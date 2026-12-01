//! Byar efter recept: ingen by ska vara den andra lik.
//!
//! Ett frö från byns läge (och vridningen i verktyget) bestämmer:
//!
//! - **form**: gatby längs en lätt böjd huvudgata, korsby, ängby runt en grön
//!   plan, eller en oregelbunden klunga;
//! - **vinkel**: fri, inte bara kvartsvarv. Gatorna är väglinjer i godtycklig
//!   riktning och husen vänds mot sin gata i närmaste kvartsvarv;
//! - **landmärke** i mitten (kyrka, brunn, torg, damm …) efter stilpaketet;
//! - **hus**: mix av hustyper och större förlagor, med avstånd och tak som varierar;
//! - **gårdar**: kålgårdar, vedtravar, höstackar, kärror, bänkar och lyktor;
//! - **broar** där en gata korsar vatten.
//!
//! Receptet läser marken, så att hus och gårdar bara hamnar på torr mark och
//! inte på något som redan är byggt. Samma värld, plats och inställningar ger
//! alltid samma by; att vrida verktyget ger en ny variant.
pub mod assets;

use crate::{
    building::{self, Brush, HouseKind, Plan, Settings, Spot, VillageSize, VillageStyle, SUB},
    houses::House,
    presets::Preset,
    roads::{self, Road, RoadClass},
    world::World,
};
use assets::{Landmark, Site, Yard};
use std::collections::HashSet;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Liten deterministisk slumpgenerator (xorshift64*).
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next() >> 33) % u64::from(n.max(1))) as u32
    }
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn pick<T: Copy>(&mut self, items: &[(T, u32)]) -> T {
        let total: u32 = items.iter().map(|i| i.1).sum();
        let mut n = self.below(total);
        for &(item, weight) in items {
            if n < weight {
                return item;
            }
            n -= weight;
        }
        items[0].0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Street,
    Crossroads,
    Green,
    Cluster,
}
impl Form {
    pub fn label(self) -> &'static str {
        match self {
            Self::Street => "Gatby",
            Self::Crossroads => "Korsby",
            Self::Green => "Ängby",
            Self::Cluster => "Klungby",
        }
    }
}

pub struct VillagePlan {
    pub form: Form,
    pub landmark: Landmark,
    /// Huvudgatans riktning i radianer.
    pub angle: f32,
    /// Gatorna som väglinjer, för kartan.
    pub streets: Vec<Road>,
    /// Bara gruset och broarna under gatorna.
    pub street_cells: Plan,
    /// Gator, landmärke, gårdar och träd. Husen stämplas ovanpå.
    pub ground: Plan,
    pub houses: Vec<House>,
}

/// Byar som byggs efter recept. Borgar och de enkla byarna behåller sina
/// mallar, eftersom murarna och vallgravarna hänger ihop med dem.
pub fn applies(s: &Settings) -> bool {
    s.brush == Brush::Village
        && !s.classic_village()
        && matches!(
            s.village_size,
            VillageSize::Small | VillageSize::Medium | VillageSize::Large
        )
}

fn house_kinds(style: VillageStyle) -> &'static [(HouseKind, u32)] {
    use HouseKind::*;
    match style {
        VillageStyle::Nordic => &[(Longhouse, 4), (Cottage, 2), (Hut, 1), (LShape, 1)],
        VillageStyle::Coastal => &[(Cottage, 4), (LShape, 2), (Longhouse, 1), (Tower, 1)],
        VillageStyle::Desert => &[(Cottage, 3), (Hut, 2), (Tower, 1), (LShape, 1)],
        VillageStyle::Jungle => &[(Hut, 5), (Longhouse, 1)],
        _ => &[(Cottage, 4), (LShape, 2), (Longhouse, 2), (Tower, 1)],
    }
}

/// Riktningen husets dörr pekar åt för varje kvartsvarv (se `House::door_offset`).
const DOOR: [[f32; 2]; 4] = [[0., 1.], [-1., 0.], [0., -1.], [1., 0.]];
fn facing(dir: [f32; 2]) -> i32 {
    (0..4)
        .max_by(|&a, &b| {
            let d = |t: usize| DOOR[t][0] * dir[0] + DOOR[t][1] * dir[1];
            d(a).total_cmp(&d(b))
        })
        .unwrap() as i32
}

