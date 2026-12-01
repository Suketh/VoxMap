mod woodland;
pub(crate) use woodland::stand;
pub use woodland::{woodland_column, woodland_coverage, WoodlandMix, WoodlandProfile};

use crate::world::{Area, Base, Cell, Level};
use image::{imageops::FilterType, ImageFormat, ImageReader, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, path::Path, sync::Arc};

pub const MAX_SIDE: u32 = 2048;
const MAX_INPUT_PIXELS: u64 = 128 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Terrain {
    Plain,
    Water,
    Sea,
    Lake,
    River,
    Hill,
    Mountain,
    Tree,
    Forest,
    Crops,
    Jungle,
    Taiga,
    Desert,
    Beach,
    Soil,
    Granite,
    Basalt,
    Sandstone,
    IronOre,
    CopperOre,
    Coal,
    Lava,
    Fire,
}
use Terrain::*;
impl Terrain {
    pub const PALETTE: [Self; 11] = [
        Plain, Forest, Taiga, Jungle, Crops, Desert, Soil, Mountain, Granite, Basalt, Sandstone,
    ];
    pub const LEGEND: [Self; 22] = [
        Sea, Lake, River, Beach, Plain, Hill, Mountain, Tree, Forest, Taiga, Jungle, Crops, Desert,
        Soil, Granite, Basalt, Sandstone, IronOre, CopperOre, Coal, Lava, Fire,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Plain => "Öppen gräsmark",
            Water => "Vatten (automatiskt)",
            Sea => "Hav",
            Lake => "Sjö",
            River => "Flod",
            Hill => "Kulle",
            Mountain => "Berg",
            Tree => "Träd",
            Forest => "Skog",
            Crops => "Åker",
            Jungle => "Djungel",
            Taiga => "Barrskog",
            Desert => "Öken",
            Beach => "Sandstrand",
            Soil => "Bar jord",
            Granite => "Granit",
            Basalt => "Basalt",
            Sandstone => "Sandsten",
            IronOre => "Järnmalm",
            CopperOre => "Kopparmalm",
            Coal => "Kol",
            Lava => "Lava",
            Fire => "Eld",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            Sea => [42, 83, 105],
            Lake | Water => [71, 149, 177],
            River => [96, 183, 191],
            Plain => [157, 177, 107],
            Hill => [174, 151, 103],
            Mountain => [146, 143, 137],
            Forest => [55, 105, 78],
            Tree => [91, 139, 77],
            Crops => [207, 177, 94],
            Jungle => [29, 128, 69],
            Taiga => [44, 88, 77],
            Desert => [229, 185, 112],
            Beach => [239, 216, 161],
            Soil => [124, 81, 52],
            Granite => [157, 140, 143],
            Basalt => [72, 68, 77],
            Sandstone => [187, 135, 91],
            IronOre => [138, 87, 70],
            CopperOre => [163, 111, 83],
            Coal => [50, 52, 57],
            Lava => [235, 79, 21],
            Fire => [254, 163, 42],
        }
    }
    pub(crate) fn wet(self) -> bool {
        matches!(self, Water | Sea | Lake | River)
    }
    pub(crate) fn woodland(self) -> bool {
        matches!(self, Forest | Tree | Taiga)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Swatch {
    pub rgb: [u8; 3],
    pub terrain: Terrain,
}

pub struct Source {
    pub name: String,
    pub original_size: [u32; 2],
    pub image: RgbaImage,
}
pub struct Imported {
    pub source: Arc<Source>,
    pub swatches: Vec<Swatch>,
    pub terrain: Vec<Terrain>,
    pub rules: ImportRules,
    pub present: Vec<Terrain>,
    pub banks: Option<crate::landscape::Banks>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportRules {
    Classic,
    Biomes,
    Landscape,
    CleanBiomes,
    CleanLandscape,
}
impl ImportRules {
    fn landscape(self) -> bool {
        matches!(self, Self::Landscape | Self::CleanLandscape)
    }
    pub fn clean(self) -> bool {
        matches!(self, Self::CleanBiomes | Self::CleanLandscape)
    }
}
impl Imported {
    pub fn at(&self, x: i32, y: i32) -> Option<Terrain> {
        let (w, h) = self.source.image.dimensions();
        (x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h)
            .then(|| self.terrain[y as usize * w as usize + x as usize])
    }
}

fn plant_offset(seed: u32) -> (f32, f32) {
    let jitter = |v: u32| 0.4 + (v % 101) as f32 / 500.;
    (jitter(seed), jitter(seed >> 8))
}

pub fn trunk_cell(gx: i32, gy: i32) -> crate::building::Spot {
    use crate::building::{noise, SUB};
    let (x, y) = plant_offset(noise(gx, gy));
    (
        gx * SUB + (x * SUB as f32) as i32,
        gy * SUB + (y * SUB as f32) as i32,
    )
}

// Synthesize only the visible detail. Its position is anchored to the terrain grid at every zoom.
pub fn vegetation(kind: Terrain, x: f32, y: f32, step: f32) -> Option<crate::building::Column> {
    use crate::building::{noise, Column, Material, FOLLOW};
    if step > 1. {
        return None;
    }
    if kind.woodland() {
        return woodland_column(kind, x, y, step, WoodlandProfile::default(), 0.);
    }
    let seed = noise(x.floor() as i32, y.floor() as i32);
    let (ox, oy) = plant_offset(seed);
    let dx = x.fract() - ox;
    let dy = y.fract() - oy;
    let radius2 = dx * dx + dy * dy;
    let (bottom, eave, top, side, cap) = match kind {
        Jungle => {
            let palm = seed.is_multiple_of(3);
            let angle = dy.atan2(dx) + (seed % 11) as f32;
            let radial = if palm {
                0.29 + 0.23 * (angle * 3.5).cos().powi(2)
            } else {
                0.46 + 0.045 * (angle * 5.).sin()
            };
            let d = radius2.sqrt() / radial;
            if d > 1. {
                return None;
            }
            let canopy = if palm { 42 } else { 26 } + (seed % 17) as u8;
            let trunk = d < 0.17;
            let top = canopy + ((1. - d * d).sqrt() * 21.) as u8;
            (
                if trunk { 0 } else { canopy - 4 },
                if trunk { canopy - 2 } else { canopy - 4 },
                top,
                Material::Timber,
                if palm {
                    Material::Palm
                } else {
                    Material::Broadleaf
                },
            )
        }
        Fire if radius2 < 0.16 => {
            let h = 3 + ((0.4 - radius2.sqrt()) * 69.) as u8 + (seed % 7) as u8;
            (0, 2, h, Material::Coal, Material::Flame)
        }
        Desert | Granite | Basalt | Sandstone | Coal | IronOre | CopperOre => {
            let density = if kind == Desert { 17 } else { 4 };
            if !seed.is_multiple_of(density) || radius2 > 0.07 {
                return None;
            }
            let cap = match kind {
                Granite => Material::Granite,
                Basalt => Material::Basalt,
                Coal => Material::Coal,
                IronOre => Material::IronOre,
                CopperOre => Material::CopperOre,
                _ => Material::Sandstone,
            };
            let top = 2 + ((1. - radius2 / 0.07) * 8.) as u8 + (seed % 7) as u8;
            (0, top, top, cap, cap)
        }
        Crops if step <= 0.25 && (x * 4.).fract() < 0.48 => {
            (0, 1, 4 + (seed % 3) as u8, Material::Earth, Material::Crop)
        }
        _ => return None,
    };
    Some(Column {
        owner: 0,
        floor: FOLLOW,
        bottom,
        eave,
        top,
        side,
        cap,
    })
}

pub fn is_image(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        ["png", "jpg", "jpeg"]
            .iter()
            .any(|ext| s.eq_ignore_ascii_case(ext))
    })
}
pub fn read(path: &Path) -> crate::project::Result<Arc<Source>> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    decode_reader(reader, name)
}

