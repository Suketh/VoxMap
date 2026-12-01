use crate::import::{Terrain, WoodlandProfile};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

pub const MAX_HEIGHT: u8 = 96;
pub const OCEAN: [u8; 3] = [25, 47, 58];

#[derive(Clone, Copy, Default)]
pub struct Cell {
    pub biome: Option<crate::import::Terrain>,
    pub woodland: Option<WoodlandProfile>,
    pub rgb: [u8; 3],
    pub height: u8,
    pub coverage: u8,
    pub lake: bool,
}

impl Cell {
    pub fn land(self) -> bool {
        self.coverage >= 80
    }
}

#[derive(Clone)]
pub struct Level {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
}

impl Level {
    pub fn get(&self, x: i32, y: i32) -> Cell {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return Cell::default();
        }
        self.cells[y as usize * self.w + x as usize]
    }

    fn reduce(
        &self,
        x: usize,
        y: usize,
        polar_ocean: bool,
        source: Option<&crate::import::Imported>,
    ) -> Cell {
        let mut weight = 0;
        let mut sum = [0u32; 3];
        let mut elev = 0;
        let mut wet = 0;
        let mut materials = [(None, 0u32); 4];
        let mut profiles = [None; 4];
        for dy in 0..2 {
            for dx in 0..2 {
                let (px, py) = ((2 * x + dx) as i32, (2 * y + dy) as i32);
                let c = self.get(px, py);
                let a = c.coverage as u32;
                let underlying = c.biome.or_else(|| source.and_then(|m| m.at(px, py)));
                let kind = if c.lake {
                    Some(
                        underlying
                            .filter(|t| t.wet())
                            .unwrap_or(crate::import::Terrain::Lake),
                    )
                } else {
                    underlying
                };
                materials[2 * dy + dx] = (kind, a);
                profiles[2 * dy + dx] = c.woodland;
                weight += a;
                elev += c.height as u32 * a;
                wet += u32::from(c.lake) * a;
                for (v, channel) in sum.iter_mut().zip(c.rgb) {
                    *v += channel as u32 * a;
                }
            }
        }
        if weight == 0 {
            if !polar_ocean {
                return Cell::default();
            }
            let mut water = [0u16; 3];
            for dy in 0..2 {
                for dx in 0..2 {
                    for (sum, ch) in water
                        .iter_mut()
                        .zip(self.get((2 * x + dx) as i32, (2 * y + dy) as i32).rgb)
                    {
                        *sum += ch as u16;
                    }
                }
            }
            return Cell {
                rgb: water.map(|sum| (sum / 4) as u8),
                ..Cell::default()
            };
        }
        // Use one material only if it covers more than half the contributing
        // land. Mixed parcels already have their coverage-weighted colour.
        let biome = materials.iter().find_map(|&(kind, a)| {
            let kind = kind.filter(|_| a != 0)?;
            let votes: u32 = materials
                .iter()
                .filter(|m| m.0 == Some(kind))
                .map(|m| m.1)
                .sum();
            (2 * votes > weight).then_some(kind)
        });
        Cell {
            rgb: sum.map(|v| (v / weight) as u8),
            height: (elev / weight) as u8,
            coverage: (weight / 4) as u8,
            lake: wet * 2 > weight,
            biome,
            woodland: if biome.is_some_and(Terrain::woodland)
                && profiles
                    .iter()
                    .zip(&materials)
                    .any(|(profile, &(kind, _))| profile.is_some() && kind == biome)
            {
                let mut density = 0;
                let mut area = 0;
                let mut parent = WoodlandProfile::default();
                let mut votes = [0; 4];
                for ((kind, a), profile) in materials.into_iter().zip(profiles) {
                    if kind == biome {
                        let profile = profile.unwrap_or_default();
                        density += u32::from(profile.density) * a;
                        area += a;
                        votes[profile.mix as usize] += a;
                    }
                }
                parent.density = ((density + area / 2) / area) as u8;
                for profile in profiles.into_iter().flatten() {
                    if votes[profile.mix as usize] > area / 2 {
                        parent.mix = profile.mix;
                    }
                }
                Some(parent)
            } else {
                None
            },
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edit {
    pub height: u8,
    pub lake: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biome: Option<crate::import::Terrain>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub woodland: Option<WoodlandProfile>,
}
impl From<Cell> for Edit {
    fn from(cell: Cell) -> Self {
        Self {
            height: cell.height,
            lake: cell.lake,
            biome: cell.biome,
            woodland: cell.woodland,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Village {
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub city: bool,
    pub x: u32,
    pub y: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}
impl Area {
    fn point(x: usize, y: usize) -> Self {
        Self {
            x0: x,
            y0: y,
            x1: x + 1,
            y1: y + 1,
        }
    }
    fn include(&mut self, a: Self) {
        self.x0 = self.x0.min(a.x0);
        self.y0 = self.y0.min(a.y0);
        self.x1 = self.x1.max(a.x1);
        self.y1 = self.y1.max(a.y1);
    }
    fn parent(self) -> Self {
        Self {
            x0: self.x0 / 2,
            y0: self.y0 / 2,
            x1: self.x1.div_ceil(2),
            y1: self.y1.div_ceil(2),
        }
    }
}

pub struct Base {
    pub seed: Option<u32>,
    pub polar: bool,
    pub fork_coast: bool,
    pub imported: Option<crate::import::Imported>,
    pub level: Level,
    pub bounds: Area,
}
impl Base {
    pub fn is_bellaria(&self) -> bool {
        self.seed.is_none() && self.imported.is_none()
    }
    pub fn generated(seed: u32) -> Arc<Self> {
        Self::from_seed(seed, true)
    }
    pub fn from_seed(seed: u32, polar: bool) -> Arc<Self> {
        Self::terrain_from_seed(seed, polar, false)
    }
    pub fn from_fork_seed(seed: u32, polar: bool) -> Arc<Self> {
        Self::terrain_from_seed(seed, polar, true)
    }
    fn terrain_from_seed(seed: u32, polar: bool, fork_coast: bool) -> Arc<Self> {
        let (w, h) = (1024usize, 768usize);
        let mut cells = Vec::with_capacity(w * h);
        let mut bounds = None;
        let noise = |x: f32, y: f32, period: f32, salt: u32| {
            let a = x / period;
            let b = y / period;
            let smooth = |t: f32| t * t * (3. - 2. * t);
            let u = smooth(a.fract());
            let v = smooth(b.fract());
            let sample = |i: i32, j: i32| {
                crate::building::noise(i.wrapping_add((seed ^ salt) as i32), j) as f32
                    / u32::MAX as f32
            };
            let (i, j) = (a.floor() as i32, b.floor() as i32);
            (sample(i, j) * (1. - u) + sample(i + 1, j) * u) * (1. - v)
                + (sample(i, j + 1) * (1. - u) + sample(i + 1, j + 1) * u) * v
        };
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f32, y as f32);
                let (rx, ry) = if polar { (422., 252.) } else { (465., 341.) };
                let d = (((px - 512.) / rx).powi(2) + ((py - 384.) / ry).powi(2)).sqrt();
                let n = noise(px, py, 105., 0x2468);
                let fine = noise(px, py, 25., 0xa141);
                let coast = (1. - d) + (n - 0.5) * 0.62 + (fine - 0.5) * 0.12;
                // Reserve open water between the continent and both ice shelves.
                let edge = y.min(h - 1 - y) as f32;
                let coast = if polar {
                    coast
                        .min((edge - 85. - 18. * n - 9. * fine) / 180.)
                        .min((x.min(w - 1 - x) as f32 - 22. - 23. * n) / 180.)
                } else {
                    coast
                };
                let ice_edge = 26. + n * 25. + fine * 15.;
                let c = if polar && edge < ice_edge {
                    let frost = ((ice_edge - edge) / 30.).min(1.)
                        * (0.38 + 0.62 * noise(px, py, 38., 0x5c09));
                    Cell {
                        biome: None,
                        woodland: None,
                        rgb: [
                            (144. + 94. * frost) as u8,
                            (196. + 46. * frost) as u8,
                            (211. + 37. * frost) as u8,
                        ],
                        coverage: 255,
                        height: (2. + frost * 11.) as u8,
                        lake: false,
                    }
                } else if polar && coast <= 0. {
                    let shelf = (1. + coast / 0.12)
                        .clamp(0., 1.)
                        .max((1. - (edge - ice_edge) / 16.).clamp(0., 1.));
                    Cell {
                        rgb: [
                            (28. + shelf * 36.) as u8,
                            (77. + shelf * 62.) as u8,
                            (99. + shelf * 49.) as u8,
                        ],
                        ..Cell::default()
                    }
                } else if coast <= 0. {
                    Cell::default()
                } else {
                    let ridge = (1. - (noise(px, py, 169., 0x1234) * 2. - 1.).abs()).powi(4);
                    let elev = if fork_coast {
                        let cliff = ((noise(px, py, 140., 0x9e37) - 0.72) / 0.08).clamp(0., 1.);
                        let shore = (coast / 0.22).clamp(0., 1.);
                        let shore_ease = shore * shore * (3. - 2. * shore);
                        let gentle = shore_ease + (1. - shore_ease) * cliff;
                        (1. + (2. * gentle)
                            + coast.min(0.75) * 8.
                            + ridge * n * 51. * gentle
                            + fine * 3. * gentle)
                            .round() as u8
                    } else {
                        (3. + coast.min(0.75) * 8. + ridge * n * 51. + fine * 3.).round() as u8
                    };
                    let elev = if polar {
                        (1. + (elev as f32 - 1.) * (coast / 0.095).clamp(0., 1.)).round() as u8
                    } else {
                        elev
                    };
                    let lush = noise(px, py, 65., 0x7531);
                    let meadow = [
                        135. - lush * 42. + fine * 12.,
                        146. - lush * 16. + fine * 16.,
                        89. - lush * 19. + fine * 10.,
                    ];
                    let rock = ((elev as f32 - 36.) / 18.).clamp(0., 1.);
                    let beach = (1. - coast / 0.065).clamp(0., 1.);
                    let rgb = std::array::from_fn(|i| {
                        let upland = meadow[i] + ([173., 174., 153.][i] - meadow[i]) * rock;
                        (upland + ([197., 178., 127.][i] - upland) * beach) as u8
                    });
                    bounds
                        .get_or_insert(Area::point(x, y))
                        .include(Area::point(x, y));
                    Cell {
                        biome: None,
                        woodland: None,
                        rgb,
                        height: elev,
                        coverage: 255,
                        lake: false,
                    }
                };
                cells.push(c);
            }
        }
        Arc::new(Base {
            seed: Some(seed),
            polar,
            fork_coast,
            imported: None,
            level: Level { w, h, cells },
            bounds: if polar {
                Area {
                    x0: 0,
                    y0: 0,
                    x1: w,
                    y1: h,
                }
            } else {
                bounds.unwrap()
            },
        })
    }
    fn bellaria_image() -> image::RgbaImage {
        image::load_from_memory(include_bytes!(concat!(env!("OUT_DIR"), "/bellaria.png")))
            .expect("Inbyggt kartunderlag")
            .into_rgba8()
    }
    pub fn bellaria() -> Arc<Self> {
        let img = Self::bellaria_image();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let mut cells = Vec::with_capacity(w * h);
        let mut bounds = None;
        for (x, y, p) in img.enumerate_pixels() {
            let [r, g, b, a] = p.0;
            let water =
                b as i16 > r as i16 + 17 && g as i16 > r as i16 + 18 && b as i16 >= g as i16 - 22;
            let (r1, g1, b1) = (r as f32, g as f32, b as f32);
            let pale = (r1.min(g1).min(b1) - 107.).max(0.) / 3.8;
            let stone = (1. - (r1.max(g1).max(b1) - r1.min(g1).min(b1)) / 55.).clamp(0., 1.);
            let ridges = (x as f32 * 0.032 + (y as f32 * 0.043).sin() * 2.)
                .sin()
                .abs();
            let height = if a == 0 {
                0
            } else if water {
                3
            } else {
                (5. + pale + stone * (7. + 15. * ridges) + (r1 - g1).clamp(0., 65.) * 0.12) as u8
            };
            let c = Cell {
                rgb: [r, g, b],
                biome: None,
                woodland: None,
                height,
                coverage: a,
                lake: water,
            };
            if c.land() {
                bounds
                    .get_or_insert(Area::point(x as usize, y as usize))
                    .include(Area::point(x as usize, y as usize));
            }
            cells.push(c);
        }
        // Printed shadows and highlights carry color detail but are noisy elevation samples.
        // Smooth the inferred relief across nearby land while keeping water surfaces level.
        for stride in [1, w] {
            let heights: Vec<_> = cells.iter().map(|c| c.height).collect();
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if !cells[i].land() || cells[i].lake {
                        continue;
                    }
                    let (coord, limit) = if stride == 1 { (x, w) } else { (y, h) };
                    let mut sum = 0u32;
                    let mut weights = 0;
                    for k in coord.saturating_sub(4)..=(coord + 4).min(limit - 1) {
                        let j = i - coord * stride + k * stride;
                        let weight = (5 - coord.abs_diff(k)) as u32;
                        sum += heights[j] as u32 * weight;
                        weights += weight;
                    }
                    cells[i].height = ((sum / weights * 4 + heights[i] as u32) / 5) as u8;
                }
            }
        }
        Arc::new(Self {
            seed: None,
            polar: false,
            fork_coast: false,
            imported: None,
            level: Level { w, h, cells },
            bounds: bounds.unwrap(),
        })
    }
    pub fn bellaria_biomes() -> Arc<Self> {
        let img = Self::bellaria_image();
        let source = Arc::new(crate::import::Source {
            name: "Bellaria".into(),
            original_size: [img.width() * 4, img.height() * 4],
            image: img,
        });
        crate::import::interpret(source, vec![])
    }
}