struct Builder<'a> {
    w: &'a World,
    p: Spot,
    angle: f32,
    taken: HashSet<Spot>,
}
impl Builder<'_> {
    /// Lokala koordinater (längs huvudgatan, tvärs) till byggceller.
    fn at(&self, u: f32, v: f32) -> [f32; 2] {
        let (s, c) = self.angle.sin_cos();
        [
            self.p.0 as f32 + u * c - v * s,
            self.p.1 as f32 + u * s + v * c,
        ]
    }
    fn spot(q: [f32; 2]) -> Spot {
        (q[0].round() as i32, q[1].round() as i32)
    }
    fn free(&self, q: Spot) -> bool {
        !self.taken.contains(&q)
            && building::dry(self.w, q)
            && self.w.build.get(0, q).is_none_or(|c| c.is_path())
    }
    /// Lägger beslag på cellerna i en plan om alla är lediga.
    fn claim(&mut self, cells: &[Spot], margin: i32) -> bool {
        if !cells.iter().all(|&q| self.free(q)) {
            return false;
        }
        for &(x, y) in cells {
            for dy in -margin..=margin {
                for dx in -margin..=margin {
                    self.taken.insert((x + dx, y + dy));
                }
            }
        }
        true
    }
}

/// Grus under linjerna och brodäck där de korsar vatten. Celler som `skip`
/// säger är tagna, eller som redan är byggda, lämnas orörda.
fn lay(
    w: &World,
    lines: &[(Vec<[f32; 2]>, i32, bool)],
    skip: impl Fn(Spot) -> bool,
) -> (Vec<Road>, Plan) {
    let mut streets = Vec::new();
    let mut out = Plan::new();
    for (line, width, smooth) in lines {
        let road = Road {
            class: RoadClass::for_width(*width),
            width: *width as f32,
            points: line.clone(),
            smooth: *smooth,
        };
        let mut raster = Plan::new();
        roads::rasterize(&mut raster, &road.line(), road.width);
        // Brodäcket i höjd med det högsta landfästet längs gatan.
        let deck = raster
            .keys()
            .filter(|&&q| building::dry(w, q))
            .map(|&q| building::datum(w, q))
            .max()
            .unwrap_or(0);
        let cells: HashSet<Spot> = raster.keys().copied().collect();
        for (q, c) in raster {
            if skip(q) || out.contains_key(&q) || w.build.get(0, q).is_some_and(|e| !e.is_path()) {
                continue;
            }
            if building::dry(w, q) {
                out.insert(q, c);
            } else {
                let rail = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| !cells.contains(&(q.0 + dx, q.1 + dy)));
                out.insert(q, Some(assets::bridge_deck(deck + 4, rail)));
            }
        }
        streets.push(road);
    }
    (streets, out)
}

