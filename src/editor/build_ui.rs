use super::*;
use crate::building::{Dye, Material, Plan};
use egui::{Event, PointerButton};

pub(super) struct AssetPreview {
    preset: crate::presets::Preset,
    turn: i32,
    rect: Rect,
    mesh: Arc<egui::Mesh>,
}

impl AssetPreview {
    fn show(cached: &mut Option<Self>, ui: &mut Ui, settings: &Settings, texture: egui::TextureId) {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 108.), egui::Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }
        ui.painter()
            .rect_filled(rect, 4., Color32::from_rgb(36, 49, 52));
        if !cached.as_ref().is_some_and(|c| {
            c.preset == settings.preset && c.turn == settings.turn && c.rect.size() == rect.size()
        }) {
            let mut mesh =
                crate::terrain::preview::mesh(settings.preset, settings.turn, rect.shrink(7.));
            mesh.texture_id = texture;
            *cached = Some(Self {
                preset: settings.preset,
                turn: settings.turn,
                rect,
                mesh: Arc::new(mesh),
            });
        }
        let preview = cached.as_mut().unwrap();
        if preview.rect.min != rect.min {
            Arc::make_mut(&mut preview.mesh).translate(rect.min - preview.rect.min);
            preview.rect = rect;
        }
        ui.painter().add(egui::Shape::Mesh(preview.mesh.clone()));
    }
}