#[derive(Default)]
pub struct Stroke {
    pub(crate) lake_level: Option<u8>,
    pub(crate) original: HashMap<usize, Option<Edit>>,
}

pub enum Command {
    WorldName(Option<String>, String),
    Settlement(usize, Village, Village),
    Region(
        usize,
        Option<crate::atlas::Region>,
        Option<crate::atlas::Region>,
    ),
    Bookmark(usize, crate::view::Bookmark, bool),
    Houses(
        crate::building::Changes,
        Vec<crate::houses::House>,
        Vec<crate::houses::House>,
        Option<Village>,
    ),
    Build(crate::building::Changes, Option<Village>),
    Paint(Vec<(usize, Option<Edit>, Option<Edit>)>),
    Village(Village),
    /// Gravel squares and the road lines they were drawn from. Each road edit
    /// replaces the road at an index: `None` before inserts, `None` after removes.
    Roads(crate::building::Changes, Vec<RoadEdit>),
    /// Several commands undone and redone as one step.
    Batch(Vec<Command>),
}
pub type RoadEdit = (
    usize,
    Option<crate::roads::Road>,
    Option<crate::roads::Road>,
);
/// Deterministic smooth mask in `0..=1`: ~95% of coastline is `0` (gentle slope), ~5% is `1` (cliff).
fn smooth_cliff_mask(x: f32, y: f32) -> f32 {
    let a = x / 16.;
    let b = y / 16.;
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let u = smooth(a.fract());
    let v = smooth(b.fract());
    let sample =
        |i: i32, j: i32| crate::building::noise(i.wrapping_add(0x51f3), j) as f32 / u32::MAX as f32;
    let (i, j) = (a.floor() as i32, b.floor() as i32);
    let n = (sample(i, j) * (1. - u) + sample(i + 1, j) * u) * (1. - v)
        + (sample(i, j + 1) * (1. - u) + sample(i + 1, j + 1) * u) * v;
    ((n - 0.72) / 0.08).clamp(0., 1.)
}

