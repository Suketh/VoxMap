use crate::building::Material;
use eframe::egui::{pos2, Color32, ColorImage, Pos2, TextureFilter, TextureOptions};
use image::imageops::{crop_imm, resize, FilterType};

// Each 256 px square has its own eight-pixel gutter for trilinear minification.
const TILE: usize = 256;
const BORDER: usize = 8;
const INNER: usize = TILE - 2 * BORDER;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Surface {
    Plain,
    Meadow,
    Terracotta,
    Slate,
    Leaves,
    Needles,
    Stone,
    Oak,
    Lime,
    Gravel,
    Water,
}
impl Surface {
    pub fn for_material(m: Material) -> Self {
        match m {
            Material::Earth | Material::Gravel => Self::Gravel,
            Material::Stone | Material::Mortar => Self::Stone,
            Material::Timber | Material::Door => Self::Oak,
            Material::Plaster => Self::Lime,
            Material::Glass => Self::Plain,
            Material::Tile => Self::Terracotta,
            Material::Slate => Self::Slate,
            Material::Leaf | Material::Birch => Self::Leaves,
            Material::Pine => Self::Needles,
            Material::Crop => Self::Meadow,
        }
    }
    pub fn uv(self, u: f32, v: f32) -> Pos2 {
        let slot = self as usize;
        let fold = |x: f32| 1. - (x.rem_euclid(2.) - 1.).abs();
        if self == Self::Plain {
            return pos2(0.125, 1. / 6.);
        }
        let (u, v) = if self == Self::Meadow {
            (
                u + 0.20 * (v * 2.1 + u * 0.7).sin(),
                v + 0.17 * (u * 1.8 - v * 0.6).sin(),
            )
        } else {
            (u, v)
        };
        let coord = |index: usize, t: f32| {
            (index * TILE + BORDER) as f32 + 0.5 + fold(t) * (INNER - 1) as f32
        };
        pos2(
            coord(slot % 4, u) / (4 * TILE) as f32,
            coord(slot / 4, v) / (3 * TILE) as f32,
        )
    }
    pub fn period(self) -> f32 {
        match self {
            Self::Meadow => 1.,
            Self::Leaves
            | Self::Needles
            | Self::Gravel
            | Self::Oak
            | Self::Terracotta
            | Self::Slate => 0.5,
            Self::Water => 2.,
            _ => 1.,
        }
    }
    fn midpoint(self) -> f32 {
        match self {
            Self::Plain => 255.,
            Self::Lime => 226.,
            Self::Water => 206.,
            _ => 178.,
        }
    }
    // Warm direct sunlight and cool skylight; albedo remains independent of orientation.
    pub fn light(self, base: [u8; 3], value: f32) -> Color32 {
        let t = ((value - 0.52) / 0.65).clamp(0., 1.);
        let gain = value * 255. / self.midpoint();
        let [r, g, b] = base;
        Color32::from_rgb(
            (r as f32 * gain * (0.90 + 0.15 * t)) as u8,
            (g as f32 * gain * (0.98 + 0.03 * t)) as u8,
            (b as f32 * gain * (1.10 - 0.17 * t)) as u8,
        )
    }
}

pub fn options() -> TextureOptions {
    TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear))
}
/// The material atlas on the CPU, so it can share a texture with the draped map.
pub fn image() -> ColorImage {
    let source = image::load_from_memory(include_bytes!("../assets/landskapsmaterial.png"))
        .expect("Materialatlas")
        .into_rgb8();
    let mut atlas = ColorImage::new([TILE * 4, TILE * 3], Color32::WHITE);
    for (i, skin) in [
        Surface::Meadow,
        Surface::Terracotta,
        Surface::Slate,
        Surface::Leaves,
        Surface::Needles,
        Surface::Stone,
        Surface::Oak,
        Surface::Lime,
        Surface::Gravel,
    ]
    .into_iter()
    .enumerate()
    {
        let (w, h) = (source.width() / 3, source.height() / 3);
        let cut = crop_imm(
            &source,
            (i % 3) as u32 * w + 2,
            (i / 3) as u32 * h + 2,
            w - 4,
            h - 4,
        )
        .to_image();
        let tile = resize(&cut, INNER as u32, INNER as u32, FilterType::Lanczos3);
        let mut mean = [0.; 3];
        for px in tile.pixels() {
            for (m, &c) in mean.iter_mut().zip(&px.0) {
                *m += c as f32;
            }
        }
        for v in &mut mean {
            *v /= (INNER * INNER) as f32;
        }
        let contrast = match skin {
            Surface::Meadow => 0.70,
            Surface::Lime => 0.67,
            Surface::Leaves | Surface::Needles => 0.96,
            _ => 0.88,
        };
        fill_slot(&mut atlas, skin, |x, y| {
            let px = tile.get_pixel(x as u32, y as u32).0;
            let [r, g, b] = std::array::from_fn(|k| {
                (skin.midpoint() + (px[k] as f32 - mean[k]) * contrast) as u8
            });
            Color32::from_rgb(r, g, b)
        });
    }
    fill_slot(&mut atlas, Surface::Water, |x, y| {
        let (u, v) = (x as f32 / INNER as f32, y as f32 / INNER as f32);
        let wave = (v * 48. + 3. * (u * 8. + v * 5.).sin() + 0.8 * (u * 16. - v * 9.).cos())
            .cos()
            .max(0.)
            .powi(7);
        let n = 198. + wave * (17. + 12. * (u * 12.).cos());
        Color32::from_rgb(n as u8, (n + wave * 7.) as u8, (n + wave * 12.) as u8)
    });
    atlas
}
fn fill_slot(
    image: &mut ColorImage,
    skin: Surface,
    mut pixel: impl FnMut(usize, usize) -> Color32,
) {
    let slot = skin as usize;
    for y in 0..TILE {
        for x in 0..TILE {
            image.pixels[(slot / 4 * TILE + y) * image.size[0] + slot % 4 * TILE + x] = pixel(
                x.saturating_sub(BORDER).min(INNER - 1),
                y.saturating_sub(BORDER).min(INNER - 1),
            );
        }
    }
}