impl Editor {
    pub(super) fn building_panel(&mut self, ui: &mut Ui) {
        let previous = self.build_settings.brush;
        let s = &mut self.build_settings;
        for pair in Brush::ALL.chunks(2) {
            ui.horizontal(|ui| {
                for &brush in pair {
                    let button = egui::Button::new(brush.label()).selected(s.brush == brush);
                    if ui.add_sized([90., 25.], button).clicked() {
                        s.brush = brush;
                    }
                }
            });
        }
        if s.brush != previous {
            self.line_start = None;
        }
        ui.separator();
        heading(ui, s.brush.label());
        if s.brush.line() || matches!(s.brush, Brush::Block | Brush::Erase) {
            ui.add(egui::Slider::new(&mut s.width, 1..=17).text("Bredd"));
        }
        if matches!(s.brush, Brush::Wall | Brush::Block) {
            ui.add(egui::Slider::new(&mut s.height, 2..=120).text("Höjd"));
        }
        if s.brush == Brush::Block {
            ui.add(egui::Slider::new(&mut s.bottom, 0..=96).text("Underkant"));
            let materials = [
                (Material::Stone, "Sten"),
                (Material::Timber, "Trä"),
                (Material::Tile, "Tegel"),
                (Material::Earth, "Jord"),
                (Material::Sand, "Sand"),
                (Material::Granite, "Granit"),
                (Material::Basalt, "Basalt"),
                (Material::Sandstone, "Sandsten"),
                (Material::IronOre, "Järnmalm"),
                (Material::CopperOre, "Kopparmalm"),
                (Material::Coal, "Kol"),
                (Material::Lava, "Lava"),
                (Material::Flame, "Eld"),
                (Material::Limestone, "Kalkstensmur"),
                (Material::DockPlank, "Bryggplank"),
                (Material::Verdigris, "Ärgad koppar"),
                (Material::AmberGlass, "Bärnstensglas"),
                (Material::MossRock, "Mossig granit"),
                (Material::BirchBark, "Björknäver"),
                (Material::Juniper, "Enris"),
                (Material::Thatch, "Vasshalm"),
                (Material::BarrelStave, "Laggek"),
                (Material::SeaIce, "Havsis"),
                (Material::Wicker, "Pilflätning"),
            ];
            egui::ComboBox::from_label("Material")
                .selected_text(
                    materials
                        .iter()
                        .find(|(m, _)| *m == s.material)
                        .map_or("Sten", |(_, label)| *label),
                )
                .show_ui(ui, |ui| {
                    for (m, t) in materials {
                        if crate::materials::Surface::for_material(m).sample_button(
                            ui,
                            self.materials.id(),
                            m.rgb(),
                            t,
                            s.material == m,
                        ) {
                            s.material = m;
                            ui.close_menu();
                        }
                    }
                });
        }
        if s.brush == Brush::Library {
            egui::ComboBox::from_label("Förlaga")
                .selected_text(s.preset.label())
                .show_ui(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.asset_search)
                            .hint_text("Sök namn eller kategori")
                            .desired_width(168.),
                    );
                    let query = self.asset_search.trim().to_lowercase();
                    let mut found = false;
                    for (category, presets) in crate::presets::Preset::GROUPS {
                        let mut matches = presets
                            .iter()
                            .filter(|p| {
                                category.to_lowercase().contains(&query)
                                    || p.label().to_lowercase().contains(&query)
                            })
                            .peekable();
                        if matches.peek().is_none() {
                            continue;
                        }
                        found = true;
                        ui.weak(category);
                        for &preset in matches {
                            if ui
                                .selectable_value(&mut s.preset, preset, preset.label())
                                .clicked()
                            {
                                ui.close_menu();
                            }
                        }
                    }
                    if !found {
                        ui.weak("Inga förlagor matchar sökningen.");
                    }
                });
            AssetPreview::show(&mut self.asset_preview, ui, s, self.materials.id());
        }
        if matches!(
            s.brush,
            Brush::House | Brush::Village | Brush::MarketStall | Brush::Library
        ) {
            if s.brush == Brush::House {
                ui.label("Byggnadstyp");
                ui.horizontal_wrapped(|ui| {
                    for kind in building::HouseKind::ALL {
                        if ui
                            .selectable_label(s.house_kind == kind, kind.label())
                            .clicked()
                        {
                            s.house_kind = kind;
                            s.longhouse = kind == building::HouseKind::Longhouse;
                        }
                    }
                });
            } else if s.brush == Brush::Village {
                ui.label("Bystorlek");
                ui.horizontal_wrapped(|ui| {
                    for size in building::VillageSize::ALL {
                        ui.selectable_value(&mut s.village_size, size, size.label());
                    }
                });
                if !s.classic_village() && !s.village_size.is_castle() {
                    ui.checkbox(&mut s.enclosure, "Mur / staket / pålar");
                }
            }
            ui.horizontal(|ui| {
                if ui.button("Rotera (R)").clicked() {
                    s.turn = (s.turn + 1) % 4;
                }
                ui.label(format!("{}°", s.turn * 90));
            });
            ui.horizontal(|ui| {
                if s.brush == Brush::MarketStall {
                    for (dye, label) in Dye::ALL {
                        ui.selectable_value(&mut s.dye, dye, label);
                    }
                } else if s.brush == Brush::Village
                    || (s.brush == Brush::House && s.style.has_roof_options(s.house_kind))
                {
                    ui.label("Takmaterial");
                    for (alternate, (_, label)) in [false, true].into_iter().zip(s.style.roofs()) {
                        ui.selectable_value(&mut s.slate, alternate, label);
                    }
                }
            });
            if matches!(s.brush, Brush::House | Brush::Village) {
                ui.label("Stil");
                ui.horizontal_wrapped(|ui| {
                    for style in building::VillageStyle::ALL {
                        ui.selectable_value(&mut s.style, style, style.label());
                    }
                });
            }
        }
        if s.brush == Brush::Village {
            ui.label("Bynamn");
            ui.add(
                egui::TextEdit::singleline(&mut self.village_name)
                    .char_limit(64)
                    .hint_text(format!("By {}", self.world.villages.len() + 1)),
            );
        }
        if matches!(s.brush, Brush::Tree | Brush::Forest) {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut s.pine, false, "Lövträd");
                ui.selectable_value(&mut s.pine, true, "Gran");
            });
            if s.brush == Brush::Forest {
                ui.add(egui::Slider::new(&mut s.radius, 8..=60).text("Radie"));
                ui.add(egui::Slider::new(&mut s.spacing, 8..=26).text("Trädavstånd"));
            }
        }
        ui.horizontal(|ui| {
            ui.label("Fäststeg");
            for (v, text) in [(1, "1/16"), (4, "1/4"), (16, "1 ruta")] {
                ui.selectable_value(&mut s.snap, v, text);
            }
        });
        let tip = if self.camera.scale < 16. {
            "Klicka i kartan där du vill bygga för att gå till detaljzoom."
        } else if s.brush.line() {
            if self.line_start.is_some() {
                "Klicka för nästa sträcka. Esc avslutar."
            } else {
                "Klicka på startpunkten och sedan på slutpunkten."
            }
        } else if s.brush.paint() {
            "Dra över marken. Ett drag kan ångras i ett steg."
        } else {
            "Klicka för att placera förhandsvisningen."
        };
        ui.label(RichText::new(tip).color(MUTED).size(12.));
        if self.line_start.is_some() && ui.button("Avsluta sträckan").clicked() {
            self.line_start = None;
        }
        ui.checkbox(&mut self.show_build_grid, "Visa lokalt byggnät");
    }

    pub(super) fn snap_at(&self, rect: Rect, pos: Pos2) -> Spot {
        if self.build_settings.brush == Brush::Library {
            let p = crate::terrain::pick_ground(self.camera, rect, pos, &self.world);
            return building::snapped(p.x, p.y, self.build_settings.snap);
        }
        if matches!(self.build_settings.brush, Brush::House | Brush::MarketStall) {
            let p = crate::terrain::pick_ground(self.camera, rect, pos, &self.world);
            let step = self.build_settings.snap;
            let snap = |v: f32| (v * 16. / step as f32).round() as i32 * step;
            return crate::houses::House::stamp_center(
                (snap(p.x), snap(p.y)),
                self.build_settings.turn,
            );
        }
        let (hit, _) = self.camera.pick(rect, pos, &self.world);
        building::snapped(hit.x, hit.y, self.build_settings.snap)
    }

    fn place(&mut self, p: Spot) {
        let s = &self.build_settings;
        if s.brush.line() && self.line_start.is_none() {
            match building::design(&self.world, s, p, None) {
                Ok(_) => {
                    self.line_start = Some(p);
                    self.status = "Startpunkt vald.".into();
                }
                Err(msg) => self.status = msg.into(),
            }
            return;
        }
        let plan = match building::design(&self.world, s, p, self.line_start) {
            Ok(plan) => plan,
            Err(msg) => {
                self.status = msg.into();
                return;
            }
        };
        let marker = if s.brush == Brush::Village {
            let v = building::village_name(&self.world, p, &self.village_name);
            match self.world.add_village(v.clone()) {
                Ok(_) => Some(v),
                Err(msg) => {
                    self.status = msg.into();
                    return;
                }
            }
        } else {
            None
        };
        if s.brush.line() {
            self.line_start = Some(p);
        }
        if !plan.is_empty() || marker.is_some() {
            self.mesh = None;
            if marker.is_some() {
                self.village_name.clear();
            }
            self.status = format!("{} · klar", s.brush.label());
            let cmd = self.world.place_stamp(s, p, plan, marker);
            if matches!(&cmd,Command::Build(changes,None) if changes.is_empty()) {
                return;
            }
            self.record(cmd);
        }
    }
    fn build_dab(&mut self, at: Spot) {
        let Some(gesture) = self.build_drag.as_mut() else {
            return;
        };
        if gesture.last == Some(at) {
            return;
        }
        let last = gesture.last.unwrap_or(at);
        let s = &self.build_settings;
        let spacing = if s.brush == Brush::Forest {
            (s.radius / 3).max(1)
        } else {
            (s.width / 3).max(1)
        };
        let length = (at.0 - last.0).abs().max((at.1 - last.1).abs());
        let steps = (length + spacing - 1) / spacing;
        let mut plan = Plan::new();
        for i in 1..=steps.max(1) {
            let t = i as f32 / steps.max(1) as f32;
            let p = (
                last.0 + ((at.0 - last.0) as f32 * t).round() as i32,
                last.1 + ((at.1 - last.1) as f32 * t).round() as i32,
            );
            match building::design(&self.world, s, p, None) {
                Ok(stamp) => plan.extend(stamp),
                Err(msg) => self.status = msg.into(),
            }
        }
        let changes = self.world.build.apply(plan);
        if !changes.is_empty() {
            self.mesh = None;
        }
        for (p, before, after) in changes {
            gesture.changes.entry(p).or_insert((before, after)).1 = after;
        }
        gesture.last = Some(at);
    }
    pub(super) fn build_input(
        &mut self,
        r: Rect,
        resp: &egui::Response,
        ctx: &egui::Context,
        pan: bool,
    ) {
        if pan || ctx.input(|i| i.key_down(egui::Key::Space)) {
            self.finish();
            return;
        }
        if self.camera.scale < 16. {
            if resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    self.build_zoom(r, pos);
                }
            }
            return;
        }
        if !self.build_settings.brush.paint() {
            if resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let spot = self.snap_at(r, pos);
                    self.place(spot);
                }
            }
            return;
        }
        let events = ctx.input(|input| input.events.clone());
        for event in events {
            let (pos, start, end) = match event {
                Event::PointerMoved(pos) => (pos, false, false),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    ..
                } => (pos, pressed, !pressed),
                Event::PointerGone => {
                    self.finish();
                    continue;
                }
                _ => continue,
            };
            if r.contains(pos) && ctx.layer_id_at(pos) == Some(resp.layer_id) {
                if start {
                    self.finish();
                    self.build_drag = Some(BuildDrag::default());
                }
                if self.build_drag.is_some() {
                    let spot = self.snap_at(r, pos);
                    self.build_dab(spot);
                }
            } else if let Some(d) = &mut self.build_drag {
                d.last = None;
            }
            if end {
                self.finish();
            }
        }
    }
    pub(super) fn build_zoom(&mut self, r: Rect, pos: Pos2) {
        let (hit, _) = self.camera.pick(r, pos, &self.world);
        self.motion = None;
        self.camera.voxel = true;
        self.camera.blend = 1.;
        self.camera.scale = building::BUILD_ZOOM;
        self.camera.pin(
            r,
            r.center(),
            hit,
            self.camera.display_height(hit, &self.world),
        );
        self.camera.clamp(&self.world);
    }
    pub(super) fn build_cursor(&self, p: &Painter, r: Rect, screen: Pos2) {
        if self.camera.scale < 16. {
            return;
        }
        let spot = self.snap_at(r, screen);
        if self.show_build_grid {
            let step = self.build_settings.snap;
            let point = |x: i32, y: i32| {
                let wx = x as f32 / 16.;
                let wy = y as f32 / 16.;
                self.camera.project(r, wx, wy, self.world.surface(wx, wy).0)
            };
            let ink = Stroke::new(0.65_f32, Color32::from_white_alpha(72));
            for a in -6..=6 {
                for b in -6..6 {
                    let (x, y) = (spot.0 + a * step, spot.1 + b * step);
                    p.line_segment([point(x, y), point(x, y + step)], ink);
                    let (x, y) = (spot.0 + b * step, spot.1 + a * step);
                    p.line_segment([point(x, y), point(x + step, y)], ink);
                }
            }
        }
        let result = building::design(&self.world, &self.build_settings, spot, self.line_start);
        match result {
            Ok(plan) => {
                crate::terrain::ghost(p, r, self.camera, &self.world, &plan);
                if matches!(self.build_settings.brush, Brush::House | Brush::MarketStall) {
                    let h = crate::houses::layout(&self.build_settings, spot)
                        .pop()
                        .unwrap();
                    p.circle(
                        self.ground_anchor(r, h.door),
                        3.8,
                        GOLD,
                        Stroke::new(1.2_f32, PANEL),
                    );
                }
            }
            Err(_) => {
                p.circle_stroke(screen, 8., Stroke::new(2_f32, Color32::LIGHT_RED));
                p.line_segment(
                    [screen - vec2(5., -5.), screen + vec2(5., -5.)],
                    Stroke::new(2_f32, Color32::LIGHT_RED),
                );
            }
        }
    }
    pub(super) fn new_world_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut seed) = self.new_seed else {
            return;
        };
        use crate::example::Scene;
        enum NewWorld {
            Landscape,
            Bellaria,
            Biomes,
            Example(Scene),
            HarborGrove,
        }
        let mut choice = None;
        let mut cancel = false;
        let mut import = false;
        let response = egui::Modal::new(egui::Id::new("ny_värld")).show(ctx, |ui| {
            ui.heading("Ny värld");
            if ui
                .button("Importera kartbild…")
                .on_hover_text("Skapa voxelterräng från PNG eller JPG")
                .clicked()
            {
                import = true;
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Världsfrö");
                ui.add(egui::DragValue::new(&mut seed));
            });
            ui.label("Nya landskap har en kontinent omgiven av hav och is vid båda polerna.");
            ui.checkbox(
                &mut self.populate_landscape,
                "Anlägg byar i det nya landskapet",
            );
            ui.horizontal(|ui| {
                if ui.button("Skapa landskap").clicked() {
                    choice = Some(NewWorld::Landscape);
                }
                if ui.button("Bellaria").clicked() {
                    choice = Some(NewWorld::Bellaria);
                }
                if ui.button("Bellaria med biomer").clicked() {
                    choice = Some(NewWorld::Biomes);
                }
            });
            ui.horizontal(|ui| {
                for (label, scene) in [
                    ("Byggexempel", Scene::Village),
                    ("Kusthamn", Scene::Harbor),
                    ("Borgfors", Scene::Borgfors),
                ] {
                    if ui.button(label).clicked() {
                        choice = Some(NewWorld::Example(scene));
                    }
                }
            });
            if ui
                .button("Prova agentuppdrag i Borgfors")
                .on_hover_text("Planera ett fiskeläge med strandbryn på en förvald strand.")
                .clicked()
            {
                choice = Some(NewWorld::HarborGrove);
            }
            if ui.button("Avbryt").clicked() {
                cancel = true;
            }
        });
        self.new_seed = Some(seed);
        if import {
            self.pick_image(ctx);
            return;
        }
        if cancel || response.should_close() {
            self.new_seed = None;
        }
        if let Some(choice) = choice {
            self.new_seed = None;
            if !self.may_leave() {
                return;
            }
            let (world, cam) = match choice {
                NewWorld::Example(scene) => scene.build(),
                NewWorld::HarborGrove => Scene::Borgfors.build(),
                NewWorld::Landscape => {
                    let mut world = World::new(Base::generated(seed));
                    if self.populate_landscape {
                        crate::settlement::populate(&mut world, 6);
                    }
                    (world, Camera::default())
                }
                NewWorld::Bellaria => {
                    let base = if self.world.base.is_bellaria() {
                        self.world.base.clone()
                    } else {
                        Base::bellaria()
                    };
                    (World::new(base), Camera::default())
                }
                NewWorld::Biomes => (World::new(Base::bellaria_biomes()), Camera::default()),
            };
            self.replace_world(ctx, world, cam, None);
            self.selected_house = if matches!(choice, NewWorld::Example(Scene::Village)) {
                self.world.houses.last_key_value().map(|(&id, _)| id)
            } else {
                None
            };
            self.fit = !matches!(choice, NewWorld::Example(_) | NewWorld::HarborGrove);
            self.tool = match choice {
                NewWorld::Example(Scene::Village) => Tool::Select,
                NewWorld::HarborGrove => Tool::Shore,
                _ => Tool::Pan,
            };
            self.revision = if !matches!(choice, NewWorld::Bellaria) {
                self.serial += 1;
                self.serial
            } else {
                0
            };
            self.saved = 0;
            self.status = match choice {
                NewWorld::Example(scene) => scene.title().into(),
                NewWorld::HarborGrove => {
                    self.shore = shore_ui::ShorePanel::grove_demo(
                        &self.world,
                        crate::shore::Intent::HarborGrove,
                        self.revision,
                    );
                    "Borgfors · fiskeläge med strandbryn".into()
                }
                NewWorld::Landscape => format!("Nytt landskap · frö {seed}"),
                NewWorld::Bellaria => "Bellaria är redo.".into(),
                NewWorld::Biomes => "Bellaria med biomer är redo.".into(),
            };
        }
    }
}