pub struct World {
    pub name: Option<String>,
    pub regions: Vec<crate::atlas::Region>,
    pub bookmarks: Vec<crate::view::Bookmark>,
    pub houses: BTreeMap<u32, crate::houses::House>,
    pub build: crate::building::Construction,
    pub base: Arc<Base>,
    pub levels: Vec<Level>,
    pub edits: BTreeMap<usize, Edit>,
    pub villages: Vec<Village>,
    pub roads: Vec<crate::roads::Road>,
    pub night_after_x: Option<f32>,
    pub(crate) painted_cells: usize,
    pub(crate) painted_water: usize,
    /// Includes drained lakes as well as added water, which both alter woodland margins.
    pub(crate) changed_water: usize,
    /// Last fine terrain cell sampled for a woodland bank, shared by its 16×16 build voxels.
    pub(crate) woodland_shore_cache: std::sync::atomic::AtomicU64,
    dirty: Option<Area>,
}
impl World {
    /// Returnerar 0.0 i dagsljus och upp till 1.0 i mörkerzonen om kartan är delad.
    pub fn darkness_at(&self, x: f32) -> f32 {
        let Some(split) = self.night_after_x else {
            return 0.0;
        };
        ((x - split) / 6.0 + 0.5).clamp(0.0, 1.0)
    }