pub fn read_bytes(name: &str, bytes: &[u8]) -> crate::project::Result<Arc<Source>> {
    let reader = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    decode_reader(reader, name.to_string())
}

fn decode_reader<R: std::io::BufRead + std::io::Seek>(
    reader: ImageReader<R>,
    name: String,
) -> crate::project::Result<Arc<Source>> {
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return Err("Välj en PNG- eller JPEG-bild.".into());
    }
    let mut decoder = reader.into_decoder()?;
    use image::ImageDecoder;
    let (w, h) = decoder.dimensions();
    if w.min(h) == 0 || u64::from(w) * u64::from(h) > MAX_INPUT_PIXELS {
        return Err(
            "Bilden är för stor eller tom. Gränsen är 128 megapixlar (134 217 728 bildpunkter)."
                .into(),
        );
    }
    let orientation = decoder.orientation()?;
    let mut image = image::DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let original_size = [image.width(), image.height()];
    if original_size[0].max(original_size[1]) > MAX_SIDE {
        image = image.resize(MAX_SIDE, MAX_SIDE, FilterType::Triangle);
    }
    Ok(Arc::new(Source {
        name,
        original_size,
        image: image.into_rgba8(),
    }))
}

fn swatch_at([r, g, b]: [u8; 3], swatches: &[Swatch]) -> Option<Terrain> {
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    let nearest = swatches
        .iter()
        .rev()
        .map(|s| {
            let [sr, sg, sb] = s.rgb.map(i32::from);
            (
                2 * (r - sr).pow(2) + 3 * (g - sg).pow(2) + (b - sb).pow(2),
                s.terrain,
            )
        })
        .min_by_key(|s| s.0);
    nearest.filter(|s| s.0 <= 6 * 26 * 26).map(|s| s.1)
}
fn classify([r, g, b]: [u8; 3]) -> Terrain {
    let [r, g, b] = [r, g, b].map(i32::from);
    if b > r + 13 && g > r + 5 && b + 23 > g {
        return Water;
    }
    let spread = r.max(g).max(b) - r.min(g).min(b);
    if (spread < 24 && (57..224).contains(&g)) || (r > g + 8 && g > b + 7 && r < 130) {
        return Mountain;
    }
    if g > r + 4 && g > b + 13 && (g < 125 || (g < 172 && g - r > 23)) {
        return Forest;
    }
    if r > g + 5 && r < g + 53 && g > b + 33 && g - b > r - g && r > 147 {
        return Crops;
    }
    if r > g + 11 && g > b + 10 && r < 219 {
        return Hill;
    }
    Plain
}

