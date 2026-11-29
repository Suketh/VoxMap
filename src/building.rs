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
}
impl Material {
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Earth => [149, 127, 87],
            Self::Gravel => [166, 146, 104],
            Self::Stone => [143, 146, 139],
            Self::Mortar => [100, 102, 94],
            Self::Timber => [96, 67, 46],
            Self::Plaster => [222, 201, 158],
            Self::Glass => [69, 113, 128],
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
}
impl VillageSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];
    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Liten (5)",
            Self::Medium => "Mellan (10)",
            Self::Large => "Stor (18)",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VillageStyle {
    Auto,
    #[default]
    Medieval,
    Nordic,
    Coastal,
    Desert,
    Jungle,
}
impl VillageStyle {
    pub const ALL: [Self; 6] = [
        Self::Auto,
        Self::Medieval,
        Self::Nordic,
        Self::Coastal,
        Self::Desert,
        Self::Jungle,
    ];
    pub const CONCRETE: [Self; 5] = [
        Self::Medieval,
        Self::Nordic,
        Self::Coastal,
        Self::Desert,
        Self::Jungle,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Anpassad (Biom)",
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
            .base
            .imported
            .as_ref()
            .and_then(|m| m.at(cell_x, cell_y));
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
                let four = [
                    (2 * x, 2 * y),
                    (2 * x + 1, 2 * y),
                    (2 * x, 2 * y + 1),
                    (2 * x + 1, 2 * y + 1),
                ];
                let rep = four
                    .iter()
                    .filter_map(|p| self.get(n - 1, *p))
                    .max_by_key(|c| c.top);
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
    Road,
    Wall,
    House,
    Village,
    Tree,
    Forest,
    Block,
    Erase,
}
impl Brush {
    pub const ALL: [Self; 8] = [
        Self::Road,
        Self::Wall,
        Self::House,
        Self::Village,
        Self::Tree,
        Self::Forest,
        Self::Block,
        Self::Erase,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Road => "Väg",
            Self::Wall => "Mur",
            Self::House => "Hus",
            Self::Village => "By",
            Self::Tree => "Träd",
            Self::Forest => "Skog",
            Self::Block => "Byggblock",
            Self::Erase => "Sudd",
        }
    }
    pub fn line(self) -> bool {
        matches!(self, Self::Road | Self::Wall)
    }
    pub fn paint(self) -> bool {
        matches!(self, Self::Forest | Self::Block | Self::Erase)
    }
}
#[derive(Clone)]
pub struct Settings {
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
    pub pine: bool,
    pub style: VillageStyle,
    pub house_kind: HouseKind,
    pub village_size: VillageSize,
    pub material: Material,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            brush: Brush::House,
            turn: 0,
            width: 5,
            radius: 18,
            height: 32,
            bottom: 0,
            longhouse: false,
            spacing: 13,
            snap: 1,
            slate: false,
            pine: false,
            style: VillageStyle::Medieval,
            house_kind: HouseKind::Cottage,
            village_size: VillageSize::Small,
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
    let c = w.cell(p.0.div_euclid(SUB), p.1.div_euclid(SUB));
    c.land() && !c.lake
}
fn datum(w: &World, p: Spot) -> u16 {
    let (x, y) = center(p);
    (w.surface(x, y).0 * 16.).round() as u16
}

