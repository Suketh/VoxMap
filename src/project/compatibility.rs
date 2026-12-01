use super::*;
use crate::{
    building::{self, Brush, HouseKind, Settings, VillageStyle, SUB},
    presets::Preset,
};

fn fingerprint(b: &Base) -> u64 {
    b.level
        .cells
        .iter()
        .flat_map(|c| {
            [
                c.height,
                c.coverage,
                c.rgb[0],
                c.rgb[1],
                c.rgb[2],
                c.lake as u8,
            ]
        })
        .fold(0xcbf29ce484222325u64, |h, n| {
            (h ^ u64::from(n)).wrapping_mul(0x100000001b3)
        })
}

#[test]
fn fork_world_keeps_its_original_coast_hut_and_heading_when_extended() {
    // Written by the unmodified project writer at bjornkindstrom/vidare-v0.3 (e6d2586).
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/project/fixtures/fork-hydda.voxmap");
    let upstream = Base::from_seed(84219, false);
    let (mut world, camera) = load(&source, upstream.clone()).unwrap();
    assert_eq!(fingerprint(&world.base), 0x505593f0a8f45c62);
    assert_ne!(fingerprint(&upstream), fingerprint(&world.base));
    assert_eq!(camera.turn, 115.);
    let hut = &world.houses[&1];
    assert_eq!(
        (hut.kind, hut.style),
        (HouseKind::Hut, VillageStyle::Nordic)
    );

    let settings = Settings {
        brush: Brush::Library,
        preset: Preset::FisherCottage,
        ..Default::default()
    };
    let spot = (516 * SUB, 384 * SUB);
    let plan = building::design(&world, &settings, spot, None).unwrap();
    world.place_stamp(&settings, spot, plan, None);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Tillsammans.voxmap");
    save(&path, &world, camera).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], 15);
    assert_eq!(json["source"], "landskap/fork-v1");
    let (copy, reopened) = load(&path, upstream).unwrap();
    assert_eq!(reopened, camera);
    assert_eq!(copy.build.cells(), world.build.cells());
    assert_eq!(copy.houses, world.houses);
    assert_eq!(fingerprint(&copy.base), fingerprint(&world.base));
    if let Some(dir) = std::env::var_os("VOXMAP_PREVIEW_DIR") {
        use eframe::egui::{pos2, Rect};
        let focus = pos2(514.0, 384.0);
        let mut view = reopened;
        let viewport = Rect::from_min_max(pos2(0.0, 0.0), pos2(1068.0, 700.0));
        view.pin(
            viewport,
            viewport.center(),
            focus,
            copy.surface(focus.x, focus.y).0 + 1.5,
        );
        save(
            &Path::new(&dir).join("Hyddan-och-fiskarstugan.voxmap"),
            &copy,
            view,
        )
        .unwrap();
    }
}

#[test]
fn legacy_upstream_seed_and_default_heading_keep_their_original_format() {
    let source = Base::from_seed(84219, false);
    let world = World::new(source);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Original.voxmap");
    save(&path, &world, Camera::default()).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], 5);
    assert_eq!(json["source"], "landskap/v1");
    assert!(json["camera"].get("turn").is_none());
    let (copy, reopened) = load(&path, Base::from_fork_seed(84219, false)).unwrap();
    assert!(!copy.base.fork_coast);
    assert_eq!(reopened.turn, crate::view::SKEW);
}

#[test]
fn fork_polar_world_keeps_its_shore_road_and_editable_torch() {
    // Written by Björn's writer at ebec4ea. The fingerprint was measured in the fork.
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/project/fixtures/fork-polarvag.voxmap");
    let upstream = Base::from_seed(84219, true);
    let (mut world, camera) = load(&path, upstream.clone()).unwrap();
    assert!(world.base.fork_coast && world.base.polar);
    assert_eq!(fingerprint(&world.base), 0x41e2f904201c3761);
    assert_eq!(world.houses[&1].preset, Some(Preset::Torch));
    assert_eq!(world.roads.len(), 1);
    let spot = (519 * SUB, 384 * SUB);
    let settings = Settings {
        brush: Brush::Library,
        preset: Preset::FisherCottage,
        ..Default::default()
    };
    let plan = building::design(&world, &settings, spot, None).unwrap();
    world.place_stamp(&settings, spot, plan, None);
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("Polarkust.voxmap");
    save(&output, &world, camera).unwrap();
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(&output).unwrap()).unwrap();
    assert_eq!(file["version"], 16);
    assert_eq!(file["source"], "landskap/fork-v2");
    let (reopened, cam) = load(&output, upstream).unwrap();
    assert_eq!(cam, camera);
    assert_eq!(reopened.roads, world.roads);
    assert_eq!(reopened.houses, world.houses);
    assert_eq!(reopened.build.cells(), world.build.cells());
    assert_eq!(fingerprint(&reopened.base), fingerprint(&world.base));
}

#[test]
fn borgfors_fishing_village_keeps_its_names_views_and_coast_after_placing_a_fork_asset() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Borgfors-fiskeby.voxmap");
    let (mut world, camera) = load(&path, Base::from_seed(84219, true)).unwrap();
    let base = world.base.clone();
    assert!(base.polar && !base.fork_coast);
    let houses = world.houses.clone();
    let spot = (537 * SUB, 381 * SUB);
    let settings = Settings {
        brush: Brush::Library,
        preset: Preset::Torch,
        ..Default::default()
    };
    let plan = building::design(&world, &settings, spot, None).unwrap();
    let command = world.place_stamp(&settings, spot, plan, None);
    assert_eq!(world.houses.len(), houses.len() + 1);
    world.replay(&command, false);
    assert_eq!(world.houses, houses);
    world.replay(&command, true);
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("Borgfors.voxmap");
    save(&copy, &world, camera).unwrap();
    let (back, cam) = load(&copy, base).unwrap();
    assert_eq!(back.villages, world.villages);
    assert_eq!(back.bookmarks, world.bookmarks);
    assert_eq!(back.houses, world.houses);
    assert_eq!(back.build.cells(), world.build.cells());
    assert_eq!(camera, cam);
    assert!(!back.base.fork_coast);
}

#[test]
fn background_snapshot_matches_manual_save_even_after_further_edits() {
    let (mut world, camera) = crate::reference_map::build();
    let dir = tempfile::tempdir().unwrap();
    let manual = dir.path().join("Manuell.voxmap");
    let recovery = dir.path().join("Återställning.voxmap");
    save(&manual, &world, camera).unwrap();
    let snapshot = Snapshot::capture(&world, camera);

    let id = *world.houses.keys().next().unwrap();
    world.delete_house(id).unwrap();
    world.name = Some("Ett senare kartnamn".into());
    world.bookmarks.clear();
    world.roads.clear();
    drop(world);

    let thread_output = recovery.clone();
    std::thread::spawn(move || snapshot.save(&thread_output).map_err(|e| e.to_string()))
        .join()
        .unwrap()
        .unwrap();
    assert_eq!(
        std::fs::read(manual).unwrap(),
        std::fs::read(recovery).unwrap()
    );
}
