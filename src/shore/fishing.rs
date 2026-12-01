use super::{batch, centered_sites, near_water, village, Point, Proposal, ShoreArea};
use crate::{
    building::{self, offset, Plan, Spot, SUB},
    presets::Preset,
    world::World,
};
use std::{
    collections::HashMap,
    iter::Peekable,
    time::{Duration, Instant},
};

/// The outer end of the pier must project over water, with its foot on land.
pub(super) fn pier_reaches_water(world: &World, anchor: Spot, turn: i32) -> bool {
    let depth = Preset::Pier.extent().1;
    let tip = offset(anchor, 0, depth, turn);
    let map = &world.base.level;
    let in_map =
        |(x, y): Spot| (0..map.w as i32 * SUB).contains(&x) && (0..map.h as i32 * SUB).contains(&y);
    in_map(anchor)
        && in_map(tip)
        && building::dry(world, anchor)
        && !building::dry(world, tip)
        && !building::dry(world, offset(anchor, 0, depth - 3, turn))
}

pub(super) fn pier_approach(pier: Spot, turn: i32) -> [i32; 4] {
    let a = offset(pier, -1, -6, turn);
    let b = offset(pier, 1, -3, turn);
    [
        a.0.min(b.0),
        a.1.min(b.1),
        a.0.max(b.0) + 1,
        a.1.max(b.1) + 1,
    ]
}

pub(super) fn pier_approach_clear(world: &World, area: &ShoreArea, pier: Spot, turn: i32) -> bool {
    // Keep the short walk from the open front of the boathouse to the pier clear.
    let [x, y, r, b] = pier_approach(pier, turn);
    if !area.region.encloses_build_box([x, y], [r, b]) || super::reserved(world, [x, y], [r, b]) {
        return false;
    }
    for y in -6..-2 {
        for x in -1..=1 {
            let p = offset(pier, x, y, turn);
            if !building::dry(world, p) || world.build.get(0, p).is_some() {
                return false;
            }
        }
    }
    true
}

fn layout(
    world: &World,
    area: &ShoreArea,
    pier: Spot,
    turn: i32,
    side: i32,
) -> Option<Vec<Proposal>> {
    if !pier_reaches_water(world, pier, turn) || !pier_approach_clear(world, area, pier, turn) {
        return None;
    }
    // In the pier's frame +Y points offshore. The boathouse door faces local +X.
    let parts = [
        (Preset::Boathouse, 0, -18, (turn + 1) % 4),
        (Preset::Pier, 0, 0, turn),
        (Preset::Crates, 14 * side, -12, turn),
        (Preset::ReedBed, -15 * side, -5, turn),
    ];
    let mut result = Vec::with_capacity(parts.len());
    for (preset, x, y, rotation) in parts {
        let anchor = offset(pier, x, y, turn);
        let (ax, ay) = building::center(anchor);
        if !area.region.contains(ax, ay)
            || !near_water(world, anchor.0.div_euclid(SUB), anchor.1.div_euclid(SUB))
        {
            return None;
        }
        let plan = Proposal::design(world, area, anchor, preset, rotation)?;
        let part = Proposal {
            preset,
            anchor,
            turn: rotation,
            plan,
            access: Plan::new(),
            habitat: None,
        };
        if result.iter().any(|other| batch::overlaps(&part, other)) {
            return None;
        }
        result.push(part);
    }
    Some(result)
}

pub struct FishingSearch {
    sites: Peekable<std::vec::IntoIter<Point>>,
    variant: usize,
    pub checked: usize,
    village: bool,
    trees: HashMap<Spot, bool>,
    best: Option<(u32, Vec<Proposal>)>,
}

impl FishingSearch {
    pub fn new(area: &ShoreArea) -> Self {
        Self {
            sites: centered_sites(area).peekable(),
            variant: 0,
            checked: 0,
            village: false,
            trees: HashMap::new(),
            best: None,
        }
    }

    pub fn village(area: &ShoreArea) -> Self {
        Self {
            village: true,
            ..Self::new(area)
        }
    }