fn hot_pigment([r, g, b]: [u8; 3]) -> bool {
    r > 182 && (r as i32 - g as i32) > 77 && g > 30 && b < 67 && i32::from(g) > i32::from(b) + 22
}

fn classify_biome(rgb: [u8; 3], image: &RgbaImage, x: u32, y: u32) -> Terrain {
    let [r, g, b] = rgb.map(i32::from);
    if r >= 181
        && g >= 135
        && b >= 73
        && r - g >= 12
        && r - g <= 72
        && g - b >= 18
        && g - b <= 95
        && (r > 211 || (r > 200 && b >= 117))
    {
        return Desert;
    }
    if g >= 77 && g - r >= 54 && g - b >= 24 && b >= r + 4 {
        return Jungle;
    }
    if (49..=117).contains(&g) && g - r >= 21 && (8..=22).contains(&(g - b)) && b >= r + 9 {
        return Taiga;
    }
    if hot_pigment(rgb) {
        // A red border by itself is a poor volcanic symbol. Require nearby dark crust.
        let stride = (image.width().min(image.height()) / 400).clamp(1, 4) as i32;
        let mut crust = 0;
        for (dx, dy) in [(-2, -1), (0, -2), (2, -1), (-2, 1), (0, 2), (2, 1)] {
            let (px, py) = (x as i32 + dx * stride, y as i32 + dy * stride);
            if px < 0 || py < 0 || px >= image.width() as i32 || py >= image.height() as i32 {
                continue;
            }
            let [rr, gg, bb, a] = image.get_pixel(px as u32, py as u32).0;
            if a >= 80 && rr.max(gg).max(bb) < 102 && rr.max(gg).max(bb) - rr.min(gg).min(bb) < 42 {
                crust += 1;
            }
        }
        if crust >= 2 {
            return Lava;
        }
    }
    if (72..153).contains(&r) && (23..56).contains(&(r - g)) && (14..48).contains(&(g - b)) {
        return Soil;
    }
    classify(rgb)
}