pub fn plan(w: &World, s: &Settings, p: Spot) -> VillagePlan {
    let style = s.style.resolve(w, p.0.div_euclid(SUB), p.1.div_euclid(SUB));
    let seed =
        u64::from(building::noise(p.0, p.1)) ^ (u64::from(s.turn.rem_euclid(4) as u32) << 40);
    let mut rng = Rng::new(seed);
    let (count, forms): (usize, &[(Form, u32)]) = match s.village_size {
        VillageSize::Small => (
            5 + rng.below(3) as usize,
            &[(Form::Cluster, 3), (Form::Street, 3), (Form::Green, 2)],
        ),
        VillageSize::Medium => (
            9 + rng.below(4) as usize,
            &[(Form::Street, 3), (Form::Crossroads, 3), (Form::Green, 3)],
        ),
        _ => (
            15 + rng.below(6) as usize,
            &[(Form::Crossroads, 4), (Form::Street, 2), (Form::Green, 3)],
        ),
    };
    let form = rng.pick(forms);
    let big = s.village_size != VillageSize::Small;
    let landmark = rng.pick(Landmark::choices(style, big));
    let angle = rng.range(0., TAU);
    let mut b = Builder {
        w,
        p,
        angle,
        taken: HashSet::new(),
    };

    // 1. Gatorna, som mjuka linjer i byns egen vinkel.
    let spacing = 22. + rng.range(0., 4.);
    // Husen står på båda sidor, så gatan behöver bara räcka till hälften.
    let half = (count as f32 * 0.25 * spacing).max(30.) + 10.;
    let wiggle = |rng: &mut Rng, half: f32, amp: f32| {
        let (k, phase) = (rng.range(0.5, 1.2), rng.range(0., TAU));
        (0..=8)
            .map(|i| {
                let u = -half + 2. * half * i as f32 / 8.;
                (u, amp * (PI * u / half * k + phase).sin())
            })
            .collect::<Vec<_>>()
    };
    let mut lines: Vec<(Vec<[f32; 2]>, i32, bool)> = Vec::new();
    let mut lm_at = (0., 0.);
    match form {
        Form::Street => {
            let amp = rng.range(5., 13.);
            let pts = wiggle(&mut rng, half, amp);
            lines.push((pts.iter().map(|&(u, v)| b.at(u, v)).collect(), 6, true));
            // Landmärket står vid gatan mitt i byn.
            let side = if rng.chance(0.5) { 1. } else { -1. };
            let v0 = pts[4].1;
            lm_at = (0., v0 + side * (landmark.radius() as f32 + 6.));
        }
        Form::Crossroads => {
            let amp = rng.range(2., 6.);
            let pts = wiggle(&mut rng, half * 0.8, amp);
            lines.push((pts.iter().map(|&(u, v)| b.at(u, v)).collect(), 6, true));
            let tilt = FRAC_PI_2 + rng.range(-0.35, 0.35);
            let cross = half * rng.range(0.45, 0.7);
            let (s2, c2) = tilt.sin_cos();
            let cross_line = (0..=6)
                .map(|i| {
                    let t = -cross + 2. * cross * i as f32 / 6.;
                    b.at(t * c2, t * s2)
                })
                .collect();
            lines.push((cross_line, 5, true));
        }
        Form::Green => {
            let a = 22. + count as f32 * 1.6;
            let bb = a * rng.range(0.6, 0.85);
            let ring: Vec<[f32; 2]> = (0..=16)
                .map(|i| {
                    let t = TAU * i as f32 / 16.;
                    b.at(a * t.cos(), bb * t.sin())
                })
                .collect();
            lines.push((ring, 5, true));
            // En väg ut ur byn.
            let exit = rng.range(0., TAU);
            lines.push((
                vec![
                    b.at(a * exit.cos(), bb * exit.sin()),
                    b.at((a + 34.) * exit.cos(), (bb + 34.) * exit.sin()),
                ],
                5,
                false,
            ));
        }
        Form::Cluster => {}
    }

    // 2. Landmärket.
    let turn = ((angle / FRAC_PI_2).round() as i32).rem_euclid(4);
    let mut ground = Plan::new();
    let lm_spot = Builder::spot(b.at(lm_at.0, lm_at.1));
    {
        let mut lm = Plan::new();
        assets::landmark(
            &mut Site {
                plan: &mut lm,
                at: lm_spot,
                turn,
                style,
            },
            landmark,
            &mut rng,
        );
        let cells: Vec<Spot> = lm.keys().copied().collect();
        if b.claim(&cells, 2) {
            ground.extend(lm);
        }
    }

    // Huvudgatorna läggs ut före husen och reserverar sina celler.
    let main_count = lines.len();
    let (mut streets, mut street_cells) = lay(w, &lines, |q| b.taken.contains(&q));
    for (q, c) in &street_cells {
        b.taken.insert(*q);
        ground.insert(*q, *c);
    }

    // 3. Husen, längs gatorna eller i en klunga.
    let kinds = house_kinds(style);
    let mut houses: Vec<House> = Vec::new();
    let mut smithy = false;
    let mut hall = false;
    let mut candidates: Vec<([f32; 2], [f32; 2])> = Vec::new(); // (plats, mot gatan)
    for (line, width, _) in &lines {
        let dense = roads::chaikin(line, 2);
        let mut travelled = 0.;
        let mut next = rng.range(4., spacing);
        for seg in dense.windows(2) {
            let (a, c) = (seg[0], seg[1]);
            let len = (c[0] - a[0]).hypot(c[1] - a[1]).max(1e-3);
            let t = [(c[0] - a[0]) / len, (c[1] - a[1]) / len];
            let n = [-t[1], t[0]];
            while next < travelled + len {
                let f = (next - travelled) / len;
                let q = [a[0] + (c[0] - a[0]) * f, a[1] + (c[1] - a[1]) * f];
                let back = *width as f32 * 0.5 + 9. + rng.range(0., 5.);
                for side in [1., -1.] {
                    let at = [q[0] + n[0] * side * back, q[1] + n[1] * side * back];
                    candidates.push((at, [-n[0] * side, -n[1] * side]));
                }
                next += spacing * rng.range(0.8, 1.25);
            }
            travelled += len;
        }
    }
    if form == Form::Cluster || candidates.len() < count {
        let r0 = landmark.radius() as f32 + 14.;
        for _ in 0..count * 4 {
            let (r, t) = (
                rng.range(r0, r0 + 18. + count as f32 * 4.),
                rng.range(0., TAU),
            );
            let at = b.at(r * t.cos(), r * t.sin());
            let to = [p.0 as f32 - at[0], p.1 as f32 - at[1]];
            let l = to[0].hypot(to[1]).max(1.);
            candidates.push((at, [to[0] / l, to[1] / l]));
        }
    }
    // Blanda platserna så att inte bara gatans ena ände får hus.
    for i in (1..candidates.len()).rev() {
        candidates.swap(i, rng.below(i as u32 + 1) as usize);
    }
    let mut doors: Vec<(Spot, [f32; 2])> = Vec::new();
    for (at, toward) in candidates {
        if houses.len() >= count {
            break;
        }
        let turn = facing(toward);
        let center = Builder::spot(at);
        let slate = rng.chance(0.35);
        let h = if big && !hall && style == VillageStyle::Medieval && rng.chance(0.12) {
            hall = true;
            House {
                door: center,
                preset: Some(Preset::TimberHall),
                ..House::at(center, turn, false, false, style)
            }
        } else if !smithy && rng.chance(0.15) {
            smithy = true;
            if style == VillageStyle::Medieval && rng.chance(0.5) {
                House {
                    door: center,
                    preset: Some(Preset::Smithy),
                    ..House::at(center, turn, false, false, style)
                }
            } else {
                House::with_kind(center, turn, slate, HouseKind::Smithy, style)
            }
        } else {
            House::with_kind(center, turn, slate, rng.pick(kinds), style)
        };
        let cells: Vec<Spot> = h.cells().collect();
        if h.check_ground(w).is_err() || !b.claim(&cells, 2) {
            if h.preset == Some(Preset::TimberHall) {
                hall = false;
            }
            continue;
        }
        doors.push((h.door, toward));
        houses.push(h);
    }

    // 4. Stigar från dörrarna till närmaste gata (eller till landmärket).
    let street_points: Vec<[f32; 2]> = lines
        .iter()
        .flat_map(|(l, _, _)| roads::chaikin(l, 2))
        .collect();
    let nearest = |q: [f32; 2]| -> Option<[f32; 2]> {
        street_points.iter().copied().min_by(|a, c| {
            let d = |x: &[f32; 2]| (x[0] - q[0]).hypot(x[1] - q[1]);
            d(a).total_cmp(&d(c))
        })
    };
    for &(door, toward) in &doors {
        let from = [
            door.0 as f32 + toward[0] * 2.,
            door.1 as f32 + toward[1] * 2.,
        ];
        let to = nearest(from)
            .filter(|t| (t[0] - from[0]).hypot(t[1] - from[1]) < 30.)
            .unwrap_or_else(|| {
                let l = landmark.radius() as f32 + 3.;
                let d = [from[0] - lm_spot.0 as f32, from[1] - lm_spot.1 as f32];
                let n = d[0].hypot(d[1]).max(1.);
                [
                    lm_spot.0 as f32 + d[0] / n * l,
                    lm_spot.1 as f32 + d[1] / n * l,
                ]
            });
        lines.push((vec![[door.0 as f32, door.1 as f32], to], 3, false));
    }

    // 5. Stigarna till dörrarna, utanför det som redan är taget.
    let solid: HashSet<Spot> = houses.iter().flat_map(|h| h.cells()).collect();
    let (paths, path_cells) = lay(w, &lines[main_count..], |q| {
        solid.contains(&q) || ground.contains_key(&q)
    });
    streets.extend(paths);
    for (q, c) in path_cells {
        b.taken.insert(q);
        street_cells.insert(q, c);
        ground.entry(q).or_insert(c);
    }

    // 6. Gårdarna: något bakom eller bredvid varje hus.
    for h in &houses {
        let center = h.center();
        let n = 1 + rng.below(3);
        for _ in 0..n {
            let kind = Yard::ALL[rng.below(Yard::ALL.len() as u32) as usize];
            let (ew, ed) = kind.extent();
            let (hw, hd) = (h.half_width(), h.half_depth());
            let spots = [
                (0, -(hd + ed + 3)),
                (hw + ew + 3, 0),
                (-(hw + ew + 3), 0),
                (hw + ew + 2, hd + 2),
            ];
            let (x, y) = spots[rng.below(spots.len() as u32) as usize];
            let mut yard = Plan::new();
            assets::yard(
                &mut Site {
                    plan: &mut yard,
                    at: building::offset(center, x, y, h.turn),
                    turn: h.turn,
                    style,
                },
                kind,
                &mut rng,
            );
            let cells: Vec<Spot> = yard.keys().copied().collect();
            if b.claim(&cells, 1) {
                ground.extend(yard);
            }
        }
    }

    // 7. Lyktor längs huvudgatan.
    if let Some((main, width, _)) = lines.first() {
        let dense = roads::chaikin(main, 2);
        for (i, seg) in dense.windows(2).enumerate().step_by(5) {
            let (a, c) = (seg[0], seg[1]);
            let len = (c[0] - a[0]).hypot(c[1] - a[1]).max(1e-3);
            let side = if i % 2 == 0 { 1. } else { -1. };
            let off = *width as f32 * 0.5 + 2.;
            let q = Builder::spot([
                a[0] - (c[1] - a[1]) / len * off * side,
                a[1] + (c[0] - a[0]) / len * off * side,
            ]);
            if b.claim(&[q], 0) {
                ground.insert(
                    q,
                    building::prop_col(
                        0,
                        28,
                        35,
                        building::Material::Timber,
                        building::Material::Flame,
                    ),
                );
            }
        }
    }

    // 8. Inhägnad runt byn, efter dess faktiska form, med öppningar för gatorna,
    // och träd i utkanten utanför den.
    let (ru, rv) = extent(&b, &ground, &street_cells);
    if s.enclosure {
        enclose(&mut b, &mut ground, &street_cells, style, ru, rv);
    }
    let pine = crate::style::BiomeStyle::of(style).tree == building::Material::Pine;
    for _ in 0..3 + rng.below(6) {
        let t = rng.range(0., TAU);
        let grow = rng.range(5., 16.);
        let q = Builder::spot(b.at((ru + grow) * t.cos(), (rv + grow) * t.sin()));
        let mut crown = Plan::new();
        building::tree(&mut crown, q, pine, w);
        let cells: Vec<Spot> = crown.keys().copied().collect();
        if b.claim(&cells, 1) {
            ground.extend(crown);
        }
    }

    VillagePlan {
        form,
        landmark,
        angle,
        streets,
        street_cells,
        ground,
        houses,
    }
}

