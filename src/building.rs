use crate::world::{Village, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const SUB: i32 = 16;
pub const BUILD_ZOOM: f32 = 96.;
pub const MAX_ZOOM: f32 = 320.;
pub const FOLLOW: u16 = u16::MAX;
pub type Spot = (i32, i32);
pub type Plan = BTreeMap<Spot, Option<Column>>;
pub type Changes = Vec<(Spot, Option<Column>, Option<Column>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dye {
    Madder,
    Indigo,
}
impl Dye {
    pub fn material(self) -> Material {
        match self {
            Self::Madder => Material::MadderLinen,
            Self::Indigo => Material::IndigoLinen,
        }
    }
    pub const ALL: [(Self, &'static str); 2] =
        [(Self::Madder, "Krappröd"), (Self::Indigo, "Indigo")];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Material {
    Earth,
    Gravel,
    Stone,
    Mortar,
    Timber,
    Plaster,
    Glass,
    Door,
    Tile,
    Slate,
    Leaf,
    Birch,
    Pine,
    Crop,
    Palm,
    Broadleaf,
    Sand,
    Granite,
    Basalt,
    Sandstone,
    IronOre,
    CopperOre,
    Coal,
    Lava,
    Flame,
    Linen,
    MadderLinen,
    IndigoLinen,
    Apples,
    Limestone,
    DockPlank,
    Verdigris,
    MossRock,
    BirchBark,
    Juniper,
    Thatch,
    BarrelStave,
    SeaIce,
    AmberGlass,
    Wicker,
    ShoreRockDark,
    ShoreRock,
    ShoreRockLight,
}
impl Material {
    pub fn coastal(self) -> bool {
        matches!(
            self,
            Self::Limestone
                | Self::DockPlank
                | Self::Verdigris
                | Self::MossRock
                | Self::BirchBark
                | Self::Juniper
                | Self::Thatch
                | Self::BarrelStave
                | Self::SeaIce
                | Self::AmberGlass
        )
    }
    pub fn is_linen(self) -> bool {
        matches!(self, Self::Linen | Self::MadderLinen | Self::IndigoLinen)
    }
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Earth => [149, 127, 87],
            Self::Gravel => [166, 146, 104],
            Self::Stone => [143, 146, 139],
            Self::Mortar => [100, 102, 94],
            Self::Timber => [96, 67, 46],
            Self::Plaster => [222, 201, 158],
            Self::Glass => [69, 113, 128],
            Self::AmberGlass => [243, 192, 104],
            Self::Door => [89, 55, 36],
            Self::Tile => [160, 77, 52],
            Self::Slate => [82, 98, 112],
            Self::Leaf => [82, 131, 65],
            Self::Birch => [109, 144, 71],
            Self::Pine => [51, 100, 75],
            Self::Crop => [202, 170, 83],
            Self::Palm => [71, 151, 75],
            Self::Broadleaf => [35, 117, 62],
            Self::Sand => [226, 190, 126],
            Self::Granite => [157, 140, 143],
            Self::Basalt => [72, 68, 77],
            Self::Sandstone => [187, 135, 91],
            Self::IronOre => [138, 87, 70],
            Self::CopperOre => [163, 111, 83],
            Self::Coal => [50, 52, 57],
            Self::Lava => [235, 79, 21],
            Self::Flame => [254, 163, 42],
            Self::Linen => [234, 215, 167],
            Self::MadderLinen => [172, 55, 47],
            Self::IndigoLinen => [55, 92, 133],
            Self::Apples => [182, 66, 44],
            Self::Limestone => [176, 166, 141],
            Self::DockPlank => [143, 122, 98],
            Self::Verdigris => [77, 139, 129],
            Self::MossRock => [112, 125, 87],
            Self::BirchBark => [207, 204, 180],
            Self::Juniper => [85, 121, 102],
            Self::Thatch => [187, 151, 88],
            Self::BarrelStave => [135, 94, 63],
            Self::SeaIce => [160, 210, 225],
            Self::Wicker => [157, 114, 68],
            Self::ShoreRockDark => [109, 106, 103],
            Self::ShoreRock => [143, 139, 132],
            Self::ShoreRockLight => [178, 173, 164],
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HouseKind {
    #[default]
    Cottage,
    Longhouse,
    Hut,
    LShape,
    Tower,
    Smithy,
}
impl HouseKind {
    pub const ALL: [Self; 6] = [
        Self::Cottage,
        Self::Longhouse,
        Self::Hut,
        Self::LShape,
        Self::Tower,
        Self::Smithy,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Cottage => "Stuga",
            Self::Longhouse => "Långhus",
            Self::Hut => "Hydda",
            Self::LShape => "Vinkelhus",
            Self::Tower => "Tornhus",
            Self::Smithy => "Smedja",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VillageSize {
    #[default]
    Small,
    Medium,
    Large,
    Fortress,
    Citadel,
}
impl VillageSize {
    pub const ALL: [Self; 5] = [
        Self::Small,
        Self::Medium,
        Self::Large,
        Self::Fortress,
        Self::Citadel,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Liten (5)",
            Self::Medium => "Mellan (10)",
            Self::Large => "Stor (18)",
            Self::Fortress => "Ringborg",
            Self::Citadel => "Citadell",
        }
    }
    pub fn is_castle(self) -> bool {
        matches!(self, Self::Fortress | Self::Citadel)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VillageStyle {
    Auto,
    Medieval,
    Nordic,
    Coastal,
    Desert,
    Jungle,
    #[default]
    Classic,
}
impl VillageStyle {
    pub const ALL: [Self; 7] = [
        Self::Classic,
        Self::Auto,
        Self::Medieval,
        Self::Nordic,
        Self::Coastal,
        Self::Desert,
        Self::Jungle,
    ];
    pub const CONCRETE: [Self; 6] = [
        Self::Classic,
        Self::Medieval,
        Self::Nordic,
        Self::Coastal,
        Self::Desert,
        Self::Jungle,
    ];
    pub(crate) fn roofs(self) -> [(Material, &'static str); 2] {
        use Material::*;
        match self {
            Self::Classic | Self::Medieval => [(Tile, "Tegel"), (Slate, "Skiffer")],
            Self::Nordic | Self::Coastal => [(Slate, "Skiffer"), (Tile, "Tegel")],
            Self::Desert => [(Sandstone, "Sandsten"), (Tile, "Tegel")],
            Self::Jungle => [(Palm, "Palmblad"), (Tile, "Tegel")],
            Self::Auto => [(Tile, "Stilens tak"), (Slate, "Alternativt tak")],
        }
    }
    pub(crate) fn has_roof_options(self, kind: HouseKind) -> bool {
        kind != HouseKind::Tower || !matches!(self, Self::Classic | Self::Medieval | Self::Desert)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Anpassad (Biom)",
            Self::Classic => "Klassisk",
            Self::Medieval => "Medeltida",
            Self::Nordic => "Nordisk",
            Self::Coastal => "Kustby",
            Self::Desert => "Öken",
            Self::Jungle => "Djungel",
        }
    }
    pub fn for_terrain(t: Option<crate::import::Terrain>, near_sea: bool) -> Self {
        use crate::import::Terrain;
        match t {
            Some(Terrain::Desert | Terrain::Sandstone) => Self::Desert,
            Some(Terrain::Jungle) => Self::Jungle,
            Some(Terrain::Taiga) => Self::Nordic,
            Some(Terrain::Beach) => Self::Coastal,
            _ if near_sea => Self::Coastal,
            _ => Self::Medieval,
        }
    }
    pub fn resolve(self, w: &World, cell_x: i32, cell_y: i32) -> Self {
        if self != Self::Auto {
            return self;
        }
        let kind = w
            .cell(cell_x, cell_y)
            .biome
            .or_else(|| w.base.imported.as_ref().and_then(|m| m.at(cell_x, cell_y)));
        let mut near_sea = false;
        for dy in -6..=6 {
            for dx in -6..=6 {
                let n = w.cell(cell_x + dx, cell_y + dy);
                if !n.land() {
                    near_sea = true;
                    break;
                }
            }
            if near_sea {
                break;
            }
        }
        Self::for_terrain(kind, near_sea)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Column {
    #[serde(default, skip_serializing_if = "unowned")]
    pub owner: u32,
    // Heights in sixteenths of the terrain elevation unit. FOLLOW anchors to local ground.
    pub floor: u16,
    pub bottom: u8,
    pub eave: u8,
    pub top: u8,
    pub side: Material,
    pub cap: Material,
}
fn unowned(id: &u32) -> bool {
    *id == 0
}
impl Column {
    pub fn valid(self) -> bool {
        (self.floor == FOLLOW || self.floor <= crate::world::MAX_HEIGHT as u16 * 16)
            && self.bottom <= self.eave
            && self.eave <= self.top
            && self.bottom < self.top
    }
    pub fn heights(self, ground: f32) -> [f32; 3] {
        let base = if self.floor == FOLLOW {
            ground
        } else {
            self.floor as f32 / 16.
        };
        [self.bottom, self.eave, self.top].map(|n| base + n as f32 / 16.)
    }
    fn solid(mat: Material, top: u8) -> Self {
        Self {
            owner: 0,
            floor: FOLLOW,
            bottom: 0,
            eave: top,
            top,
            side: mat,
            cap: mat,
        }
    }
}

/// The tallest child represents the parent. Ties follow the same quadrant order for
/// committed construction and provisional geometry at a coarser zoom.
pub(crate) fn representative(
    (x, y): Spot,
    column: impl FnMut(Spot) -> Option<Column>,
) -> Option<Column> {
    [
        (2 * x, 2 * y),
        (2 * x + 1, 2 * y),
        (2 * x, 2 * y + 1),
        (2 * x + 1, 2 * y + 1),
    ]
    .into_iter()
    .filter_map(column)
    .max_by_key(|c| c.top)
}

// Each level stores only occupied squares. A local change propagates once per parent.
#[derive(Default)]
pub struct Construction {
    levels: [HashMap<Spot, Column>; 7],
    pub generation: u64,
}
impl Construction {
    pub fn cells(&self) -> &HashMap<Spot, Column> {
        &self.levels[0]
    }
    pub fn get(&self, lod: usize, at: Spot) -> Option<Column> {
        self.levels.get(lod)?.get(&at).copied()
    }
    pub fn apply(&mut self, plan: Plan) -> Changes {
        let mut changes = Vec::new();
        for (at, new) in plan {
            let old = self.get(0, at);
            if old != new {
                changes.push((at, old, new));
            }
        }
        self.replay(&changes, true);
        changes
    }
    pub fn replay(&mut self, changes: &Changes, forward: bool) {
        if changes.is_empty() {
            return;
        }
        let mut parents = HashSet::new();
        for &(at, before, after) in changes {
            let value = if forward { after } else { before };
            if let Some(c) = value {
                self.levels[0].insert(at, c);
            } else {
                self.levels[0].remove(&at);
            }
            parents.insert((at.0 >> 1, at.1 >> 1));
        }
        for n in 1..self.levels.len() {
            let mut next = HashSet::new();
            for (x, y) in parents {
                let rep = representative((x, y), |p| self.get(n - 1, p));
                if self.get(n, (x, y)) != rep {
                    if let Some(c) = rep {
                        self.levels[n].insert((x, y), c);
                    } else {
                        self.levels[n].remove(&(x, y));
                    }
                    next.insert((x >> 1, y >> 1));
                }
            }
            parents = next;
        }
        self.generation = self.generation.wrapping_add(1);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Brush {
    Library,
    Road,
    Wall,
    Bridge,
    House,
    Village,
    MarketStall,
    Tree,
    Torch,
    Forest,
    Block,
    Erase,
}
impl Brush {
    pub const ALL: [Self; 12] = [
        Self::Road,
        Self::Wall,
        Self::Bridge,
        Self::House,
        Self::Village,
        Self::Tree,
        Self::Torch,
        Self::Forest,
        Self::Block,
        Self::Erase,
        Self::MarketStall,
        Self::Library,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Road => "Väg",
            Self::Wall => "Mur",
            Self::Bridge => "Bro",
            Self::House => "Hus",
            Self::Village => "By",
            Self::MarketStall => "Marknadsstånd",
            Self::Library => "Objektbibliotek",
            Self::Tree => "Träd",
            Self::Torch => "Fackla",
            Self::Forest => "Skog",
            Self::Block => "Byggblock",
            Self::Erase => "Sudd",
        }
    }
    pub fn line(self) -> bool {
        matches!(self, Self::Road | Self::Wall | Self::Bridge)
    }
    pub fn paint(self) -> bool {
        matches!(self, Self::Forest | Self::Block | Self::Erase | Self::Torch)
    }
}
#[derive(Clone)]
pub struct Settings {
    pub preset: crate::presets::Preset,
    pub brush: Brush,
    pub turn: i32,
    pub width: i32,
    pub radius: i32,
    pub height: u8,
    pub bottom: u8,
    pub longhouse: bool,
    pub spacing: i32,
    pub snap: i32,
    pub slate: bool,
    pub dye: Dye,
    pub pine: bool,
    pub style: VillageStyle,
    pub house_kind: HouseKind,
    pub village_size: VillageSize,
    pub enclosure: bool,
    pub plain_village: bool,
    pub material: Material,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            brush: Brush::House,
            preset: crate::presets::Preset::Beacon,
            turn: 0,
            width: 5,
            radius: 18,
            height: 32,
            bottom: 0,
            longhouse: false,
            spacing: 13,
            snap: 1,
            slate: false,
            dye: Dye::Madder,
            pine: false,
            style: VillageStyle::Classic,
            house_kind: HouseKind::Cottage,
            village_size: VillageSize::Small,
            enclosure: true,
            plain_village: false,
            material: Material::Stone,
        }
    }
}
pub fn noise(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x85ebca77) ^ (y as u32).wrapping_mul(0xc2b2ae3d);
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n ^ (n >> 15)
}
pub fn snapped(x: f32, y: f32, step: i32) -> Spot {
    let snap = |v: f32| ((v * SUB as f32 - 0.5) / step as f32).round() as i32 * step;
    (snap(x), snap(y))
}
pub fn center(p: Spot) -> (f32, f32) {
    ((p.0 as f32 + 0.5) / 16., (p.1 as f32 + 0.5) / 16.)
}
pub(crate) fn offset(p: Spot, x: i32, y: i32, turn: i32) -> Spot {
    let (a, b) = match turn.rem_euclid(4) {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    };
    (p.0 + a, p.1 + b)
}
pub(crate) fn dry(w: &World, p: Spot) -> bool {
    if w.base.polar || w.painted_water > 0 {
        let (x, y) = center(p);
        if let Some(bank) = w.bank(x, y) {
            return bank.distance > 0.;
        }
    }
    let c = w.cell(p.0.div_euclid(SUB), p.1.div_euclid(SUB));
    c.land() && !c.lake
}
pub(crate) fn datum(w: &World, p: Spot) -> u16 {
    let (x, y) = center(p);
    (w.surface(x, y).0 * 16.).round() as u16
}

pub(crate) fn plain_house(plan: &mut Plan, w: &World, p: Spot, turn: i32, slate: bool, long: bool) {
    let cap = if slate {
        Material::Slate
    } else {
        Material::Tile
    };
    let end = if long { 10 } else { 7 };
    let floor = [(-end, -5), (end, -5), (end, 5), (-end, 5), (0, 0)]
        .map(|(x, y)| datum(w, offset(p, x, y, turn)))
        .into_iter()
        .max()
        .unwrap();
    for y in -6i32..=6 {
        for x in -end - 1..=end + 1 {
            let overhang = x.abs() == end + 1 || y.abs() == 6;
            let frame = x.abs() == end || y.abs() == 5;
            let side = if frame && (x.abs() == end && y.abs() >= 4 || x % 7 == -1) {
                Material::Timber
            } else if y == 5 && (0..=1).contains(&x) {
                Material::Door
            } else if (y.abs() == 5 && matches!(x, -5 | -4 | 4 | 5))
                || (x.abs() == end && y.abs() <= 1)
            {
                Material::Glass
            } else {
                Material::Plaster
            };
            let mut c = Column {
                owner: 0,
                floor,
                bottom: if overhang { 41 } else { 0 },
                eave: 44,
                top: (48 + (6 - y.abs()) * 5) as u8,
                side,
                cap,
            };
            if c.bottom == 0 && !overhang && !frame && (4..=5).contains(&x) && (-2..=0).contains(&y)
            {
                c.eave = c.top;
                c.top = 91;
                c.cap = Material::Stone;
            }
            plan.insert(offset(p, x, y, turn), Some(c));
        }
    }
}

pub(crate) fn house(plan: &mut Plan, w: &World, p: Spot, turn: i32, slate: bool, long: bool) {
    house_styled(plan, w, p, turn, slate, long, VillageStyle::Classic);
}

pub(crate) fn house_styled(
    plan: &mut Plan,
    w: &World,
    p: Spot,
    turn: i32,
    slate: bool,
    long: bool,
    style: VillageStyle,
) {
    let kind = if long {
        HouseKind::Longhouse
    } else {
        HouseKind::Cottage
    };
    house_with_kind(plan, w, p, turn, slate, kind, style);
}

pub(crate) fn house_with_kind(
    plan: &mut Plan,
    w: &World,
    p: Spot,
    turn: i32,
    slate: bool,
    kind: HouseKind,
    style: VillageStyle,
) {
    let style = if style == VillageStyle::Auto {
        VillageStyle::Medieval
    } else {
        style
    };
    let palette = crate::style::BiomeStyle::of(style).palette;
    let (wall, frame_mat, default_cap, alt_cap, chimney_mat) = (
        palette.wall,
        palette.frame,
        palette.roof,
        palette.alt_roof,
        palette.chimney,
    );
    let cap = if slate { alt_cap } else { default_cap };
    let long = kind == HouseKind::Longhouse;
    let end = if long { 10 } else { 7 };
    let floor = [(-end, -5), (end, -5), (end, 5), (-end, 5), (0, 0)]
        .map(|(x, y)| datum(w, offset(p, x, y, turn)))
        .into_iter()
        .max()
        .unwrap();

    if kind == HouseKind::Hut {
        for y in -6i32..=6 {
            for x in -6i32..=6 {
                let d2 = x * x + y * y;
                if d2 > 34 {
                    continue;
                }
                let dist = (d2 as f32).sqrt();
                let is_door = y >= 4 && (0..=1).contains(&x);
                let is_outer = d2 > 22;
                let is_wall = d2 > 13 && !is_outer;
                let (mut bottom, mut eave, mut top, mut side, mut col_cap) = if is_outer {
                    (28, 30, 35, frame_mat, cap)
                } else if is_wall {
                    (0, 28, 40, if is_door { Material::Door } else { wall }, cap)
                } else {
                    let peak = if style == VillageStyle::Desert {
                        (56. - dist * 2.5) as u8
                    } else {
                        (66. - dist * 5.2) as u8
                    };
                    (0, 30, peak.max(38), wall, cap)
                };
                if style == VillageStyle::Jungle {
                    if is_door {
                        bottom = 0;
                        eave = 14;
                        top = 14;
                        side = Material::Timber;
                        col_cap = Material::Timber;
                    } else if is_outer {
                        bottom = if x.abs() == 5 || y.abs() == 5 { 0 } else { 14 };
                        eave = 30;
                        top = 35;
                    }
                }
                if x == 0 && y == 0 && style == VillageStyle::Nordic {
                    top = 70;
                    col_cap = chimney_mat;
                }
                plan.insert(
                    offset(p, x, y, turn),
                    Some(Column {
                        owner: 0,
                        floor,
                        bottom,
                        eave,
                        top,
                        side,
                        cap: col_cap,
                    }),
                );
            }
        }
        return;
    }

    if kind == HouseKind::Tower {
        for y in -5i32..=5 {
            for x in -5i32..=5 {
                let edge = x.abs() == 5 || y.abs() == 5;
                let corner = x.abs() == 5 && y.abs() == 5;
                let door = y == 5 && (0..=1).contains(&x);
                let window = edge && !corner && !door && (x.abs() <= 1 || y.abs() <= 1);
                let side = if door {
                    Material::Door
                } else if corner {
                    frame_mat
                } else if window {
                    Material::Glass
                } else {
                    wall
                };
                let (eave, top, col_cap) = match style {
                    VillageStyle::Classic | VillageStyle::Medieval | VillageStyle::Desert => {
                        let merlon = edge && ((x + y).rem_euclid(2) == 0);
                        (76, if merlon { 92 } else { 84 }, frame_mat)
                    }
                    _ => {
                        let ring = x.abs().max(y.abs());
                        (74, (100 - ring * 5) as u8, cap)
                    }
                };
                plan.insert(
                    offset(p, x, y, turn),
                    Some(Column {
                        owner: 0,
                        floor,
                        bottom: 0,
                        eave,
                        top,
                        side,
                        cap: col_cap,
                    }),
                );
            }
        }
        return;
    }

    let mirror = !matches!(style, VillageStyle::Classic | VillageStyle::Medieval)
        && noise(p.0, p.1).is_multiple_of(2);
    for y in -6i32..=6 {
        for x in -end - 1..=end + 1 {
            if kind == HouseKind::LShape && x < -1 && y > 1 {
                // Courtyard garden in the missing L-wing quadrant.
                let fence = x == -end || y == 5;
                if fence && x >= -end && y <= 5 {
                    plan.insert(
                        offset(p, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom: 0,
                            eave: 12,
                            top: 12,
                            side: frame_mat,
                            cap: frame_mat,
                        }),
                    );
                } else if x == -4 && y == 3 {
                    plan.insert(
                        offset(p, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom: 0,
                            eave: 16,
                            top: 18,
                            side: Material::Timber,
                            cap: if style == VillageStyle::Desert {
                                Material::Palm
                            } else {
                                Material::Leaf
                            },
                        }),
                    );
                }
                continue;
            }

            if kind == HouseKind::Smithy && x < 0 {
                // Open-sided smithy work porch with glowing forge.
                if x == -end - 1 || y.abs() == 6 {
                    plan.insert(
                        offset(p, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom: 34,
                            eave: 38,
                            top: 44,
                            side: Material::Timber,
                            cap,
                        }),
                    );
                } else if x == -end && y.abs() == 5 {
                    plan.insert(
                        offset(p, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom: 0,
                            eave: 36,
                            top: 44,
                            side: Material::Timber,
                            cap,
                        }),
                    );
                } else if (-5..=-3).contains(&x) && (-2..=0).contains(&y) {
                    let fire = x == -4 && y == -1;
                    plan.insert(
                        offset(p, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom: 0,
                            eave: 18,
                            top: if fire { 24 } else { 84 },
                            side: Material::Stone,
                            cap: if fire {
                                Material::Flame
                            } else {
                                Material::Stone
                            },
                        }),
                    );
                } else {
                    plan.insert(
                        offset(p, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom: 34,
                            eave: 38,
                            top: (44 + (6 - y.abs()) * 4) as u8,
                            side: Material::Timber,
                            cap,
                        }),
                    );
                }
                continue;
            }

            let overhang = x.abs() == end + 1 || y.abs() == 6;
            let frame = x.abs() == end || y.abs() == 5;
            let side = if frame && (x.abs() == end && y.abs() >= 4 || x % 7 == -1) {
                frame_mat
            } else if y == 5 && (0..=1).contains(&x) {
                Material::Door
            } else if (y.abs() == 5 && matches!(x, -5 | -4 | 4 | 5))
                || (x.abs() == end && y.abs() <= 1)
            {
                Material::Glass
            } else {
                wall
            };
            let mut bottom = if overhang { 41 } else { 0 };
            let mut eave = 44;
            let tower_side = if mirror {
                x <= -1 && x >= -end
            } else {
                x >= 1 && x <= end
            };
            let mut top = match style {
                VillageStyle::Desert => {
                    if overhang {
                        42
                    } else if tower_side && y.abs() <= 4 {
                        if x.abs() == 1 || x.abs() == end || y.abs() == 4 {
                            75
                        } else {
                            70
                        }
                    } else if frame {
                        48
                    } else {
                        42
                    }
                }
                VillageStyle::Nordic => (44 + (6 - y.abs()) * 7) as u8,
                VillageStyle::Coastal => {
                    if y == 6 {
                        12
                    } else if (-2..=2).contains(&x) && (2..=5).contains(&y) {
                        74
                    } else {
                        (48 + (6 - y.abs()) * 5) as u8
                    }
                }
                VillageStyle::Jungle => {
                    if y == 6 {
                        22
                    } else if y == 0 && (-2..=2).contains(&x) {
                        80
                    } else {
                        (42 + (6 - y.abs()) * 5) as u8
                    }
                }
                VillageStyle::Classic | VillageStyle::Medieval | VillageStyle::Auto => {
                    (48 + (6 - y.abs()) * 5) as u8
                }
            };
            let mut col_side = side;
            let mut col_cap = cap;

            match style {
                VillageStyle::Classic => {}
                VillageStyle::Medieval | VillageStyle::Auto => {
                    if y == 6 && (-1..=2).contains(&x) {
                        bottom = if x == -1 || x == 2 { 0 } else { 28 };
                        eave = 30;
                        top = 35;
                        col_side = frame_mat;
                    }
                }
                VillageStyle::Nordic => {
                    if x.abs() == end + 1 && y == 0 {
                        bottom = 0;
                        eave = 82;
                        top = 90;
                        col_side = Material::Timber;
                        col_cap = Material::Slate;
                    } else if y == 6 && (-4..=-2).contains(&x) {
                        bottom = 0;
                        eave = 20;
                        top = 25;
                        col_side = Material::Timber;
                    }
                }
                VillageStyle::Coastal => {
                    if y == 6 && x.abs() <= end {
                        bottom = 0;
                        eave = if x.abs() == end { 22 } else { 12 };
                        top = eave;
                        col_side = Material::Timber;
                        col_cap = Material::Timber;
                    } else if (-2..=2).contains(&x) && (2..=5).contains(&y) {
                        col_side = if y == 5 && x.abs() <= 1 {
                            Material::Glass
                        } else {
                            wall
                        };
                    }
                }
                VillageStyle::Desert => {
                    if y == 6 && (-1..=2).contains(&x) {
                        bottom = if x == -1 || x == 2 { 0 } else { 26 };
                        eave = 28;
                        top = 33;
                        col_side = Material::Timber;
                        col_cap = Material::Tile;
                    } else if tower_side && y.abs() <= 4 && !overhang {
                        if (x.abs() == 1 || x.abs() == end) && y.abs() <= 1 {
                            col_side = Material::Glass;
                        } else if x.abs() == 1 || x.abs() == end || y.abs() == 4 {
                            col_side = Material::Sandstone;
                        }
                    }
                }
                VillageStyle::Jungle => {
                    if y == 6 && x.abs() <= end {
                        if (0..=1).contains(&x) {
                            bottom = 0;
                            eave = 14;
                            top = 14;
                            col_side = Material::Timber;
                            col_cap = Material::Timber;
                        } else {
                            let post = x.abs() == end || x % 4 == 0;
                            bottom = if post { 0 } else { 16 };
                            eave = 22;
                            top = 22;
                            col_side = Material::Timber;
                            col_cap = Material::Timber;
                        }
                    } else if overhang && y.abs() == 6 && x.abs() == end + 1 {
                        bottom = 0;
                        eave = 42;
                        top = 45;
                        col_side = Material::Timber;
                    }
                }
            }

            let mut c = Column {
                owner: 0,
                floor,
                bottom,
                eave,
                top,
                side: col_side,
                cap: col_cap,
            };
            let cx = if mirror {
                (-5..=-4).contains(&x)
            } else {
                (4..=5).contains(&x)
            };
            if style != VillageStyle::Desert
                && c.bottom == 0
                && !overhang
                && !frame
                && cx
                && (-2..=0).contains(&y)
            {
                c.eave = c.top;
                c.top = 91;
                c.cap = chimney_mat;
            }
            plan.insert(offset(p, x, y, turn), Some(c));
        }
    }
}
fn market_stall(plan: &mut Plan, p: Spot, turn: i32, floor: u16, dye: Dye) {
    let mut put = |x, y, bottom, eave, top, side, cap| {
        plan.insert(
            offset(p, x, y, turn),
            Some(Column {
                owner: 0,
                floor,
                bottom,
                eave,
                top,
                side,
                cap,
            }),
        );
    };
    // Keep the counter forward of the hanging cloth so that both fit the column grid.
    for x in -7i32..=7 {
        let stripe = (x + 7) / 3;
        let cloth = if stripe % 2 == 0 {
            dye.material()
        } else {
            Material::Linen
        };
        for y in -5i32..=2 {
            let top = (42 - (y + 2).abs() * 3) as u8;
            let post = x.abs() == 6 && matches!(y, -4 | 1);
            let hem = if y == 2 {
                6 - ((x + 7) % 3 - 1).unsigned_abs() as u8
            } else {
                3
            };
            let eave = top - hem;
            put(
                x,
                y,
                if post { 0 } else { eave },
                eave,
                top,
                Material::Timber,
                cloth,
            );
        }
    }
    for x in -7i32..=7 {
        for y in 3..=5 {
            let goods = match (x, y) {
                (-5..=-2, 4) => Some(Material::Apples),
                (0..=4, 4) => Some(Material::Crop),
                _ => None,
            };
            let leg = x.abs() == 6;
            let top = if goods.is_some() {
                18 + (x % 2 == 0) as u8 * 2
            } else {
                16
            };
            put(
                x,
                y,
                if leg { 0 } else { 11 },
                15,
                top,
                Material::Timber,
                goods.unwrap_or(Material::Timber),
            );
        }
    }
}

pub(crate) fn tree(plan: &mut Plan, p: Spot, pine: bool, w: &World) {
    let h = noise(p.0, p.1);
    let radius = if pine { 5 } else { 7 } + (h % 3) as i32;
    let mat = if pine {
        Material::Pine
    } else if h.is_multiple_of(4) {
        Material::Birch
    } else {
        Material::Leaf
    };
    let floor = datum(w, p);
    let theta = (h % 628) as f32 * 0.01;
    let (sn, cs) = theta.sin_cos();
    let vigor = 0.84 + ((h >> 12) % 32) as f32 / 100.;
    for y in -radius..=radius {
        for x in -radius..=radius {
            let (u, v) = (x as f32 / radius as f32, y as f32 / radius as f32);
            let (u, v) = (u * cs - v * sn, u * sn + v * cs);
            let mut top = 0.0_f32;
            let mut under = f32::MAX;
            if pine {
                // Each whorl has a broad, irregular skirt and a narrower upright terminal shoot.
                let angle = v.atan2(u);
                let d = u.hypot(v)
                    * (1. + 0.095 * (5. * angle + theta).sin() + 0.065 * (3. * angle - 0.4).cos());
                for (width, base, tip) in [
                    (1., 28., 69.),
                    (0.76, 46., 87.),
                    (0.52, 66., 101.),
                    (0.28, 86., 116.),
                ] {
                    let r = d / width;
                    if r <= 1. {
                        top = top.max(base + (tip - base) * (1. - r).powf(0.78));
                        under = under.min(base - 4. + r * 4.);
                    }
                }
            } else {
                // Overlapping ellipsoids give each crown a rounded underside and irregular silhouette.
                for (ox, oy, rx, ry, mid, rz) in [
                    (0., -0.04, 0.66, 0.66, 64., 26.),
                    (-0.40, 0.08, 0.54, 0.54, 48., 18.),
                    (0.30, 0.32, 0.55, 0.61, 53., 21.),
                    (0.24, -0.38, 0.55, 0.48, 55., 23.),
                    (-0.17, -0.34, 0.59, 0.49, 59., 21.),
                    (-0.23, 0.45, 0.49, 0.45, 51., 19.),
                ] {
                    let d = ((u - ox) / rx).powi(2) + ((v - oy) / ry).powi(2);
                    if d < 1. {
                        let span = (1. - d).sqrt() * rz;
                        top = top.max(mid + span);
                        under = under.min(mid - span);
                    }
                }
            }
            if top == 0. {
                continue;
            }
            let grain = (noise(p.0 + x, p.1 + y) % 5) as f32;
            let trunk = x.abs() <= 1 && y.abs() <= 1;
            let fork = !pine && ((x == 0 && y.abs() <= 3) || (y == 1 && x.abs() <= 3));
            let bottom = if trunk {
                0
            } else if fork {
                (16. + u.hypot(v) * 34.) as u8
            } else {
                (under * vigor) as u8
            };
            let eave = if trunk || fork {
                (under * vigor) as u8
            } else {
                bottom
            };
            plan.insert(
                (p.0 + x, p.1 + y),
                Some(Column {
                    owner: 0,
                    floor,
                    bottom,
                    eave: eave.max(bottom),
                    top: ((top * vigor + grain) as u8).max(eave.max(bottom) + 1),
                    side: Material::Timber,
                    cap: mat,
                }),
            );
        }
    }
}

fn disk(p: Spot, r: f32, mut f: impl FnMut(Spot)) {
    let n = r.ceil() as i32;
    for y in -n..=n {
        for x in -n..=n {
            if (x * x + y * y) as f32 <= r * r {
                f((p.0 + x, p.1 + y));
            }
        }
    }
}
pub fn along(a: Spot, b: Spot, mut f: impl FnMut(Spot)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let count = dx.abs().max(dy.abs()).max(1);
    for i in 0..=count {
        let t = i as f32 / count as f32;
        f((
            a.0 + (dx as f32 * t).round() as i32,
            a.1 + (dy as f32 * t).round() as i32,
        ));
    }
}
pub(crate) fn road_column(p: Spot) -> Column {
    path_column(noise(p.0, p.1))
}

pub(crate) fn line_cells(a: Spot, b: Spot, width: i32, mut visit: impl FnMut(Spot)) {
    along(a, b, |p| disk(p, width as f32 * 0.5, &mut visit));
}

pub(crate) fn line(plan: &mut Plan, a: Spot, b: Spot, width: i32, wall: bool, height: u8) {
    line_cells(a, b, width, |q| {
        let c = if wall {
            let battlement = (q.0 + q.1).rem_euclid(7) < 3;
            Column {
                top: height.saturating_add(if battlement { 8 } else { 0 }),
                ..Column::solid(Material::Stone, height)
            }
        } else {
            road_column(q)
        };
        plan.insert(q, Some(c));
    });
}
/// One square of a gravel road, speckled with bare earth.
pub(crate) fn path_column(h: u32) -> Column {
    Column::solid(
        if h % 9 < 2 {
            Material::Earth
        } else {
            Material::Gravel
        },
        2,
    )
}
pub(crate) fn bridge_line(w: &World, plan: &mut Plan, a: Spot, b: Spot, width: i32) {
    let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    let len = dx.hypot(dy);
    if len < 1.0 {
        return;
    }
    let (nx, ny) = (-dy / len, dx / len);
    let za = w
        .surface(a.0 as f32 / SUB as f32, a.1 as f32 / SUB as f32)
        .0;
    let zb = w
        .surface(b.0 as f32 / SUB as f32, b.1 as f32 / SUB as f32)
        .0;
    let base_z = za.min(zb);
    let floor = (base_z * 16.)
        .round()
        .clamp(0., (crate::world::MAX_HEIGHT as f32) * 16.) as u16;
    let arch_peak = (len * 0.10).clamp(6.0, 34.0);
    let half = (width.max(3) - 1) / 2;
    let steps = len.ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps.max(1) as f32;
        let cx = a.0 as f32 + dx * t;
        let cy = a.1 as f32 + dy * t;
        let slope = ((za + (zb - za) * t) - base_z) * 16.;
        let arch = 4.0 * t * (1.0 - t) * arch_peak;
        let deck_top = (4.0 + slope + arch).round().clamp(4., 230.) as u8;
        let pier = i == 0 || i == steps || i % 10 == 0;
        let post = i % 4 == 0;
        for d in -half..=half {
            let px = (cx + nx * d as f32).round() as i32;
            let py = (cy + ny * d as f32).round() as i32;
            let edge = d.abs() == half;
            let top = if edge {
                deck_top.saturating_add(if post { 6 } else { 4 })
            } else {
                deck_top
            };
            let bottom = if pier && edge {
                0
            } else {
                deck_top.saturating_sub(3)
            };
            let col = Column {
                owner: 0,
                floor,
                bottom,
                eave: top.saturating_sub(1),
                top,
                side: if pier && edge {
                    Material::Stone
                } else {
                    Material::Timber
                },
                cap: if edge {
                    Material::Timber
                } else {
                    Material::DockPlank
                },
            };
            if col.valid() {
                plan.insert((px, py), Some(col));
            }
        }
    }
}

pub fn design(
    w: &World,
    s: &Settings,
    p: Spot,
    anchor: Option<Spot>,
) -> Result<Plan, &'static str> {
    let mut plan = Plan::new();
    match s.brush {
        Brush::Road | Brush::Wall => {
            let a = anchor.unwrap_or(p);
            if a.0.abs_diff(p.0).max(a.1.abs_diff(p.1)) > 2048 {
                return Err("Dela upp sträckan i kortare etapper.");
            }
            line(&mut plan, a, p, s.width, s.brush == Brush::Wall, s.height);
        }
        Brush::Bridge => {
            let a = anchor.unwrap_or(p);
            if a.0.abs_diff(p.0).max(a.1.abs_diff(p.1)) > 2048 {
                return Err("Dela upp bron i kortare etapper.");
            }
            bridge_line(w, &mut plan, a, p, s.width);
            let (width, height) = (w.base.level.w as i32 * SUB, w.base.level.h as i32 * SUB);
            if plan
                .keys()
                .any(|&(x, y)| !(0..width).contains(&x) || !(0..height).contains(&y))
            {
                return Err("Hela bron måste rymmas på kartan.");
            }
        }
        Brush::House | Brush::Village | Brush::MarketStall | Brush::Library => {
            let style = s.style.resolve(w, p.0.div_euclid(SUB), p.1.div_euclid(SUB));
            let recipe = crate::village::applies(s).then(|| crate::village::plan(w, s, p));
            if s.brush == Brush::Village && recipe.is_none() {
                plan = stamp_roads(s, p);
                if !s.classic_village() {
                    village_props(&mut plan, p, s.turn, style);
                    town_greenery(&mut plan, w, p, s.turn, style, s.village_size);
                    if s.enclosure || s.village_size.is_castle() {
                        village_enclosure(&mut plan, w, p, s.turn, style, s.village_size);
                    }
                }
            }
            let houses = if let Some(village) = recipe {
                plan = village.ground;
                village.houses
            } else {
                crate::houses::layout(s, p, w)
            };
            for h in houses {
                let center = h.center();
                if let Some(preset) = h.preset {
                    h.check_ground(w)?;
                    preset.stamp(&mut plan, center, h.turn, h.ground_floor(w));
                } else if let Some(dye) = h.canopy {
                    market_stall(&mut plan, center, h.turn, h.ground_floor(w), dye);
                } else if s.plain_village {
                    plain_house(&mut plan, w, center, h.turn, h.slate, h.long);
                } else {
                    house_with_kind(&mut plan, w, center, h.turn, h.slate, h.kind, style);
                }
            }
            if plan
                .keys()
                .any(|&q| w.build.get(0, q).is_some_and(|c| !c.is_path()))
            {
                return Err("Här står redan ett träd, en mur eller en byggnad.");
            }
        }
        Brush::Tree => tree(&mut plan, p, s.pine, w),
        Brush::Torch => {
            plan.insert(
                p,
                Some(Column {
                    owner: 0,
                    floor: FOLLOW,
                    bottom: 0,
                    eave: 18,
                    top: 20,
                    side: Material::Timber,
                    cap: Material::Flame,
                }),
            );
        }
        Brush::Forest => {
            let r = s.radius;
            let spacing = s.spacing;
            for gy in (p.1 - r - spacing).div_euclid(spacing)..=(p.1 + r).div_euclid(spacing) {
                for gx in (p.0 - r - spacing).div_euclid(spacing)..=(p.0 + r).div_euclid(spacing) {
                    let h = noise(gx, gy);
                    let j = (spacing - 3).max(1) as u32;
                    let q = (
                        gx * spacing + (h % j) as i32,
                        gy * spacing + ((h >> 9) % j) as i32,
                    );
                    if (q.0 - p.0).pow(2) + (q.1 - p.1).pow(2) <= r * r && dry(w, q) {
                        let mut crown = Plan::new();
                        tree(&mut crown, q, s.pine, w);
                        if crown.keys().all(|&cell| {
                            dry(w, cell)
                                && w.build.get(0, cell).is_none_or(|v| {
                                    v.owner == 0
                                        && matches!(
                                            v.cap,
                                            Material::Leaf | Material::Birch | Material::Pine
                                        )
                                })
                        }) {
                            plan.extend(crown);
                        }
                    }
                }
            }
        }
        Brush::Block | Brush::Erase => disk(p, (s.width as f32 / 2.).max(0.5), |q| {
            plan.insert(
                q,
                if s.brush == Brush::Erase {
                    w.uncovered(q)
                } else {
                    Some(Column {
                        owner: w.build.get(0, q).map_or(0, |c| c.owner),
                        bottom: s.bottom,
                        ..Column::solid(s.material, s.bottom.saturating_add(s.height))
                    })
                },
            );
        }),
    }
    if s.brush == Brush::Road {
        plan.retain(|&q, _| w.build.get(0, q).is_none_or(|c| c.owner == 0));
        // Remove entire unowned trees touched by the road instead of slicing them in half.
        let is_tree = |c: Column| {
            c.owner == 0 && matches!(c.cap, Material::Leaf | Material::Birch | Material::Pine)
        };
        let mut queue: Vec<Spot> = plan
            .keys()
            .copied()
            .filter(|&q| w.build.get(0, q).is_some_and(is_tree))
            .collect();
        let mut cleared = HashSet::new();
        while let Some(cur) = queue.pop() {
            if !cleared.insert(cur) || cleared.len() > 2048 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cur.0 + dx, cur.1 + dy);
                if !cleared.contains(&n) && w.build.get(0, n).is_some_and(is_tree) {
                    plan.entry(n).or_insert(None);
                    queue.push(n);
                }
            }
        }
    }
    if matches!(
        s.brush,
        Brush::Tree | Brush::Wall | Brush::Torch | Brush::Bridge
    ) && plan
        .keys()
        .any(|&q| w.build.get(0, q).is_some_and(|c| c.owner != 0))
    {
        return Err("Placeringen går in i ett hus.");
    }
    if !matches!(
        s.brush,
        Brush::Erase | Brush::Forest | Brush::Library | Brush::Bridge
    ) && plan.keys().any(|&q| {
        !dry(w, q)
            && !(s.brush == Brush::Block
                && w.build
                    .get(0, q)
                    .and_then(|c| w.houses.get(&c.owner))
                    .is_some_and(|h| h.preset.is_some_and(|p| p.spans_water())))
    }) {
        return Err("Hela placeringen behöver ligga på torr mark.");
    }
    if s.brush == Brush::Village {
        let style = s.style.resolve(w, p.0.div_euclid(SUB), p.1.div_euclid(SUB));
        if style == VillageStyle::Coastal {
            coastal_pier(&mut plan, w, p, s.turn, s.village_size);
            if plan
                .keys()
                .any(|&q| w.build.get(0, q).is_some_and(|c| !c.is_path()))
            {
                return Err("Här står redan ett träd, en mur eller en byggnad.");
            }
        }
    }
    Ok(plan)
}
pub(crate) const VILLAGE_HOUSES: [Spot; 5] = [(-23, -12), (0, -12), (23, -12), (-13, 12), (13, 12)];
const SMALL_SLOTS: [(i32, i32, HouseKind); 5] = [
    (-23, -12, HouseKind::Cottage),
    (0, -12, HouseKind::Hut),
    (23, -12, HouseKind::LShape),
    (-13, 12, HouseKind::Longhouse),
    (13, 12, HouseKind::Smithy),
];
const MEDIUM_SLOTS: [(i32, i32, HouseKind); 10] = [
    (-38, -12, HouseKind::Hut),
    (-16, -12, HouseKind::Cottage),
    (16, -12, HouseKind::LShape),
    (38, -12, HouseKind::Hut),
    (-38, 12, HouseKind::Smithy),
    (-16, 12, HouseKind::Longhouse),
    (16, 12, HouseKind::Cottage),
    (38, 12, HouseKind::Hut),
    (-16, -32, HouseKind::Tower),
    (16, 32, HouseKind::Hut),
];
const LARGE_SLOTS: [(i32, i32, HouseKind); 18] = [
    (-62, -12, HouseKind::Hut),
    (-40, -12, HouseKind::LShape),
    (-14, -12, HouseKind::Longhouse),
    (14, -12, HouseKind::Tower),
    (40, -12, HouseKind::Cottage),
    (62, -12, HouseKind::Hut),
    (-62, 12, HouseKind::Hut),
    (-40, 12, HouseKind::Smithy),
    (-14, 12, HouseKind::Cottage),
    (14, 12, HouseKind::LShape),
    (40, 12, HouseKind::Longhouse),
    (62, 12, HouseKind::Hut),
    (-40, -32, HouseKind::Hut),
    (-14, -32, HouseKind::Cottage),
    (14, -32, HouseKind::Hut),
    (40, -32, HouseKind::Tower),
    (-14, 32, HouseKind::Hut),
    (14, 32, HouseKind::Smithy),
];
const FORTRESS_SLOTS: [(i32, i32, HouseKind); 14] = [
    (0, -14, HouseKind::Tower),
    (-24, -14, HouseKind::Longhouse),
    (24, -14, HouseKind::Longhouse),
    (-24, 14, HouseKind::Smithy),
    (0, 14, HouseKind::Cottage),
    (24, 14, HouseKind::LShape),
    (-42, -14, HouseKind::Hut),
    (42, -14, HouseKind::Hut),
    (-42, 14, HouseKind::Hut),
    (42, 14, HouseKind::Hut),
    (-14, -32, HouseKind::Cottage),
    (14, -32, HouseKind::Cottage),
    (-14, 32, HouseKind::Hut),
    (14, 32, HouseKind::Hut),
];
const CITADEL_SLOTS: [(i32, i32, HouseKind); 12] = [
    (0, -14, HouseKind::Tower),
    (-22, -14, HouseKind::Longhouse),
    (22, -14, HouseKind::Longhouse),
    (-22, 14, HouseKind::Smithy),
    (0, 14, HouseKind::Tower),
    (22, 14, HouseKind::LShape),
    (-40, -14, HouseKind::Cottage),
    (40, -14, HouseKind::Cottage),
    (-40, 14, HouseKind::Hut),
    (40, 14, HouseKind::Hut),
    (-14, -30, HouseKind::Cottage),
    (14, 30, HouseKind::Smithy),
];
pub(crate) fn village_slots(size: VillageSize) -> &'static [(i32, i32, HouseKind)] {
    match size {
        VillageSize::Small => &SMALL_SLOTS,
        VillageSize::Medium => &MEDIUM_SLOTS,
        VillageSize::Large => &LARGE_SLOTS,
        VillageSize::Fortress => &FORTRESS_SLOTS,
        VillageSize::Citadel => &CITADEL_SLOTS,
    }
}
impl Settings {
    pub(crate) fn classic_village(&self) -> bool {
        self.plain_village
            || (self.style == VillageStyle::Classic && self.village_size == VillageSize::Small)
    }
}