fn volcanic_areas(kinds: &mut [Terrain], pinned: &[bool], image: &RgbaImage, landscape: bool) {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let mut queue: VecDeque<_> = kinds
        .iter()
        .enumerate()
        .filter_map(|(i, &k)| (k == Lava && !pinned[i]).then_some(i))
        .collect();
    while let Some(i) = queue.pop_front() {
        neighbors(i, w, h, |j| {
            if pinned[j] || kinds[j].wet() || matches!(kinds[j], Lava | Basalt) {
                return;
            }
            let [r, g, b, a] = image.get_pixel((j % w) as u32, (j / w) as u32).0;
            if a < 80 {
                return;
            }
            if hot_pigment([r, g, b]) {
                if landscape && kinds[j] == Sandstone {
                    return;
                }
                kinds[j] = Lava;
                queue.push_back(j);
            } else if r.max(g).max(b) < 92 && r.max(g).max(b) - r.min(g).min(b) < 30 {
                kinds[j] = Basalt;
                queue.push_back(j);
            }
        });
    }
}

// Cold shadows on painted snow can have the same hue as water. Look for the
// neighbouring bright snow and contrasting blue-grey ink before interpreting the hue.
fn snowy_relief(image: &RgbaImage, x: u32, y: u32) -> bool {
    let step = (image.width().max(image.height()) / 480).clamp(1, 5) as i32;
    let mut snow = 0;
    let mut shadow = 0;
    let (mut darkest, mut brightest) = (255, 0);
    for dy in -2..=2 {
        for dx in -2..=2 {
            let (px, py) = (x as i32 + dx * step, y as i32 + dy * step);
            if px < 0 || py < 0 || px >= image.width() as i32 || py >= image.height() as i32 {
                continue;
            }
            let [r, g, b, a] = image.get_pixel(px as u32, py as u32).0.map(i32::from);
            if a < 80 || b + 4 < g || g + 5 < r || b - r > 110 {
                continue;
            }
            snow += i32::from(r >= 170 && b >= r);
            shadow += i32::from(r < 158 && b > r + 10 && g > r + 3);
            darkest = darkest.min(r);
            brightest = brightest.max(r);
        }
    }
    snow >= 4 && shadow >= 2 && brightest - darkest >= 48
}

fn neighbors(i: usize, w: usize, h: usize, mut f: impl FnMut(usize)) {
    let x = i % w;
    if x > 0 {
        f(i - 1)
    }
    if x + 1 < w {
        f(i + 1)
    }
    if i >= w {
        f(i - w)
    }
    if i + w < w * h {
        f(i + w)
    }
}
// Two sweeps give the Manhattan distance to the nearest cell outside the mask.
fn distance(kinds: &[Terrain], w: usize, h: usize, inside: impl Fn(Terrain) -> bool) -> Vec<u16> {
    let mut d: Vec<u16> = kinds
        .iter()
        .map(|&k| if inside(k) { 8192 } else { 0 })
        .collect();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x > 0 {
                d[i] = d[i].min(d[i - 1] + 1)
            }
            if y > 0 {
                d[i] = d[i].min(d[i - w] + 1)
            }
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if x + 1 < w {
                d[i] = d[i].min(d[i + 1] + 1)
            }
            if y + 1 < h {
                d[i] = d[i].min(d[i + w] + 1)
            }
        }
    }
    d
}

