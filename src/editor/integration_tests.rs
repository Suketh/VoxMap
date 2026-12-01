use super::*;

#[test]
fn village_suggestion_rechecks_a_new_reserve_before_placing_even_its_marker() {
    use crate::{
        atlas::{Region, RegionKind},
        settlement::{SettlementKind, Suggestion},
    };
    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--borgfors".into()));
    let (x, y) = (522, 394);
    assert!(editor.world.cell(x, y).land() && !editor.world.cell(x, y).lake);
    let suggestion = Suggestion {
        name: "Åängen".into(),
        x: x as u32,
        y: y as u32,
        kind: SettlementKind::River,
        style: building::VillageStyle::Auto,
        reason: "Vid floden",
        score: 1.,
    };
    let reserve = Region {
        name: "Strandäng".into(),
        kind: RegionKind::Reserve,
        border: vec![[520, 392], [525, 392], [525, 397], [520, 397]],
    };
    editor.world.edit_region(None, reserve).unwrap();
    let before = editor.world.villages.clone();
    let generation = editor.world.build.generation;
    for buildings in [false, true] {
        assert!(!editor.found_suggested_village(&suggestion, buildings));
    }
    assert_eq!(editor.world.villages, before);
    assert_eq!(editor.world.build.generation, generation);
    assert!(editor.undo.is_empty());
}

#[test]
fn rerolling_a_city_keeps_its_atlas_entry_and_respects_the_next_edit() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--borgfors".into()));
    let site = editor.suggestions.first().expect("ledig byplats").clone();
    let spot = building::snapped(site.x as f32 + 0.5, site.y as f32 + 0.5, 1);
    let city = Village {
        name: "Tallbacken".into(),
        city: true,
        x: site.x,
        y: site.y,
    };
    assert!(
        editor.found_settlement(city.clone(), spot, true, Some(&site)),
        "{}",
        editor.status
    );
    assert!(editor.suggestions_dirty);
    assert!(editor.last_placed.is_some());
    editor.reroll_last_or_pick();
    assert!(editor.status.starts_with("Slumpade"), "{}", editor.status);
    assert!(editor.world.villages.contains(&city));
    assert_eq!(editor.undo.len(), 1);
    let name = editor.world.rename("Västlandet").unwrap().unwrap();
    editor.record(name);
    editor.reroll_last_or_pick();
    assert_eq!(editor.world.name.as_deref(), Some("Västlandet"));
    assert!(editor.world.villages.contains(&city));
    editor.history(false); // Världsnamnet
    assert!(editor.world.villages.contains(&city));
    editor.history(false); // Byn med hus och vägar
    assert!(!editor.world.villages.contains(&city));
    editor.history(true);
    assert!(editor.world.villages.contains(&city));
}

