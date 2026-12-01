use super::{batch, fishing::plan_covers_tree, reserved, Proposal, ShoreArea};
use crate::{
    building::{self, offset, Plan, Spot},
    presets::Preset,
    world::World,
};

// The timber hall's stairs rise three height sixteenths per building cell.
const STEP: f32 = 3. / 16.;

fn ground(world: &World, spot: Spot) -> f32 {
    let (x, y) = building::center(spot);
    world.surface(x, y).0
}

pub(super) fn valid_access(world: &World, area: &ShoreArea, plan: &Plan) -> bool {
    plan.iter().all(|(&(x, y), &column)| {
        let min = [x, y];
        let max = [x + 1, y + 1];
        column == Some(building::road_column((x, y)))
            && world.build.get(0, (x, y)).is_none()
            && area.region.encloses_build_box(min, max)
            && !reserved(world, min, max)
            && building::dry(world, (x, y))
    }) && !plan_covers_tree(world, plan)
        && plan.keys().all(|&(x, y)| {
            let from = ground(world, (x, y));
            [(x + 1, y), (x, y + 1)]
                .into_iter()
                .all(|to| !plan.contains_key(&to) || (ground(world, to) - from).abs() <= STEP)
        })
}

fn meets_step(world: &World, plan: &Plan, step: Spot, street: Spot, max_rise: f32) -> bool {
    plan.get(&step)
        .copied()
        .flatten()
        .is_some_and(|step_column| {
            let street_z = building::road_column(street).heights(ground(world, street))[2];
            let step_z = step_column.heights(ground(world, step))[2];
            (step_z - street_z).abs() <= max_rise
        })
}

fn front_door(preset: Preset) -> Option<Spot> {
    let x = match preset {
        Preset::FisherCottage => 0,
        Preset::TimberHall => 5,
        _ => return None,
    };
    Some((x, preset.extent().1 + 1))
}

pub(super) fn doorstep_reachable(world: &World, part: &Proposal) -> bool {
    let Some((x, y)) = front_door(part.preset) else {
        return true;
    };
    let outside = offset(part.anchor, x, y, part.turn);
    let step = offset(part.anchor, x, y - 1, part.turn);
    part.access.contains_key(&outside) && meets_step(world, &part.plan, step, outside, STEP)
}

pub(super) fn dock_reachable(world: &World, pier: &Proposal) -> bool {
    // The timber deck itself is eight sixteenths high above its fixed datum.
    meets_step(
        world,
        &pier.plan,
        offset(pier.anchor, 0, -2, pier.turn),
        offset(pier.anchor, 0, -3, pier.turn),
        8. / 16.,
    )
}

// The path brush is three cells wide. Each orthogonal segment includes a
// one-cell cap, so its last row meets the steps without overlapping the lot.
fn path(waypoints: &[Spot]) -> Plan {
    let mut result = Plan::new();
    for segment in waypoints.windows(2) {
        let [(ax, ay), (bx, by)] = [segment[0], segment[1]];
        debug_assert!(ax == bx || ay == by);
        for y in ay.min(by) - 1..=ay.max(by) + 1 {
            for x in ax.min(bx) - 1..=ax.max(bx) + 1 {
                result.insert((x, y), Some(building::road_column((x, y))));
            }
        }
    }
    result
}