/// Painted texture is not land cover. A brush stroke of lighter paint in a
/// field, or the dark blue shading of a tree symbol, classifies as its own
/// small patch. Such patches take the land cover around them:
///
/// - open ground (meadow, field, soil, sand, hills) smaller than `10 s²`
///   pixels, where `s` grows with the image (one per 400 px of its short side);
/// - meadow inside a field, which on a painted map is the field's own
///   texture, up to `48 s²`;
/// - water wholly ringed by woodland, up to `12 s²`: shading, not a pond.
///
/// Woodland stays as painted, since a lone tree is a deliberate symbol, and
/// so do pixels pinned by a calibrated swatch. Land is never absorbed by
/// water, so small islands survive.
fn tidy_regions(kinds: &mut [Terrain], pinned: &[bool], w: usize, h: usize) {
    let s = (w.min(h) / 400).max(1);
    let area = s * s;
    let open = |k: Terrain| matches!(k, Plain | Crops | Soil | Desert | Beach | Hill);
    let woodland = |k: Terrain| matches!(k, Forest | Taiga | Jungle | Tree);
    let mut seen = vec![false; kinds.len()];
    let mut component = Vec::new();
    let mut around: Vec<Terrain> = Vec::new();
    for start in 0..kinds.len() {
        if seen[start] {
            continue;
        }
        let kind = kinds[start];
        component.clear();
        around.clear();
        component.push(start);
        seen[start] = true;
        let mut at = 0;
        let mut fixed = false;
        while at < component.len() {
            let j = component[at];
            at += 1;
            fixed |= pinned[j];
            neighbors(j, w, h, |n| {
                if kinds[n] == kind {
                    if !seen[n] {
                        seen[n] = true;
                        component.push(n);
                    }
                } else {
                    around.push(kinds[n]);
                }
            });
        }
        if fixed || around.is_empty() {
            continue;
        }
        let share = |f: &dyn Fn(Terrain) -> bool| {
            around.iter().filter(|&&k| f(k)).count() as f32 / around.len() as f32
        };
        let limit = if kind == Plain && share(&|k| k == Crops) >= 0.85 {
            48 * area
        } else if open(kind) {
            10 * area
        } else if kind == Water && share(&woodland) >= 0.85 {
            12 * area
        } else {
            0
        };
        if component.len() >= limit {
            continue;
        }
        around.sort_unstable_by_key(|&k| k as u8);
        let mut best = (0, around[0]);
        let mut run = (0, around[0]);
        for &k in &around {
            run = if k == run.1 { (run.0 + 1, k) } else { (1, k) };
            if run.0 > best.0 {
                best = run;
            }
        }
        // Land never drowns: a small island stays an island.
        if best.1.wet() && !kind.wet() {
            continue;
        }
        for &j in &component {
            kinds[j] = best.1;
        }
    }
}

fn water_shapes(kinds: &mut [Terrain], w: usize, h: usize, landscape: bool) {
    let width = (w.min(h) / 160).clamp(2, 7) as u16;
    let depth = distance(kinds, w, h, Terrain::wet);
    let mut seen = vec![false; kinds.len()];
    let mut fringe = VecDeque::new();
    let mut component = Vec::new();
    // Wide water bodies form separate cores even when a thin river joins them.
    for i in 0..kinds.len() {
        if seen[i] || depth[i] < width {
            continue;
        }
        component.clear();
        component.push(i);
        seen[i] = true;
        let mut ocean = false;
        let mut at = 0;
        while at < component.len() {
            let j = component[at];
            at += 1;
            ocean |=
                j < w || j + w >= kinds.len() || j % w == 0 || j % w == w - 1 || kinds[j] == Sea;
            neighbors(j, w, h, |n| {
                if !seen[n] && depth[n] >= width {
                    seen[n] = true;
                    component.push(n)
                }
            });
        }
        let kind = if ocean {
            Sea
        } else if landscape && crate::landscape::channel(&component, &depth, w, h, width) {
            River
        } else {
            Lake
        };
        for &j in &component {
            if kinds[j] == Water {
                kinds[j] = kind
            }
            if depth[j] == width {
                fringe.push_back((j, kind, 1u16))
            }
        }
    }
    while let Some((j, kind, step)) = fringe.pop_front() {
        neighbors(j, w, h, |n| {
            if !seen[n] && depth[n] > 0 {
                seen[n] = true;
                if kinds[n] == Water {
                    kinds[n] = kind
                }
                if step < width - 1 {
                    fringe.push_back((n, kind, step + 1))
                }
            }
        });
    }
    // Fine detached ponds and long watercourses may have no core at all.
    for i in 0..kinds.len() {
        if kinds[i] != Water {
            continue;
        }
        component.clear();
        component.push(i);
        kinds[i] = River;
        let (mut xmin, mut xmax, mut ymin, mut ymax) = (i % w, i % w, i / w, i / w);
        let mut at = 0;
        while at < component.len() {
            let j = component[at];
            at += 1;
            xmin = xmin.min(j % w);
            xmax = xmax.max(j % w);
            ymin = ymin.min(j / w);
            ymax = ymax.max(j / w);
            neighbors(j, w, h, |n| {
                if kinds[n] == Water {
                    kinds[n] = River;
                    component.push(n)
                }
            });
        }
        let (a, b) = (xmax - xmin + 1, ymax - ymin + 1);
        if a.max(b) <= usize::from(width) * 2 && a.max(b) <= 2 * a.min(b) {
            let mut contact = [0; 3];
            if landscape {
                for &j in &component {
                    neighbors(j, w, h, |n| {
                        if seen[n] {
                            match kinds[n] {
                                Sea => contact[0] += 1,
                                River => contact[1] += 1,
                                Lake => contact[2] += 1,
                                _ => (),
                            }
                        }
                    });
                }
            }
            let fringe_kind = if contact[0] > contact[1].max(contact[2]) {
                Sea
            } else if contact[1] > contact[2] {
                River
            } else {
                Lake
            };
            for &j in &component {
                kinds[j] = fringe_kind;
            }
        }
    }
}