pub(crate) fn house(plan: &mut Plan, w: &World, p: Spot, turn: i32, slate: bool, long: bool) {
    house_styled(plan, w, p, turn, slate, long, VillageStyle::Medieval);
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
    let (wall, frame_mat, default_cap, alt_cap, chimney_mat) = match style {
        VillageStyle::Nordic => (
            Material::Timber,
            Material::Stone,
            Material::Slate,
            Material::Tile,
            Material::Stone,
        ),
        VillageStyle::Coastal => (
            Material::Plaster,
            Material::Slate,
            Material::Slate,
            Material::Tile,
            Material::Stone,
        ),
        VillageStyle::Desert => (
            Material::Sandstone,
            Material::Sand,
            Material::Sandstone,
            Material::Tile,
            Material::Sandstone,
        ),
        VillageStyle::Jungle => (
            Material::Timber,
            Material::Timber,
            Material::Palm,
            Material::Tile,
            Material::Stone,
        ),
        VillageStyle::Medieval | VillageStyle::Auto => (
            Material::Plaster,
            Material::Timber,
            Material::Tile,
            Material::Slate,
            Material::Stone,
        ),
    };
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
                    (
                        0,
                        28,
                        40,
                        if is_door { Material::Door } else { wall },
                        cap,
                    )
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
                    VillageStyle::Medieval | VillageStyle::Desert => {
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

    let mirror = style != VillageStyle::Medieval && noise(p.0, p.1).is_multiple_of(2);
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
                            cap: if fire { Material::Flame } else { Material::Stone },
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
            let tower_side = if mirror { x <= -1 && x >= -end } else { x >= 1 && x <= end };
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
                VillageStyle::Medieval | VillageStyle::Auto => (48 + (6 - y.abs()) * 5) as u8,
            };
            let mut col_side = side;
            let mut col_cap = cap;

            match style {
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
            let cx = if mirror { (-5..=-4).contains(&x) } else { (4..=5).contains(&x) };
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
fn tree(plan: &mut Plan, p: Spot, pine: bool, w: &World) {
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
fn line(plan: &mut Plan, a: Spot, b: Spot, width: i32, wall: bool, height: u8) {
    along(a, b, |p| {
        disk(p, width as f32 * 0.5, |q| {
            let h = noise(q.0, q.1);
            let c = if wall {
                let battlement = (q.0 + q.1).rem_euclid(7) < 3;
                Column {
                    top: height.saturating_add(if battlement { 8 } else { 0 }),
                    ..Column::solid(Material::Stone, height)
                }
            } else {
                Column::solid(
                    if h % 9 < 2 {
                        Material::Earth
                    } else {
                        Material::Gravel
                    },
                    2,
                )
            };
            plan.insert(q, Some(c));
        })
    });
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
        Brush::House | Brush::Village => {
            let style = s.style.resolve(w, p.0.div_euclid(SUB), p.1.div_euclid(SUB));
            if s.brush == Brush::Village {
                plan = village_roads_sized(p, s.turn, s.village_size);
                village_props(&mut plan, p, s.turn, style);
            }
            for h in crate::houses::layout(s, p) {
                let center = h.center();
                house_with_kind(&mut plan, w, center, h.turn, h.slate, h.kind, style);
            }
            if plan
                .keys()
                .any(|&q| w.build.get(0, q).is_some_and(|c| !c.is_path()))
            {
                return Err("Här står redan ett träd, en mur eller en byggnad.");
            }
        }
        Brush::Tree => tree(&mut plan, p, s.pine, w),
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
                                    matches!(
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
    }
    if matches!(s.brush, Brush::Tree | Brush::Wall)
        && plan
            .keys()
            .any(|&q| w.build.get(0, q).is_some_and(|c| c.owner != 0))
    {
        return Err("Placeringen går in i ett hus.");
    }
    if !matches!(s.brush, Brush::Erase | Brush::Forest) && plan.keys().any(|&q| !dry(w, q)) {
        return Err("Hela placeringen behöver ligga på torr mark.");
    }
    Ok(plan)
}
#[allow(dead_code)]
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
pub(crate) fn village_slots(size: VillageSize) -> &'static [(i32, i32, HouseKind)] {
    match size {
        VillageSize::Small => &SMALL_SLOTS,
        VillageSize::Medium => &MEDIUM_SLOTS,
        VillageSize::Large => &LARGE_SLOTS,
    }
}
#[allow(dead_code)]
pub(crate) fn village_roads(p: Spot, turn: i32) -> Plan {
    village_roads_sized(p, turn, VillageSize::Small)
}
pub(crate) fn village_roads_sized(p: Spot, turn: i32, size: VillageSize) -> Plan {
    let mut plan = Plan::new();
    let half_road = match size {
        VillageSize::Small => 34,
        VillageSize::Medium => 48,
        VillageSize::Large => 72,
    };
    line(
        &mut plan,
        offset(p, -half_road, 0, turn),
        offset(p, half_road, 0, turn),
        6,
        false,
        0,
    );
    match size {
        VillageSize::Small => {}
        VillageSize::Medium => {
            line(
                &mut plan,
                offset(p, 0, -34, turn),
                offset(p, 0, 34, turn),
                5,
                false,
                0,
            );
        }
        VillageSize::Large => {
            for x in [-27, 27] {
                line(
                    &mut plan,
                    offset(p, x, -34, turn),
                    offset(p, x, 34, turn),
                    5,
                    false,
                    0,
                );
            }
            line(
                &mut plan,
                offset(p, -44, -22, turn),
                offset(p, 44, -22, turn),
                4,
                false,
                0,
            );
            line(
                &mut plan,
                offset(p, -18, 22, turn),
                offset(p, 18, 22, turn),
                4,
                false,
                0,
            );
        }
    }
    for &(x, y, _) in village_slots(size) {
        let target_y = if y.abs() > 20 { 22 * y.signum() } else { 0 };
        line(
            &mut plan,
            offset(p, x, y - 6 * y.signum(), turn),
            offset(p, x, target_y, turn),
            3,
            false,
            0,
        );
    }
    plan
}
fn prop_col(bottom: u8, eave: u8, top: u8, side: Material, cap: Material) -> Option<Column> {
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
fn place_stall(plan: &mut Plan, p: Spot, turn: i32, cx: i32, cy: i32, awning: Material) {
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
fn place_lantern(plan: &mut Plan, p: Spot, turn: i32, cx: i32, cy: i32, post: Material) {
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
        VillageStyle::Medieval | VillageStyle::Auto => {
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
        x: p.0.div_euclid(SUB) as u32,
        y: p.1.div_euclid(SUB) as u32,
        name: if name.trim().is_empty() {
            format!("By {}", w.villages.len() + 1)
        } else {
            name.trim().into()
        },
    }
}
