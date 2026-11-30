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
    Library,
    Road,
    Wall,
    House,
    Village,
    MarketStall,
    Tree,
    Forest,
    Block,
    Erase,
}
impl Brush {
    pub const ALL: [Self; 10] = [
        Self::Road,
        Self::Wall,
        Self::House,
        Self::Village,
        Self::Tree,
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
            Self::House => "Hus",
            Self::Village => "By",
            Self::MarketStall => "Marknadsstånd",
            Self::Library => "Objektbibliotek",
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
fn datum(w: &World, p: Spot) -> u16 {
    let (x, y) = center(p);
    (w.surface(x, y).0 * 16.).round() as u16
}

pub(crate) fn house(plan: &mut Plan, w: &World, p: Spot, turn: i32, slate: bool, long: bool) {
    let cap = if slate {
        Material::Slate
    } else {
        Material::Tile
    };
    // A level foundation and roof ridge span the whole footprint, even on a slope.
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
        Brush::House | Brush::Village | Brush::MarketStall | Brush::Library => {
            if s.brush == Brush::Village {
                plan = village_roads(p, s.turn);
            }
            for h in crate::houses::layout(s, p) {
                let center = h.center();
                if let Some(preset) = h.preset {
                    h.check_ground(w)?;
                    preset.stamp(&mut plan, center, h.turn, h.ground_floor(w));
                } else if let Some(dye) = h.canopy {
                    market_stall(&mut plan, center, h.turn, h.ground_floor(w), dye);
                } else {
                    house(&mut plan, w, center, h.turn, h.slate, h.long);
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
    }
    if matches!(s.brush, Brush::Tree | Brush::Wall)
        && plan
            .keys()
            .any(|&q| w.build.get(0, q).is_some_and(|c| c.owner != 0))
    {
        return Err("Placeringen går in i ett hus.");
    }
    if !matches!(s.brush, Brush::Erase | Brush::Forest | Brush::Library)
        && plan.keys().any(|&q| {
            !dry(w, q)
                && !(s.brush == Brush::Block
                    && w.build
                        .get(0, q)
                        .and_then(|c| w.houses.get(&c.owner))
                        .is_some_and(|h| h.preset.is_some_and(|p| p.spans_water())))
        })
    {
        return Err("Hela placeringen behöver ligga på torr mark.");
    }
    Ok(plan)
}
pub(crate) const VILLAGE_HOUSES: [Spot; 5] = [(-23, -12), (0, -12), (23, -12), (-13, 12), (13, 12)];
pub(crate) fn village_roads(p: Spot, turn: i32) -> Plan {
    let mut plan = Plan::new();
    line(
        &mut plan,
        offset(p, -34, 0, turn),
        offset(p, 34, 0, turn),
        6,
        false,
        0,
    );
    for (x, y) in VILLAGE_HOUSES {
        line(
            &mut plan,
            offset(p, x, y - 6 * y.signum(), turn),
            offset(p, x, 0, turn),
            3,
            false,
            0,
        );
    }
    plan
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
