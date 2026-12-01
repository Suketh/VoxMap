use super::*;
use crate::presets::Preset;
use std::{
    fs,
    path::Path,
    process,
    time::{Duration, Instant},
};

const CHILD_ROOT: &str = "VOXMAP_TEST_CRASH_ROOT";
const RESTART: &str = "VOXMAP_TEST_CRASH_AFTER_RESTORE";
const CRASH_CODE: i32 = 42;
const FORGE: Spot = (80, 420);
const ROAD: [Spot; 2] = [(128, 430), (200, 430)];

fn open_editor(ctx: &egui::Context, dir: &Path) -> Editor {
    let manual = dir.join("Manuell.voxmap");
    let path = manual.exists().then_some(manual);
    let initial = path.clone().unwrap_or_else(|| "--referens".into());
    let mut editor = Editor::new(ctx, Some(initial));
    assert_eq!(editor.path, path);
    editor.enable_recovery(&dir.join("recovery")).unwrap();
    editor
}

fn await_checkpoint(editor: &mut Editor, ctx: &egui::Context, now: &mut Instant) {
    editor.recovery_tick(ctx, *now);
    *now += Duration::from_secs(31);
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        editor.recovery_tick(ctx, *now);
        if editor.recovery.as_ref().unwrap().completed == Some(editor.revision) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Checkpoint timeout: {}",
            editor.status
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn edit_then_crash(dir: &Path) -> ! {
    let ctx = egui::Context::default();
    let mut editor = open_editor(&ctx, dir);
    if std::env::var_os(RESTART).is_some() {
        assert!(!editor.restore_checkpoint(&ctx, 0).unwrap());
        check_world(&editor.world, false);
        // A regular file cannot act as the parent directory for Save As.
        editor.path = Some(dir.join("Manuell.voxmap").join("Räddad.voxmap"));
        assert!(!editor.save(false));
        assert_ne!(editor.revision, editor.saved);
        process::exit(CRASH_CODE);
    }
    editor.selected_house = Some(forge(&editor.world).id);
    assert!(editor.commit_house(FORGE, 1, false), "{}", editor.status);

    let settings = Settings {
        brush: Brush::Road,
        width: 5,
        ..Settings::default()
    };
    let [start, end] = ROAD;
    let plan = building::design(&editor.world, &settings, end, Some(start)).unwrap();
    let road = editor.world.place_road(settings.width, start, end, plan);
    editor.record(road);

    let first = Village {
        name: "Åsby".into(),
        x: 7,
        y: 26,
        city: false,
    };
    let index = editor.world.villages.len();
    assert!(
        editor.found_settlement(first, (112, 416), false, None),
        "{}",
        editor.status
    );
    let mut now = Instant::now();
    await_checkpoint(&mut editor, &ctx, &mut now);
    let rename = editor
        .world
        .edit_settlement(index, "Ljuså", true)
        .unwrap()
        .unwrap();
    editor.record(rename);
    await_checkpoint(&mut editor, &ctx, &mut now);

    // Terminate without running Editor::drop or any normal shutdown path.
    process::exit(CRASH_CODE);
}

fn crash_process(dir: &Path, after_restore: bool) {
    let mut child = process::Command::new(std::env::current_exe().unwrap());
    child
        .args([
            "--exact",
            "editor::recovery_tests::abrupt_exit_recovers_named_and_unsaved_worlds",
            "--nocapture",
        ])
        .env(CHILD_ROOT, dir)
        .env_remove(RESTART);
    if after_restore {
        child.env(RESTART, "1");
    }
    let output = child.output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(CRASH_CODE),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn forge(world: &World) -> &crate::houses::House {
    world
        .houses
        .values()
        .find(|h| h.preset == Some(Preset::BlueForge))
        .unwrap()
}

fn check_world(world: &World, fallback: bool) {
    let house = forge(world);
    assert_eq!((house.door, house.turn), (FORGE, 1));
    assert!(world.build.cells().values().any(|c| c.owner == house.id));
    let points = ROAD.map(|(x, y)| [x as f32, y as f32]);
    assert!(world
        .roads
        .iter()
        .any(|r| r.width == 5. && r.points == points));
    assert_eq!(
        world.build.get(0, ROAD[0]),
        Some(building::road_column(ROAD[0]))
    );
    let place = world
        .villages
        .iter()
        .find(|v| (v.x, v.y) == (7, 26))
        .unwrap();
    let expected = if fallback {
        ("Åsby", false)
    } else {
        ("Ljuså", true)
    };
    assert_eq!((place.name.as_str(), place.city), expected);
}

#[test]
fn abrupt_exit_recovers_named_and_unsaved_worlds() {
    if let Some(dir) = std::env::var_os(CHILD_ROOT) {
        edit_then_crash(Path::new(&dir));
    }
    for named in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let manual = dir.path().join("Manuell.voxmap");
        let original = named.then(|| {
            let (world, camera) = crate::reference_map::build();
            project::save(&manual, &world, camera).unwrap();
            fs::read(&manual).unwrap()
        });
        let check_original = || match &original {
            Some(bytes) => assert!(
                fs::read(&manual).unwrap() == *bytes,
                "Originalet skrevs över"
            ),
            None => assert!(!manual.exists()),
        };
        crash_process(dir.path(), false);
        check_original();

        let fallback = !named;
        if fallback {
            let latest = fs::read_dir(dir.path().join("recovery"))
                .unwrap()
                .map(|session| session.unwrap().path().join("point-2/world.voxmap"))
                .find(|path| path.is_file())
                .expect("andra återställningspunkten");
            fs::write(latest, b"{").unwrap();
        }

        let ctx = egui::Context::default();
        {
            let mut editor = open_editor(&ctx, dir.path());
            let candidates = &editor.recovery.as_ref().unwrap().candidates;
            assert_eq!(candidates.len(), 1);
            assert_eq!(
                candidates[0].name(),
                if named { "Manuell" } else { "Referensby" }
            );
            assert!(candidates[0].saved_at() > std::time::UNIX_EPOCH);
            editor.postpone_recovery();
            assert!(editor.recovery.as_ref().unwrap().candidates.is_empty());
            assert_ne!(forge(&editor.world).door, FORGE);
            assert_eq!(editor.revision, editor.saved);
        }
        check_original();
        if named {
            // Another crash after accepting recovery and a failed Save As must also be recoverable.
            crash_process(dir.path(), true);
            check_original();
        }
        let mut editor = open_editor(&ctx, dir.path());
        assert_eq!(editor.recovery.as_ref().unwrap().candidates.len(), 1);
        assert_eq!(editor.restore_checkpoint(&ctx, 0).unwrap(), fallback);
        assert!(editor.path.is_none() && editor.revision != editor.saved);
        check_world(&editor.world, fallback);
        check_original();

        let rescued = dir.path().join("Räddad.voxmap");
        editor.path = Some(rescued.clone()); // File chosen by Save As.
        assert!(editor.save(false), "{}", editor.status);
        let (world, _) = project::load(&rescued, editor.world.base.clone()).unwrap();
        check_world(&world, fallback);
        check_original();
        drop(editor);
        assert!(crate::recovery::scan(&dir.path().join("recovery"))
            .unwrap()
            .is_empty());
    }
}

#[test]
fn undo_to_saved_revision_retires_its_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut editor = open_editor(&ctx, dir.path());
    let rename = editor.world.rename("Ljusdalen").unwrap().unwrap();
    editor.record(rename);
    let mut now = Instant::now();
    await_checkpoint(&mut editor, &ctx, &mut now);
    editor.history(false);
    editor.recovery_tick(&ctx, now);
    assert_eq!(editor.revision, editor.saved);
    assert_eq!(editor.recovery.as_ref().unwrap().completed, None);
    drop(editor);
    assert!(crate::recovery::scan(&dir.path().join("recovery"))
        .unwrap()
        .is_empty());
}