pub fn interpret(source: Arc<Source>, swatches: Vec<Swatch>) -> Arc<Base> {
    interpret_with(source, swatches, ImportRules::CleanLandscape)
}

pub fn interpret_with(source: Arc<Source>, swatches: Vec<Swatch>, rules: ImportRules) -> Arc<Base> {
    let image = &source.image;
    let (w, h) = (image.width() as usize, image.height() as usize);
    let mut pinned = vec![false; w * h];
    let mut kinds: Vec<_> = image
        .enumerate_pixels()
        .map(|(x, y, p)| {
            let [r, g, b, a] = p.0;
            if a < 80 {
                Sea
            } else if let Some(kind) = swatch_at([r, g, b], &swatches) {
                pinned[y as usize * w + x as usize] = true;
                kind
            } else {
                let [red, green, blue] = [r, g, b].map(i32::from);
                if red >= 50
                    && blue + 4 >= green
                    && green + 5 >= red
                    && (0..100).contains(&(blue - red))
                    && snowy_relief(image, x, y)
                {
                    Mountain
                } else if rules != ImportRules::Classic {
                    let kind = classify_biome([r, g, b], image, x, y);
                    if rules.landscape()
                        && hot_pigment([r, g, b])
                        && !crate::landscape::volcanic_paint(image, x, y)
                    {
                        if red - green > 100 && green < 127 {
                            classify([r, g, b])
                        } else {
                            Sandstone
                        }
                    } else {
                        kind
                    }
                } else {
                    classify([r, g, b])
                }
            }
        })
        .collect();
    let landscape = rules.landscape();
    if rules != ImportRules::Classic {
        volcanic_areas(&mut kinds, &pinned, image, landscape);
    }
    if landscape {
        crate::landscape::painted_relief(&mut kinds, &pinned, image);
    }
    if rules.clean() {
        tidy_regions(&mut kinds, &pinned, w, h);
    }
    water_shapes(&mut kinds, w, h, landscape);
    // An isolated green symbol is a tree. Continuous green areas form forest.
    let green = kinds.clone();
    for (i, k) in kinds.iter_mut().enumerate() {
        if !matches!(k, Forest | Taiga | Jungle) || pinned[i] {
            continue;
        }
        let mut count = 0;
        for y in (i / w).saturating_sub(2)..=(i / w + 2).min(h - 1) {
            for x in (i % w).saturating_sub(2)..=(i % w + 2).min(w - 1) {
                count += usize::from(matches!(green[y * w + x], Forest | Taiga | Jungle));
            }
        }
        if count <= 4 {
            *k = Tree;
        }
    }
    let shore = distance(&kinds, w, h, |k| !k.wet());
    if rules != ImportRules::Classic {
        let beach_width = (w.min(h) / 300).clamp(2, 6) as u16;
        for (i, kind) in kinds.iter_mut().enumerate() {
            if !pinned[i] && *kind == Desert && shore[i] <= beach_width {
                *kind = Beach;
            }
        }
    }
    let upland = distance(&kinds, w, h, |k| {
        matches!(k, Hill | Mountain | Granite | Sandstone | Basalt)
    });
    let mut cells: Vec<_> = kinds
        .iter()
        .enumerate()
        .map(|(i, &kind)| {
            let [r, g, b, _] = image.get_pixel((i % w) as u32, (i / w) as u32).0;
            let tone = (r as f32 * 0.28 + g as f32 * 0.56 + b as f32 * 0.16) / 255.;
            let inland = shore[i].min(24) as f32;
            let foot = 2. + inland * 0.17;
            let ridge = (upland[i] as f32).sqrt().min(6.);
            let height = match kind {
                Sea => 0.,
                Lake | River | Water => 1.,
                Hill => foot + 2. + ridge * 2.6,
                Mountain => foot + 5. + ridge * (5.8 + 2.4 * tone),
                Sandstone | Granite | Basalt => foot + 1.5 + ridge * 1.6,
                Desert => {
                    let x = (i % w) as f32;
                    let y = (i / w) as f32;
                    let dune = (x * 0.17 + y * 0.11 + 1.3 * (y * 0.095).sin()).sin();
                    foot + inland.min(8.) * 0.36 * (0.5 + 0.5 * dune).powi(2)
                }
                Beach => 1.5 + 0.28 * inland,
                _ => foot,
            };
            let mut rgb = kind
                .color()
                .map(|v| (v as f32 * (0.84 + 0.27 * tone)) as u8);
            if kind == Mountain && b >= r {
                let snow = ((tone - 0.46) * 2.1).clamp(0., 1.);
                rgb = std::array::from_fn(|i| {
                    (rgb[i] as f32 * (1. - snow) + [226., 233., 239.][i] * snow) as u8
                });
            }
            Cell {
                rgb,
                biome: None,
                woodland: None,
                height: height.round() as u8,
                coverage: if kind == Sea { 0 } else { 255 },
                lake: kind.wet() && kind != Sea,
            }
        })
        .collect();
    let heights: Vec<_> = cells.iter().map(|c| u16::from(c.height)).collect();
    for (i, c) in cells.iter_mut().enumerate() {
        if kinds[i].wet() {
            continue;
        }
        let mut sum = 4 * heights[i];
        let mut weight = 4;
        neighbors(i, w, h, |j| {
            sum += heights[j];
            weight += 1;
        });
        c.height = ((sum + weight / 2) / weight) as u8;
    }
    let banks = landscape.then(|| {
        let banks = crate::landscape::Banks::new(&kinds, w, h);
        banks.shape_land(&mut cells, &kinds, image);
        banks
    });
    let mut bounds = Area {
        x0: w,
        y0: h,
        x1: 0,
        y1: 0,
    };
    for (x, y, p) in image.enumerate_pixels() {
        if p.0[3] >= 80 {
            bounds.x0 = bounds.x0.min(x as usize);
            bounds.y0 = bounds.y0.min(y as usize);
            bounds.x1 = bounds.x1.max(x as usize + 1);
            bounds.y1 = bounds.y1.max(y as usize + 1);
        }
    }
    if bounds.x1 == 0 {
        bounds = Area {
            x0: 0,
            y0: 0,
            x1: w,
            y1: h,
        };
    }
    let mut used = [false; Terrain::LEGEND.len() + 1];
    for &k in &kinds {
        used[k as usize] = true;
    }
    let present = Terrain::LEGEND
        .into_iter()
        .filter(|&k| used[k as usize])
        .collect();
    Arc::new(Base {
        fork_coast: false,
        imported: Some(Imported {
            source,
            swatches,
            terrain: kinds,
            rules,
            present,
            banks,
        }),
        seed: None,
        polar: false,
        level: Level { w, h, cells },
        bounds,
    })
}

