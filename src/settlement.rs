use crate::building::{self, Plan, VillageStyle, SUB};
use crate::import::Terrain;
use crate::world::{Command, World};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettlementKind {
    Harbor,
    River,
    Farming,
    Mining,
}
impl SettlementKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Harbor => "⚓",
            Self::River => "〰",
            Self::Farming => "🌾",
            Self::Mining => "⛏",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Harbor => "Hamnstad",
            Self::River => "Flodby",
            Self::Farming => "Jordbruksby",
            Self::Mining => "Gruvby",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Suggestion {
    pub x: u32,
    pub y: u32,
    pub kind: SettlementKind,
    pub style: VillageStyle,
    pub name: String,
    pub reason: &'static str,
    pub score: f32,
}

const HARBOR_NAMES: &[&str] = &[
    "Vikhamn",
    "Sundvik",
    "Skärhamn",
    "Saltsjö",
    "Klipphamn",
    "Båtvik",
];
const RIVER_NAMES: &[&str] = &[
    "Åkrök",
    "Forsby",
    "Brovik",
    "Strandnäset",
    "Vadställe",
    "Älvnäs",
];
const FARM_NAMES: &[&str] = &[
    "Ängby",
    "Solåker",
    "Kornhult",
    "Grönbacka",
    "Söderby",
    "Löväng",
];
const MINE_NAMES: &[&str] = &[
    "Malmberg",
    "Järnvik",
    "Stenås",
    "Koppardal",
    "Gruvberget",
    "Granitkulle",
];

fn pick_name(kind: SettlementKind, x: i32, y: i32) -> String {
    let list = match kind {
        SettlementKind::Harbor => HARBOR_NAMES,
        SettlementKind::River => RIVER_NAMES,
        SettlementKind::Farming => FARM_NAMES,
        SettlementKind::Mining => MINE_NAMES,
    };
    let h = building::noise(x, y) as usize;
    list[h % list.len()].to_string()
}

pub(crate) fn permits_marker(w: &World, x: u32, y: u32) -> bool {
    let (x, y) = (x as i32 * SUB + SUB / 2, y as i32 * SUB + SUB / 2);
    !crate::shore::reserved(w, [x, y], [x + 1, y + 1])
}

pub(crate) fn permits_settlement(
    w: &World,
    settings: &building::Settings,
    spot: building::Spot,
    plan: &Plan,
) -> bool {
    if w.regions
        .iter()
        .all(|r| r.kind != crate::atlas::RegionKind::Reserve)
    {
        return true;
    }
    // A protected boundary also applies to open courtyards of sparse house stamps.
    for house in crate::houses::layout(settings, spot, w) {
        let (mut min, mut max) = ([i32::MAX; 2], [i32::MIN; 2]);
        for (x, y) in house.cells() {
            min = [min[0].min(x), min[1].min(y)];
            max = [max[0].max(x + 1), max[1].max(y + 1)];
        }
        if crate::shore::reserved(w, min, max) {
            return false;
        }
    }
    plan.keys()
        .all(|&(x, y)| !crate::shore::reserved(w, [x, y], [x + 1, y + 1]))
}

