use super::{Proposal, ShoreArea};
use crate::{
    building::{offset, Plan, Spot},
    presets::Preset,
    world::{Command, World},
};

#[cfg(test)]
mod access_tests;

// The inspector and house moves use the full rectangular footprint, including gaps in the model.
pub(super) fn footprint(part: &Proposal) -> [i32; 4] {
    footprint_at(part.preset, part.anchor, part.turn)
}

pub(super) fn footprint_at(preset: Preset, anchor: Spot, turn: i32) -> [i32; 4] {
    let width = preset.extent().0;
    let depth = preset.depth_range();
    let a = offset(anchor, -width, *depth.start(), turn);
    let b = offset(anchor, width, *depth.end(), turn);
    [
        a.0.min(b.0),
        a.1.min(b.1),
        a.0.max(b.0) + 1,
        a.1.max(b.1) + 1,
    ]
}

pub(super) fn overlaps(a: &Proposal, b: &Proposal) -> bool {
    rects_overlap(footprint(a), footprint(b))
}

pub(super) fn rects_overlap([left, top, right, bottom]: [i32; 4], [x, y, r, b]: [i32; 4]) -> bool {
    left < r && x < right && top < b && y < bottom
}

pub fn apply_selected(
    world: &mut World,
    area: &ShoreArea,
    parts: Vec<Proposal>,
) -> Result<Command, &'static str> {
    if parts.is_empty() {
        return Err("Välj minst ett objekt att placera.");
    }
    if parts.len() > (u32::MAX as usize).saturating_sub(world.houses.len()) {
        return Err("Det finns inga lediga objektnummer för hela förslaget.");
    }
    let footprints: Vec<_> = parts.iter().map(footprint).collect();
    let mut paths = Plan::new();
    for (i, part) in parts.iter().enumerate() {
        if !part.valid_for(world, area) {
            return Err("Tomten har ändrats. Skapa ett nytt förslag.");
        }
        if parts[..i].iter().any(|other| overlaps(other, part)) {
            return Err("Förslagets objekt överlappar. Skapa ett nytt förslag.");
        }
        if !super::village::valid_access(world, area, &part.access) {
            return Err("Gångvägen har ändrats. Skapa ett nytt förslag.");
        }
        for (&(x, y), &column) in &part.access {
            if footprints.iter().any(|&[left, top, right, bottom]| {
                (left..right).contains(&x) && (top..bottom).contains(&y)
            }) {
                return Err("Gångvägen går genom en vald tomt. Skapa ett nytt förslag.");
            }
            if paths
                .insert((x, y), column)
                .is_some_and(|old| old != column)
            {
                return Err("Gångvägarna har olika underlag. Skapa ett nytt förslag.");
            }
        }
    }
    if !paths.is_empty()
        && parts
            .iter()
            .any(|part| part.preset == Preset::Pier && !super::village::dock_reachable(world, part))
    {
        return Err("Gångvägen når inte längre bryggans nivå. Skapa ett nytt förslag.");
    }
    Ok(world.place_preset_group(
        parts
            .into_iter()
            .map(|p| (p.preset, p.anchor, p.turn, p.plan)),
        paths,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{building::SUB, example::Scene, presets::Preset, project};

    fn pair(world: &World, area: &ShoreArea) -> Vec<Proposal> {
        let mut parts = Vec::new();
        for preset in [Preset::Boathouse, Preset::ShoreStone] {
            'search: for y in 378..395 {
                for x in 495..513 {
                    if !crate::shore::near_water(world, x, y) {
                        continue;
                    }
                    let anchor = (x * SUB + SUB / 2, y * SUB + SUB / 2);
                    if let Some(plan) = Proposal::design(world, area, anchor, preset, 0) {
                        let p = Proposal {
                            preset,
                            anchor,
                            turn: 0,
                            plan,
                            access: Plan::new(),
                            habitat: None,
                        };
                        if p.valid_for(world, area)
                            && parts.iter().all(|other| !overlaps(other, &p))
                        {
                            parts.push(p);
                            break 'search;
                        }
                    }
                }
            }
        }
        assert_eq!(parts.len(), 2);
        parts
    }

    #[test]
    fn reserved_footprints_include_empty_reed_edges_and_rotate_with_the_pier() {
        let reeds = |x| {
            let mut plan = crate::building::Plan::new();
            let anchor = (x, 20);
            Preset::ReedBed.stamp(&mut plan, anchor, 0, 0);
            Proposal {
                preset: Preset::ReedBed,
                anchor,
                turn: 0,
                plan,
                access: Plan::new(),
                habitat: None,
            }
        };
        let a = reeds(20);
        let b = reeds(32);
        assert!(a.plan.keys().all(|p| !b.plan.contains_key(p)));
        assert!(overlaps(&a, &b));
        assert!(!overlaps(&a, &reeds(33)));
        assert_eq!(
            footprint_at(Preset::Pier, (100, 200), 1),
            [83, 196, 103, 205]
        );
    }

    #[test]
    fn rejected_batch_preserves_all_cells_houses_and_generation() {
        let (mut world, _) = Scene::Borgfors.build();
        let area = ShoreArea::rectangle([495, 378], [512, 394], &world).unwrap();
        let parts = pair(&world, &area);
        let first = &parts[0];
        let duplicate = Proposal {
            preset: first.preset,
            anchor: first.anchor,
            turn: first.turn,
            plan: first.plan.clone(),
            access: first.access.clone(),
            habitat: None,
        };
        let before = world.build.generation;
        let mut duplicate_parts = pair(&world, &area);
        duplicate_parts.push(duplicate);
        assert!(apply_selected(&mut world, &area, Vec::new()).is_err());
        assert!(apply_selected(&mut world, &area, duplicate_parts).is_err());
        assert_eq!(world.build.generation, before);
        let (&spot, &stone) = parts[1].plan.first_key_value().unwrap();
        world.build.apply([(spot, stone)].into_iter().collect());
        let cells = world.build.cells().clone();
        let houses = world.houses.clone();
        let generation = world.build.generation;
        assert!(apply_selected(&mut world, &area, parts).is_err());
        assert_eq!(world.build.cells(), &cells);
        assert_eq!(world.houses, houses);
        assert_eq!(world.build.generation, generation);
    }

    #[test]
    fn approved_batch_has_one_replay_and_independent_objects_after_reopening() {
        let (mut world, camera) = Scene::Borgfors.build();
        let area = ShoreArea::rectangle([495, 378], [512, 394], &world).unwrap();
        let parts = pair(&world, &area);
        let before_cells = world.build.cells().clone();
        let before_houses = world.houses.clone();
        let generation = world.build.generation;
        let cmd = apply_selected(&mut world, &area, parts).unwrap();
        assert_eq!(world.build.generation, generation + 1);
        let after_cells = world.build.cells().clone();
        let after_houses = world.houses.clone();
        assert_eq!(after_houses.len(), before_houses.len() + 2);
        world.replay(&cmd, false);
        assert_eq!(world.houses, before_houses);
        assert_eq!(world.build.cells(), &before_cells);
        world.replay(&cmd, true);
        assert_eq!(world.houses, after_houses);
        assert_eq!(world.build.cells(), &after_cells);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Strandgrupp.voxmap");
        project::save(&path, &world, camera).unwrap();
        let (mut reopened, _) = project::load(&path, world.base.clone()).unwrap();
        assert_eq!(reopened.houses, after_houses);
        assert_eq!(reopened.build.cells(), &after_cells);
        for (&id, house) in after_houses
            .iter()
            .filter(|(id, _)| !before_houses.contains_key(id))
        {
            let edit = reopened
                .edit_house(id, house.door, house.turn + 2, false)
                .unwrap()
                .unwrap();
            assert_eq!(reopened.houses[&id].turn, (house.turn + 2) % 4);
            assert!(reopened
                .houses
                .iter()
                .all(|(k, h)| *k == id || h == &after_houses[k]));
            reopened.replay(&edit, false);
            assert_eq!(reopened.build.cells(), &after_cells);
        }
    }
}