pub(crate) fn stamp_roads(s: &Settings, p: Spot) -> Plan {
    let mut plan = Plan::new();
    for (a, b, width) in stamp_streets(s, p) {
        line(&mut plan, a, b, width, false, 0);
    }
    plan
}
pub(crate) fn stamp_streets(s: &Settings, p: Spot) -> Vec<(Spot, Spot, i32)> {
    if !s.classic_village() {
        return village_streets(p, s.turn, s.village_size);
    }
    let at = |x, y| offset(p, x, y, s.turn);
    let mut legs = vec![(at(-34, 0), at(34, 0), 6)];
    for (x, y) in VILLAGE_HOUSES {
        legs.push((at(x, y - 6 * y.signum()), at(x, 0), 3));
    }
    legs
}
/// Straight street segments through a village and out to its doorways.
fn village_streets(p: Spot, turn: i32, size: VillageSize) -> Vec<(Spot, Spot, i32)> {
    let at = |x, y| offset(p, x, y, turn);
    let half_road = match size {
        VillageSize::Small => 42,
        VillageSize::Medium => 56,
        VillageSize::Large => 82,
        VillageSize::Fortress => 58,
        VillageSize::Citadel => 54,
    };
    let mut legs = vec![(at(-half_road, 0), at(half_road, 0), 6)];
    match size {
        VillageSize::Small => {}
        VillageSize::Medium => legs.push((at(0, -44), at(0, 44), 5)),
        VillageSize::Large => {
            for x in [-27, 27] {
                legs.push((at(x, -42), at(x, 42), 5));
            }
            legs.push((at(-48, -22), at(48, -22), 4));
            legs.push((at(-22, 22), at(22, 22), 4));
        }
        VillageSize::Fortress | VillageSize::Citadel => {
            let v_half = if size == VillageSize::Fortress {
                50
            } else {
                42
            };
            legs.push((at(0, -v_half), at(0, v_half), 5));
            for y in [-23, 23] {
                legs.push((at(-44, y), at(44, y), 4));
            }
        }
    }
    for &(x, y, _) in village_slots(size) {
        let target_y = if y.abs() > 20 { 22 * y.signum() } else { 0 };
        legs.push((at(x, y - 6 * y.signum()), at(x, target_y), 3));
    }
    legs
}
pub(crate) fn prop_col(
    bottom: u8,
    eave: u8,
    top: u8,
    side: Material,
    cap: Material,
) -> Option<Column> {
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
pub(crate) fn place_stall(plan: &mut Plan, p: Spot, turn: i32, cx: i32, cy: i32, awning: Material) {
    for dy in -1i32..=1 {
        for dx in -2i32..=2 {
            let post = dx.abs() == 2 && dy.abs() == 1;
            let c = if post {
                prop_col(0, 30, 34, Material::Timber, awning)
            } else if dy == 0 {
                prop_col(0, 14, 14, Material::Timber, Material::Timber)
            } else {
                prop_col(28, 31, 35, Material::Timber, awning)
            };
            plan.insert(offset(p, cx + dx, cy + dy, turn), c);
        }
    }
}
pub(crate) fn place_lantern(plan: &mut Plan, p: Spot, turn: i32, cx: i32, cy: i32, post: Material) {
    plan.insert(
        offset(p, cx, cy, turn),
        prop_col(0, 28, 35, post, Material::Flame),
    );
}
pub(crate) fn village_props(plan: &mut Plan, p: Spot, turn: i32, style: VillageStyle) {
    let style = if style == VillageStyle::Auto {
        VillageStyle::Medieval
    } else {
        style
    };
    match style {
        VillageStyle::Classic | VillageStyle::Medieval | VillageStyle::Auto => {
            // Cobblestone plaza at (0, 0) + roofed stone well at (0, 10) off the main street.
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    plan.insert(
                        offset(p, dx, dy, turn),
                        prop_col(0, 2, 2, Material::Stone, Material::Stone),
                    );
                }
            }
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let c = if dx == 0 && dy == 0 {
                        prop_col(0, 8, 8, Material::Stone, Material::Glass)
                    } else if dx.abs() == 1 && dy == 0 {
                        prop_col(0, 34, 46, Material::Stone, Material::Tile)
                    } else {
                        prop_col(0, 18, 18, Material::Stone, Material::Stone)
                    };
                    plan.insert(offset(p, dx, 10 + dy, turn), c);
                }
            }
            place_stall(plan, p, turn, -29, 9, Material::Tile);
            place_lantern(plan, p, turn, -28, 5, Material::Timber);
            place_lantern(plan, p, turn, 27, 5, Material::Timber);
        }
        VillageStyle::Nordic => {
            // Stone hearth firepit at (0, 10) + tall runestone at (0, 7).
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let c = if dx == 0 && dy == 0 {
                        prop_col(0, 10, 14, Material::Coal, Material::Flame)
                    } else {
                        prop_col(0, 10, 10, Material::Stone, Material::Stone)
                    };
                    plan.insert(offset(p, dx, 10 + dy, turn), c);
                }
            }
            plan.insert(
                offset(p, 0, 7, turn),
                prop_col(0, 38, 44, Material::Stone, Material::Granite),
            );
            place_stall(plan, p, turn, -29, 9, Material::Slate);
            place_lantern(plan, p, turn, -28, 5, Material::Timber);
            place_lantern(plan, p, turn, 27, 5, Material::Timber);
        }
        VillageStyle::Coastal => {
            // Harbor stone beacon tower at (0, 10) + drying racks & crates at (-29, 9).
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let c = if dx == 0 && dy == 0 {
                        prop_col(0, 56, 66, Material::Plaster, Material::Flame)
                    } else {
                        prop_col(0, 36, 40, Material::Stone, Material::Slate)
                    };
                    plan.insert(offset(p, dx, 10 + dy, turn), c);
                }
            }
            for dx in -2i32..=2 {
                let c = if dx.abs() == 2 {
                    prop_col(0, 28, 28, Material::Timber, Material::Timber)
                } else {
                    prop_col(0, 14, 14, Material::Timber, Material::Timber)
                };
                plan.insert(offset(p, -29 + dx, 9, turn), c);
            }
            place_lantern(plan, p, turn, -28, 5, Material::Stone);
            place_lantern(plan, p, turn, 27, 5, Material::Stone);
        }
        VillageStyle::Desert => {
            // Oasis sandstone fountain at (0, 10) + bazaar awnings.
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let rim = dx.abs() == 2 || dy.abs() == 2;
                    let c = if dx == 0 && dy == 0 {
                        prop_col(0, 26, 26, Material::Sandstone, Material::Sandstone)
                    } else if rim {
                        prop_col(0, 14, 14, Material::Sandstone, Material::Sandstone)
                    } else {
                        prop_col(0, 10, 10, Material::Sandstone, Material::Glass)
                    };
                    plan.insert(offset(p, dx, 10 + dy, turn), c);
                }
            }
            place_stall(plan, p, turn, -29, 9, Material::Tile);
            place_stall(plan, p, turn, 27, 9, Material::Plaster);
        }
        VillageStyle::Jungle => {
            // Stepped stone shrine at (0, 10) + torch totems.
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let c = if dx == 0 && dy == 0 {
                        prop_col(0, 42, 46, Material::Granite, Material::Palm)
                    } else if dx.abs() == 1 && dy.abs() == 1 {
                        prop_col(0, 26, 32, Material::Stone, Material::Flame)
                    } else {
                        prop_col(0, 24, 24, Material::Granite, Material::Stone)
                    };
                    plan.insert(offset(p, dx, 10 + dy, turn), c);
                }
            }
            place_lantern(plan, p, turn, -29, 9, Material::Timber);
            place_lantern(plan, p, turn, -28, 5, Material::Timber);
            place_lantern(plan, p, turn, 27, 5, Material::Timber);
        }
    }
}

