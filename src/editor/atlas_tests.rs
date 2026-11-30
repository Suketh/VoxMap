use super::*;
use crate::shore::FishingRecipe;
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
    use crate::presets::Preset;
    let mut win = Window::shoreline();
    let houses = win.editor.world.houses.clone();
    let cells = win.editor.world.build.cells().clone();
    win.select_bank(FishingRecipe::Landing);
    let create = |win: &mut Window, approve: &str| {
        let start = std::time::Instant::now();
        win.button("Skapa förslag");
        while !win.labels.contains_key(approve) {
            assert!(
                win.labels.contains_key("Avbryt")
                    && !win.labels.contains_key("Godkänn placering")
                    && !win.labels.contains_key("Godkänn valda delar")
                    && start.elapsed().as_secs() < 130,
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
    create(&mut win, "Godkänn placering");
    assert!(win.labels.keys().any(|s| s.starts_with("Vassrugge ·")));
    assert_eq!(win.editor.world.build.cells(), &cells);
    win.button("Avbryt");
    assert_eq!(win.editor.world.houses, houses);
    assert!(win.editor.undo.is_empty());
    win.type_below("Uppdrag", "Lägg en liten strandsten vid vattnet.");
    create(&mut win, "Godkänn placering");
    assert!(win.labels.contains_key("Strandsten · 72 byggceller"));
    win.button("Avbryt");
    win.type_below("Uppdrag", "Jag vill ha en liten sjöbod där, nära vattnet.");
    create(&mut win, "Godkänn placering");
    win.button("Godkänn placering");
    assert_eq!(win.editor.undo.len(), 1);
    assert_eq!(win.editor.world.houses.len(), houses.len() + 1);
    assert_eq!(
        win.editor.world.houses.last_key_value().unwrap().1.preset,
        Some(Preset::Boathouse)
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

    win.editor.history(false);
    win.frame(vec![]);
    win.select_bank(FishingRecipe::Landing);
    win.type_below("Uppdrag", "Skapa ett litet fiskeläge här vid stranden.");
    create(&mut win, "Godkänn valda delar");
    for part in ["Sjöbod", "Träbrygga", "Lastlådor", "Vassrugge"] {
        assert!(
            win.labels.contains_key(part),
            "Delen {part} saknas i förslaget"
        );
    }
    win.button("Lastlådor");
    assert_eq!(win.editor.world.houses, houses);
    assert_eq!(win.editor.world.build.cells(), &cells);
    assert!(win.editor.undo.is_empty());
    win.button("Godkänn valda delar");
    assert_eq!(win.editor.undo.len(), 1);
    let placed = &win.editor.world.houses;
    assert_eq!(placed.len(), houses.len() + 3);
    let additions: Vec<_> = placed
        .iter()
        .filter(|(id, _)| !houses.contains_key(*id))
        .map(|(_, h)| h.preset.unwrap())
        .collect();
    assert_eq!(additions.len(), 3);
    for expected in [Preset::Boathouse, Preset::Pier, Preset::ReedBed] {
        assert!(additions.contains(&expected));
    }
    let after_houses = placed.clone();
    let after_cells = win.editor.world.build.cells().clone();
    win.editor.history(false);
    assert_eq!(win.editor.world.houses, houses);
    assert_eq!(win.editor.world.build.cells(), &cells);
    win.editor.history(true);
    assert_eq!(win.editor.world.houses, after_houses);
    assert_eq!(win.editor.world.build.cells(), &after_cells);
    win.editor.path = Some(dir.path().join("Fiskeläge.voxmap"));
    assert!(win.editor.save(false));
    let reopened = Editor::new(&win.ctx, win.editor.path.clone());
    assert_eq!(reopened.world.houses, after_houses);
    assert_eq!(reopened.world.build.cells(), &after_cells);

    win.editor.history(false);
    win.frame(vec![]);
    win.select_bank(FishingRecipe::Village);
    win.type_below(
        "Uppdrag",
        "Bygg en fiskeby med bostäder och gångvägar till bryggan.",
    );
    create(&mut win, "Godkänn valda delar");
    assert!(win.labels.contains_key("Fiskeby") && win.labels.contains_key("Fiskarstuga med stig"));
    win.button("Avbryt");
    win.type_below("Uppdrag", "Plantera ett strandbryn med vass, björk och en.");
    create(&mut win, "Godkänn valda delar");
    assert!(win.labels.contains_key("Silverbjörk") && win.labels.contains_key("Vindpinad en"));
    win.button("Avbryt");
    win.button("Markera på nytt");
    win.select_area(shore_ui::harbor_demo_area(&win.editor.world));
    win.type_below("Uppdrag", "Skapa ett fiskeläge med strandbryn.");
    create(&mut win, "Godkänn valda delar");
    assert!(
        win.labels.contains_key("Arkitekten · hamnen")
            && win.labels.contains_key("Naturvårdaren · strandbrynet")
    );
    win.button("Avbryt");
    assert_eq!(win.editor.world.build.cells(), &cells);
}

#[test]
fn harbor_and_grove_can_be_reviewed_and_partly_approved_from_the_panel() {
    let mut win = Window::shoreline();
    let before = win.editor.world.build.cells().clone();
    let houses = win.editor.world.houses.clone();
    win.select_area(shore_ui::harbor_demo_area(&win.editor.world));
    win.button("Fiskeläge med strandbryn");
    let start = std::time::Instant::now();
    while !win.labels.contains_key("Godkänn valda delar") {
        assert!(win.labels.contains_key("Avbryt") && start.elapsed().as_secs() < 15);
        win.frame(vec![]);
    }
    assert!(
        win.labels.contains_key("Arkitekten · hamnen")
            && win.labels.contains_key("Naturvårdaren · strandbrynet")
    );
    win.button("Silverbjörk");
    assert!(win.labels.contains_key("5 av 6 delar valda"));
    win.button("Godkänn valda delar");
    let added: Vec<_> = win
        .editor
        .world
        .houses
        .iter()
        .filter(|(id, _)| !houses.contains_key(id))
        .filter_map(|(_, h)| h.preset)
        .collect();
    assert_eq!(added.len(), 5);
    assert!(!added.contains(&crate::presets::Preset::SilverBirch));
    assert_eq!(win.editor.undo.len(), 1);
    win.editor.history(false);
    assert_eq!(win.editor.world.houses, houses);
    assert_eq!(win.editor.world.build.cells(), &before);
}

#[test]
fn grove_can_be_compared_and_a_single_species_approved_from_the_panel() {
    let mut win = Window::shoreline();
    let before = win.editor.world.build.cells().clone();
    let houses = win.editor.world.houses.clone();
    win.select_bank(FishingRecipe::Landing);
    let baseline = win.frame(vec![]);
    let camera = win.editor.camera;
    win.button("Planera strandbryn");
    let start = std::time::Instant::now();
    while !win.labels.contains_key("Godkänn valda delar") {
        assert!(win.labels.contains_key("Avbryt") && start.elapsed().as_secs() < 15);
        win.frame(vec![]);
    }
    let planned = win.frame(vec![]);
    assert!(planned > baseline);
    win.button("Före");
    assert_eq!(win.frame(vec![]), baseline);
    win.button("Med förslag");
    assert_eq!(win.frame(vec![]), planned);
    assert_eq!(win.editor.camera, camera);
    assert_eq!(win.editor.world.build.cells(), &before);
    win.button("1");
    assert_ne!(win.editor.camera, camera);
    assert!(win
        .labels
        .keys()
        .any(|label| label.starts_with("Vassrugge · ") && label.contains("till närmaste vatten")));
    assert!(win.editor.undo.is_empty());
    win.button("Vindpinad en");
    win.button("Vassrugge");
    win.button("Godkänn valda delar");
    assert_eq!(win.editor.undo.len(), 1);
    assert_eq!(win.editor.world.houses.len(), houses.len() + 1);
    let added = win.editor.world.houses.last_key_value().unwrap().1;
    assert_eq!(added.preset, Some(crate::presets::Preset::SilverBirch));
    win.editor.history(false);
    assert_eq!(win.editor.world.build.cells(), &before);
    assert_eq!(win.editor.world.houses, houses);
}

#[test]
fn oversize_selection_keeps_the_first_corner_for_correction() {
    let mut win = Window::shoreline();
    win.editor.camera.scale = 7.;
    win.editor.camera.center = [525., 384.];
    win.frame(vec![]);
    let click_tile = |win: &mut Window, x: f32, y: f32| {
        win.click(
            win.editor
                .camera
                .project(win.editor.canvas, x + 0.5, y + 0.5, 0.),
        );
    };
    click_tile(&mut win, 495., 378.);
    click_tile(&mut win, 560., 393.);
    assert!(win.editor.shore.area.is_none());
    click_tile(&mut win, 510., 393.);
    let area = win.editor.shore.area.as_ref().unwrap();
    assert_eq!(area.region.border[0], [495, 378]);
    assert_eq!(area.size(), [16, 16]);
}

#[test]
fn fishing_layout_updates_the_visible_preview_and_cancels_without_a_model() {
    let mut win = Window::shoreline();
    let houses = win.editor.world.houses.clone();
    let cells = win.editor.world.build.cells().clone();
    win.select_bank(FishingRecipe::Landing);
    let baseline = win.frame(vec![egui::Event::PointerMoved(pos2(5., 5.))]);
    win.button("Planera fiskeläge");
    let start = std::time::Instant::now();
    while !win.labels.contains_key("Godkänn valda delar") {
        assert!(win.labels.contains_key("Avbryt") && start.elapsed().as_secs() < 10);
        win.frame(vec![]);
    }
    let mut previous = win.frame(vec![]);
    for part in ["Sjöbod", "Träbrygga", "Lastlådor", "Vassrugge"] {
        win.button(part);
        let remaining = win.frame(vec![]);
        assert!(
            remaining < previous,
            "Förhandsvisningen av {part} ligger kvar"
        );
        previous = remaining;
    }
    assert_eq!(previous, baseline);
    win.button("Godkänn valda delar");
    assert!(win.labels.contains_key("Avbryt"));
    win.button("Vassrugge");
    assert!(win.frame(vec![]) > baseline);
    win.button("Avbryt");
    assert_eq!(win.frame(vec![]), baseline);
    assert!(win.labels.contains_key("Planera fiskeläge"));
    assert!(win.editor.undo.is_empty());
    assert_eq!(win.editor.world.houses, houses);
    assert_eq!(win.editor.world.build.cells(), &cells);
}

#[test]
fn residential_paths_follow_the_selection_in_the_fishing_village_preview() {
    let mut win = Window::shoreline();
    win.select_bank(FishingRecipe::Village);
    let cells = win.editor.world.build.cells().clone();
    let houses = win.editor.world.houses.clone();
    let baseline = win.frame(vec![]);
    win.button("Planera fiskeby");
    let start = std::time::Instant::now();
    while !win.labels.contains_key("Godkänn valda delar") {
        assert!(
            win.labels.contains_key("Avbryt") && start.elapsed().as_secs() < 15,
            "{:?}",
            win.labels.keys()
        );
        win.frame(vec![]);
    }
    assert!(win.labels.contains_key("Fiskeby"));
    for name in [
        "Sjöbod",
        "Träbrygga",
        "Lastlådor",
        "Vassrugge",
        "Korsvirkesgård med stig",
    ] {
        win.button(name);
    }
    let one_home = win.frame(vec![]);
    win.button("Fiskarstuga med stig");
    assert_eq!(win.frame(vec![]), baseline);
    win.button("Fiskarstuga med stig");
    assert_eq!(win.frame(vec![]), one_home);
    assert_eq!(win.editor.world.build.cells(), &cells);
    win.button("Godkänn valda delar");
    assert_eq!(win.editor.undo.len(), 1);
    assert_eq!(win.editor.world.houses.len(), houses.len() + 1);
    assert!(win
        .editor
        .world
        .build
        .cells()
        .iter()
        .any(|(p, c)| !cells.contains_key(p) && c.is_path()));
    win.editor.history(false);
    assert_eq!(win.editor.world.houses, houses);
    assert_eq!(win.editor.world.build.cells(), &cells);
}

impl Window {
    fn shoreline() -> Self {
        let ctx = egui::Context::default();
        let mut editor = Editor::new(&ctx, Some("--strandassistent".into()));
        assert!(editor.tool == Tool::Shore);
        editor.camera = Camera {
            center: [512., 384.],
            scale: 22.,
            voxel: false,
            ..Camera::default()
        };
        let mut win = Self {
            ctx,
            editor,
            labels: HashMap::new(),
            time: 0.,
        };
        win.frame(vec![]);
        win.frame(vec![]);
        win
    }
    fn select_bank(&mut self, recipe: FishingRecipe) {
        self.select_area(recipe.demo_area(&self.editor.world));
    }
    fn select_area(&mut self, area: crate::shore::ShoreArea) {
        let [left, top] = area.region.border[0].map(|v| v as f32);
        let [right, bottom] = area.region.border[2].map(|v| v as f32);
        self.editor.camera.center = [(left + right) * 0.5, (top + bottom) * 0.5];
        self.editor.camera.scale = 16.;
        self.frame(vec![]);
        for [x, y] in [[left + 0.5, top + 0.5], [right - 0.5, bottom - 0.5]] {
            self.click(self.editor.camera.project(self.editor.canvas, x, y, 0.));
        }
        assert_eq!(
            self.editor.shore.area.as_ref().unwrap().region.border,
            area.region.border
        );
    }
    fn frame(&mut self, events: Vec<egui::Event>) -> usize {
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
        // For a stationary camera this changes when proposal meshes enter or leave the map.
        let mut canvas_vertices = 0;
        for shape in output.shapes {
            if shape.clip_rect.contains(self.editor.canvas.center()) {
                if let egui::Shape::Mesh(mesh) = &shape.shape {
                    canvas_vertices += mesh.vertices.len();
                }
            }
            if let egui::Shape::Text(t) = shape.shape {
                if t.pos.x < self.editor.canvas.left() {
                    self.labels.insert(
                        t.galley.job.text.clone(),
                        Rect::from_min_size(t.pos, t.galley.size()).center(),
                    );
                }
            }
        }
        canvas_vertices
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
        ..Camera::default()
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
    win.button("Österdal · Landskap");
    win.button("Skyddsområde");
    win.button("Spara ändring");
    assert_eq!(
        win.editor.world.regions[0].kind,
        crate::atlas::RegionKind::Reserve
    );
    win.editor.history(false);
    assert_eq!(
        win.editor.world.regions[0].kind,
        crate::atlas::RegionKind::Landscape
    );
    win.editor.history(true);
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