/// Analyzes the world in coarse resolution and returns top candidate locations for villages/towns.
pub fn suggest(w: &World) -> Vec<Suggestion> {
    let b = w.base.bounds;
    let bw = b.x1.saturating_sub(b.x0);
    let bh = b.y1.saturating_sub(b.y0);
    if bw < 24 || bh < 24 {
        return vec![];
    }
    let step = ((bw.max(bh) / 96).clamp(12, 24)) as i32;
    let margin = 14i32;
    let x0 = b.x0 as i32 + margin;
    let y0 = b.y0 as i32 + margin;
    let x1 = b.x1 as i32 - margin;
    let y1 = b.y1 as i32 - margin;
    if x0 >= x1 || y0 >= y1 {
        return vec![];
    }

    let imported = w.base.imported.as_ref();
    let mut candidates = Vec::new();

    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            if w.villages
                .iter()
                .any(|v| (v.x as i32 - x).pow(2) + (v.y as i32 - y).pow(2) < 72 * 72)
            {
                x += step;
                continue;
            }
            let center = w.cell(x, y);
            if !center.land() || center.lake || !permits_marker(w, x as u32, y as u32) {
                x += step;
                continue;
            }
            let (mut lo, mut hi) = (center.height, center.height);
            let mut dry = true;
            for dy in -3..=3 {
                for dx in -3..=3 {
                    let n = w.cell(x + dx, y + dy);
                    if !n.land() || n.lake {
                        dry = false;
                        break;
                    }
                    lo = lo.min(n.height);
                    hi = hi.max(n.height);
                }
                if !dry {
                    break;
                }
            }
            let spread = hi.saturating_sub(lo);
            if !dry || spread > 6 {
                x += step;
                continue;
            }

            let mut sea_count = 0i32;
            let mut river_or_lake = 0i32;
            let mut fertile = 0i32;
            let mut mountain_or_ore = 0i32;
            for dy in -12..=12 {
                for dx in -12..=12 {
                    let d2 = dx * dx + dy * dy;
                    if d2 > 144 {
                        continue;
                    }
                    let nx = x + dx;
                    let ny = y + dy;
                    let n = w.cell(nx, ny);
                    if !n.land() {
                        sea_count += 1;
                    } else if n.lake {
                        river_or_lake += 1;
                    }
                    let terrain = n.biome.or_else(|| imported.and_then(|m| m.at(nx, ny)));
                    if let Some(kind) = terrain {
                        match kind {
                            Terrain::Sea => sea_count += 1,
                            Terrain::River | Terrain::Lake => river_or_lake += 1,
                            Terrain::Crops | Terrain::Plain => fertile += 1,
                            Terrain::Mountain
                            | Terrain::IronOre
                            | Terrain::CopperOre
                            | Terrain::Coal
                            | Terrain::Granite => mountain_or_ore += 1,
                            _ => {}
                        }
                    } else {
                        if n.land() && !n.lake && n.height <= 12 {
                            fertile += 1;
                        }
                        if n.height >= 26 {
                            mountain_or_ore += 1;
                        }
                    }
                }
            }

            let flat_bonus = (6 - spread as i32) as f32 * 4.0;
            let (kind, reason, score) = if (18..=210).contains(&sea_count) {
                (
                    SettlementKind::Harbor,
                    "Skyddat kustläge nära öppet vatten",
                    65.0 + flat_bonus + (sea_count.min(120) as f32) * 0.35,
                )
            } else if river_or_lake >= 10 {
                (
                    SettlementKind::River,
                    "Färskvatten och jämn byggmark vid vattendrag",
                    58.0 + flat_bonus + (river_or_lake.min(80) as f32) * 0.45,
                )
            } else if mountain_or_ore >= 18 {
                (
                    SettlementKind::Mining,
                    "Nära berg och mineralfyndigheter",
                    52.0 + flat_bonus + (mountain_or_ore.min(90) as f32) * 0.4,
                )
            } else if fertile >= 40 && spread <= 3 {
                (
                    SettlementKind::Farming,
                    "Bördig och plan slätt lämplig för gårdar",
                    48.0 + flat_bonus + (fertile.min(200) as f32) * 0.18,
                )
            } else {
                x += step;
                continue;
            };

            let style = if kind == SettlementKind::Harbor {
                VillageStyle::Coastal
            } else {
                VillageStyle::Auto.resolve(w, x, y)
            };
            candidates.push(Suggestion {
                x: x as u32,
                y: y as u32,
                kind,
                style,
                name: pick_name(kind, x, y),
                reason,
                score,
            });
            x += step;
        }
        y += step;
    }

    candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut picked: Vec<Suggestion> = Vec::new();
    let min_sep = (bw.max(bh) as i32 / 14).clamp(64, 120);
    for c in candidates {
        if picked.iter().all(|p| {
            (p.x as i32 - c.x as i32).pow(2) + (p.y as i32 - c.y as i32).pow(2) >= min_sep * min_sep
        }) {
            picked.push(c);
            if picked.len() >= 10 {
                break;
            }
        }
    }
    picked
}