fn town_greenery(
    plan: &mut Plan,
    w: &World,
    p: Spot,
    turn: i32,
    style: VillageStyle,
    size: VillageSize,
) {
    if size == VillageSize::Small {
        return;
    }
    let spots: &[(i32, i32)] = match size {
        VillageSize::Small => &[],
        VillageSize::Medium => &[(-27, -26), (27, -26), (-27, 26), (27, 26)],
        VillageSize::Large => &[
            (-54, -26),
            (54, -26),
            (-54, 26),
            (54, 26),
            (-27, -29),
            (27, 29),
        ],
        VillageSize::Fortress | VillageSize::Citadel => {
            &[(-34, -30), (34, -30), (-34, 30), (34, 30)]
        }
    };
    let cap = crate::style::BiomeStyle::of(style).tree;
    for &(cx, cy) in spots {
        let q = offset(p, cx, cy, turn);
        if !dry(w, q) {
            continue;
        }
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                if dx * dx + dy * dy <= 5 {
                    let cell = offset(p, cx + dx, cy + dy, turn);
                    if dry(w, cell) {
                        let trunk = dx == 0 && dy == 0;
                        let h = 28 - (dx.abs() + dy.abs()) as u8 * 4;
                        plan.insert(
                            cell,
                            prop_col(0, if trunk { h } else { 14 }, h + 8, Material::Timber, cap),
                        );
                    }
                }
            }
        }
    }
}

