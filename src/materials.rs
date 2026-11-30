use crate::building::Material;
use eframe::egui::{
    self, pos2, Color32, ColorImage, Pos2, TextureFilter, TextureHandle, TextureOptions,
};
use image::imageops::{crop_imm, resize, FilterType};

mod micro;

// Each 256 px square has its own eight-pixel gutter for trilinear minification.
const TILE: usize = 256;
const BORDER: usize = 8;
const INNER: usize = TILE - 2 * BORDER;
const COLUMNS: usize = 5;
const ROWS: usize = 8;
// Flat primitives sample white at the corner or centre of tile zero. Two
// unused quadrants carry glass and bark, each with its own mip gutter.
const GLASS_ORIGIN: [usize; 2] = [16, 144];
const BARK_ORIGIN: [usize; 2] = [144, 16];
const PATCH_INNER: usize = 88;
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
    Sand,
    Soil,
    Granite,
    Basalt,
    Sandstone,
    IronOre,
    CopperOre,
    Coal,
    Tropical,
    Lava,
    WetSand,
    ShallowWater,
    OpenWater,
    JungleFloor,
    NeedleFloor,
    PalmFronds,
    Snow,
    Furrows,
    Linen,
    Limestone,
    DockPlank,
    Verdigris,
    MossRock,
    BirchBark,
    Juniper,
    Thatch,
    BarrelStave,
    SeaIce,
    Wicker,
    Glass,
    Bark,
}
impl Surface {
    pub fn for_material(m: Material) -> Self {
        match m {
            Material::Earth => Self::Soil,
            Material::Gravel => Self::Gravel,
            Material::Stone | Material::Mortar => Self::Stone,
            Material::Timber | Material::Door => Self::Oak,
            Material::Plaster => Self::Lime,
            Material::Glass | Material::AmberGlass => Self::Glass,
            Material::Tile => Self::Terracotta,
            Material::Slate => Self::Slate,
            Material::Leaf | Material::Birch => Self::Leaves,
            Material::Pine => Self::Needles,
            Material::Crop => Self::Meadow,
            Material::Palm => Self::PalmFronds,
            Material::Broadleaf => Self::Tropical,
            Material::Sand => Self::Sand,
            Material::Granite
            | Material::ShoreRockDark
            | Material::ShoreRock
            | Material::ShoreRockLight => Self::Granite,
            Material::Basalt => Self::Basalt,
            Material::Sandstone => Self::Sandstone,
            Material::IronOre => Self::IronOre,
            Material::CopperOre => Self::CopperOre,
            Material::Coal => Self::Coal,
            Material::Lava => Self::Lava,
            Material::Flame => Self::Plain,
            Material::Linen | Material::MadderLinen | Material::IndigoLinen => Self::Linen,
            Material::Apples => Self::Plain,
            Material::Limestone => Self::Limestone,
            Material::DockPlank => Self::DockPlank,
            Material::Verdigris => Self::Verdigris,
            Material::MossRock => Self::MossRock,
            Material::BirchBark => Self::BirchBark,
            Material::Juniper => Self::Juniper,
            Material::Thatch => Self::Thatch,
            Material::BarrelStave => Self::BarrelStave,
            Material::SeaIce => Self::SeaIce,
            Material::Wicker => Self::Wicker,
        }
    }
    pub fn for_terrain(kind: crate::import::Terrain) -> Self {
        use crate::import::Terrain::*;
        match kind {
            Water | River | Lake => Self::ShallowWater,
            Sea => Self::OpenWater,
            Plain | Tree | Forest => Self::Meadow,
            Hill => Self::Gravel,
            Mountain => Self::Granite,
            Jungle => Self::JungleFloor,
            Taiga => Self::NeedleFloor,
            Beach => Self::WetSand,
            Desert => Self::Sand,
            Crops => Self::Furrows,
            Soil => Self::Soil,
            Granite => Self::Granite,
            Basalt => Self::Basalt,
            Sandstone => Self::Sandstone,
            IronOre => Self::IronOre,
            CopperOre => Self::CopperOre,
            Coal | Fire => Self::Coal,
            Lava => Self::Lava,
        }
    }
    pub fn sample_button(
        self,
        ui: &mut egui::Ui,
        atlas: egui::TextureId,
        rgb: [u8; 3],
        label: &str,
        selected: bool,
    ) -> bool {
        let uv = egui::Rect::from_min_max(self.uv(0.04, 0.04), self.uv(0.96, 0.96));
        let image = egui::Image::new((atlas, egui::vec2(26., 20.)))
            .uv(uv)
            .tint(self.light(rgb, 1.));
        ui.add(egui::Button::image_and_text(image, label).selected(selected))
            .clicked()
    }
    pub fn uv(self, u: f32, v: f32) -> Pos2 {
        let fold = |x: f32| 1. - (x.rem_euclid(2.) - 1.).abs();
        if self == Self::Plain {
            return pos2(0.5 / COLUMNS as f32, 0.5 / ROWS as f32);
        }
        let (u, v) = if self == Self::Meadow {
            (
                u + 0.20 * (v * 2.1 + u * 0.7).sin(),
                v + 0.17 * (u * 1.8 - v * 0.6).sin(),
            )
        } else {
            (u, v)
        };
        self.atlas_uv(fold(u), fold(v))
    }
    fn atlas_uv(self, u: f32, v: f32) -> Pos2 {
        let slot = self as usize;
        let (origin, inner) = match self {
            Self::Glass => (GLASS_ORIGIN, PATCH_INNER),
            Self::Bark => (BARK_ORIGIN, PATCH_INNER),
            _ => (
                [
                    (slot % COLUMNS) * TILE + BORDER,
                    (slot / COLUMNS) * TILE + BORDER,
                ],
                INNER,
            ),
        };
        let coord = |i: usize, t: f32| origin[i] as f32 + 0.5 + t * (inner - 1) as f32;
        pos2(
            coord(0, u) / (COLUMNS * TILE) as f32,
            coord(1, v) / (ROWS * TILE) as f32,
        )
    }
    /// Keep both endpoints of an edge in the same repeat. Wrapping each vertex
    /// separately would stretch the last cell across the whole texture.
    pub fn quad_uv(self, u: [f32; 2], v: [f32; 2]) -> [Pos2; 4] {
        if micro::has_courses(self) {
            let within = |[a, b]: [f32; 2]| {
                let repeat = ((a + b) * 0.5).floor();
                [(a - repeat).clamp(0., 1.), (b - repeat).clamp(0., 1.)]
            };
            let ([a, b], [c, d]) = (within(u), within(v));
            return [
                self.atlas_uv(a, c),
                self.atlas_uv(b, c),
                self.atlas_uv(b, d),
                self.atlas_uv(a, d),
            ];
        }
        let ([a, b], [c, d]) = (u, v);
        [self.uv(a, c), self.uv(b, c), self.uv(b, d), self.uv(a, d)]
    }
    pub fn runs_down_roof(self) -> bool {
        matches!(self, Self::Thatch | Self::Terracotta | Self::Slate)
    }
    pub fn period(self) -> f32 {
        match self {
            Self::Wicker | Self::Glass | Self::Bark => 0.5,
            Self::Water
            | Self::ShallowWater
            | Self::OpenWater
            | Self::Sand
            | Self::Meadow
            | Self::Soil
            | Self::WetSand
            | Self::Sandstone => 2.,
            _ => 1.,
        }
    }
    fn midpoint(self) -> f32 {
        match self {
            Self::Plain => 255.,
            Self::Lime => 226.,
            Self::Snow => 230.,
            Self::Water => 206.,
            _ => 178.,
        }
    }
    // Warm direct sunlight and cool skylight; albedo remains independent of orientation.
    pub fn light(self, base: [u8; 3], value: f32) -> Color32 {
        if self == Self::Lava {
            return Color32::from_gray((215. + 36. * value) as u8);
        }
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

const BIOME_SURFACES: [Surface; 9] = [
    Surface::WetSand,
    Surface::ShallowWater,
    Surface::OpenWater,
    Surface::JungleFloor,
    Surface::NeedleFloor,
    Surface::PalmFronds,
    Surface::Snow,
    Surface::Lava,
    Surface::Furrows,
];

pub fn options() -> TextureOptions {
    TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear))
}
fn fill_sheet(atlas: &mut ColorImage, bytes: &[u8], slots: [Surface; 9]) {
    let source = image::load_from_memory(bytes)
        .expect("Materialatlas")
        .into_rgb8();
    for (i, skin) in slots.into_iter().enumerate() {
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
        // Retain pores and fibres from the source under the new masonry bond,
        // lap or straw bundles. Subtracting its broad shapes avoids double joints.
        let soft = micro::has_courses(skin).then(|| {
            let small = resize(&tile, 18, 18, FilterType::Triangle);
            resize(&small, INNER as u32, INNER as u32, FilterType::Triangle)
        });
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
            Surface::OpenWater => 0.34,
            Surface::ShallowWater => 0.25,
            Surface::Meadow => 0.70,
            Surface::Lime => 0.67,
            Surface::Leaves | Surface::Needles => 0.96,
            _ => 0.88,
        };
        let fine_weight = match skin {
            Surface::Meadow | Surface::Soil | Surface::Gravel => 0.65,
            Surface::Leaves | Surface::Needles | Surface::Juniper | Surface::Tropical => 0.54,
            Surface::JungleFloor | Surface::NeedleFloor | Surface::WetSand | Surface::Snow => 0.46,
            Surface::OpenWater | Surface::ShallowWater => 0.50,
            _ => 0.,
        };
        let water = matches!(skin, Surface::ShallowWater | Surface::OpenWater);
        fill_slot(atlas, skin, |x, y| {
            // The source furrows run diagonally. Align them with the raised crop
            // rows before mirrored tiling, so rows stay continuous in overview.
            let (x, y) = if skin == Surface::Furrows {
                ((x + y) / 2, (INNER - 1 + x - y) / 2)
            } else {
                (x, y)
            };
            let px = tile.get_pixel(x as u32, y as u32).0;
            if skin == Surface::Lava {
                return Color32::from_rgb(px[0], px[1], px[2]);
            }
            let (u, v) = (x as f32 / (INNER - 1) as f32, y as f32 / (INNER - 1) as f32);
            let offset: [f32; 3] = if let Some(soft) = &soft {
                let low = soft.get_pixel(x as u32, y as u32).0;
                let relief = micro::finish(skin, u, v);
                // Fade the source residual at tile edges; adjacent construction
                // repeats meet on the same bevel, including on rotated roofs.
                let margin = u.min(1. - u).min(v.min(1. - v));
                let grain = 0.48 * (margin * 30.).clamp(0., 1.);
                std::array::from_fn(|k| relief + (f32::from(px[k]) - f32::from(low[k])) * grain)
            } else {
                // Sample a second patch at half the wavelength. Mirroring here
                // keeps the two scales continuous inside the 256-pixel tile.
                let reflect =
                    |p: usize| ((p % (2 * (INNER - 1))) as i32 - (INNER - 1) as i32).unsigned_abs();
                let grain = if fine_weight > 0. {
                    tile.get_pixel(reflect(2 * x + 73), reflect(2 * y + 181)).0
                } else {
                    px
                };
                let ripples = if water {
                    micro::ripple(u, v) * 0.60
                } else {
                    0.
                };
                std::array::from_fn(|k| {
                    ((1. - fine_weight) * f32::from(px[k]) + fine_weight * f32::from(grain[k])
                        - mean[k])
                        * contrast
                        + ripples
                })
            };
            let [r, g, b] = offset.map(|grain| (skin.midpoint() + grain) as u8);
            Color32::from_rgb(r, g, b)
        });
    }
}
pub fn image() -> ColorImage {
    use Surface::*;
    let mut atlas = ColorImage::new([TILE * COLUMNS, TILE * ROWS], Color32::WHITE);
    fill_sheet(
        &mut atlas,
        include_bytes!("../assets/landskapsmaterial.png"),
        [
            Meadow, Terracotta, Slate, Leaves, Needles, Stone, Oak, Lime, Gravel,
        ],
    );
    fill_sheet(
        &mut atlas,
        include_bytes!("../assets/biommaterial.png"),
        [
            Sand, Soil, Granite, Basalt, Sandstone, IronOre, CopperOre, Coal, Tropical,
        ],
    );
    fill_sheet(
        &mut atlas,
        include_bytes!("../assets/biomytor.png"),
        BIOME_SURFACES,
    );
    fill_sheet(
        &mut atlas,
        include_bytes!("../assets/kustmaterial.png"),
        [
            Limestone,
            DockPlank,
            Verdigris,
            MossRock,
            BirchBark,
            Juniper,
            Thatch,
            BarrelStave,
            SeaIce,
        ],
    );
    fill_slot(&mut atlas, Surface::Water, |x, y| {
        let (u, v) = (x as f32 / (INNER - 1) as f32, y as f32 / (INNER - 1) as f32);
        let n = micro::ripple(u, v);
        Color32::from_rgb(
            (206. + n * 0.84) as u8,
            (206. + n) as u8,
            (206. + n * 1.07) as u8,
        )
    });
    for (origin, paint) in [
        (GLASS_ORIGIN, micro::glass as fn(f32, f32) -> u8),
        (BARK_ORIGIN, micro::bark),
    ] {
        for y in 0..PATCH_INNER + 2 * BORDER {
            for x in 0..PATCH_INNER + 2 * BORDER {
                let coord = |t: usize| {
                    t.saturating_sub(BORDER).min(PATCH_INNER - 1) as f32 / (PATCH_INNER - 1) as f32
                };
                let index = (origin[1] - BORDER + y) * atlas.size[0] + origin[0] - BORDER + x;
                atlas.pixels[index] = Color32::from_gray(paint(coord(x), coord(y)));
            }
        }
    }
    fill_slot(&mut atlas, Surface::Linen, |x, y| {
        let warp = [6, 2, -4, -2][x % 4];
        let weft = [4, 1, -3, -1][y % 4];
        Color32::from_gray((178 + warp + weft) as u8)
    });
    fill_slot(&mut atlas, Surface::Wicker, |x, y| {
        // Horizontal withies weave in front of alternating vertical stakes.
        let u = x as f32 / (INNER - 1) as f32;
        let v = y as f32 / (INNER - 1) as f32;
        let course = v * 14.;
        let stake = (u * std::f32::consts::TAU * 3.).cos();
        let bend = if course.floor() as i32 % 2 == 0 {
            stake
        } else {
            -stake
        };
        let round = (course.fract() * std::f32::consts::PI).sin();
        let bark = (u * 58. + v * 16.).sin() * 3.;
        let light = 154. + round * 33. + bend * 15. + bark;
        Color32::from_gray(light as u8)
    });
    atlas
}
pub fn load(ctx: &egui::Context) -> TextureHandle {
    ctx.load_texture("Voxelatlas", image(), options())
}
fn fill_slot(
    image: &mut ColorImage,
    skin: Surface,
    mut pixel: impl FnMut(usize, usize) -> Color32,
) {
    let slot = skin as usize;
    for y in 0..TILE {
        for x in 0..TILE {
            image.pixels[(slot / COLUMNS * TILE + y) * image.size[0] + slot % COLUMNS * TILE + x] =
                pixel(
                    x.saturating_sub(BORDER).min(INNER - 1),
                    y.saturating_sub(BORDER).min(INNER - 1),
                );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn courses_keep_their_direction_and_stay_in_the_tile_on_repeat_edges() {
        let slate = Surface::Slate;
        assert!(Surface::for_terrain(crate::import::Terrain::Mountain) == Surface::Granite);
        let a = slate.quad_uv([-0.125, 0.], [0.25, 0.375]);
        let b = slate.quad_uv([0., 0.125], [0.25, 0.375]);
        assert!(a[0].x < a[1].x && b[0].x < b[1].x);
        assert_eq!(a[1], slate.atlas_uv(1., 0.25));
        assert_eq!(b[0], slate.atlas_uv(0., 0.25));
        assert_eq!(a, slate.quad_uv([2.875, 3.], [-4.75, -4.625]));
        let glass = Surface::for_material(Material::Glass);
        let a = glass.uv(0., 0.);
        let b = glass.uv(1., 1.);
        let white = Surface::Plain.uv(0., 0.);
        assert!(a.x > 0. && b.x < white.x && a.y > white.y);
        assert!(micro::glass(0., 0.) + 30 < micro::glass(0.09, 0.06));
    }

    #[test]
    fn the_field_texture_runs_parallel_to_the_raised_crop_rows() {
        let mut atlas = ColorImage::new([COLUMNS * TILE, ROWS * TILE], Color32::WHITE);
        fill_sheet(
            &mut atlas,
            include_bytes!("../assets/biomytor.png"),
            BIOME_SURFACES,
        );
        let slot = Surface::Furrows as usize;
        let origin =
            (slot / COLUMNS * TILE + BORDER) * atlas.size[0] + slot % COLUMNS * TILE + BORDER;
        let light = |x, y| {
            let p: Color32 = atlas.pixels[origin + y * atlas.size[0] + x];
            i32::from(p.r()) + 2 * i32::from(p.g()) + i32::from(p.b())
        };
        let (mut across, mut along) = (0, 0);
        for y in (8..INNER - 24).step_by(4) {
            for x in (8..INNER - 24).step_by(4) {
                let here = light(x, y);
                across += (here - light(x + 16, y)).abs();
                along += (here - light(x, y + 16)).abs();
            }
        }
        // Crop geometry traces constant world X. The old diagonal tile had
        // almost equal contrast on both axes and produced diamonds when mirrored.
        assert!(across > along * 12 / 10);
    }
}