/// Automatically founds and builds up to `limit` suggested villages/towns on `w`.
pub fn populate(w: &mut World, limit: usize) -> usize {
    let list = suggest(w);
    let mut built = 0;
    for s in list {
        if built == limit {
            break;
        }
        let village = crate::world::Village {
            city: false,
            name: s.name.clone(),
            x: s.x,
            y: s.y,
        };
        let spot = building::snapped(s.x as f32 + 0.5, s.y as f32 + 0.5, 1);
        let sizes = match built {
            0 => [
                building::VillageSize::Citadel,
                building::VillageSize::Fortress,
                building::VillageSize::Large,
            ],
            1 => [
                building::VillageSize::Fortress,
                building::VillageSize::Large,
                building::VillageSize::Medium,
            ],
            2 => [
                building::VillageSize::Medium,
                building::VillageSize::Small,
                building::VillageSize::Small,
            ],
            _ => [
                building::VillageSize::Small,
                building::VillageSize::Small,
                building::VillageSize::Small,
            ],
        };
        for size in sizes {
            let settings = building::Settings {
                brush: building::Brush::Village,
                style: s.style,
                village_size: size,
                ..building::Settings::default()
            };
            if let Ok(plan) = building::design(w, &settings, spot, None) {
                if !permits_settlement(w, &settings, spot, &plan) {
                    continue;
                }
                if w.add_village(village.clone()).is_ok() {
                    w.place_stamp(&settings, spot, plan, Some(village));
                    built += 1;
                }
                break;
            }
        }
    }
    built
}

#[derive(Copy, Clone, PartialEq)]
struct Node {
    f: f32,
    g: f32,
    pos: (i32, i32),
}
impl Eq for Node {}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.total_cmp(&self.f)
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const ROAD_WIDTH: i32 = 5;

fn road_center((x, y): building::Spot) -> building::Spot {
    (x * SUB + SUB / 2, y * SUB + SUB / 2)
}

fn road_fits(w: &World, a: building::Spot, b: building::Spot) -> bool {
    // A step between adjacent tile centres can touch up to four terrain tiles.
    if [a, b, (a.0, b.1), (b.0, a.1)]
        .iter()
        .all(|&tile| w.build.get(4, tile).is_none())
    {
        return true;
    }
    let mut clear = true;
    building::line_cells(road_center(a), road_center(b), ROAD_WIDTH, |q| {
        clear = clear && w.build.get(0, q).is_none_or(|c| c.is_path());
    });
    clear
}

/// Map squares containing gravel, including roads narrower than a terrain tile.
pub fn road_squares(w: &World) -> HashSet<(i32, i32)> {
    w.build
        .cells()
        .iter()
        .filter(|(_, c)| c.is_path())
        .map(|(q, _)| (q.0.div_euclid(SUB), q.1.div_euclid(SUB)))
        .collect()
}

/// Finds a natural terrain-following path (avoiding steep slopes, water, and buildings) between two cell coordinates.
#[cfg(test)]
pub fn natural_path(w: &World, start: (i32, i32), goal: (i32, i32)) -> Vec<(i32, i32)> {
    natural_path_along(w, start, goal, &road_squares(w))
}

