use super::{Region, RegionKind};
use crate::{
    building::{Plan, SUB},
    presets::Preset,
    project,
    world::Base,
};
use std::{fs, path::Path};

fn reserve(border: Vec<[u32; 2]>) -> Region {
    Region {
        name: "Strandängen".into(),
        kind: RegionKind::Reserve,
        border,
    }
}

#[test]
fn protected_footprints_handle_concavity_crossings_and_shared_edges() {
    let bank = reserve(vec![
        [2, 2],
        [8, 2],
        [8, 8],
        [6, 8],
        [6, 4],
        [4, 4],
        [4, 8],
        [2, 8],
    ]);
    let hits = |min: [i32; 2], max: [i32; 2]| bank.intersects_build_box(min, max);
    assert!(!hits([4 * SUB + 1, 5 * SUB], [6 * SUB - 1, 7 * SUB])); // inside the open notch
    assert!(hits([3 * SUB, 3 * SUB], [3 * SUB + 1, 3 * SUB + 1])); // entirely protected
    assert!(hits([SUB, SUB], [9 * SUB, 9 * SUB])); // entire reserve inside box
    assert!(hits([SUB, 5 * SUB], [9 * SUB, 6 * SUB])); // all corners outside
    assert!(hits([8 * SUB, 3 * SUB], [9 * SUB, 4 * SUB])); // shared edge
    assert!(hits([8 * SUB, 8 * SUB], [9 * SUB, 9 * SUB])); // one shared point
    assert!(!hits([8 * SUB + 1, 3 * SUB], [9 * SUB, 4 * SUB]));
    assert!(!hits([2 * SUB, 2 * SUB], [2 * SUB, 3 * SUB])); // zero occupied cells

    let at_map_edge = reserve(vec![[0, 0], [1, 0], [1, 1], [0, 1]]);
    assert!(at_map_edge.intersects_build_box([-SUB, 1], [0, 2]));
    assert!(!at_map_edge.intersects_build_box([-SUB, 1], [-1, 2]));
}

#[test]
fn rotating_a_real_boathouse_can_clear_a_protected_border() {
    let bank = reserve(vec![[10, 10], [12, 10], [12, 12], [10, 12]]);
    let crosses = |turn| {
        let mut plan = Plan::new();
        Preset::Boathouse.stamp(&mut plan, (10 * SUB - 8, 11 * SUB), turn, 0);
        let mut min = [i32::MAX; 2];
        let mut max = [i32::MIN; 2];
        for &(x, y) in plan.keys() {
            min = [min[0].min(x), min[1].min(y)];
            max = [max[0].max(x + 1), max[1].max(y + 1)];
        }
        bank.intersects_build_box(min, max)
    };
    assert!(crosses(0) && crosses(2));
    assert!(!crosses(1) && !crosses(3));
}

#[test]
fn reserve_roundtrips_upgrades_only_while_present_and_replays_in_region_history() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Provkarta.voxmap");
    let (mut world, camera) = project::load(&source, Base::bellaria()).unwrap();
    let protected = reserve(vec![[10, 10], [40, 10], [40, 40], [10, 40]]);
    let district = Region {
        kind: RegionKind::District,
        ..protected.clone()
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Åstranden.voxmap");
    let contents =
        || serde_json::from_slice::<serde_json::Value>(&fs::read(&path).unwrap()).unwrap();
    world.edit_region(None, district.clone()).unwrap();
    let change = world
        .edit_region(Some(0), protected.clone())
        .unwrap()
        .unwrap();
    project::save(&path, &world, camera).unwrap();
    let mut json = contents();
    assert_eq!(json["version"], 13);
    let (copy, _) = project::load(&path, world.base.clone()).unwrap();
    assert_eq!(copy.regions, world.regions);
    json["version"] = 12.into();
    fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    assert!(project::load(&path, world.base.clone()).is_err());

    world.replay(&change, false);
    assert_eq!(world.regions, [district]);
    project::save(&path, &world, camera).unwrap();
    assert_eq!(contents()["version"], 10);
    let (copy, _) = project::load(&path, world.base.clone()).unwrap();
    assert_eq!(copy.regions, world.regions);
    world.replay(&change, true);
    assert_eq!(world.regions, [protected]);
    project::save(&path, &world, camera).unwrap();
    assert_eq!(contents()["version"], 13);
}