    pub fn new(base: Arc<Base>) -> Self {
        let mut levels = vec![base.level.clone()];
        while levels.len() < 3 || levels.last().unwrap().w.max(levels.last().unwrap().h) > 1 {
            let prev = levels.last().unwrap();
            let (w, h) = (prev.w.div_ceil(2), prev.h.div_ceil(2));
            let source = if levels.len() == 1 {
                base.imported.as_ref()
            } else {
                None
            };
            let cells = (0..w * h)
                .map(|i| prev.reduce(i % w, i / w, base.polar, source))
                .collect();
            levels.push(Level { w, h, cells });
        }
        Self {
            houses: BTreeMap::new(),
            name: None,
            regions: Vec::new(),
            bookmarks: vec![],
            build: Default::default(),
            base,
            levels,
            edits: BTreeMap::new(),
            villages: vec![],
            roads: Vec::new(),
            night_after_x: None,
            painted_cells: 0,
            painted_water: 0,
            changed_water: 0,
            woodland_shore_cache: Default::default(),
            dirty: None,
        }
    }
    pub fn cell(&self, x: i32, y: i32) -> Cell {
        self.levels[0].get(x, y)
    }
    pub fn woodland_profile(&self, x: i32, y: i32) -> WoodlandProfile {
        self.cell(x, y).woodland.unwrap_or_default()
    }

