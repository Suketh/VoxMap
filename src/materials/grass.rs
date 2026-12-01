use super::{atlas_region, Surface, BORDER};
use eframe::egui::{Color32, ColorImage};
use image::{
    imageops::{crop_imm, resize, FilterType},
    RgbImage,
};

fn luma(rgb: [f32; 3]) -> f32 {
    rgb[0] * 0.30 + rgb[1] * 0.59 + rgb[2] * 0.11
}

/// Keep the painted blades, clover and flowers at a size that survives a
/// building-view mip. Lower frequencies describe patches of exposed turf.
/// A neutral mean lets the same grass take the colour of the underlying biome.
pub(super) fn fill(atlas: &mut ColorImage, skin: Surface, source: &RgbImage) {
    let (origin, width) = atlas_region(skin as usize);
    let (w, h) = source.dimensions();
    let field = if skin == Surface::Meadow {
        crop_imm(source, w / 6, h / 5, w * 5 / 8, h * 5 / 8).to_image()
    } else {
        source.clone()
    };
    let tile = resize(&field, width as u32, width as u32, FilterType::Lanczos3);
    let low = resize(&tile, 18, 18, FilterType::Triangle);
    let low = resize(&low, width as u32, width as u32, FilterType::Triangle);
    let mut mean = [0.; 3];
    for px in tile.pixels() {
        for (sum, &c) in mean.iter_mut().zip(&px.0) {
            *sum += f32::from(c);
        }
    }
    let mean = mean.map(|sum| sum / (width * width) as f32);
    let mean_tone = luma(mean);
    let mid = skin.midpoint();
    for y in 0..width + 2 * BORDER {
        let sy = y.saturating_sub(BORDER).min(width - 1);
        for x in 0..width + 2 * BORDER {
            let sx = x.saturating_sub(BORDER).min(width - 1);
            let source = tile.get_pixel(sx as u32, sy as u32).0.map(f32::from);
            let patch = low.get_pixel(sx as u32, sy as u32).0.map(f32::from);
            let tone = luma(source);
            let blade = tone - luma(patch);
            let broad = luma(patch) - mean_tone;
            let rgb: [f32; 3] = std::array::from_fn(|k| {
                let pigment = source[k] - mean[k] - (tone - mean_tone);
                if skin == Surface::Meadow {
                    mid + 1.20 * broad + 1.53 * blade + pigment
                } else {
                    // Fine moss and low blades in the shade of deciduous trees.
                    mid + 0.96 * broad + 1.22 * blade + 0.75 * pigment + [-4., 0., 4.][k]
                }
            });
            let [r, g, b] = rgb.map(|c| c.round().clamp(0., 255.) as u8);
            let dst = (origin[1] - BORDER + y) * atlas.size[0] + origin[0] - BORDER + x;
            atlas.pixels[dst] = Color32::from_rgb(r, g, b);
        }
    }
}

/// A few small fallen leaves lie among the moss. Sample just their local
/// relief so that the painted woodland colour is still visible in direct sun.
pub(super) fn leaf_litter(atlas: &mut ColorImage, source: &RgbImage) {
    let (origin, width) = atlas_region(Surface::WoodlandFloor as usize);
    let side = width / 3;
    let scatter = resize(source, side as u32, side as u32, FilterType::Triangle);
    let mean = scatter
        .pixels()
        .map(|p| luma(p.0.map(f32::from)))
        .sum::<f32>()
        / (side * side) as f32;
    let index = |p: usize| {
        let p = p.saturating_sub(BORDER).min(width - 1) % (2 * side);
        p.min(2 * side - 1 - p) as u32
    };
    for y in 0..width + 2 * BORDER {
        for x in 0..width + 2 * BORDER {
            let leaf = scatter.get_pixel(index(x), index(y)).0.map(f32::from);
            let cover = 0.16 * ((leaf[0] - leaf[1]) / 28.).clamp(0., 1.);
            let tone = Surface::WoodlandFloor.midpoint() + luma(leaf) - mean;
            let dst = (origin[1] - BORDER + y) * atlas.size[0] + origin[0] - BORDER + x;
            let [r, g, b, _] = atlas.pixels[dst].to_array();
            let [r, g, b] =
                [r, g, b].map(|c| (f32::from(c) * (1. - cover) + tone * cover).round() as u8);
            atlas.pixels[dst] = Color32::from_rgb(r, g, b);
        }
    }
}