/// As `natural_path`, but following the squares in `roads` where it can, so a
/// new route joins the roads that are already there instead of running beside them.
fn natural_path_along(
    w: &World,
    start: (i32, i32),
    goal: (i32, i32),
    roads: &HashSet<(i32, i32)>,
) -> Vec<(i32, i32)> {
    let (mw, mh) = (w.base.level.w as i32, w.base.level.h as i32);
    let mut terrain = HashMap::new();
    let mut open_ground = |(x, y): (i32, i32)| {
        *terrain.entry((x, y)).or_insert_with(|| {
            if x < 0 || y < 0 || x >= mw || y >= mh {
                return false;
            }
            let cell = w.cell(x, y);
            cell.land()
                && !cell.lake
                && !crate::shore::reserved(w, [x * SUB, y * SUB], [(x + 1) * SUB, (y + 1) * SUB])
        })
    };
    if !open_ground(start) || !open_ground(goal) {
        return vec![];
    }
    let mut open = BinaryHeap::new();
    let mut g_score: HashMap<(i32, i32), f32> = HashMap::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();

    let h = |a: (i32, i32), b: (i32, i32)| {
        let dx = (a.0 - b.0) as f32;
        let dy = (a.1 - b.1) as f32;
        dx.hypot(dy)
    };
    g_score.insert(start, 0.);
    open.push(Node {
        f: h(start, goal),
        g: 0.,
        pos: start,
    });

    let dirs = [
        (1, 0, 1.0f32),
        (-1, 0, 1.0),
        (0, 1, 1.0),
        (0, -1, 1.0),
        (1, 1, 1.414),
        (1, -1, 1.414),
        (-1, 1, 1.414),
        (-1, -1, 1.414),
    ];

    let max_visits = 60_000usize;
    let mut visits = 0usize;
    while let Some(Node { g, pos, .. }) = open.pop() {
        if pos == goal {
            let mut path = vec![goal];
            let mut cur = goal;
            while let Some(&prev) = came_from.get(&cur) {
                path.push(prev);
                cur = prev;
                if cur == start {
                    break;
                }
            }
            path.reverse();
            return path;
        }
        visits += 1;
        if visits > max_visits {
            break;
        }
        if g > *g_score.get(&pos).unwrap_or(&f32::INFINITY) {
            continue;
        }
        let c_cur = w.cell(pos.0, pos.1);
        for (dx, dy, dist) in dirs {
            let next = (pos.0 + dx, pos.1 + dy);
            // A five-subcell diagonal occupies parts of both neighboring tiles at the corner.
            if !open_ground(next)
                || (dx != 0
                    && dy != 0
                    && (!open_ground((pos.0, next.1)) || !open_ground((next.0, pos.1))))
                || !road_fits(w, pos, next)
            {
                continue;
            }
            let c_next = w.cell(next.0, next.1);
            let slope = (c_next.height as i32 - c_cur.height as i32).abs() as f32;
            let mut step_cost = dist * (1.0 + slope * slope * 3.5 + c_next.height as f32 * 0.12);
            if roads.contains(&next) {
                step_cost *= 0.3;
            }
            let ng = g + step_cost;
            if ng < *g_score.get(&next).unwrap_or(&f32::INFINITY) {
                g_score.insert(next, ng);
                came_from.insert(next, pos);
                open.push(Node {
                    f: ng + h(next, goal),
                    g: ng,
                    pos: next,
                });
            }
        }
    }
    vec![]
}

/// Finds the best existing road exit near `center` facing toward `target`.
pub fn village_exit(w: &World, center: (i32, i32), target: (i32, i32)) -> (i32, i32) {
    let mut best = center;
    let mut best_score = f32::MAX;
    for dy in -6i32..=6 {
        for dx in -6i32..=6 {
            let d2 = dx * dx + dy * dy;
            if !(4..=36).contains(&d2) {
                continue;
            }
            let cell = (center.0 + dx, center.1 + dy);
            let c = w.cell(cell.0, cell.1);
            if !c.land() || c.lake {
                continue;
            }
            let has_road = (2..SUB).step_by(4).any(|oy| {
                (2..SUB).step_by(4).any(|ox| {
                    w.build
                        .get(0, (cell.0 * SUB + ox, cell.1 * SUB + oy))
                        .is_some_and(|col| col.is_path())
                })
            });
            if has_road {
                let dist_to_target = ((cell.0 - target.0) as f32).hypot((cell.1 - target.1) as f32);
                let score = dist_to_target - (d2 as f32).sqrt() * 0.15;
                if score < best_score {
                    best_score = score;
                    best = cell;
                }
            }
        }
    }
    best
}