    pub fn suppress_woodland(&mut self, x: i32, y: i32) -> Option<Command> {
        let cell = self.cell(x, y);
        if !cell.land() || cell.lake {
            return None;
        }
        let kind = cell.biome.or_else(|| self.base.imported.as_ref()?.at(x, y));
        if !kind.is_some_and(Terrain::woodland) {
            return None;
        }
        let i = y as usize * self.base.level.w + x as usize;
        let before = self.edits.get(&i).copied();
        let mut edit = Edit::from(cell);
        let mut profile = self.woodland_profile(x, y);
        if profile.density == 0 {
            return None;
        }
        profile.density = 0;
        edit.woodland = Some(profile);
        self.set(i, Some(edit));
        Some(Command::Paint(vec![(i, before, Some(edit))]))
    }
    pub(crate) fn changed_relief(&self, i: usize) -> bool {
        let original = self.base.level.cells[i];
        let current = self.levels[0].cells[i];
        original.height != current.height || original.lake != current.lake
    }
    pub fn surface(&self, x: f32, y: f32) -> (f32, [u8; 3]) {
        if let Some(bank) = self.bank(x, y) {
            return (bank.height, bank.rgb);
        }
        self.interior_surface(x, y)
    }
    pub fn bank(&self, x: f32, y: f32) -> Option<crate::landscape::Bank> {
        if self.painted_water > 0 {
            if let Some(bank) = crate::landscape::painted_bank(self, x, y) {
                return Some(bank);
            }
        }
        if self.base.polar {
            return crate::landscape::sandy_shore(self, x, y);
        }
        self.base
            .imported
            .as_ref()?
            .banks
            .as_ref()?
            .sample(self, x, y)
    }
    pub fn interior_surface(&self, x: f32, y: f32) -> (f32, [u8; 3]) {
        let (_, lake, z, rgb) = self.surface_sample(x, y);
        if lake {
            let c = self.cell(x.floor() as i32, y.floor() as i32);
            (c.height as f32, c.rgb)
        } else {
            (z, rgb)
        }
    }
    /// Bilinear land/lake weights and interpolated surface height/color at `(x, y)`.
    pub fn surface_sample(&self, x: f32, y: f32) -> (bool, bool, f32, [u8; 3]) {
        let c = self.cell(x.floor() as i32, y.floor() as i32);
        let (u, v) = (x - 0.5, y - 0.5);
        let (ix, iy) = (u.floor() as i32, v.floor() as i32);
        let (fx, fy) = (u - u.floor(), v - v.floor());
        let mut dry_w = 0.;
        let mut land_w = 0.;
        let mut lake_w = 0.;
        let mut height = 0.;
        let mut rgb = [0.; 3];
        let mut lake_height = 0.;
        let mut lake_rgb = [0.; 3];
        for (dx, dy, weight) in [
            (0, 0, (1. - fx) * (1. - fy)),
            (1, 0, fx * (1. - fy)),
            (0, 1, (1. - fx) * fy),
            (1, 1, fx * fy),
        ] {
            let n = self.cell(ix + dx, iy + dy);
            if n.land() {
                land_w += weight;
                if n.lake {
                    lake_w += weight;
                    lake_height += n.height as f32 * weight;
                    for (out, ch) in lake_rgb.iter_mut().zip(n.rgb) {
                        *out += ch as f32 * weight;
                    }
                } else {
                    dry_w += weight;
                    height += n.height as f32 * weight;
                    for (out, ch) in rgb.iter_mut().zip(n.rgb) {
                        *out += ch as f32 * weight;
                    }
                }
            }
        }
        if dry_w >= 0.5 {
            let mut z = height / dry_w;
            if dry_w < 1. {
                let cliff = smooth_cliff_mask(x, y);
                let t = ((dry_w - 0.5) / 0.5).clamp(0., 1.);
                let s = t * t * (3. - 2. * t);
                let factor = s + (1. - s) * cliff;
                z *= factor;
            }
            (true, false, z, rgb.map(|v| (v / dry_w) as u8))
        } else if land_w >= 0.5 && lake_w > 0. {
            (
                true,
                true,
                lake_height / lake_w,
                lake_rgb.map(|v| (v / lake_w) as u8),
            )
        } else {
            (false, c.lake, 0., c.rgb)
        }
    }

