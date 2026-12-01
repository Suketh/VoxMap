use super::{Surface, BARK_ORIGIN, BORDER, COLUMNS, GLASS_ORIGIN, INNER, PATCH_INNER, TILE};
use eframe::egui::ColorImage;
use std::sync::OnceLock;

// Keep a compact filtered copy for the CPU ray marcher, shared by every editor.
// Each material has private mip levels, including the two inset bark/glass patches.
const SIDE: usize = 128;
const COUNT: usize = Surface::Bark as usize + 1;
static ATLAS: OnceLock<Atlas> = OnceLock::new();

pub(crate) struct Atlas {
    levels: Vec<Vec<[u8; 3]>>,
}

pub(super) fn prepare(image: &ColorImage) {
    ATLAS.get_or_init(|| Atlas::from_image(image));
}

pub(crate) fn shared() -> &'static Atlas {
    if ATLAS.get().is_none() {
        // Standalone renderers need no egui context. image() also prepares this sampler.
        let _ = super::image();
    }
    ATLAS.get().expect("Materialatlas för gångläget")
}

impl Atlas {
    fn from_image(image: &ColorImage) -> Self {
        let mut pixels = vec![[255; 3]; COUNT * SIDE * SIDE];
        for slot in 1..COUNT {
            let (origin, width) = if slot == Surface::Bark as usize {
                (BARK_ORIGIN, PATCH_INNER)
            } else if slot == Surface::Glass as usize {
                (GLASS_ORIGIN, PATCH_INNER)
            } else {
                (
                    [
                        (slot % COLUMNS) * TILE + BORDER,
                        (slot / COLUMNS) * TILE + BORDER,
                    ],
                    INNER,
                )
            };
            for y in 0..SIDE {
                for x in 0..SIDE {
                    let mut sum = [0u32; 3];
                    let mut n = 0;
                    let span = |index: usize| {
                        let start = index * width / SIDE;
                        start..((index + 1) * width / SIDE).max(start + 1)
                    };
                    for j in span(y) {
                        let start = (origin[1] + j) * image.size[0] + origin[0];
                        for k in span(x) {
                            let c = image.pixels[start + k];
                            for (i, v) in [c.r(), c.g(), c.b()].into_iter().enumerate() {
                                sum[i] += u32::from(v);
                            }
                            n += 1;
                        }
                    }
                    pixels[(slot * SIDE + y) * SIDE + x] = sum.map(|v| ((v + n / 2) / n) as u8);
                }
            }
        }
        let mut levels = vec![pixels];
        let mut size = SIDE;
        while size > 1 {
            let source = levels.last().unwrap();
            let half = size / 2;
            let mut mip = Vec::with_capacity(COUNT * half * half);
            for tile in source.chunks_exact(size * size) {
                for y in 0..half {
                    for x in 0..half {
                        let i = (2 * y) * size + 2 * x;
                        mip.push(std::array::from_fn(|c| {
                            let sum: u16 = [i, i + 1, i + size, i + size + 1]
                                .iter()
                                .map(|&j| u16::from(tile[j][c]))
                                .sum();
                            ((sum + 2) / 4) as u8
                        }));
                    }
                }
            }
            levels.push(mip);
            size = half;
        }
        Self { levels }
    }

    pub(crate) fn sample(&self, skin: Surface, u: f32, v: f32, footprint: f32) -> [f32; 3] {
        let (u, v) = skin.tile_coords(u, v);
        let lod = (footprint * SIDE as f32)
            .max(1.)
            .log2()
            .clamp(0., SIDE.ilog2() as f32);
        let level = lod.round() as usize;
        let size = SIDE >> level;
        let x = u * (size - 1) as f32;
        let y = v * (size - 1) as f32;
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let start = (skin as usize) * size * size;
        let pixels = &self.levels[level];
        let at = |i: usize, j: usize| pixels[start + j * size + i];
        let [a, b, c, d] = [
            at(ix, iy),
            at((ix + 1).min(size - 1), iy),
            at(ix, (iy + 1).min(size - 1)),
            at((ix + 1).min(size - 1), (iy + 1).min(size - 1)),
        ];
        std::array::from_fn(|k| {
            let top = f32::from(a[k]) + fx * (f32::from(b[k]) - f32::from(a[k]));
            let low = f32::from(c[k]) + fx * (f32::from(d[k]) - f32::from(c[k]));
            top + fy * (low - top)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_glass_and_bark_converge_to_their_own_tile_averages() {
        let atlas = shared();
        for surface in [Surface::Glass, Surface::Bark, Surface::ShallowWater] {
            let far = atlas.sample(surface, 0., 0., 3.);
            let mut range = [f32::MAX, f32::MIN];
            let mut sum = 0.;
            for y in 0..32 {
                for x in 0..32 {
                    let (u, v) = ((x as f32 + 0.5) / 32., (y as f32 + 0.5) / 32.);
                    let near = atlas.sample(surface, u, v, 0.)[1];
                    range = [range[0].min(near), range[1].max(near)];
                    sum += near;
                    assert_eq!(atlas.sample(surface, u, v, 3.), far);
                }
            }
            assert!(range[1] - range[0] > 28.);
            assert!((far[1] - sum / 1024.).abs() < 5.);
        }
    }
}