/// Byns utbredning i dess egen vinkel: halvaxlarna för en ellips runt hus,
/// landmärke och gårdar, med lite luft.
fn extent(b: &Builder, ground: &Plan, streets: &Plan) -> (f32, f32) {
    let (s, c) = b.angle.sin_cos();
    let (mut ru, mut rv) = (16.0_f32, 12.0_f32);
    for &q in ground.keys() {
        if streets.contains_key(&q) {
            continue;
        }
        let (dx, dy) = ((q.0 - b.p.0) as f32, (q.1 - b.p.1) as f32);
        ru = ru.max((dx * c + dy * s).abs());
        rv = rv.max((-dx * s + dy * c).abs());
    }
    // An ellipse through the corners of that box, so nothing pokes out.
    (ru * 1.25 + 4., rv * 1.25 + 4.)
}

/// En inhägnad som följer byn: en ellips i byns vinkel, med grindstolpar
/// där gatorna går ut.
fn enclose(
    b: &mut Builder,
    ground: &mut Plan,
    streets: &Plan,
    style: VillageStyle,
    ru: f32,
    rv: f32,
) {
    use building::Material::*;
    let (side, cap, height, post): (_, _, u8, u8) = match style {
        VillageStyle::Nordic => (Timber, Timber, 26, 32),
        VillageStyle::Desert => (Sandstone, Sandstone, 20, 26),
        VillageStyle::Jungle => (Palm, Palm, 22, 28),
        VillageStyle::Coastal => (Wicker, Wicker, 10, 14),
        _ => (Stone, MossRock, 12, 18),
    };
    let steps = ((ru + rv) * 4.) as usize;
    let mut last = None;
    for i in 0..steps {
        let t = TAU * i as f32 / steps as f32;
        let q = Builder::spot(b.at(ru * t.cos(), rv * t.sin()));
        if last == Some(q) {
            continue;
        }
        last = Some(q);
        if streets.contains_key(&q) || !building::dry(b.w, q) || ground.contains_key(&q) {
            continue;
        }
        if b.w.build.get(0, q).is_some_and(|e| !e.is_path()) {
            continue;
        }
        // Grindstolpar intill varje gata som går ut.
        let gate = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
        ]
        .iter()
        .any(|(dx, dy)| streets.contains_key(&(q.0 + dx, q.1 + dy)));
        let pointed = style == VillageStyle::Nordic && (q.0 + q.1).rem_euclid(2) == 0;
        let top = if gate {
            post + 10
        } else if pointed {
            height + 6
        } else {
            height
        };
        ground.insert(
            q,
            building::prop_col(
                0,
                height.min(top),
                top,
                side,
                if gate { Flame } else { cap },
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Base;

    fn settings(size: VillageSize, turn: i32) -> Settings {
        Settings {
            brush: Brush::Village,
            village_size: size,
            turn,
            ..Settings::default()
        }
    }

    #[test]
    fn villages_differ_from_each_other_but_each_is_reproducible() {
        let w = World::new(Base::generated(84219));
        let land: Vec<Spot> = (0..w.base.level.h as i32)
            .step_by(23)
            .flat_map(|y| (0..w.base.level.w as i32).step_by(29).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                (-6..=6).all(|d| {
                    w.cell(x + d, y).land() && !w.cell(x + d, y).lake && w.cell(x, y + d).land()
                })
            })
            .take(12)
            .map(|(x, y)| (x * SUB + 8, y * SUB + 8))
            .collect();
        assert!(land.len() >= 8, "enough dry places on the test map");
        let s = settings(VillageSize::Medium, 0);
        let mut seen = HashSet::new();
        let mut forms = HashSet::new();
        let mut landmarks = HashSet::new();
        for &p in &land {
            let a = plan(&w, &s, p);
            let again = plan(&w, &s, p);
            assert_eq!(a.ground, again.ground, "same place, same village");
            assert!(!a.houses.is_empty());
            // A village's fingerprint: form, landmark, angle and its house types.
            let mut kinds: Vec<_> = a
                .houses
                .iter()
                .map(|h| (h.kind as u8, h.preset.is_some()))
                .collect();
            kinds.sort();
            seen.insert((
                a.form as u8,
                a.landmark as u8,
                (a.angle * 100.) as i32,
                kinds,
            ));
            forms.insert(a.form as u8);
            landmarks.insert(a.landmark as u8);
        }
        assert_eq!(seen.len(), land.len(), "no two villages alike");
        assert!(forms.len() >= 2 && landmarks.len() >= 3);
        // Turning the tool gives another variant at the same place.
        let p = land[0];
        assert_ne!(
            plan(&w, &s, p).ground,
            plan(&w, &settings(VillageSize::Medium, 1), p).ground
        );
    }

    #[test]
    fn houses_and_yards_never_overlap_streets_or_each_other() {
        let w = World::new(Base::generated(84219));
        let p = (500 * SUB, 380 * SUB);
        for size in [VillageSize::Small, VillageSize::Medium, VillageSize::Large] {
            let v = plan(&w, &settings(size, 2), p);
            let mut cells = HashSet::new();
            for h in &v.houses {
                for q in h.cells() {
                    assert!(cells.insert(q), "two houses share a cell");
                    assert!(!v.street_cells.contains_key(&q), "a house on the street");
                }
            }
            for c in v.ground.values().flatten() {
                assert!(c.valid(), "every column is well formed");
            }
        }
    }
}