fn enclosure_radii(size: VillageSize) -> (i32, i32, u8) {
    match size {
        VillageSize::Small => (42, 28, 12),
        VillageSize::Medium => (56, 46, 22),
        VillageSize::Large => (82, 50, 28),
        VillageSize::Fortress => (58, 52, 38),
        VillageSize::Citadel => (54, 44, 40),
    }
}

pub(crate) fn village_enclosure(
    plan: &mut Plan,
    w: &World,
    p: Spot,
    turn: i32,
    style: VillageStyle,
    size: VillageSize,
) {
    let (rx, ry, base_h) = enclosure_radii(size);
    let style = if style == VillageStyle::Auto {
        VillageStyle::Medieval
    } else {
        style
    };
    let is_castle = size.is_castle();
    let (wall_mat, cap_mat) = match style {
        VillageStyle::Nordic => (Material::Timber, Material::Timber),
        VillageStyle::Coastal => (
            if is_castle {
                Material::Stone
            } else {
                Material::Timber
            },
            if is_castle {
                Material::Slate
            } else {
                Material::Timber
            },
        ),
        VillageStyle::Desert => (Material::Sandstone, Material::Sandstone),
        VillageStyle::Jungle => (
            Material::Timber,
            if is_castle {
                Material::Palm
            } else {
                Material::Timber
            },
        ),
        VillageStyle::Classic | VillageStyle::Medieval | VillageStyle::Auto => {
            (Material::Stone, Material::Stone)
        }
    };

    let banner_mat = match style {
        VillageStyle::Nordic | VillageStyle::Coastal => Material::Slate,
        VillageStyle::Jungle => Material::Palm,
        _ => Material::Tile,
    };

    if size == VillageSize::Citadel {
        // Citadel: square fortress with projecting corner bastions, water moat, and drawbridges.
        let moat_out = 7i32;
        for y in -(ry + moat_out)..=(ry + moat_out) {
            for x in -(rx + moat_out)..=(rx + moat_out) {
                let q = offset(p, x, y, turn);
                if !dry(w, q) {
                    continue;
                }
                let ax = x.abs();
                let ay = y.abs();
                let in_bastion =
                    ax >= rx - 4 && ay >= ry - 4 && (ax - (rx - 4)) + (ay - (ry - 4)) <= 12;
                let in_bastion_moat = ax >= rx - 5
                    && ay >= ry - 5
                    && (ax - (rx - 4)) + (ay - (ry - 4)) <= 18
                    && !in_bastion;
                let on_wall = ((ax == rx || ax == rx - 1) && ay <= ry)
                    || ((ay == ry || ay == ry - 1) && ax <= rx)
                    || in_bastion;
                let on_moat = ((ax > rx && ax <= rx + 6 && ay <= ry + 6)
                    || (ay > ry && ay <= ry + 6 && ax <= rx + 6)
                    || in_bastion_moat)
                    && !on_wall;
                let gate_x = ay <= 3 && ax >= rx - 1;
                let gate_y = ax <= 3 && ay >= ry - 1;

                if gate_x || gate_y {
                    if on_wall {
                        let pole =
                            (gate_x && ax == rx && ay == 2) || (gate_y && ay == ry && ax == 2);
                        if pole {
                            plan.insert(
                                q,
                                prop_col(36, 44, base_h + 30, Material::Timber, banner_mat),
                            );
                        } else {
                            plan.insert(q, prop_col(36, 44, base_h + 12, wall_mat, cap_mat));
                        }
                    } else if on_moat {
                        let rail = if gate_x { ay == 3 } else { ax == 3 };
                        let top = if rail { 13 } else { 7 };
                        plan.insert(
                            q,
                            prop_col(4, top - 1, top, Material::Timber, Material::Timber),
                        );
                    }
                    continue;
                }
                if on_moat {
                    plan.insert(q, prop_col(0, 2, 3, wall_mat, Material::Glass));
                    continue;
                }
                if on_wall {
                    let bastion_tip = in_bastion && (ax - (rx - 4)) + (ay - (ry - 4)) >= 11;
                    let gate_post = (ax == rx && ay == 4) || (ay == ry && ax == 4);
                    let merlon = ((x + y).rem_euclid(3) == 0) as u8 * 6;
                    let h = if bastion_tip {
                        base_h + 22
                    } else if gate_post {
                        base_h + 16
                    } else {
                        base_h + merlon
                    };
                    let top_mat = if bastion_tip || gate_post {
                        Material::Flame
                    } else {
                        cap_mat
                    };
                    plan.insert(q, prop_col(0, h - 4, h, wall_mat, top_mat));
                }
            }
        }
        return;
    }

    // Rounded oval perimeter for Small/Medium/Large villages and Ringborg (Fortress) with moat & drawbridges.
    let moat_pad = if is_castle { 8 } else { 0 };
    for y in -(ry + moat_pad)..=(ry + moat_pad) {
        for x in -(rx + moat_pad)..=(rx + moat_pad) {
            let d = ((x as f32 / rx as f32).powi(2) + (y as f32 / ry as f32).powi(2)).sqrt();
            let wall_inner = if is_castle { 0.96 } else { 0.975 };
            let on_wall = (wall_inner..=1.015).contains(&d);
            let on_moat = is_castle && (1.015..=1.14).contains(&d);
            if !on_wall && !on_moat {
                continue;
            }
            let q = offset(p, x, y, turn);
            if !dry(w, q) {
                continue;
            }
            let gate_x = y.abs() <= 3;
            let gate_y = x.abs() <= 3 && size != VillageSize::Small;
            let gate_open = gate_x || gate_y;

            if gate_open {
                if is_castle && on_wall {
                    let pole = (gate_x && y.abs() == 2 && x.abs() >= rx - 1)
                        || (gate_y && x.abs() == 2 && y.abs() >= ry - 1);
                    if pole {
                        plan.insert(
                            q,
                            prop_col(36, 44, base_h + 30, Material::Timber, banner_mat),
                        );
                    } else {
                        plan.insert(q, prop_col(36, 44, base_h + 12, wall_mat, cap_mat));
                    }
                } else if on_moat {
                    // Wooden drawbridge spanning across the castle moat!
                    let rail = (gate_x && y.abs() == 3) || (gate_y && x.abs() == 3);
                    let top = if rail { 13 } else { 7 };
                    plan.insert(
                        q,
                        prop_col(4, top - 1, top, Material::Timber, Material::Timber),
                    );
                }
                continue;
            }
            if on_moat {
                plan.insert(q, prop_col(0, 2, 3, wall_mat, Material::Glass));
                continue;
            }

            let gate_post = (y.abs() == 4 && x.abs() >= rx - 4)
                || (size != VillageSize::Small && x.abs() == 4 && y.abs() >= ry - 4);
            let corner_tower = is_castle && x.abs() > 16 && y.abs() > 16 && (x + y).abs() % 28 <= 2;
            let h = match style {
                VillageStyle::Nordic | VillageStyle::Jungle => {
                    let spike = ((x + y).rem_euclid(2) as u8) * 5;
                    if corner_tower {
                        base_h + 18
                    } else if gate_post {
                        base_h + 12
                    } else {
                        base_h + spike
                    }
                }
                VillageStyle::Coastal if !is_castle => {
                    if (x + y).rem_euclid(6) == 0 {
                        base_h + 4
                    } else {
                        base_h.saturating_sub(2)
                    }
                }
                _ => {
                    let merlon = ((x + y).rem_euclid(3) == 0) as u8 * 6;
                    if corner_tower {
                        base_h + 22
                    } else if gate_post {
                        base_h + 14
                    } else {
                        base_h + merlon
                    }
                }
            };
            let top_mat = if (corner_tower || gate_post) && is_castle {
                Material::Flame
            } else {
                cap_mat
            };
            plan.insert(q, prop_col(0, h.saturating_sub(4), h, wall_mat, top_mat));
        }
    }
}

