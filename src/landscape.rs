use crate::{
    import::Terrain::{self, *},
    materials::Surface,
    world::{Cell, World, OCEAN},
};
use image::RgbaImage;

// Ochre cliffs and glowing lava can both be orange. Look for charcoal-grey
// crust and a red-hot accent in the same patch before growing a lava flow.
pub fn volcanic_paint(image: &RgbaImage, x: u32, y: u32) -> bool {
    let (mut crust, mut glow) = (0, 0);
    let stride = (image.width().min(image.height()) / 400).clamp(1, 3) as i32;
    for dy in -2..=2 {
        for dx in -2..=2 {
            let (xx, yy) = (x as i32 + dx * stride, y as i32 + dy * stride);
            if xx < 0 || yy < 0 || xx >= image.width() as i32 || yy >= image.height() as i32 {
                continue;
            }
            let [r, g, b, a] = image.get_pixel(xx as u32, yy as u32).0.map(i32::from);
            if a < 80 {
                continue;
            }
            let max = r.max(g).max(b);
            crust += i32::from(max < 105 && max - r.min(g).min(b) < 33);
            glow += i32::from(r > 175 && r - g > 100 && g < 127);
        }
    }
    crust >= 4 && glow >= 1
}

// Painted ridges combine warm highlights and nearly neutral, dark rock in a
// small neighbourhood. Green crowns also have shadows, but a different hue.
pub fn painted_relief(kinds: &mut [Terrain], pinned: &[bool], image: &RgbaImage) {
    let (w, h) = image.dimensions();
    for (i, k) in kinds.iter_mut().enumerate() {
        if pinned[i] || !matches!(k, Plain | Hill | Mountain | Crops | Soil | Desert) {
            continue;
        }
        let (x, y) = ((i % w as usize) as i32, (i / w as usize) as i32);
        let [r, g, b, _] = image.get_pixel(x as u32, y as u32).0.map(i32::from);
        if b > g || r < g - 8 || r - b > 115 {
            continue;
        }
        let mut rock = 0;
        let mut leaves = 0;
        let (mut low, mut high) = (255, 0);
        for (dx, dy) in [
            (-3, -2),
            (0, -3),
            (3, -2),
            (-2, 0),
            (2, 0),
            (-3, 2),
            (0, 3),
            (3, 2),
        ] {
            let (xx, yy) = (x + dx, y + dy);
            if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 {
                continue;
            }
            let [a, c, d, alpha] = image.get_pixel(xx as u32, yy as u32).0.map(i32::from);
            if alpha < 80 {
                continue;
            }
            leaves += i32::from(c > a + 5 && c > d + 33);
            if a >= c - 4 && c >= d && c - d < 36 && a - c < 43 {
                rock += 1;
                low = low.min(c);
                high = high.max(c);
            }
        }
        if rock >= 5 && high - low >= 32 && leaves <= 1 && g - b <= 48 {
            *k = Mountain;
        } else if leaves >= 4 && g >= r - 8 && g - b >= 29 && g <= 133 {
            *k = Forest;
        }
    }
}

// A locally wider bend can have a small eroded core, just like a pond.
// Look for separate arms crossing a circle beyond the widest point.
pub fn channel(core: &[usize], depth: &[u16], w: usize, h: usize, width: u16) -> bool {
    let &peak = core.iter().max_by_key(|&&i| depth[i]).unwrap();
    let radius = depth[peak];
    if radius > width + width / 2 + 1 {
        return false;
    }
    let (x, y) = ((peak % w) as f32, (peak / w) as f32);
    let ring: [bool; 48] = std::array::from_fn(|i| {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 48.).sin_cos();
        let (xx, yy) = (
            (x + cos * 2.6 * radius as f32).round() as i32,
            (y + sin * 2.6 * radius as f32).round() as i32,
        );
        xx >= 0
            && yy >= 0
            && xx < w as i32
            && yy < h as i32
            && depth[yy as usize * w + xx as usize] > 0
    });
    // Ignore single specks and demand exits on different sides of the bend.
    let starts: Vec<_> = (0..48)
        .filter(|&i| !ring[(i + 47) % 48] && ring[i] && ring[(i + 1) % 48])
        .collect();
    starts
        .iter()
        .any(|a| starts.iter().any(|b| (8..=40).contains(&a.abs_diff(*b))))
}

fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

