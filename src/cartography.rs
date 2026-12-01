use crate::world::{Area, Level};
use eframe::egui::{Color32, ColorImage};

mod regional;
pub(crate) use regional::{generated_kind, map_texel, regional_rgb, texel_kind, woodland_albedo};
pub mod fine;

pub const SHORE_MARGIN: usize = 32;
pub const RELIEF_RADIUS: usize = 4;

// Propagate the coordinates of the closest shoreline in both directions.
// Padding keeps coastlines continuous where art meets the edge of the world.
pub fn coastal_water(l: &Level) -> ColorImage {
    let (width, height) = (l.w + 2 * SHORE_MARGIN, l.h + 2 * SHORE_MARGIN);
    let none = (100i16, 100i16);
    let mut d = vec![none; width * height];
    for (i, c) in l.cells.iter().enumerate() {
        if c.land() {
            d[(i / l.w + SHORE_MARGIN) * width + i % l.w + SHORE_MARGIN] = (0, 0);
        }
    }
    let squared = |(x, y): (i16, i16)| x * x + y * y;
    for reverse in [false, true] {
        for index in 0..d.len() {
            let i = if reverse { d.len() - 1 - index } else { index };
            if d[i] == (0, 0) {
                continue;
            }
            let (x, y) = ((i % width) as i32, (i / width) as i32);
            let dir = if reverse { 1 } else { -1 };
            for (dx, dy) in [(dir, 0), (0, dir), (dir, dir), (-dir, dir)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < width as i32 && ny < height as i32 {
                    let prev = d[ny as usize * width + nx as usize];
                    if prev == none {
                        continue;
                    }
                    let candidate = (prev.0 + dx as i16, prev.1 + dy as i16);
                    let distance = squared(candidate);
                    if distance <= (SHORE_MARGIN * SHORE_MARGIN) as i16 && distance < squared(d[i])
                    {
                        d[i] = candidate;
                    }
                }
            }
        }
    }
    let pixels = d
        .into_iter()
        .map(|v| {
            let distance = (squared(v) as f32).sqrt();
            if v == (0, 0) || distance >= SHORE_MARGIN as f32 {
                return Color32::TRANSPARENT;
            }
            let shelf = (1. - distance / SHORE_MARGIN as f32).powi(2);
            let line = |center: f32, width: f32| (1. - (distance - center).abs() / width).max(0.);
            let engrave = line(3.8, 1.15) + line(8.8, 1.4) * 0.62;
            Color32::from_rgba_unmultiplied(
                (62. + 52. * engrave) as u8,
                (133. + 39. * engrave) as u8,
                (133. + 29. * engrave) as u8,
                (78. * shelf + 32. * engrave) as u8,
            )
        })
        .collect();
    ColorImage {
        size: [width, height],
        pixels,
    }
}

pub fn relief(l: &Level, a: Area) -> ColorImage {
    let mut pixels = Vec::with_capacity((a.x1 - a.x0) * (a.y1 - a.y0));
    for y in a.y0..a.y1 {
        for x in a.x0..a.x1 {
            let cell = l.cells[y * l.w + x];
            if !cell.land() || cell.lake {
                pixels.push(Color32::TRANSPARENT);
                continue;
            }
            let z = |dx: i32, dy: i32| {
                let n = l.get(x as i32 + dx, y as i32 + dy);
                if n.land() {
                    n.height as f32
                } else {
                    cell.height as f32
                }
            };
            // Sample several distances so a single integer height step does not draw a contour.
            let gradient = |r: i32| {
                ((z(r, 0) - z(-r, 0)) * 0.62 + (z(0, r) - z(0, -r)) * 0.78) / (4 * r) as f32
            };
            let shade = ((gradient(1) + gradient(2) * 2. + gradient(RELIEF_RADIUS as i32) * 3.)
                * 5.2)
                .clamp(-78., 65.);
            pixels.push(if shade > 0. {
                Color32::from_rgba_unmultiplied(255, 235, 180, shade as u8)
            } else {
                Color32::from_rgba_unmultiplied(32, 44, 62, (-shade) as u8)
            });
        }
    }
    ColorImage {
        size: [a.x1 - a.x0, a.y1 - a.y0],
        pixels,
    }
}
