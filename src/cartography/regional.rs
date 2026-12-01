use crate::{
    import::Terrain::{self, *},
    world::{Cell, World},
};
use eframe::egui::Color32;
use std::sync::OnceLock;

// One signed tone per material family and terrain cell, with box-filtered
// levels. Neither the cost nor the resolution depends on the size of a world.
const SIDE: usize = 256;
const FAMILIES: usize = 10;
type Tone = [i8; FAMILIES];
const MEADOW: usize = 0;
const CANOPY: usize = 1;
const CONIFERS: usize = 2;
const FIELD: usize = 3;
const ROCK: usize = 4;
const DUNE: usize = 5;
const WATER: usize = 6;
const ICE: usize = 7;
const SOIL: usize = 8;
const LAVA: usize = 9;

static LEVELS: OnceLock<Vec<Vec<Tone>>> = OnceLock::new();

// A periodic field used only while building the small texture pyramid.
fn noise(x: i32, y: i32, period: i32, salt: i32) -> f32 {
    let count = SIDE as i32 / period;
    let at = |dx: i32, dy: i32| {
        let h = crate::building::noise(
            (x.div_euclid(period) + dx).rem_euclid(count) + salt,
            (y.div_euclid(period) + dy).rem_euclid(count),
        );
        ((h >> 16) as f32 / 32767.5) - 1.
    };
    let smooth = |i: i32| {
        let a = i.rem_euclid(period) as f32 / period as f32;
        a * a * (3. - 2. * a)
    };
    let (u, v) = (smooth(x), smooth(y));
    (at(0, 0) * (1. - u) + at(1, 0) * u) * (1. - v) + (at(0, 1) * (1. - u) + at(1, 1) * u) * v
}

fn tones(x: i32, y: i32) -> Tone {
    let broad = noise(x, y, 32, 57);
    let patch = noise(x, y, 8, 394);
    let tuft = noise(x, y, 4, 278);
    let (u, v) = (x as f32, y as f32);
    let phase = std::f32::consts::TAU / SIDE as f32;
    let dune = ((15. * u + 7. * v) * phase + 3.6 * broad + 0.7 * patch).sin();
    let seam = ((7. * u - 13. * v) * phase + 3.4 * broad + patch).sin();
    let swell = ((2. * u + 16. * v) * phase + 2.0 * broad + 0.8 * patch).cos();
    // The crops in the world run along Y. Wide strips survive after the
    // individual modelled rows become smaller than a pixel.
    let strip = noise(x * 4, y, 16, 911);
    [
        13. * broad + 8. * patch + 2. * tuft,
        13. * broad + 16. * patch + 4. * tuft,
        8. * broad + 13. * noise(x * 2 + y, y, 8, 783) + 3. * tuft,
        7. * broad + 13. * strip,
        6. * broad + 5. * patch + 14. * (seam.abs() - 0.62),
        5. * broad + 11. * dune.max(0.).powi(2) - 3.,
        8. * broad + 3. * patch + 8. * swell * (0.55 + 0.45 * patch),
        4. * broad - 12. * (1. - 3. * seam.abs()).max(0.) + 1.,
        9. * broad + 5. * patch + 3. * tuft,
        4. * broad + 13. * (1. - 2. * seam.abs()).max(0.) - 3.,
    ]
    .map(|v| v.round() as i8)
}

fn levels() -> &'static [Vec<Tone>] {
    LEVELS.get_or_init(|| {
        let base = (0..SIDE * SIDE)
            .map(|i| tones((i % SIDE) as i32, (i / SIDE) as i32))
            .collect();
        let mut layers = vec![base];
        let mut size = SIDE;
        while size > 1 {
            let parent: &Vec<Tone> = layers.last().unwrap();
            let half = size / 2;
            let next = (0..half * half)
                .map(|i| {
                    let start = (i / half * size + i % half) * 2;
                    std::array::from_fn(|k| {
                        let sum = [0, 1, size, size + 1]
                            .map(|d| i16::from(parent[start + d][k]))
                            .into_iter()
                            .sum::<i16>();
                        (f32::from(sum) * 0.25).round() as i8
                    })
                })
                .collect();
            layers.push(next);
            size = half;
        }
        layers
    })
}