// Gravel seen through the last strip of shallow water. The bed disappears
// with depth while the level and outline of the painted channel stay intact.
fn shoal(water: [u8; 3], bed: [u8; 3], x: f32, y: f32, visibility: f32) -> [u8; 3] {
    let light = (x * 9.2 - y * 5.7 + 1.4 * (y * 2.9 + x * 1.7).sin()).cos();
    let stones = (light.max(0.).powi(3) - 0.25) * 23.;
    blend(
        water,
        bed.map(|ch| (f32::from(ch) + stones) as u8),
        ease(visibility),
    )
}

// The same signed shoreline that shapes the water clips the vegetation on land.
// Clumps stay attached to world coordinates when the brush reshapes a bank.
pub fn bank_detail(
    bank: &Bank,
    painted: Option<Terrain>,
    x: f32,
    y: f32,
    step: f32,
) -> Option<crate::building::Column> {
    use crate::building::{noise, Column, Material, FOLLOW};
    if step > 0.5 || !(-0.18..0.85).contains(&bank.distance) {
        return None;
    }
    if painted.is_some_and(|p| !matches!(p, Plain | Tree | Forest | Taiga | Jungle | Beach)) {
        return None;
    }
    if painted.is_none() && matches!(bank.terrain, Crops | Fire | Lava) {
        return None;
    }
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let seed = noise(ix, iy);
    // Each patch spans a few cells along a bank, with gaps between individual tufts.
    let patch = noise((ix + iy.div_euclid(3)).div_euclid(4), iy.div_euclid(3));
    let stone = seed.is_multiple_of(5);
    let fertile = matches!(
        painted.unwrap_or(bank.terrain),
        Plain | Tree | Forest | Taiga | Jungle | Soil
    );
    if !stone && (!fertile || bank.distance <= 0. || (patch % 5) < 2 || seed % 4 == 1) {
        return None;
    }
    let dx = x.fract() - (0.34 + (seed & 15) as f32 * 0.021);
    let dy = y.fract() - (0.34 + ((seed >> 8) & 15) as f32 * 0.021);
    let (u, v) = if seed & 64 == 0 { (dx, dy) } else { (dy, dx) };
    let (top, side, cap) = if stone {
        let slab = 1. - (u / 0.27).powi(2) - (v / 0.18).powi(2);
        let chip = 1. - ((u - 0.20) / 0.11).powi(2) - ((v + 0.13) / 0.085).powi(2);
        let shape = slab.max(chip * 0.43);
        if shape <= 0. {
            return None;
        }
        let exposed = ((bank.distance + 0.18) * 4.2).clamp(0., 1.);
        let h = 1 + (shape.sqrt() * exposed * (4. + (seed % 6) as f32)) as u8;
        let rock = if seed & 32 == 0 {
            Material::Granite
        } else {
            Material::Basalt
        };
        let cap = if bank.distance > 0.08 && fertile {
            Material::MossRock
        } else {
            rock
        };
        (h, rock, cap)
    } else {
        // Separate narrow blades are legible up close. Broader fans survive at
        // intermediate mesh pitches without a second distribution of plants.
        let blade = |x: f32, y: f32| (1. - x.abs() / 0.072 - y.abs() / 0.22).max(0.);
        let middle = blade(u, v);
        let left = blade(u + 0.12 + v * 0.30, v - 0.04) * 0.72;
        let right = blade(u - 0.14 - v * 0.38, v + 0.06) * 0.81;
        let tuft = middle.max(left).max(right);
        if tuft <= 0. {
            return None;
        }
        let h = 2 + (tuft * (11. + ((seed >> 5) % 8) as f32)) as u8;
        let tip = if middle > 0.70 && (seed >> 4).is_multiple_of(3) {
            Material::Thatch
        } else {
            Material::Juniper
        };
        (h, Material::Juniper, tip)
    };
    Some(Column {
        owner: 0,
        floor: FOLLOW,
        bottom: 0,
        eave: top.saturating_sub(2),
        top,
        side,
        cap,
    })
}

pub struct Bank {
    pub height: f32,
    pub rgb: [u8; 3],
    pub terrain: Terrain,
    pub distance: f32,
    pub sediment: Option<Surface>,
}