#[cfg(test)]
mod tidy_tests {
    use super::*;

    #[test]
    fn brush_strokes_and_tree_shading_take_the_land_around_them_but_islands_stay() {
        let (w, h) = (40, 30);
        let mut kinds = vec![Crops; w * h];
        // Left: sea with a 3 × 3 island. Middle: a lighter stroke in the field.
        for y in 0..h {
            for x in 0..12 {
                kinds[y * w + x] = Sea;
            }
        }
        for y in 10..13 {
            for x in 4..7 {
                kinds[y * w + x] = Plain;
            }
        }
        for y in 12..16 {
            for x in 20..26 {
                kinds[y * w + x] = Plain;
            }
        }
        // Right: a tree with dark blue shading in its crown.
        for y in 4..10 {
            for x in 30..36 {
                kinds[y * w + x] = Forest;
            }
        }
        kinds[6 * w + 32] = Water;
        kinds[7 * w + 33] = Water;
        let pinned = vec![false; w * h];
        tidy_regions(&mut kinds, &pinned, w, h);
        assert_eq!(kinds[11 * w + 5], Plain, "the island stays land");
        assert_eq!(kinds[13 * w + 22], Crops, "the stroke is part of the field");
        assert_eq!(kinds[6 * w + 32], Forest, "shading is not a pond");
        assert_eq!(kinds[5 * w + 2], Sea);
    }
}
