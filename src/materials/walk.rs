use super::{atlas_region, Surface, INNER};
use eframe::egui::ColorImage;
use std::sync::OnceLock;

// Keep a compact filtered copy for the CPU ray marcher, shared by every editor.
// Each material has private mip levels, including the two inset bark/glass patches.
const SIDE: usize = 128;
const COUNT: usize = Surface::WoodlandFloor as usize + 1;
static ATLAS: OnceLock<Atlas> = OnceLock::new();

pub(crate) struct Atlas {
    levels: Vec<Vec<[u8; 3]>>,
    // At the walker's feet the individual blades exceed the 128 px base tile.
    // One native meadow tile keeps those details for about 169 KiB.
    meadow_detail: Vec<[u8; 3]>,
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
            let (origin, width) = atlas_region(slot);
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
        let (origin, width) = atlas_region(Surface::Meadow as usize);
        let mut meadow_detail = Vec::with_capacity(width * width);
        for y in 0..width {
            let start = (origin[1] + y) * image.size[0] + origin[0];
            meadow_detail.extend(
                image.pixels[start..start + width]
                    .iter()
                    .map(|c| [c.r(), c.g(), c.b()]),
            );
        }
        Self {
            levels,
            meadow_detail,
        }
    }

    pub(crate) fn sample(&self, skin: Surface, u: f32, v: f32, footprint: f32) -> [f32; 3] {
        let (u, v) = skin.tile_coords(u, v);
        let lod = (footprint * SIDE as f32)
            .max(1.)
            .log2()
            .clamp(0., SIDE.ilog2() as f32);
        let sample_level = |level: usize| {
            let size = SIDE >> level;
            let start = (skin as usize) * size * size;
            bilinear(&self.levels[level][start..], size, u, v)
        };
        if skin == Surface::Meadow && footprint < 1. / SIDE as f32 {
            let fine = bilinear(&self.meadow_detail, INNER, u, v);
            let t = (footprint * INNER as f32 - 1.) / (INNER as f32 / SIDE as f32 - 1.);
            return if t > 0. {
                blend(fine, sample_level(0), t)
            } else {
                fine
            };
        }
        if matches!(skin, Surface::Meadow | Surface::WoodlandFloor) {
            let level = lod as usize;
            let t = lod - level as f32;
            let fine = sample_level(level);
            if t > 0. {
                return blend(fine, sample_level(level + 1), t);
            }
            return fine;
        }
        sample_level(lod.round() as usize)
    }
}

fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}

fn bilinear(pixels: &[[u8; 3]], size: usize, u: f32, v: f32) -> [f32; 3] {
    let x = u * (size - 1) as f32;
    let y = v * (size - 1) as f32;
    let (ix, iy) = (x as usize, y as usize);
    let (fx, fy) = (x - ix as f32, y - iy as f32);
    let at = |i: usize, j: usize| pixels[j * size + i];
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grass_retains_fine_blades_and_filters_continuously_into_the_distance() {
        let atlas = shared();
        let mut detail = 0.0_f32;
        for surface in [Surface::Meadow, Surface::WoodlandFloor] {
            let far = atlas.sample(surface, 0., 0., 2.);
            for y in 0..27 {
                for x in 0..27 {
                    let (u, v) = ((x as f32 + 0.3) / 27., (y as f32 + 0.7) / 27.);
                    let near = atlas.sample(surface, u, v, 0.);
                    let base = atlas.sample(surface, u, v, 1. / SIDE as f32);
                    if surface == Surface::Meadow {
                        detail = detail.max((near[1] - base[1]).abs());
                    }
                    for texels in [1.0, std::f32::consts::SQRT_2, 4., 16., 128.] {
                        let at = |scale| atlas.sample(surface, u, v, scale / SIDE as f32)[1];
                        assert!((at(texels * 0.9999) - at(texels * 1.0001)).abs() < 0.25);
                    }
                    assert_eq!(atlas.sample(surface, u, v, 2.), far);
                }
            }
        }
        assert!(
            detail > 5.,
            "Near grass should retain detail lost at 128 px"
        );
    }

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
