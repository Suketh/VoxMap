use super::*;
use crate::{
    building::{self, Brush, HouseKind, Settings, VillageStyle, SUB},
    presets::Preset,
};

#[test]
fn fork_world_keeps_its_original_coast_hut_and_heading_when_extended() {
    // Written by the unmodified project writer at bjornkindstrom/vidare-v0.3 (e6d2586).
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/project/fixtures/fork-hydda.voxmap");
    let upstream = Base::from_seed(84219, false);
    let (mut world, camera) = load(&source, upstream.clone()).unwrap();
    let fingerprint = |b: &Base| {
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
    };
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
    let (copy, reopened) = load(&path, Base::from_fork_seed(84219)).unwrap();
    assert!(!copy.base.fork_coast);
    assert_eq!(reopened.turn, crate::view::SKEW);
}
