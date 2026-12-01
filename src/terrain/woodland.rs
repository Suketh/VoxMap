use crate::{
    building::{Column, Material},
    import::{Terrain, WoodlandProfile},
    world::World,
};

// Evaluate the distance at the trunk's terrain cell. Sampling the bank at each
// branch could turn one side of a birch into a different species.
pub(crate) fn woodland_shore(w: &World, x: i32, y: i32) -> f32 {
    if w.changed_water == 0 {
        if let Some(banks) = w.base.imported.as_ref().and_then(|m| m.banks.as_ref()) {
            return (1. - banks.cell_distance(x, y) / 3.5).clamp(0., 1.);
        }
    }
    let level = &w.levels[0];
    if x < 0 || y < 0 || x as usize >= level.w || y as usize >= level.h {
        return 0.;
    }
    // Keep key and distance in one relaxed atomic: concurrent views can evict
    // one another's entry, but cannot read a different cell's distance.
    use std::sync::atomic::Ordering::Relaxed;
    let key = (y as u64 * level.w as u64 + x as u64 + 1) << 8;
    let cached = w.woodland_shore_cache.load(Relaxed);
    if cached & !255 == key {
        return 1. - f32::from(cached as u8) / 28.;
    }
    let wet = |c: &crate::world::Cell| c.lake || !c.land();
    let mut best = 28;
    let interior = x >= 3 && y >= 3 && x + 3 < level.w as i32 && y + 3 < level.h as i32;
    for dy in [0_i32, -1, 1, -2, 2, -3, 3] {
        let costs = &BANK_COSTS[(dy + 3) as usize];
        if dy != 0 && best <= costs[3] {
            break;
        }
        let row = y + dy;
        if interior {
            // One range check covers all seven potential samples in the row.
            let start = row as usize * level.w + x as usize - 3;
            let cells = level.cells[start..].first_chunk::<7>().unwrap();
            best = row_distance(best, costs, |i| wet(&cells[i]));
        } else if (0..level.h as i32).contains(&row) {
            let start = row as usize * level.w;
            let cells = &level.cells[start..start + level.w];
            best = row_distance(best, costs, |i| {
                cells.get((x + i as i32 - 3) as usize).is_some_and(wet)
            });
        }
    }
    w.woodland_shore_cache.store(key | u64::from(best), Relaxed);
    1. - f32::from(best) / 28.
}

// Costs are eighths of a terrain cell, matching the imported Banks distance
// transform: a cardinal step costs 8, a diagonal 11, and the final step ends
// halfway between land and water. The three off-axis costs of 15, 23 and 26
// reproduce Banks' two ordered passes. Looking up this small kernel keeps
// unedited shores identical when a lake changes elsewhere on the map.
const BANK_COSTS: [[u8; 7]; 7] = [
    [27, 24, 21, 20, 21, 24, 27],
    [24, 16, 13, 12, 13, 16, 24],
    [21, 13, 5, 4, 5, 13, 21],
    [20, 12, 4, 28, 4, 12, 20],
    [23, 15, 5, 4, 5, 13, 21],
    [26, 16, 13, 12, 13, 16, 24],
    [27, 24, 21, 20, 21, 24, 27],
];

#[inline]
fn row_distance(best: u8, costs: &[u8; 7], wet: impl Fn(usize) -> bool) -> u8 {
    if costs[3] < best && wet(3) {
        return costs[3];
    }
    for dx in 1..4 {
        if costs[3 + dx] >= best {
            break;
        }
        if wet(3 + dx) {
            return costs[3 + dx];
        }
        if wet(3 - dx) {
            return best.min(costs[3 - dx]);
        }
    }
    best
}