    pub fn set(&mut self, i: usize, change: Option<Edit>) {
        let base = self.base.level.cells[i];
        let previous = self.levels[0].cells[i];
        let c = match change {
            None => {
                self.edits.remove(&i);
                base
            }
            Some(e) => {
                self.edits.insert(i, e);
                Cell {
                    height: e.height,
                    lake: e.lake,
                    biome: e.biome,
                    woodland: e.woodland,
                    rgb: self.edit_albedo(i, e),
                    ..base
                }
            }
        };
        self.levels[0].cells[i] = c;
        self.painted_cells -= usize::from(previous.biome.is_some());
        self.painted_water -= usize::from(previous.lake && !base.lake);
        self.changed_water -= usize::from(previous.lake != base.lake);
        self.painted_cells += usize::from(c.biome.is_some());
        self.painted_water += usize::from(c.lake && !base.lake);
        self.changed_water += usize::from(c.lake != base.lake);
        if c.lake != previous.lake {
            *self.woodland_shore_cache.get_mut() = 0;
        }
        let w = self.base.level.w;
        let area = Area::point(i % w, i / w);
        self.dirty.get_or_insert(area).include(area);
    }

    fn edit_albedo(&self, i: usize, edit: Edit) -> [u8; 3] {
        let base = self.base.level.cells[i];
        let rgb = edit.biome.map_or(base.rgb, Terrain::color);
        let Some(profile) = edit.woodland else {
            return rgb;
        };
        let width = self.base.level.w;
        let (x, y) = ((i % width) as i32, (i / width) as i32);
        let kind = edit.biome.or_else(|| self.base.imported.as_ref()?.at(x, y));
        kind.map_or(rgb, |kind| {
            crate::cartography::woodland_albedo(self, kind, rgb, profile, x, y)
        })
    }