    fn tree_cover(&mut self, world: &World, parts: &[Proposal]) -> Option<u32> {
        let bounds = parts
            .iter()
            .map(batch::footprint)
            .reduce(|a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            })
            .unwrap();
        let [left, top, right, bottom] = bounds;
        let map = &world.base.level;
        let mut score = 0;
        for y in
            (top.div_euclid(SUB) - 1).max(0)..=(bottom.div_euclid(SUB) + 1).min(map.h as i32 - 1)
        {
            for x in (left.div_euclid(SUB) - 1).max(0)
                ..=(right.div_euclid(SUB) + 1).min(map.w as i32 - 1)
            {
                let trunk = crate::import::trunk_cell(x, y);
                if !*self
                    .trees
                    .entry((x, y))
                    .or_insert_with(|| visible_tree(world, (x, y), trunk))
                {
                    continue;
                }
                if parts
                    .iter()
                    .any(|p| p.plan.contains_key(&trunk) || p.access.contains_key(&trunk))
                {
                    return None;
                }
                let inside = (left..right).contains(&trunk.0) && (top..bottom).contains(&trunk.1);
                score += if inside { 3 } else { 1 };
            }
        }
        Some(score)
    }

    pub fn step(
        &mut self,
        world: &World,
        area: &ShoreArea,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        self.search(world, area, false)
    }

    // A cooperating planner can reject a perfectly valid harbor because
    // its own elements do not fit. Resume at the next intact bank or mirror.
    pub(super) fn next_harbor(
        &mut self,
        world: &World,
        area: &ShoreArea,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        self.search(world, area, true)
    }

    fn search(
        &mut self,
        world: &World,
        area: &ShoreArea,
        yield_each: bool,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        // A centre may fall just inland or offshore on a sloping bank. Shift the
        // foot within its tile, rotate toward the water and mirror the work yard.
        const SHIFTS: [i32; 3] = [0, -SUB / 3, SUB / 3];
        let start = Instant::now();
        for i in 0..128 {
            if i > 0 && start.elapsed() >= Duration::from_millis(3) {
                break;
            }
            let Some(&[x, y]) = self.sites.peek() else {
                return self.best.take().map(|(_,parts)| Some(parts)).ok_or(if self.village {
                    "Här ryms ingen hel fiskeby. Markera en längre strand med ledig mark för hus och gångvägar."
                } else {
                    "Här ryms inget helt fiskeläge. Markera en längre strand med ledig mark och vatten."
                });
            };
            if self.variant == 0 {
                self.checked += 1;
                if !near_water(world, x as i32, y as i32) {
                    self.sites.next();
                    continue;
                }
            }
            let turn = (self.variant % 4) as i32;
            let side = [1, -1][(self.variant / 4) % 2];
            let shift = SHIFTS[(self.variant / 8) % SHIFTS.len()];
            // A village occupies several terrain tiles. Sliding the quay along
            // its bank can keep a doorstep off a trunk or an existing yard.
            let along_bank = SHIFTS[self.variant / (8 * SHIFTS.len())];
            self.variant += 1;
            if self.variant == SHIFTS.len() * 8 * if self.village { SHIFTS.len() } else { 1 } {
                self.sites.next();
                self.variant = 0;
            }
            let center = (x as i32 * SUB + SUB / 2, y as i32 * SUB + SUB / 2);
            let pier = offset(center, along_bank, shift, turn);
            if let Some(mut parts) = layout(world, area, pier, turn, side) {
                if self.village
                    && village::extend(world, area, pier, turn, side, &mut parts).is_none()
                {
                    continue;
                }
                if let Some(score) = self.tree_cover(world, &parts) {
                    if score == 0 || yield_each {
                        return Ok(Some(parts));
                    }
                    // Keep the best intact wooded bank as a fallback while looking for a clearing.
                    if self.best.as_ref().is_none_or(|(best, _)| score < *best) {
                        self.best = Some((score, parts));
                    }
                }
            }
        }
        Ok(None)
    }
}

// Match the jittered stems and bank clipping visible in the building viewport.
pub(super) fn visible_tree(world: &World, tile: Spot, trunk: Spot) -> bool {
    use crate::import::Terrain::{Forest, Jungle, Taiga, Tree};
    let (x, y) = building::center(trunk);
    let cell = world.cell(tile.0, tile.1);
    let kind = cell
        .biome
        .or_else(|| world.bank(x, y).map(|bank| bank.terrain))
        .or_else(|| world.base.imported.as_ref()?.at(tile.0, tile.1));
    if !matches!(kind, Some(Tree | Forest | Taiga | Jungle)) || world.build.get(0, trunk).is_some()
    {
        return false;
    }
    let camera = crate::view::Camera {
        scale: building::BUILD_ZOOM,
        voxel: true,
        ..Default::default()
    };
    crate::terrain::height(camera, eframe::egui::pos2(x, y), world) > world.surface(x, y).0 + 0.45
}

