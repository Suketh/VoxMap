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