pub(super) fn extend(
    world: &World,
    area: &ShoreArea,
    pier: Spot,
    turn: i32,
    side: i32,
    parts: &mut Vec<Proposal>,
) -> Option<()> {
    // In the pier's frame +Y is offshore. Bend the shared lane around the
    // boathouse and cargo yard, then turn each front gable toward the lane.
    let lane = 25 * side;
    let dock = parts.iter().find(|part| part.preset == Preset::Pier)?;
    if !dock_reachable(world, dock) {
        return None;
    }
    for (preset, flank, y) in [
        (Preset::FisherCottage, -side, -42),
        (Preset::TimberHall, side, -35),
    ] {
        let rotation = (turn + if flank == 1 { 1 } else { 3 }) % 4;
        let (door_x, first_outside) = front_door(preset)?;
        let outside = offset(pier, lane + 6 * flank, y, turn);
        let anchor = offset(outside, -door_x, -first_outside, rotation);
        let plan = Proposal::design(world, area, anchor, preset, rotation)?;
        let road_end = offset(outside, 0, 1, rotation);
        let access = path(&[
            offset(pier, 0, -4, turn),
            offset(pier, lane, -4, turn),
            offset(pier, lane, y, turn),
            road_end,
        ]);
        let house = Proposal {
            preset,
            anchor,
            turn: rotation,
            plan,
            access,
            habitat: None,
        };
        if !doorstep_reachable(world, &house)
            || parts.iter().any(|p| batch::overlaps(p, &house))
            || !valid_access(world, area, &house.access)
        {
            return None;
        }
        parts.push(house);
    }

    let footprints: Vec<_> = parts.iter().map(batch::footprint).collect();
    if parts.iter().any(|p| {
        p.access.keys().any(|&(x, y)| {
            footprints.iter().any(|&[left, top, right, bottom]| {
                (left..right).contains(&x) && (top..bottom).contains(&y)
            })
        })
    }) {
        return None;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        example::Scene,
        shore::fishing::{pier_reaches_water, FishingSearch},
    };
    use std::collections::{HashSet, VecDeque};

    fn find(world: &World, area: &ShoreArea) -> Vec<Proposal> {
        let mut search = FishingSearch::village(area);
        loop {
            if let Some(parts) = search.step(world, area).unwrap() {
                return parts;
            }
        }
    }

    #[test]
    fn route_rechecks_relief_water_trunks_reserves_and_selection_boundaries() {
        use crate::{
            atlas::RegionKind,
            building::SUB,
            import::{self, Source, Swatch, Terrain},
            world::{Edit, MAX_HEIGHT},
        };
        use std::sync::Arc;
        const RGB: [u8; 3] = [148, 157, 94];
        let base = import::interpret(
            Arc::new(Source {
                name: "Strandäng".into(),
                original_size: [12, 12],
                image: image::RgbaImage::from_pixel(
                    12,
                    12,
                    image::Rgba([RGB[0], RGB[1], RGB[2], 255]),
                ),
            }),
            vec![Swatch {
                rgb: RGB,
                terrain: Terrain::Plain,
            }],
        );
        let mut world = World::new(base);
        let area = ShoreArea::rectangle([1, 1], [10, 10], &world).unwrap();
        let trunk = import::trunk_cell(6, 5);
        let access = path(&[(3 * SUB, trunk.1), (9 * SUB, trunk.1)]);
        assert!(valid_access(&world, &area, &access));
        let i = 5 * world.base.level.w + 6;
        let original = Edit::from(world.cell(6, 5));
        for edit in [
            Edit {
                height: MAX_HEIGHT,
                ..original
            },
            Edit {
                lake: true,
                ..original
            },
            Edit {
                biome: Some(Terrain::Tree),
                ..original
            },
        ] {
            world.set(i, Some(edit));
            assert!(!valid_access(&world, &area, &access), "{edit:?}");
            world.set(i, None);
        }
        let cropped = ShoreArea::rectangle([1, 1], [7, 10], &world).unwrap();
        assert!(!valid_access(&world, &cropped, &access));
        let mut reserve = ShoreArea::rectangle([6, 5], [6, 5], &world).unwrap().region;
        reserve.kind = RegionKind::Reserve;
        world.edit_region(None, reserve).unwrap();
        assert!(!valid_access(&world, &area, &access));
    }

    #[test]
    fn borgfors_village_has_a_separate_continuous_route_from_each_door_to_the_pier() {
        let (world, _) = Scene::Borgfors.build();
        let area = ShoreArea::rectangle([506, 377], [535, 396], &world).unwrap();
        let parts = find(&world, &area);
        assert_eq!(parts.len(), 6);
        let pier = parts.iter().find(|p| p.preset == Preset::Pier).unwrap();
        assert!(pier_reaches_water(&world, pier.anchor, pier.turn));
        let landing = offset(pier.anchor, 0, -3, pier.turn);
        for (preset, door_x, wall_y) in [(Preset::FisherCottage, 0, 4), (Preset::TimberHall, 5, 8)]
        {
            let house = parts.iter().find(|p| p.preset == preset).unwrap();
            let doorway = offset(house.anchor, door_x, wall_y, house.turn);
            assert_eq!(house.plan[&doorway].unwrap().side, building::Material::Door);
            for y in wall_y + 1..=preset.extent().1 {
                let step = offset(house.anchor, door_x, y, house.turn);
                assert_eq!(house.plan[&step].unwrap().cap, building::Material::Granite);
            }
            let door = offset(house.anchor, door_x, preset.extent().1 + 1, house.turn);
            assert!(house.access.contains_key(&door));
            assert!(doorstep_reachable(&world, house));
            assert!(valid_access(&world, &area, &house.access));
            let mut seen = HashSet::from([door]);
            let mut queue = VecDeque::from([door]);
            while let Some((x, y)) = queue.pop_front() {
                for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if house.access.contains_key(&next) && seen.insert(next) {
                        queue.push_back(next);
                    }
                }
            }
            assert!(seen.contains(&landing));
            assert_eq!(seen.len(), house.access.len());
            assert!(!plan_covers_tree(&world, &house.plan));
            assert!(parts.iter().all(|p| {
                let [left, top, right, bottom] = batch::footprint(p);
                house
                    .access
                    .keys()
                    .all(|&(x, y)| !(left..right).contains(&x) || !(top..bottom).contains(&y))
            }));
        }
        let repeated = find(&world, &area);
        assert!(parts.iter().zip(repeated).all(|(a, b)| {
            (a.preset, a.anchor, a.turn, &a.access) == (b.preset, b.anchor, b.turn, &b.access)
        }));
    }
}