pub(super) fn plan_covers_tree(world: &World, plan: &Plan) -> bool {
    plan.keys().any(|&spot| {
        let tile = (spot.0.div_euclid(SUB), spot.1.div_euclid(SUB));
        crate::import::trunk_cell(tile.0, tile.1) == spot && visible_tree(world, tile, spot)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{interpret, Source};
    use std::sync::Arc;

    fn find(world: &World, area: &ShoreArea) -> Vec<Proposal> {
        let mut search = FishingSearch::new(area);
        loop {
            if let Some(parts) = search.step(world, area).unwrap() {
                return parts;
            }
        }
    }

    #[test]
    fn fishing_landing_prefers_the_clearing_and_preserves_wooded_banks() {
        use crate::import::{Swatch, Terrain};
        const FOREST: [u8; 3] = [40, 96, 47];
        const PLAIN: [u8; 3] = [148, 157, 94];
        let pixels = image::RgbaImage::from_fn(32, 22, |x, y| {
            if y > 10 {
                return image::Rgba([0; 4]);
            }
            let [r, g, b] = if x < 16 { FOREST } else { PLAIN };
            image::Rgba([r, g, b, 255])
        });
        let world = World::new(interpret(
            Arc::new(Source {
                name: "Skogsstrand".into(),
                original_size: [32, 22],
                image: pixels,
            }),
            vec![
                Swatch {
                    rgb: FOREST,
                    terrain: Terrain::Forest,
                },
                Swatch {
                    rgb: PLAIN,
                    terrain: Terrain::Plain,
                },
            ],
        ));
        for (right, open) in [(23, true), (11, false)] {
            let area = ShoreArea::rectangle([3, 6], [right, 15], &world).unwrap();
            let chosen = find(&world, &area);
            let score = FishingSearch::new(&area)
                .tree_cover(&world, &chosen)
                .expect("Ingen placerad del täcker en befintlig stam");
            assert_eq!(score == 0, open);
            assert_eq!(chosen[1].anchor, find(&world, &area)[1].anchor);
            assert!(pier_reaches_water(&world, chosen[1].anchor, chosen[1].turn));
        }
    }

    #[test]
    fn blocked_approach_rejects_the_entire_borgfors_harbor() {
        let (mut world, _) = crate::example::Scene::Borgfors.build();
        let area = ShoreArea::rectangle([495, 378], [512, 394], &world).unwrap();
        let parts = find(&world, &area);
        let pier = &parts[1];
        assert_eq!(pier.preset, Preset::Pier);
        let approach = offset(pier.anchor, 0, -4, pier.turn);
        let block = building::Settings {
            brush: building::Brush::Block,
            width: 1,
            ..Default::default()
        };
        let obstruct = building::design(&world, &block, approach, None).unwrap();
        world.place_stamp(&block, approach, obstruct, None);
        let before = world.build.cells().clone();
        let houses = world.houses.clone();
        assert!(!pier_approach_clear(&world, &area, pier.anchor, pier.turn));
        assert!(batch::apply_selected(&mut world, &area, parts).is_err());
        assert_eq!(world.build.cells(), &before);
        assert_eq!(world.houses, houses);
    }

    #[test]
    fn pier_and_door_face_the_water_on_all_four_banks() {
        for expected in 0..4 {
            let (nx, ny) = offset((0, 0), 0, 1, expected);
            let pixels = image::RgbaImage::from_fn(22, 22, |x, y| {
                if (x as i32 - 10) * nx + (y as i32 - 10) * ny > 0 {
                    image::Rgba([0, 0, 0, 0])
                } else {
                    image::Rgba([148, 157, 94, 255])
                }
            });
            let world = World::new(interpret(
                Arc::new(Source {
                    name: "Strand".into(),
                    original_size: [22, 22],
                    image: pixels,
                }),
                vec![],
            ));
            let area = ShoreArea::rectangle([6, 6], [14, 14], &world).unwrap();
            let parts = find(&world, &area);
            let [shed, pier, cargo, reeds] = parts.as_slice() else {
                panic!("Fyra strandobjekt")
            };
            assert_eq!(
                [shed.preset, pier.preset, cargo.preset, reeds.preset],
                [
                    Preset::Boathouse,
                    Preset::Pier,
                    Preset::Crates,
                    Preset::ReedBed
                ]
            );
            assert_eq!(pier.turn, expected);
            assert_eq!(shed.turn, (expected + 1) % 4);
            assert!(pier_reaches_water(&world, pier.anchor, expected));
            assert!(!pier_reaches_water(&world, pier.anchor, expected + 2));
            assert!(parts.iter().all(|part| part.valid_for(&world, &area)));
        }
    }
}
