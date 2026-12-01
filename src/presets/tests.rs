use super::Preset;
use crate::{
    building::{self, offset, Brush, Material, Settings},
    import::{self, ImportRules, Source},
    project,
    view::Camera,
    world::World,
};
use std::sync::Arc;

fn village_lot() -> World {
    let source = Source {
        name: "Bytomt".into(),
        original_size: [32, 24],
        image: image::RgbaImage::from_pixel(32, 24, image::Rgba([148, 157, 94, 255])),
    };
    World::new(import::interpret_with(
        Arc::new(source),
        vec![],
        ImportRules::Biomes,
    ))
}

#[test]
fn village_objects_rotate_over_a_path_and_reopen_on_an_older_import() {
    let start = (96, 96);
    let dest = (150, 130);
    let road = Settings {
        brush: Brush::Road,
        width: 4,
        ..Default::default()
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Smedbyn.voxmap");
    for preset in [
        Preset::TimberHall,
        Preset::Smithy,
        Preset::WattleFence,
        Preset::ReedBed,
        Preset::ShoreStone,
        Preset::FisherCottage,
    ] {
        let mut world = village_lot();
        let settings = Settings {
            brush: Brush::Library,
            preset,
            ..Default::default()
        };
        let paving = building::design(&world, &road, start, Some((54, 96))).unwrap();
        world.place_stamp(&road, start, paving, None);
        let street = world.build.cells().clone();
        let stamp = building::design(&world, &settings, start, None).unwrap();
        assert!(!stamp.is_empty() && stamp.values().flatten().all(|c| c.valid()));
        if preset == Preset::ShoreStone {
            assert_eq!(stamp.len(), 72);
            let colors: std::collections::BTreeSet<_> = stamp
                .values()
                .flatten()
                .flat_map(|c| [c.side.rgb(), c.cap.rgb()])
                .collect();
            assert_eq!(
                colors,
                [[109, 106, 103], [143, 139, 132], [178, 173, 164]].into()
            );
            let volume: usize = stamp
                .values()
                .flatten()
                .map(|c| usize::from(c.top - c.bottom))
                .sum();
            assert_eq!(volume, 326);
            assert_eq!(
                stamp.values().flatten().filter(|c| c.bottom > 0).count(),
                20
            );
        }
        let place = world.place_stamp(&settings, start, stamp.clone(), None);
        let id = *world.houses.keys().next().unwrap();
        let before = world.build.cells().clone();
        for turn in 1..=3 {
            let movement = world.edit_house(id, dest, turn, false).unwrap().unwrap();
            let floor = if preset == Preset::ReedBed {
                building::FOLLOW
            } else {
                world.houses[&id].floor
            };
            for (&(x, y), c) in &stamp {
                let pos = offset(dest, x - start.0, y - start.1, turn);
                let cell = world.build.get(0, pos).unwrap();
                assert_eq!(
                    cell,
                    building::Column {
                        owner: id,
                        floor,
                        ..c.unwrap()
                    }
                );
            }
            assert_eq!(world.build.get(0, start), street.get(&start).copied());
            world.replay(&movement, false);
            assert_eq!(world.build.cells(), &before);
        }
        project::save(&path, &world, Camera::default()).unwrap();
        let (loaded, _) = project::load(&path, world.base.clone()).unwrap();
        assert_eq!(loaded.houses, world.houses);
        assert_eq!(loaded.build.cells(), world.build.cells());
        let mut data: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(data["source"], "kartbild/v2");
        let version = match preset {
            Preset::FisherCottage => 14,
            Preset::ShoreStone => 12,
            _ => 11,
        };
        assert_eq!(data["version"], version);
        data["version"] = (version - 1).into();
        std::fs::write(&path, data.to_string()).unwrap();
        assert!(project::load(&path, world.base.clone()).is_err());
        world.replay(&place, false);
        assert_eq!(world.build.cells(), &street);
        world.replay(&place, true);
        assert_eq!(world.build.cells(), &before);
    }
}

#[test]
fn fisher_cottage_keeps_its_threshold_roof_and_flue_when_turned() {
    let preset = Preset::FisherCottage;
    assert!(preset.is_building());
    for turn in 0..4 {
        let mut plan = building::Plan::new();
        let anchor = (80, 80);
        preset.stamp(&mut plan, anchor, turn, 0);
        let cell = |x, y| plan[&offset(anchor, x, y, turn)].unwrap();
        for x in -1..=1 {
            let door = cell(x, 4);
            assert_eq!((door.bottom, door.side), (0, Material::Door));
        }
        assert_eq!(cell(4, 4).side, Material::Glass);
        assert_eq!([5, 6, 7].map(|y| cell(0, y).top), [6, 4, 2]);
        assert!(!plan.contains_key(&offset(anchor, 0, 8, turn)));
        let ridge = cell(0, 0);
        let eave = cell(8, 0);
        assert_eq!((ridge.cap, eave.cap), (Material::Slate, Material::Slate));
        assert!(ridge.top > eave.top && eave.bottom > 0);
        let rim = cell(1, -3);
        let flue = cell(2, -3);
        assert_eq!((rim.side, flue.cap), (Material::Tile, Material::Coal));
        assert!(rim.top > flue.top && flue.top > ridge.top);
    }
}

#[test]
fn a_hand_placed_wicker_block_requires_the_same_format_as_the_fence() {
    let mut world = village_lot();
    let at = (64, 64);
    let block = Settings {
        brush: Brush::Block,
        width: 1,
        material: Material::Wicker,
        ..Default::default()
    };
    let plan = building::design(&world, &block, at, None).unwrap();
    world.place_stamp(&block, at, plan, None);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Flätverk.voxmap");
    project::save(&path, &world, Camera::default()).unwrap();
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(data["version"], 11);
    let (copy, _) = project::load(&path, world.base.clone()).unwrap();
    assert_eq!(copy.build.cells(), world.build.cells());
    data["version"] = 10.into();
    std::fs::write(&path, data.to_string()).unwrap();
    assert!(project::load(&path, world.base.clone()).is_err());
}

#[test]
fn library_objects_fit_the_footprints_used_to_select_move_and_delete_them() {
    let mut seen = Vec::new();
    for (_, group) in Preset::GROUPS {
        for &preset in group {
            assert!(
                !seen.contains(&preset),
                "duplicate catalog entry {preset:?}"
            );
            seen.push(preset);
            let mut stamp = building::Plan::new();
            preset.stamp(&mut stamp, (0, 0), 0, 16);
            assert!(!stamp.is_empty(), "empty stamp {preset:?}");
            let (half_width, _) = preset.extent();
            for ((x, y), col) in stamp {
                assert!(
                    x.abs() <= half_width && preset.depth_range().contains(&y),
                    "{preset:?} has an uneditable cell at ({x}, {y})"
                );
                assert!(
                    col.is_some_and(|c| c.valid()),
                    "invalid column in {preset:?}"
                );
            }
        }
    }
}