fn filtered(family: usize, x: f32, y: f32, footprint: f32) -> f32 {
    let layers = levels();
    let level = (footprint as u32).max(1).ilog2().min(SIDE.ilog2()) as usize;
    let at = |n: usize| {
        let size = SIDE >> n;
        let inv = 1. / (1 << n) as f32;
        let (x, y) = (x * inv - 0.5, y * inv - 0.5);
        let (ix, iy) = (x.floor(), y.floor());
        let (u, v) = (x - ix, y - iy);
        let texel = |dx, dy| {
            let col = ((ix as i32 + dx) as usize) & (size - 1);
            let row = ((iy as i32 + dy) as usize) & (size - 1);
            f32::from(layers[n][row * size + col][family])
        };
        let a = texel(0, 0);
        if u == 0. && v == 0. {
            return a;
        }
        let low = a + u * (texel(1, 0) - a);
        let b = texel(0, 1);
        low + v * (b + u * (texel(1, 1) - b) - low)
    };
    let fine = at(level);
    let mix = footprint / (1 << level) as f32 - 1.;
    if mix > 0. && level + 1 < layers.len() {
        fine + mix * (at(level + 1) - fine)
    } else {
        fine
    }
}

/// Sample in terrain-cell coordinates, with an explicit footprint in those
/// units. This is shared by the top-down map and the voxel terrain.
pub(crate) fn regional_rgb(
    kind: Option<Terrain>,
    polar_ice: bool,
    rgb: [u8; 3],
    x: f32,
    y: f32,
    footprint: f32,
) -> [u8; 3] {
    let (family, channels) = if polar_ice {
        (ICE, [1.24, 0.83, 0.65])
    } else {
        match kind {
            // Dry grass warms toward straw, sheltered patches retain more blue.
            Some(Plain | Hill) => (MEADOW, [1.36, 0.70, -0.22]),
            Some(Forest | Tree) => (CANOPY, [1.12, 0.93, 0.25]),
            Some(Jungle) => (CANOPY, [0.57, 0.92, 0.58]),
            Some(Taiga) => (CONIFERS, [0.75, 1.00, 0.68]),
            Some(Crops) => (FIELD, [1.03, 0.97, 0.60]),
            Some(Mountain | Granite | Sandstone | Basalt | IronOre | CopperOre | Coal) => {
                (ROCK, [0.90, 0.97, 1.07])
            }
            Some(Desert) => (DUNE, [1.02, 0.93, 0.72]),
            Some(Beach) => (DUNE, [0.51, 0.47, 0.36]),
            Some(Lake | River | Water) => (WATER, [0.58, 1.02, 0.88]),
            Some(Sea) => (WATER, [0.50, 0.83, 0.97]),
            Some(Soil) => (SOIL, [1.05, 0.88, 0.70]),
            Some(Fire | Lava) => (LAVA, [1.18, 0.75, 0.36]),
            None => return rgb,
        }
    };
    let value = filtered(family, x, y, footprint);
    let opening = if footprint < 4. && matches!(kind, Some(Forest | Taiga)) && !polar_ice {
        let (_, glade) = crate::import::stand(x.floor() as i32, y.floor() as i32);
        (1. - glade * 0.5).max(0.) * ((4. - footprint) / 3.).min(1.)
    } else {
        0.
    };
    std::array::from_fn(|i| {
        (f32::from(rgb[i]) + value * channels[i] + opening * [13., 11., 3.][i]).round() as u8
    })
}