/// The gravel cell in map square `t` closest to `toward`, from the world or from
/// roads planned earlier in the same network.
fn nearest_gravel(w: &World, plan: &Plan, t: (i32, i32), toward: [f32; 2]) -> Option<[f32; 2]> {
    let mut best: Option<(f32, [f32; 2])> = None;
    for y in t.1 * SUB..(t.1 + 1) * SUB {
        for x in t.0 * SUB..(t.0 + 1) * SUB {
            let gravel = match plan.get(&(x, y)) {
                Some(c) => c.is_some_and(|c| c.is_path()),
                None => w.build.get(0, (x, y)).is_some_and(|c| c.is_path()),
            };
            if gravel {
                let d = (x as f32 - toward[0]).hypot(y as f32 - toward[1]);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, [x as f32, y as f32]));
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// Check the actual drawn road width, including any bends between terrain tiles.
fn route_gravel(w: &World, road: &crate::roads::Road) -> Option<Plan> {
    if !road.valid(w.base.level.w, w.base.level.h) {
        return None;
    }
    let mut gravel = Plan::new();
    crate::roads::rasterize(&mut gravel, &road.line(), road.width);
    if gravel.keys().any(|&(x, y)| {
        !building::dry(w, (x, y))
            || crate::shore::reserved(w, [x, y], [x + 1, y + 1])
            || w.build.get(0, (x, y)).is_some_and(|c| !c.is_path())
    }) {
        return None;
    }
    gravel.retain(|&q, _| w.build.get(0, q).is_none());
    Some(gravel)
}

/// Connects all villages in `w` via a Minimum Spanning Tree of natural terrain-following roads.
pub fn build_road_network(w: &mut World) -> Option<(Command, usize)> {
    let n = w.villages.len();
    if n < 2 {
        return None;
    }
    // Prim's MST over villages so every village is connected cleanly without criss-crossing.
    let mut in_tree = vec![false; n];
    let mut edges = Vec::with_capacity(n - 1);
    let mut nearest = vec![(i64::MAX, 0); n];
    let mut added = 0;
    for _ in 1..n {
        in_tree[added] = true;
        let a = &w.villages[added];
        let mut next = None;
        for (j, b) in w.villages.iter().enumerate() {
            if in_tree[j] {
                continue;
            }
            let dx = i64::from(a.x) - i64::from(b.x);
            let dy = i64::from(a.y) - i64::from(b.y);
            nearest[j] = nearest[j].min((dx * dx + dy * dy, added));
            let candidate = (nearest[j], j);
            if next.is_none_or(|best| candidate < best) {
                next = Some(candidate);
            }
        }
        if let Some(((_, parent), j)) = next {
            edges.push((parent, j));
            added = j;
        }
    }

    let mut plan = Plan::new();
    let mut roads = Vec::new();
    let mut connected = 0usize;
    let mut on_road = road_squares(w);
    for (u, v) in edges {
        let ca = (w.villages[u].x as i32, w.villages[u].y as i32);
        let cb = (w.villages[v].x as i32, w.villages[v].y as i32);
        let a = village_exit(w, ca, cb);
        let b = village_exit(w, cb, ca);
        let path = natural_path_along(w, a, b, &on_road);
        if path.len() < 2 {
            continue;
        }
        // Only the stretches off the existing roads are new. Each one starts and
        // ends on the gravel it branches from.
        let mut stretches = Vec::new();
        let mut stretch: Vec<(i32, i32)> = Vec::new();
        for (i, &t) in path.iter().enumerate() {
            if !on_road.contains(&t) {
                if stretch.is_empty() && i > 0 {
                    stretch.push(path[i - 1]);
                }
                stretch.push(t);
            } else if !stretch.is_empty() {
                stretch.push(t);
                stretches.push(std::mem::take(&mut stretch));
            }
        }
        if stretch.len() >= 2 {
            stretches.push(stretch);
        }
        if stretches.is_empty() {
            continue;
        }
        let mut new_roads = Vec::new();
        let mut new_cells = Plan::new();
        for stretch in stretches {
            // The route steps from square to square. Straighten the staircase, round
            // the bends and lay the gravel along the curve that the map draws.
            let mut centres: Vec<[f32; 2]> = stretch
                .iter()
                .map(|c| [(c.0 * SUB + SUB / 2) as f32, (c.1 * SUB + SUB / 2) as f32])
                .collect();
            for (end, inner) in [(0, 1), (centres.len() - 1, centres.len() - 2)] {
                if let Some(q) = nearest_gravel(w, &plan, stretch[end], centres[inner]) {
                    centres[end] = q;
                }
            }
            let mut road = crate::roads::Road {
                class: crate::roads::RoadClass::Highway,
                width: ROAD_WIDTH as f32,
                points: crate::roads::simplify(&centres, SUB as f32 * 0.55),
                smooth: true,
            };
            let mut gravel = route_gravel(w, &road);
            if gravel.is_none() {
                // Rounding can cut across a protected corner or graze a structure.
                // Follow the original path through the opening instead.
                road.smooth = false;
                road.points = crate::roads::simplify(&centres, 0.);
                gravel = route_gravel(w, &road);
            }
            let Some(gravel) = gravel else {
                // Do not lay a partial connection if one of its stretches cannot fit.
                new_roads.clear();
                break;
            };
            new_cells.extend(gravel);
            new_roads.push(road);
        }
        if !new_roads.is_empty() && !new_cells.is_empty() {
            on_road.extend(
                new_cells
                    .keys()
                    .map(|q| (q.0.div_euclid(SUB), q.1.div_euclid(SUB))),
            );
            plan.extend(new_cells);
            roads.extend(new_roads);
            connected += 1;
        }
    }
    if plan.is_empty() {
        return None;
    }
    let changes = w.build.apply(plan);
    let start = w.roads.len();
    let edits: Vec<_> = roads
        .into_iter()
        .enumerate()
        .map(|(k, r)| (start + k, None, Some(r)))
        .collect();
    w.roads.extend(edits.iter().filter_map(|e| e.2.clone()));
    Some((Command::Roads(changes, edits), connected))
}

/// Placerar automatiskt byar, nya referenshus, gruvor, grottor och lägereldar
/// utifrån kartans terrängförslag (`suggest`), som ett enda ångrasteg.
pub fn populate_map(world: &mut World) -> Option<Command> {
    use crate::building::{Brush, Settings};
    use crate::presets::Preset;

    let suggestions = suggest(world);
    if suggestions.is_empty() {
        return None;
    }
    let mut cmds = Vec::new();
    let mine_presets = [
        Preset::MineShaft,
        Preset::CrystalCave,
        Preset::MossCave,
        Preset::PassBastion,
        Preset::CampfireSite,
    ];
    let cozy_presets = [
        Preset::ChimneyTimber,
        Preset::Bakery,
        Preset::Tavern,
        Preset::ThatchCottage,
        Preset::FlowerCottage,
        Preset::SlateDwelling,
        Preset::BlueForge,
        Preset::Windmill,
    ];

    for (idx, s) in suggestions.iter().take(6).enumerate() {
        let spot = building::snapped(s.x as f32 + 0.5, s.y as f32 + 0.5, 1);
        let seed = building::noise(s.x as i32 + idx as i32 * 13, s.y as i32);
        let turn = (seed as i32).rem_euclid(4);
        let settings = if idx < 3 && s.kind != SettlementKind::Mining {
            Settings {
                brush: Brush::Village,
                style: s.style,
                ..Settings::default()
            }
        } else {
            let presets: &[Preset] = if s.kind == SettlementKind::Mining {
                &mine_presets
            } else {
                &cozy_presets
            };
            Settings {
                brush: Brush::Library,
                preset: presets[(seed as usize) % presets.len()],
                turn,
                ..Settings::default()
            }
        };
        let Ok(plan) = building::design(world, &settings, spot, None) else {
            continue;
        };
        if !permits_settlement(world, &settings, spot, &plan) {
            continue;
        }
        let marker = if settings.brush == Brush::Village {
            let village = crate::world::Village {
                city: false,
                name: s.name.clone(),
                x: s.x,
                y: s.y,
            };
            if world.add_village(village.clone()).is_err() {
                continue;
            }
            Some(village)
        } else {
            None
        };
        cmds.push(world.place_stamp(&settings, spot, plan, marker));
    }
    if cmds.is_empty() {
        None
    } else {
        Some(Command::Batch(cmds))
    }
}