// Fine silt and gravel accumulate in pockets of a grass or woodland bank.
// Interpolate world-space noise so the margin winds across the voxel grid.
fn sediment(x: f32, y: f32, distance: f32, rgb: [u8; 3]) -> Option<(Surface, [u8; 3])> {
    let (u, v) = (x * 0.43 + y * 0.17, y * 0.43 - x * 0.17);
    let (ix, iy) = (u.floor() as i32, v.floor() as i32);
    let (a, b) = (ease(u - u.floor()), ease(v - v.floor()));
    let grain = |i, j| (crate::building::noise(i, j) & 255) as f32 / 255.;
    let row = |j| grain(ix, j) * (1. - a) + grain(ix + 1, j) * a;
    let patch = row(iy) * (1. - b) + row(iy + 1) * b;
    let cover = ease(((patch - 0.31) * 0.61 - distance) / 0.16);
    if cover <= 0.1 {
        return None;
    }
    let (skin, color) = if patch > 0.55 {
        (
            Surface::Gravel,
            blend([110, 119, 103], [139, 140, 114], ease(distance * 3.)),
        )
    } else {
        (Surface::Soil, [119, 109, 86])
    };
    Some((skin, blend(rgb, color, 0.68 * cover)))
}

// A hand-painted channel has one water level per stroke. Resolve its banks between cell centres.
pub fn painted_bank(w: &World, x: f32, y: f32) -> Option<Bank> {
    let level = &w.levels[0];
    if x < 0.5 || y < 0.5 || x >= level.w as f32 - 0.5 || y >= level.h as f32 - 0.5 {
        return None;
    }
    let (xx, yy) = (x - 0.5, y - 0.5);
    let i = yy.floor() as usize * level.w + xx.floor() as usize;
    let indices = [i, i + 1, i + level.w, i + level.w + 1];
    let cells = indices.map(|n| level.cells[n]);
    if cells.iter().all(|c| !c.lake)
        || cells.iter().any(|c| !c.land())
        || !indices
            .iter()
            .any(|&n| level.cells[n].lake && !w.base.level.cells[n].lake)
    {
        return None;
    }
    let (u, v) = (xx.fract(), yy.fract());
    let weights = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
    let mut dry = 0.;
    let mut bank_z = 0.;
    let mut water_z = 0.;
    let mut bank_rgb = [0.; 3];
    let mut water_rgb = [0.; 3];
    let mut dominant = (i, -1.);
    for ((c, t), n) in cells.into_iter().zip(weights).zip(indices) {
        let (z, rgb) = if c.lake {
            (&mut water_z, &mut water_rgb)
        } else {
            dry += t;
            if t > dominant.1 {
                dominant = (n, t);
            }
            (&mut bank_z, &mut bank_rgb)
        };
        *z += f32::from(c.height) * t;
        for (out, ch) in rgb.iter_mut().zip(c.rgb) {
            *out += f32::from(ch) * t;
        }
    }
    if dry < 0.001 {
        return Some(Bank {
            height: f32::from(w.cell(x.floor() as i32, y.floor() as i32).height),
            rgb: water_rgb.map(|ch| (ch / (1. - dry)).round() as u8),
            terrain: Lake,
            distance: -1.,
            sediment: None,
        });
    }
    if dry >= 0.999 {
        return None;
    }
    let water = water_z / (1. - dry);
    let distance = dry - 0.5;
    let (height, rgb, terrain) = if distance > 0. {
        let t = ease(2. * distance);
        (
            water + (bank_z / dry - water) * t,
            blend([115, 116, 87], bank_rgb.map(|v| (v / dry) as u8), t),
            Soil,
        )
    } else {
        (
            water,
            shoal(
                water_rgb.map(|v| (v / (1. - dry)) as u8),
                [139, 164, 139],
                x,
                y,
                dry * 2.,
            ),
            Lake,
        )
    };
    let deposit = if distance > 0. && distance < 0.40 {
        let cell = level.cells[dominant.0];
        let kind = cell
            .biome
            .or_else(|| w.base.imported.as_ref().map(|m| m.terrain[dominant.0]));
        let [r, g, b] = cell.rgb.map(i16::from);
        let grassy = kind.map_or(g > b + 12 && g + 12 > r, |k| {
            matches!(k, Plain | Tree | Forest | Taiga | Jungle)
        });
        if grassy {
            sediment(x, y, distance, rgb)
        } else {
            None
        }
    } else {
        None
    };
    Some(Bank {
        height,
        rgb: deposit.map_or(rgb, |d| d.1),
        terrain,
        distance,
        sediment: deposit.map(|d| d.0),
    })
}

