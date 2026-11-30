use crate::{
    import::Terrain::{self, *},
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

pub fn pebble(x: f32, y: f32, step: f32) -> Option<crate::building::Column> {
    use crate::building::{noise, Column, Material, FOLLOW};
    if step > 0.5 {
        return None;
    }
    let seed = noise(x.floor() as i32, y.floor() as i32);
    if !seed.is_multiple_of(6) {
        return None;
    }
    let dx = (x.fract() - 0.3 - (seed % 41) as f32 / 100.) / 0.29;
    let dy = (y.fract() - 0.34 - ((seed >> 8) % 37) as f32 / 100.) / 0.20;
    let r = dx * dx + dy * dy;
    if r >= 1. {
        return None;
    }
    let h = 1 + ((1. - r).sqrt() * (3. + (seed % 5) as f32)) as u8;
    Some(Column {
        owner: 0,
        floor: FOLLOW,
        bottom: 0,
        eave: h,
        top: h,
        side: Material::Stone,
        cap: Material::Granite,
    })
}

pub struct Bank {
    pub height: f32,
    pub rgb: [u8; 3],
    pub terrain: Terrain,
    pub distance: f32,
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
    for (c, t) in cells.into_iter().zip(weights) {
        let (z, rgb) = if c.lake {
            (&mut water_z, &mut water_rgb)
        } else {
            dry += t;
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
            blend([143, 142, 108], bank_rgb.map(|v| (v / dry) as u8), t),
            Soil,
        )
    } else {
        (
            water,
            blend(
                water_rgb.map(|v| (v / (1. - dry)) as u8),
                [134, 172, 156],
                ease(dry * 2.),
            ),
            Lake,
        )
    };
    Some(Bank {
        height,
        rgb,
        terrain,
        distance,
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
            blend([64, 139, 148], [172, 195, 175], ease(land * 2.)),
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
        })
    }
}