fn click_new_world_option(option: &str) -> (Editor, egui::Context) {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--borgfors".into()));
    editor.new_seed = Some(42);
    editor.walker = Some(Walker::new(pos2(512., 384.), 0.));
    editor.first_person = true;
    let mut time = 0.;
    let mut frame = |editor: &mut Editor, events| {
        time += 0.1;
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 680.))),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| editor.new_world_dialog(ctx),
        )
        .shapes
    };
    frame(&mut editor, vec![]);
    let shapes = frame(&mut editor, vec![]);
    let label = |name: &str| {
        shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(t) if t.galley.job.text == name => {
                    Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                }
                _ => None,
            })
            .expect(name)
    };
    let target = label(option);
    assert_ne!(target, label("Bellaria"));
    for pressed in [true, false] {
        frame(
            &mut editor,
            vec![
                egui::Event::PointerMoved(target),
                egui::Event::PointerButton {
                    pos: target,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    assert!(editor.new_seed.is_none());
    (editor, ctx)
}

#[test]
fn new_world_dialog_opens_the_biome_interpretation_with_a_fresh_camera() {
    let (editor, _) = click_new_world_option("Bellaria med biomer");
    assert!(editor.world.base.imported.is_some());
    assert!(editor.tool == Tool::Pan && editor.fit);
    assert!(editor.walker.is_none() && !editor.first_person && editor.motion.is_none());
    assert!(editor.path.is_none() && editor.revision != editor.saved);
}

#[test]
fn new_world_dialog_opens_the_agent_assignment_in_a_fresh_borgfors() {
    let (mut editor, ctx) = click_new_world_option("Prova agentuppdrag i Borgfors");
    assert!(editor.tool == Tool::Shore && !editor.first_person && !editor.fit);
    assert_eq!(
        editor.shore.area.as_ref().unwrap().region.border,
        shore_ui::harbor_demo_area(&editor.world).region.border
    );
    editor.canvas = Rect::from_min_size(Pos2::ZERO, vec2(900., 650.));
    let start = std::time::Instant::now();
    while editor.shore.visible_plan().is_none() {
        assert!(start.elapsed().as_secs() < 5);
        let _ = ctx.run(Default::default(), |ctx| {
            egui::SidePanel::left("agenttest").show(ctx, |ui| editor.shore_panel(ui));
        });
    }
    assert!(editor.undo.is_empty());
}

#[test]
fn reference_village_houses_can_be_selected_and_the_forge_moved_undone_and_reopened() {
    use crate::presets::Preset::*;
    use egui::{Event, Key, PointerButton};

    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--referens".into()));
    editor.change_tool(Tool::Select);
    let frame = |editor: &mut Editor, events| {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.))),
                events,
                ..Default::default()
            },
            |ctx| {
                editor.shortcuts(ctx);
                egui::CentralPanel::default().show(ctx, |ui| editor.canvas(ui));
            },
        );
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };

    frame(&mut editor, vec![]);
    let rect = editor.canvas;
    editor.camera.scale = 120.;
    for preset in [
        ChimneyTimber,
        TwinTowerKeep,
        RedTownhouse,
        StuccoTower,
        FlowerCottage,
        SlateDwelling,
        BlueForge,
    ] {
        let house = editor
            .world
            .houses
            .values()
            .find(|h| h.preset == Some(preset))
            .unwrap_or_else(|| panic!("{} saknar objektpost i startbyn", preset.label()));
        let id = house.id;
        let (x, y) = building::center(house.center());
        let roof = editor.camera.display_height(pos2(x, y), &editor.world);
        editor.camera.pin(rect, rect.center(), pos2(x, y), roof);
        let at = rect.center();
        frame(&mut editor, vec![Event::PointerMoved(at), button(at, true)]);
        frame(&mut editor, vec![button(at, false)]);
        assert_eq!(editor.selected_house, Some(id), "{}", preset.label());
    }

    let original_houses = editor.world.houses.clone();
    let original_cells = editor.world.build.cells().clone();
    let forge = editor.selection().unwrap().clone();
    let destination = (80, 420);
    // Keep both the roof and the free plot visible while dragging.
    let at = rect.center_top() + vec2(0., 100.);
    let (x, y) = building::center(forge.center());
    let roof = editor.camera.display_height(pos2(x, y), &editor.world);
    editor.camera.pin(rect, at, pos2(x, y), roof);
    let drop =
        at + (editor.ground_anchor(rect, destination) - editor.ground_anchor(rect, forge.door));
    assert!(rect.contains(drop));
    frame(&mut editor, vec![Event::PointerMoved(at), button(at, true)]);
    frame(&mut editor, vec![Event::PointerMoved(drop)]);
    frame(&mut editor, vec![button(drop, false)]);
    assert_eq!(
        editor.world.houses[&forge.id].door, destination,
        "{}",
        editor.status
    );
    frame(
        &mut editor,
        vec![Event::Key {
            key: Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    let moved = &editor.world.houses[&forge.id];
    assert_eq!(
        (moved.door, moved.turn),
        (destination, (forge.turn + 1) % 4)
    );
    for (p, col) in &original_cells {
        if col.owner == forge.id {
            let under = forge
                .underneath
                .iter()
                .find(|(q, _)| q == p)
                .map(|(_, c)| *c);
            assert_eq!(editor.world.build.get(0, *p), under, "gamla tomten {p:?}");
            let (x, y) = forge.local(*p);
            let rotated = building::offset(destination, x, y, moved.turn);
            let target = editor
                .world
                .build
                .get(0, rotated)
                .expect("flyttad byggcell");
            assert_eq!(
                (
                    target.owner,
                    target.side,
                    target.cap,
                    target.bottom,
                    target.eave,
                    target.top
                ),
                (forge.id, col.side, col.cap, col.bottom, col.eave, col.top),
                "smedjans material och form på {rotated:?}"
            );
        } else {
            assert_eq!(
                editor.world.build.get(0, *p),
                Some(*col),
                "grannobjekt på {p:?}"
            );
        }
    }

    let moved_cells = editor.world.build.cells().clone();
    let moved_houses = editor.world.houses.clone();
    editor.history(false); // rotation
    editor.history(false); // move
    assert_eq!(editor.world.houses, original_houses);
    assert_eq!(editor.world.build.cells(), &original_cells);
    editor.history(true);
    editor.history(true);
    assert_eq!(editor.world.houses, moved_houses);
    assert_eq!(editor.world.build.cells(), &moved_cells);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Referensbyn.voxmap");
    editor.path = Some(path.clone());
    assert!(editor.save(false), "{}", editor.status);
    let reopened = Editor::new(&ctx, Some(path));
    assert_eq!(reopened.world.houses, moved_houses);
    assert_eq!(reopened.world.build.cells(), &moved_cells);
    assert_eq!(reopened.world.roads, editor.world.roads);
}