// Resolve the generated sandy shore at voxel scale using the neighbouring terrain cells.
pub fn sandy_shore(world: &World, x: f32, y: f32) -> Option<Bank> {
    let level = &world.levels[0];
    if x < 1. || x >= level.w as f32 - 1. || y < 80. || y >= level.h as f32 - 80. {
        return None;
    }
    let center = world.cell(x.floor() as i32, y.floor() as i32);
    if center.height > 3 || center.lake || (!center.land() && center.rgb[1] < 125) {
        return None;
    }
    let (u, v) = (x - 0.5, y - 0.5);
    let (ix, iy) = (u.floor() as usize, v.floor() as usize);
    let (u, v) = (u.fract(), v.fract());
    let mut land = 0.;
    let mut height = 0.;
    let mut sand = [0.; 3];
    for (dx, dy, weight) in [
        (0, 0, (1. - u) * (1. - v)),
        (1, 0, u * (1. - v)),
        (0, 1, (1. - u) * v),
        (1, 1, u * v),
    ] {
        let i = (iy + dy) * level.w + ix + dx;
        if !world.edits.is_empty() && world.changed_relief(i) {
            return None;
        }
        let cell = level.cells[i];
        if cell.land() {
            land += weight;
            height += weight * cell.height as f32;
            for (out, ch) in sand.iter_mut().zip(cell.rgb) {
                *out += weight * ch as f32;
            }
        }
    }
    if !(0.001..0.999).contains(&land) {
        return None;
    }
    let distance = land - 0.5;
    let (height, rgb, terrain) = if distance <= 0. {
        (
            0.,
            shoal([64, 139, 148], [160, 181, 154], x, y, land * 2.),
            Sea,
        )
    } else {
        let t = ease(distance * 2.);
        (
            height / land * t,
            blend([157, 145, 113], sand.map(|ch| (ch / land) as u8), t),
            Beach,
        )
    };
    Some(Bank {
        height,
        rgb,
        terrain,
        distance,
        sediment: None,
    })
}