    // Recook only the touched rectangle at each terrain resolution.
    pub fn flush(&mut self) -> Option<Area> {
        let changed = self.dirty.take()?;
        let w = self.base.level.w;
        let area = Area {
            x0: changed.x0.saturating_sub(4),
            y0: changed.y0.saturating_sub(4),
            x1: (changed.x1 + 4).min(w),
            y1: (changed.y1 + 4).min(self.base.level.h),
        };
        for y in area.y0..area.y1 {
            for (&idx, &edit) in self.edits.range(y * w + area.x0..y * w + area.x1) {
                let (px, py) = ((idx % w) as i32, y as i32);
                let level = &self.levels[0];
                let base = self.base.level.cells[idx];
                let grain = (crate::building::noise(px, py) % 7) as f32 - 3.;
                let rgb = if edit.lake {
                    let mut shallow = 0.;
                    for dist in [1, 2, 4] {
                        if [
                            (dist, 0),
                            (-dist, 0),
                            (0, dist),
                            (0, -dist),
                            (dist, dist),
                            (-dist, -dist),
                            (dist, -dist),
                            (-dist, dist),
                        ]
                        .into_iter()
                        .any(|(a, b)| {
                            let c = level.get(px + a, py + b);
                            c.land() && !c.lake
                        }) {
                            shallow = 1. / (dist as f32).sqrt();
                            break;
                        }
                    }
                    let mut connected: Option<[u8; 3]> = None;
                    'ring: for dist in (1..=48i32).step_by(1) {
                        if dist > 8 && dist % 2 == 1 {
                            continue;
                        }
                        for (a, b) in [
                            (dist, 0),
                            (-dist, 0),
                            (0, dist),
                            (0, -dist),
                            (dist, dist),
                            (-dist, dist),
                            (dist, -dist),
                            (-dist, -dist),
                        ] {
                            let nx = px + a;
                            let ny = py + b;
                            if (0..self.base.level.w as i32).contains(&nx)
                                && (0..self.base.level.h as i32).contains(&ny)
                            {
                                let n = self.base.level.get(nx, ny);
                                if !n.land() {
                                    connected = Some(if n.rgb == [0, 0, 0] {
                                        crate::import::Terrain::Sea.color()
                                    } else {
                                        n.rgb
                                    });
                                    break 'ring;
                                } else if n.lake {
                                    connected = Some(n.rgb);
                                    break 'ring;
                                }
                            }
                        }
                    }
                    if let Some(c_rgb) = connected {
                        [
                            (c_rgb[0] as f32 + shallow * 6. + grain).clamp(0., 255.),
                            (c_rgb[1] as f32 + shallow * 8. + grain).clamp(0., 255.),
                            (c_rgb[2] as f32 + shallow * 6. + grain).clamp(0., 255.),
                        ]
                    } else {
                        [
                            30. + shallow * 26. + grain,
                            85. + shallow * 50. + grain,
                            111. + shallow * 36. + grain,
                        ]
                    }
                } else {
                    let h = |x, y| level.get(x, y).height as f32;
                    let dx = (h(px + 1, py) - h(px - 1, py)) * 0.28;
                    let dy = (h(px, py + 1) - h(px, py - 1)) * 0.28;
                    let light = (0.81
                        + (0.38 * dx + 0.52 * dy + 0.25) / (1. + dx * dx + dy * dy).sqrt())
                    .clamp(0.52, 1.30);
                    let rock = (0.10
                        + (edit.height as f32 - base.height as f32).max(0.) / 45.
                        + (dx.abs() + dy.abs()) * 0.08)
                        .clamp(0., 0.95);
                    let snow = ((edit.height as f32 - 55.) / 28.).clamp(0., 1.);
                    let albedo = self.edit_albedo(idx, edit);
                    std::array::from_fn(|i| {
                        let stone =
                            [156., 141., 116.][i] * (1. - snow) + [232., 236., 230.][i] * snow;
                        ((1. - rock) * albedo[i] as f32 + rock * stone) * light + grain
                    })
                };
                self.levels[0].cells[idx].rgb = rgb.map(|v| v as u8);
            }
        }
        let mut box_ = area;
        for n in 1..self.levels.len() {
            box_ = box_.parent();
            let (lower, upper) = self.levels.split_at_mut(n);
            let src = &lower[n - 1];
            let dst = &mut upper[0];
            let source = if n == 1 {
                self.base.imported.as_ref()
            } else {
                None
            };
            for y in box_.y0..box_.y1 {
                for x in box_.x0..box_.x1 {
                    dst.cells[y * dst.w + x] = src.reduce(x, y, self.base.polar, source);
                }
            }
        }
        Some(area)
    }

    pub fn finish(&self, stroke: Stroke) -> Option<Command> {
        if stroke.original.is_empty() {
            return None;
        }
        Some(Command::Paint(
            stroke
                .original
                .into_iter()
                .map(|(i, before)| (i, before, self.edits.get(&i).copied()))
                .collect(),
        ))
    }
    pub fn add_village(&mut self, v: Village) -> Result<Command, &'static str> {
        let c = self.cell(v.x as i32, v.y as i32);
        if !c.land() || c.lake {
            return Err("Placera orten på torr mark.");
        }
        if self.villages.iter().any(|p| (p.x, p.y) == (v.x, v.y)) {
            return Err("Här finns redan en ort.");
        }
        self.villages.push(v.clone());
        Ok(Command::Village(v))
    }
    pub fn replay(&mut self, cmd: &Command, forward: bool) {
        match cmd {
            Command::WorldName(before, after) => {
                self.name = if forward {
                    Some(after.clone())
                } else {
                    before.clone()
                };
            }
            Command::Settlement(index, before, after) => {
                self.villages[*index] = if forward { after } else { before }.clone();
            }
            Command::Region(index, before, after) => {
                let (from, to) = if forward {
                    (before, after)
                } else {
                    (after, before)
                };
                match (from, to) {
                    (Some(_), Some(region)) => self.regions[*index] = region.clone(),
                    (None, Some(region)) => self.regions.insert(*index, region.clone()),
                    (Some(_), None) => {
                        self.regions.remove(*index);
                    }
                    (None, None) => {}
                }
            }
            Command::Bookmark(i, entry, insert) => {
                if *insert == forward {
                    self.bookmarks.insert(*i, entry.clone());
                } else {
                    self.bookmarks.remove(*i);
                }
            }
            Command::Build(changes, marker) | Command::Houses(changes, _, _, marker) => {
                if let Command::Houses(_, before, after, _) = cmd {
                    let (remove, insert) = if forward {
                        (before, after)
                    } else {
                        (after, before)
                    };
                    for h in remove {
                        self.houses.remove(&h.id);
                    }
                    for h in insert {
                        self.houses.insert(h.id, h.clone());
                    }
                }
                self.build.replay(changes, forward);
                if let Some(v) = marker {
                    if forward {
                        self.villages.push(v.clone());
                    } else {
                        self.villages.pop();
                    }
                }
            }
            Command::Paint(changes) => {
                for &(i, old, new) in changes {
                    self.set(i, if forward { new } else { old });
                }
            }
            Command::Village(v) => {
                if forward {
                    self.villages.push(v.clone());
                } else {
                    self.villages.pop();
                }
            }
            Command::Batch(cmds) => {
                if forward {
                    cmds.iter().for_each(|c| self.replay(c, true));
                } else {
                    cmds.iter().rev().for_each(|c| self.replay(c, false));
                }
            }
            Command::Roads(changes, edits) => {
                self.build.replay(changes, forward);
                let mut step = |(i, before, after): &RoadEdit| {
                    let (old, new) = if forward {
                        (before, after)
                    } else {
                        (after, before)
                    };
                    match (old, new) {
                        (None, Some(r)) => self.roads.insert(*i, r.clone()),
                        (Some(_), None) => {
                            self.roads.remove(*i);
                        }
                        (Some(_), Some(r)) => self.roads[*i] = r.clone(),
                        (None, None) => {}
                    }
                };
                if forward {
                    edits.iter().for_each(&mut step);
                } else {
                    edits.iter().rev().for_each(&mut step);
                }
            }
        }
    }
    /// Lay a road leg from `a` to `b` with its gravel `plan`. A leg that starts
    /// where a road of the same width ends continues that road.
    pub fn place_road(
        &mut self,
        width: i32,
        a: crate::building::Spot,
        b: crate::building::Spot,
        plan: crate::building::Plan,
    ) -> Command {
        use crate::roads::{Road, RoadClass};
        let (pa, pb) = ([a.0 as f32, a.1 as f32], [b.0 as f32, b.1 as f32]);
        let edit = match self
            .roads
            .iter()
            .rposition(|r| !r.smooth && r.width == width as f32 && r.points.last() == Some(&pa))
        {
            Some(i) if self.roads[i].points.len() < Road::MAX_POINTS => {
                let before = self.roads[i].clone();
                let mut after = before.clone();
                after.points.push(pb);
                (i, Some(before), Some(after))
            }
            _ => (
                self.roads.len(),
                None,
                Some(Road {
                    class: RoadClass::for_width(width),
                    width: width as f32,
                    points: vec![pa, pb],
                    smooth: false,
                }),
            ),
        };
        let changes = self.build.apply(plan);
        match &edit {
            (i, None, Some(r)) => self.roads.insert(*i, r.clone()),
            (i, Some(_), Some(r)) => self.roads[*i] = r.clone(),
            _ => {}
        }
        Command::Roads(changes, vec![edit])
    }
}