pub(crate) fn generated_kind(rgb: [u8; 3], height: u8) -> Terrain {
    if height <= 4 && rgb[0] > rgb[2].saturating_add(35) {
        Beach
    } else if height > 36 {
        Mountain
    } else {
        Plain
    }
}

// Bake the clearing and canopy colours before reducing the terrain pyramid.
// Small clearings then contribute to the colour of the entire forest at atlas scale.
pub(crate) fn woodland_albedo(
    world: &World,
    kind: Terrain,
    rgb: [u8; 3],
    profile: crate::import::WoodlandProfile,
    x: i32,
    y: i32,
) -> [u8; 3] {
    use crate::import::{woodland_coverage, WoodlandMix};
    let shore = crate::terrain::woodland_shore(world, x, y);
    let cover = woodland_coverage(kind, x, y, profile, shore);
    let density = f32::from(profile.density.min(100)) / 100.;
    let shade = (cover * 1.55 + density * 0.30).min(1.);
    let canopy = match profile.mix {
        WoodlandMix::Mixed => rgb,
        WoodlandMix::Spruce => [48, 86, 74],
        WoodlandMix::Birch => [104, 139, 73],
        WoodlandMix::Oak => [74, 109, 57],
    };
    let meadow = [137., 153., 95.];
    std::array::from_fn(|i| (meadow[i] + (f32::from(canopy[i]) - meadow[i]) * shade).round() as u8)
}

/// The land cover a map texel shows: painted biome, then the imported or
/// generated interpretation.
pub(crate) fn texel_kind(w: &World, c: Cell, x: usize, y: usize) -> Option<Terrain> {
    c.biome.or_else(|| {
        if c.lake && !w.base.level.cells[y * w.base.level.w + x].lake {
            Some(Lake)
        } else if let Some(m) = w.base.imported.as_ref() {
            m.at(x as i32, y as i32)
        } else if w.base.seed.is_none() {
            None
        } else if !c.land() {
            Some(Sea)
        } else {
            Some(generated_kind(c.rgb, c.height))
        }
    })
}

pub(crate) fn map_texel(w: &World, c: Cell, x: usize, y: usize) -> Color32 {
    let imported = w.base.imported.as_ref();
    let alpha = if w.base.polar {
        255
    } else if let Some(m) = imported {
        m.source.image.get_pixel(x as u32, y as u32).0[3]
    } else {
        c.coverage
    };
    if alpha == 0 {
        return Color32::TRANSPARENT;
    }
    let ice = w.base.polar
        && c.land()
        && !c.lake
        && c.biome.is_none()
        && y.min(w.base.level.h - 1 - y) < 80;
    let kind = texel_kind(w, c, x, y);
    let pos = eframe::egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
    let base = if ice || c.lake {
        c.rgb
    } else {
        crate::terrain::map_rock(w, kind, c.rgb, pos, f32::from(c.height))
            .map_or(c.rgb, |(_, rock)| rock)
    };
    let rgb = regional_rgb(kind, ice, base, pos.x, pos.y, 1.);
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_keep_their_direction_and_are_area_filtered_at_distance() {
        let tone = |x, y, footprint| regional_rgb(Some(Crops), false, [146; 3], x, y, footprint)[1];
        let (mut across, mut along) = (0, 0);
        for y in 0..32 {
            for x in 0..64 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                across += u32::from(tone(px, py, 1.).abs_diff(tone(px + 1., py, 1.)));
                along += u32::from(tone(px, py, 1.).abs_diff(tone(px, py + 1., 1.)));
            }
        }
        assert!(across > along * 2);
        for start in [-4., 0., 24., 252., 256.] {
            let mut sum = 0u32;
            for y in 0..4 {
                for x in 0..4 {
                    sum += u32::from(tone(start + x as f32 + 0.5, y as f32 + 0.5, 1.));
                }
            }
            let coarse = i32::from(tone(start + 2., 2., 4.));
            assert!((coarse - (sum as i32 + 8) / 16).abs() <= 2);
        }
    }
}