pub(crate) fn woodland_context(
    w: &World,
    x: i32,
    y: i32,
) -> Option<(Terrain, WoodlandProfile, f32)> {
    let c = w.cell(x, y);
    if !c.land() || c.lake {
        return None;
    }
    let kind = c.biome.or_else(|| w.base.imported.as_ref()?.at(x, y))?;
    kind.woodland().then(|| {
        (
            kind,
            c.woodland.unwrap_or_default(),
            woodland_shore(w, x, y),
        )
    })
}

// Picking uses the same visibility rules as the voxel renderer, including
// overlying stamps, reeds and banks. Every crown column has woody sides.
pub(crate) fn woodland_at(w: &World, x: f32, y: f32, step: f32) -> Option<Column> {
    let level = ((step * 16.).log2().round() as i32).clamp(0, 4) as usize;
    let pitch = super::pitch(level);
    let tile = ((x / pitch).floor() as i32, (y / pitch).floor() as i32);
    if w.build.get(level, tile).is_some() {
        return None;
    }
    let s = super::sample(w, level, tile.0, tile.1, 255);
    s.object.filter(|c| {
        s.kind.is_some_and(Terrain::woodland)
            && matches!(c.side, Material::Timber | Material::BirchBark)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        import::{interpret_with, ImportRules, Source, Swatch},
        landscape::Banks,
        world::Edit,
    };
    use std::sync::Arc;

    #[test]
    fn shore_follows_edited_lakes_and_matches_imported_banks_up_to_map_edges() {
        let (width, height) = (19, 16);
        let green = [35, 100, 42];
        let blue = [45, 122, 161];
        let mut kinds = vec![Terrain::Forest; width * height];
        let image = image::RgbaImage::from_fn(width as u32, height as u32, |x, y| {
            let lake = x == 3 && y <= 8 || x == 7 && (3..=4).contains(&y) || x >= 16 && y > 9;
            let [r, g, b] = if lake {
                kinds[y as usize * width + x as usize] = Terrain::Lake;
                blue
            } else {
                green
            };
            image::Rgba([r, g, b, 255])
        });
        let mut world = World::new(interpret_with(
            Arc::new(Source {
                name: "Strandprov".into(),
                original_size: [width as u32, height as u32],
                image,
            }),
            vec![
                Swatch {
                    rgb: green,
                    terrain: Terrain::Forest,
                },
                Swatch {
                    rgb: blue,
                    terrain: Terrain::Lake,
                },
            ],
            ImportRules::Landscape,
        ));
        let check = |world: &World, kinds: &[Terrain]| {
            let banks = Banks::new(kinds, width, height);
            for y in 0..height {
                for x in 0..width {
                    if !kinds[y * width + x].wet() {
                        let factor =
                            (1. - banks.cell_distance(x as i32, y as i32) / 3.5).clamp(0., 1.);
                        assert_eq!(
                            woodland_shore(world, x as i32, y as i32),
                            factor,
                            "avstånd i ruta {x}, {y}"
                        );
                    }
                }
            }
        };
        check(&world, &kinds);
        // A new one-cell pond touches the edge; raising land also dries sections
        // of an imported lake. Distant shores must be identical across the edit.
        for (x, y, lake) in [(0, 15, true), (3, 0, false), (7, 3, false), (7, 4, false)] {
            let i = y * width + x;
            let original = Edit::from(world.base.level.cells[i]);
            world.set(i, Some(Edit { lake, ..original }));
            kinds[i] = if lake { Terrain::Lake } else { Terrain::Forest };
            check(&world, &kinds);
        }
        // Reading the same dry cell immediately after painting/undoing its pond
        // must not reuse the previous cached distance.
        let before = woodland_shore(&world, 11, 6);
        let i = 6 * width + 12;
        let ground = Edit::from(world.base.level.cells[i]);
        world.set(
            i,
            Some(Edit {
                lake: true,
                ..ground
            }),
        );
        let after = woodland_shore(&world, 11, 6);
        assert!(after > before);
        world.set(i, None);
        assert_eq!(woodland_shore(&world, 11, 6), before);
    }
}