// Signed distance to the bank, in eighths of a terrain cell. A diagonal step
// costs 11/8. Saturation bounds memory and keeps the two passes independent of zoom.
pub struct Banks {
    signed: Vec<i8>,
    w: usize,
    h: usize,
}
impl Banks {
    pub(crate) fn cell_distance(&self, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return f32::INFINITY;
        }
        f32::from(self.signed[y as usize * self.w + x as usize]) / 8.
    }

    pub fn new(kinds: &[Terrain], w: usize, h: usize) -> Self {
        let mut dist = vec![127u8; kinds.len()];
        for reverse in [false, true] {
            let s = if reverse { 1 } else { -1 };
            for n in 0..kinds.len() {
                let i = if reverse { kinds.len() - 1 - n } else { n };
                let (x, y) = ((i % w) as i32, (i / w) as i32);
                for (dx, dy, cost) in [(s, 0, 8), (0, s, 8), (s, s, 11), (-s, s, 11)] {
                    let (xx, yy) = (x + dx, y + dy);
                    if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 {
                        continue;
                    }
                    let j = yy as usize * w + xx as usize;
                    let d = if kinds[i].wet() != kinds[j].wet() {
                        cost / 2
                    } else {
                        dist[j].saturating_add(cost)
                    };
                    dist[i] = dist[i].min(d);
                }
            }
        }
        let signed = dist
            .into_iter()
            .zip(kinds)
            .map(|(d, k)| if k.wet() { -(d as i8) } else { d as i8 })
            .collect();
        Self { signed, w, h }
    }

    pub fn shape_land(&self, cells: &mut [Cell], kinds: &[Terrain], image: &RgbaImage) {
        let heights: Vec<_> = cells.iter().map(|c| c.height as u32).collect();
        // A separable tent joins painted fragments into slopes. Keep some local
        // relief so the bright crest and shaded flank of a drawn peak survive.
        let mut row = vec![0u32; cells.len()];
        let idx = |i: usize, off: i32, vertical: bool| {
            if vertical {
                ((i / self.w) as i32 + off).clamp(0, self.h as i32 - 1) as usize * self.w
                    + i % self.w
            } else {
                i / self.w * self.w
                    + ((i % self.w) as i32 + off).clamp(0, self.w as i32 - 1) as usize
            }
        };
        for (i, out) in row.iter_mut().enumerate() {
            if self.signed[i] < -4 * 8 {
                continue;
            }
            *out = (-4i32..=4)
                .map(|d| (5 - d.unsigned_abs()) * heights[idx(i, d, false)])
                .sum();
        }
        for (i, c) in cells.iter_mut().enumerate() {
            if kinds[i].wet() {
                continue;
            }
            let avg = (-4i32..=4)
                .map(|d| (5 - d.unsigned_abs()) * row[idx(i, d, true)])
                .sum::<u32>() as f32
                / 625.;
            let [r, g, b, _] = image.get_pixel((i % self.w) as u32, (i / self.w) as u32).0;
            let tone = g as f32 / 255.;
            let ridge = if kinds[i] == Mountain {
                (tone - 0.48) * 8.
            } else {
                0.
            };
            let z = (avg * 0.64 + c.height as f32 * 0.36 + ridge).max(1.);
            let d = self.signed[i] as f32 / 8.;
            c.height = (1. + (z - 1.) * ease(d / 11.).sqrt()).round() as u8;
            if matches!(kinds[i], Mountain | Hill | Forest | Tree | Desert) {
                let art = [r, g, b].map(|v| (v as f32 * 0.80 + 33.) as u8);
                c.rgb = blend(c.rgb, art, if kinds[i] == Mountain { 0.53 } else { 0.35 });
            }
        }
    }

    pub fn sample(&self, world: &World, x: f32, y: f32) -> Option<Bank> {
        let m = world.base.imported.as_ref()?;
        let (cx, cy) = (x.floor() as i32, y.floor() as i32);
        let center = m.at(cx, cy)?;
        let ci = cy as usize * self.w + cx as usize;
        if self.signed[ci] > 25
            || (self.signed[ci] < -115
                && center == Sea
                && m.source.image.get_pixel(cx as u32, cy as u32)[3] < 80)
        {
            return None;
        }
        let (xx, yy) = (x - 0.5, y - 0.5);
        let (ix, iy) = (xx.floor() as i32, yy.floor() as i32);
        let (u, v) = (xx - xx.floor(), yy - yy.floor());
        let (mut d, mut land_z, mut land_w) = (0., 0., 0.);
        let mut land_rgb = [0.; 3];
        let (mut dry, mut water) = (Plain, if center.wet() { center } else { Lake });
        let (mut best_dry, mut best_wet) = (-1., -1.);
        let mut opacity = 0.;
        for (ox, oy, wt) in [
            (0, 0, (1. - u) * (1. - v)),
            (1, 0, u * (1. - v)),
            (0, 1, (1. - u) * v),
            (1, 1, u * v),
        ] {
            let px = (ix + ox).clamp(0, self.w as i32 - 1) as usize;
            let py = (iy + oy).clamp(0, self.h as i32 - 1) as usize;
            let i = py * self.w + px;
            if !world.edits.is_empty() && world.changed_relief(i) {
                return None;
            }
            d += self.signed[i] as f32 * wt / 8.;
            opacity += m.source.image.get_pixel(px as u32, py as u32)[3] as f32 * wt / 255.;
            let k = m.terrain[i];
            if k.wet() {
                if wt > best_wet {
                    best_wet = wt;
                    water = k
                }
            } else {
                if wt > best_dry {
                    best_dry = wt;
                    dry = k
                }
                let cell = world.levels[0].cells[i];
                land_z += cell.height as f32 * wt;
                for (a, b) in land_rgb.iter_mut().zip(cell.rgb) {
                    *a += wt * b as f32
                }
                land_w += wt;
            }
        }
        let water_z = if water == Sea { 0. } else { 1. };
        let sand = matches!(dry, Desert | Beach | Sandstone);
        let rgb = if d <= 0. {
            let depth = -d;
            let shoal = if sand {
                [130, 165, 147]
            } else {
                [101, 153, 152]
            };
            let deep = if water == Sea {
                [35, 75, 98]
            } else {
                [41, 104, 131]
            };
            let rgb = blend(shoal, deep, ease(depth / 4.7).sqrt());
            let wave = (y * 5.2 + x * 0.9 + 1.3 * (x * 1.7 + y * 0.75).sin()).cos();
            let rgb = rgb.map(|v| (v as f32 + 4. * wave) as u8);
            let rgb = blend(rgb, [184, 211, 194], 0.45 * (1. - (depth / 0.30).min(1.)));
            if water == Sea {
                blend(rgb, OCEAN, ease((depth - 4.) / 7.) * (1. - opacity))
            } else {
                rgb
            }
        } else {
            let base = land_rgb.map(|v| (v / land_w.max(0.001)) as u8);
            let edge = if sand {
                [186, 164, 118]
            } else if matches!(dry, Mountain | Granite | Basalt) {
                blend([121, 130, 132], base, 0.55)
            } else {
                [124, 139, 99]
            };
            blend(edge, base, ease(d / 1.65))
        };
        let height = if d <= 0. {
            water_z
        } else {
            let z = land_z / land_w.max(0.001);
            water_z + (z - water_z) * ease(d / 1.45)
        };
        Some(Bank {
            height,
            rgb,
            terrain: if d <= 0. { water } else { dry },
            distance: d,
            sediment: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::Material;

    #[test]
    fn a_painted_river_deposits_sediment_only_on_vegetated_banks() {
        use crate::{
            import::{interpret, Source, Swatch},
            sculpt::{Brush, Operation},
            world::Stroke,
        };
        use std::sync::Arc;
        let source = Arc::new(Source {
            name: "Åbrink".into(),
            original_size: [48, 20],
            image: image::RgbaImage::from_pixel(48, 20, image::Rgba([80, 125, 68, 255])),
        });
        for terrain in [Forest, Granite, Desert, Crops] {
            let mut world = World::new(interpret(
                source.clone(),
                vec![Swatch {
                    rgb: [80, 125, 68],
                    terrain,
                }],
            ));
            let brush = Brush {
                radius: 1.28,
                ..Brush::default()
            };
            let mut stroke = Stroke::default();
            for x in 3..45 {
                world.dab(&mut stroke, [x as f32 + 0.5, 10.5], brush, Operation::Lake);
            }
            let water = world.cell(24, 10).height as f32;
            let (mut gravel, mut silt, mut gaps) = (0, 0, 0);
            for x in 32..352 {
                for y in 62..108 {
                    let Some(b) =
                        painted_bank(&world, (x as f32 + 0.5) / 8., (y as f32 + 0.5) / 8.)
                    else {
                        continue;
                    };
                    if b.distance <= 0. {
                        assert!((b.height - water).abs() < 0.001 && b.sediment.is_none());
                    } else if b.distance < 0.4 {
                        match b.sediment {
                            Some(Surface::Gravel) => gravel += 1,
                            Some(Surface::Soil) => silt += 1,
                            None => gaps += 1,
                            _ => unreachable!(),
                        }
                    }
                }
            }
            assert!(gaps > 0);
            assert_eq!(
                (gravel > 0, silt > 0),
                (terrain == Forest, terrain == Forest)
            );
        }
    }

    #[test]
    fn shore_plants_grow_in_patches_on_dry_ground_and_respect_paint() {
        let bank = |distance, terrain| Bank {
            distance,
            terrain,
            rgb: [0; 3],
            height: 1.,
            sediment: None,
        };
        let dry = bank(0.24, Soil);
        let wet = bank(-0.12, Lake);
        let deep = bank(-0.40, Lake);
        let mut tufts = 0;
        let mut rocks = 0;
        for i in 0..16 * 12 {
            for j in 0..16 {
                let (x, y) = ((i as f32 + 0.5) / 16., 7. + (j as f32 + 0.5) / 16.);
                assert!(bank_detail(&dry, Some(Crops), x, y, 0.0625).is_none());
                assert!(bank_detail(&deep, None, x, y, 0.0625).is_none());
                assert!(bank_detail(&dry, None, x, y, 1.).is_none());
                let here = bank_detail(&dry, Some(Forest), x, y, 0.0625);
                assert_eq!(here, bank_detail(&dry, Some(Forest), x, y, 0.25));
                if let Some(c) = here {
                    assert!(c.valid());
                    tufts += usize::from(c.side == Material::Juniper);
                }
                if let Some(c) = bank_detail(&wet, None, x, y, 0.0625) {
                    assert!(
                        c.valid()
                            && matches!(c.side, Material::Granite | Material::Basalt)
                            && c.top <= 4
                    );
                    rocks += 1;
                }
            }
        }
        assert!(tufts > 10 && rocks > 10);
    }
}