/// Extends a wooden harbor pier out over nearby water for Coastal villages/towns.
pub(crate) fn coastal_pier(plan: &mut Plan, w: &World, p: Spot, turn: i32, size: VillageSize) {
    let (rx, ry, _) = enclosure_radii(size);
    let dirs = [(1, 0, rx), (-1, 0, rx), (0, 1, ry), (0, -1, ry)];
    for (dx, dy, start_r) in dirs {
        // Look up to 34 sub-cells past the village edge for open water.
        let mut water_start = None;
        for step in start_r..=start_r + 34 {
            let q = offset(p, dx * step, dy * step, turn);
            if !dry(w, q) {
                water_start = Some(step);
                break;
            }
        }
        let Some(ws) = water_start else { continue };
        let end = ws + 22;
        for step in (ws - 4).max(start_r - 2)..=end {
            for side in -2i32..=2 {
                let (lx, ly) = if dx != 0 {
                    (dx * step, side)
                } else {
                    (side, dy * step)
                };
                let q = offset(p, lx, ly, turn);
                let in_bounds = (0..w.base.level.w as i32 * SUB).contains(&q.0)
                    && (0..w.base.level.h as i32 * SUB).contains(&q.1);
                if !in_bounds {
                    continue;
                }
                let piling = side.abs() == 2 && (step - ws).rem_euclid(5) == 0;
                let end_post = step == end && side.abs() == 2;
                let crate_spot = step == end - 3 && side == -1;
                let col = if end_post {
                    prop_col(0, 18, 24, Material::Timber, Material::Flame)
                } else if crate_spot {
                    prop_col(10, 18, 18, Material::Timber, Material::Timber)
                } else if piling {
                    prop_col(0, 14, 16, Material::Timber, Material::Timber)
                } else {
                    prop_col(10, 12, 13, Material::Timber, Material::Timber)
                };
                plan.insert(q, col);
            }
        }
        break;
    }
}
impl Column {
    pub fn is_path(self) -> bool {
        self.owner == 0
            && self.floor == FOLLOW
            && self.bottom == 0
            && self.top == 2
            && matches!(self.cap, Material::Earth | Material::Gravel)
    }
}
pub fn village_name(w: &World, p: Spot, name: &str) -> Village {
    Village {
        city: false,
        x: p.0.div_euclid(SUB) as u32,
        y: p.1.div_euclid(SUB) as u32,
        name: if name.trim().is_empty() {
            format!("By {}", w.villages.len() + 1)
        } else {
            name.trim().into()
        },
    }
}
