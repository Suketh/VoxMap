use super::*;
use std::collections::HashMap;

struct Window {
    ctx: egui::Context,
    editor: Editor,
    labels: HashMap<String, Pos2>,
    time: f64,
}

#[test]
#[ignore = "Kör med lokal Ollama och qwen3.5:4b"]
fn shoreline_request_through_the_editor_with_ollama() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--strandassistent".into()));
    assert!(editor.tool == Tool::Shore);
    editor.camera = Camera {
        center: [512., 384.],
        scale: 22.,
        voxel: false,
    };
    let houses = editor.world.houses.clone();
    let cells = editor.world.build.cells().clone();
    let mut win = Window {
        ctx,
        editor,
        labels: HashMap::new(),
        time: 0.,
    };
    win.frame(vec![]);
    win.frame(vec![]);
    for [x, y] in [[495.5, 378.5], [512.5, 394.5]] {
        win.click(win.editor.camera.project(win.editor.canvas, x, y, 0.));
    }
    assert_eq!(win.editor.shore.area.as_ref().unwrap().size(), [18, 17]);
    let create = |win: &mut Window| {
        let start = std::time::Instant::now();
        win.button("Skapa förslag");
        while !win.labels.contains_key("Godkänn placering") {
            assert!(
                win.labels.contains_key("Avbryt") && start.elapsed().as_secs() < 130,
                "Förslaget uteblev. Synliga texter: {:?}",
                win.labels.keys()
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
            win.frame(vec![]);
        }
        println!(
            "Förhandsvisning efter {:.2} s",
            start.elapsed().as_secs_f64()
        );
    };
    win.type_below("Uppdrag", "Plantera en vassrugge vid stranden.");
    create(&mut win);
    assert!(win.labels.keys().any(|s| s.starts_with("Vassrugge ·")));
    assert_eq!(win.editor.world.build.cells(), &cells);
    win.button("Avbryt");
    assert_eq!(win.editor.world.houses, houses);
    assert!(win.editor.undo.is_empty());
    win.type_below("Uppdrag", "Lägg en liten strandsten vid vattnet.");
    create(&mut win);
    assert!(win.labels.contains_key("Strandsten · 72 byggceller"));
    win.button("Avbryt");
    win.type_below("Uppdrag", "Jag vill ha en liten sjöbod där, nära vattnet.");
    create(&mut win);
    win.button("Godkänn placering");
    assert_eq!(win.editor.undo.len(), 1);
    assert_eq!(win.editor.world.houses.len(), houses.len() + 1);
    assert_eq!(
        win.editor.world.houses.last_key_value().unwrap().1.preset,
        Some(crate::presets::Preset::Boathouse)
    );
    assert_ne!(win.editor.world.build.cells(), &cells);
    win.editor.history(false);
    assert_eq!(win.editor.world.houses, houses);
    assert_eq!(win.editor.world.build.cells(), &cells);
    win.editor.history(true);
    let dir = tempfile::tempdir().unwrap();
    win.editor.path = Some(dir.path().join("Strandprov.voxmap"));
    assert!(win.editor.save(false));
    let reopened = Editor::new(&win.ctx, win.editor.path.clone());
    assert_eq!(reopened.world.houses, win.editor.world.houses);
    assert_eq!(reopened.world.build.cells(), win.editor.world.build.cells());
}
impl Window {
    fn frame(&mut self, events: Vec<egui::Event>) {
        self.time += 0.1;
        let output = self.ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1300., 960.))),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ctx| {
                self.editor.shortcuts(ctx);
                self.editor.top(ctx);
                self.editor.sidebar(ctx);
                egui::CentralPanel::default().show(ctx, |ui| self.editor.canvas(ui));
            },
        );
        self.labels.clear();
        for shape in output.shapes {
            if let egui::Shape::Text(t) = shape.shape {
                if t.pos.x < self.editor.canvas.left() {
                    self.labels.insert(
                        t.galley.job.text.clone(),
                        Rect::from_min_size(t.pos, t.galley.size()).center(),
                    );
                }
            }
        }
    }
    fn click(&mut self, p: Pos2) {
        for pressed in [true, false] {
            self.frame(vec![
                egui::Event::PointerMoved(p),
                egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        self.frame(vec![]);
    }
    fn button(&mut self, name: &str) {
        let pos = *self
            .labels
            .get(name)
            .unwrap_or_else(|| panic!("Knappen {name} saknas"));
        self.click(pos);
    }
    fn type_below(&mut self, label: &str, name: &str) {
        let p = self.labels[label];
        self.click(p + vec2(18., 28.));
        let modifiers = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        self.frame(vec![
            egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            },
            egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers,
            },
            egui::Event::Text(name.into()),
        ]);
    }
}

#[test]
fn rename_a_town_and_draw_a_country_through_the_editor() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--borgfors".into()));
    editor.camera = Camera {
        center: [512., 384.],
        scale: 12.,
        voxel: false,
    };
    let buildings = editor.world.houses.clone();
    let mut win = Window {
        ctx,
        editor,
        labels: HashMap::new(),
        time: 0.,
    };
    win.frame(vec![]);
    win.frame(vec![]);
    win.button("Atlas");
    win.button("Borgfors · By");
    win.type_below("Namn", "Älvhamn");
    win.button("Stad");
    win.button("Spara ändring");
    assert_eq!(win.editor.world.villages[0].name, "Älvhamn");
    assert!(win.editor.world.villages[0].city);
    assert_eq!(win.editor.world.houses, buildings);
    win.button("Ändra världens namn…");
    win.type_below("Namn", "Tuvalla");
    win.button("Spara ändring");
    assert_eq!(win.editor.map_title(), "Tuvalla");
    win.button("Rita område");
    win.type_below("Namn", "Nordlandet");
    win.button("Land");
    let points = [[504, 372], [525, 372], [525, 393], [504, 393]];
    for [x, y] in points {
        let p = win
            .editor
            .camera
            .project(win.editor.canvas, x as f32, y as f32, 0.);
        win.click(p);
    }
    win.button("Spara ändring");
    assert_eq!(win.editor.world.regions[0].border, points);
    assert_eq!(
        win.editor.world.regions[0].kind,
        crate::atlas::RegionKind::Country
    );
    win.button("Nordlandet · Land");
    win.type_below("Namn", "Österdal");
    win.button("Landskap");
    win.button("Spara ändring");
    win.button("Österdal · Landskap");
    win.button("Ta bort området");
    assert!(win.editor.world.regions.is_empty());
    win.editor.history(false);
    assert_eq!(win.editor.world.regions[0].name, "Österdal");
    win.frame(vec![]);
    win.button("Ny ort");
    win.button("Stad");
    let new_town = win
        .editor
        .camera
        .project(win.editor.canvas, 530.5, 380.5, 0.);
    win.click(new_town);
    assert_eq!(win.editor.world.villages.len(), 2);
    assert!(win.editor.world.villages[1].city);
    assert_eq!(win.editor.world.houses, buildings);
    let dir = tempfile::tempdir().unwrap();
    win.editor.path = Some(dir.path().join("test.voxmap"));
    assert!(win.editor.save(false));
    let loaded = Editor::new(&win.ctx, win.editor.path.clone());
    assert_eq!(loaded.map_title(), "Tuvalla");
    assert_eq!(loaded.world.regions, win.editor.world.regions);
    assert_eq!(loaded.world.villages, win.editor.world.villages);
}
