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
        let brush_label = s.brush.label();
        ui.separator();
        ui.horizontal(|ui| {
            if ui
                .button("🎲 Slumpa stil")
                .on_hover_text("Slumpa ny stil på senast placerade byggnad (eller välj ny variant)")
                .clicked()
            {
                self.reroll_last_or_pick();
            }
            if ui
                .add_enabled(!self.undo.is_empty(), egui::Button::new("↩ Ångra"))
                .on_hover_text("Ångra senaste (Ctrl+Z)")
                .clicked()
            {
                self.history(false);
                self.last_placed = None;
            }
            if ui
                .button("✨ Befolka")
                .on_hover_text("Lägg automatiskt till byar, hus, gruvor och grottor på kartan")
                .clicked()
            {
                self.populate_current_map();
            }
        });
        ui.separator();
        heading(ui, brush_label);
        let s = &mut self.build_settings;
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
        let road_from = self.line_start.filter(|_| s.brush == Brush::Road);
        if s.brush == Brush::Bridge {
            if self.line_start.is_none() {
                self.line_start = Some(p);
                self.status = "Bro: klicka på slutpunkten (Esc avbryter).".into();
                return;
            }
            self.line_start = None;
        } else if s.brush.line() {
            self.line_start = Some(p);
        }
        if !plan.is_empty() || marker.is_some() {
            self.mesh = None;
            if marker.is_some() {
                self.village_name.clear();
            }
            self.status = if crate::village::applies(s) {
                let v = crate::village::plan(&self.world, s, p);
                format!(
                    "{} med {} · {}°",
                    v.form.label(),
                    v.landmark.label(),
                    v.angle.to_degrees().round() as i32
                )
            } else {
                format!("{} · klar", s.brush.label())
            };
            let cmd = match road_from {
                Some(a) => self.world.place_road(s.width, a, p, plan),
                None => self.world.place_stamp(s, p, plan, marker),
            };
            if matches!(&cmd,Command::Build(changes,None) if changes.is_empty()) {
                return;
            }
            let reroll = matches!(
                s.brush,
                Brush::Library | Brush::House | Brush::MarketStall | Brush::Village
            )
            .then(|| (p, s.clone()));
            self.record(cmd);
            self.last_placed = reroll;
        }
    }
    pub(super) fn reroll_last_or_pick(&mut self) {
        self.random_seq = self.random_seq.wrapping_add(1);
        let Some((spot, prev)) = self.last_placed.clone() else {
            // Slumpa bara inställningarna om inget placerats än.
            let buildings = crate::presets::Preset::GROUPS[0].1;
            let idx = (building::noise(self.random_seq as i32, 17) as usize) % buildings.len();
            self.build_settings.brush = Brush::Library;
            self.build_settings.preset = buildings[idx];
            self.build_settings.turn = (self.random_seq as i32) % 4;
            self.status = format!("Valde {}.", self.build_settings.preset.label());
            return;
        };
        let marker = if prev.brush == Brush::Village {
            let x = spot.0.div_euclid(building::SUB) as u32;
            let y = spot.1.div_euclid(building::SUB) as u32;
            self.world
                .villages
                .iter()
                .find(|v| (v.x, v.y) == (x, y))
                .cloned()
        } else {
            None
        };
        self.history(false);
        let mut next = prev.clone();
        let seed = building::noise(
            spot.0 ^ (self.random_seq as i32 * 31),
            spot.1 + self.random_seq as i32,
        );
        next.turn = (seed as i32).rem_euclid(4);
        match prev.brush {
            Brush::House => {
                let kinds = crate::building::HouseKind::ALL;
                next.house_kind = kinds[(seed as usize) % kinds.len()];
                next.slate = (seed >> 4) & 1 == 1;
                next.dye = if (seed >> 5) & 1 == 0 {
                    Dye::Madder
                } else {
                    Dye::Indigo
                };
            }
            Brush::Library => {
                if let Some((_, group)) = crate::presets::Preset::GROUPS
                    .iter()
                    .find(|(_, items)| items.contains(&prev.preset))
                {
                    next.preset = group[(seed as usize) % group.len()];
                }
            }
            Brush::Village => {
                next.turn = (prev.turn + 1 + (seed % 3) as i32).rem_euclid(4);
            }
            Brush::MarketStall => {
                next.dye = if prev.dye == Dye::Madder {
                    Dye::Indigo
                } else {
                    Dye::Madder
                };
            }
            _ => {}
        }
        let result = building::design(&self.world, &next, spot, None).and_then(|plan| {
            if marker.is_some()
                && !crate::settlement::permits_settlement(&self.world, &next, spot, &plan)
            {
                return Err("Den nya byn ryms inte på den här platsen.");
            }
            if let Some(village) = &marker {
                self.world.add_village(village.clone())?;
            }
            let cmd = self.world.place_stamp(&next, spot, plan, marker);
            if matches!(&cmd, Command::Build(changes, None) if changes.is_empty()) {
                return Err("Varianten gav ingen ändring.");
            }
            Ok(cmd)
        });
        match result {
            Ok(cmd) => {
                self.mesh = None;
                self.record(cmd);
                self.status = format!(
                    "Slumpade ny stil: {}.",
                    match next.brush {
                        Brush::House => next.house_kind.label(),
                        Brush::Library => next.preset.label(),
                        brush => brush.label(),
                    }
                );
                self.last_placed = Some((spot, next.clone()));
                self.build_settings = next;
            }
            Err(reason) => {
                self.history(true);
                self.last_placed = Some((spot, prev));
                self.status = reason.into();
            }
        }
    }
    fn stamp_random_group(&mut self, spot: Spot, group_idx: usize) {
        self.random_seq = self.random_seq.wrapping_add(1);
        let list = crate::presets::Preset::GROUPS[group_idx].1;
        let seed = building::noise(spot.0 + self.random_seq as i32 * 19, spot.1 ^ 97);
        let preset = list[(seed as usize) % list.len()];
        let turn = (seed as i32).rem_euclid(4);
        let s = Settings {
            brush: Brush::Library,
            preset,
            turn,
            ..self.build_settings.clone()
        };
        self.build_settings = s.clone();
        match building::design(&self.world, &s, spot, None) {
            Ok(plan) => {
                let cmd = self.world.place_stamp(&s, spot, plan, None);
                if !matches!(&cmd, Command::Build(changes, None) if changes.is_empty()) {
                    self.mesh = None;
                    self.record(cmd);
                    self.last_placed = Some((spot, s));
                    self.status = format!("Placerade {}.", preset.label());
                }
            }
            Err(msg) => self.status = msg.to_string(),
        }
    }
    pub(super) fn copy_selected_house(&mut self) {
        let Some(h) = self.selection().cloned() else {
            self.status = "Markera en byggnad eller asset först för att kopiera.".into();
            return;
        };
        let mut s = self.build_settings.clone();
        s.turn = h.turn;
        s.slate = h.slate;
        s.style = h.style;
        let label = if let Some(preset) = h.preset {
            s.brush = Brush::Library;
            s.preset = preset;
            preset.label()
        } else if let Some(dye) = h.canopy {
            s.brush = Brush::MarketStall;
            s.dye = dye;
            "Marknadsstånd"
        } else {
            s.brush = Brush::House;
            s.house_kind = h.kind;
            h.kind.label()
        };
        self.copied_woodland = self
            .selected_woodland
            .clone()
            .or_else(|| crate::houses::WoodlandSelection::copy_object(&self.world, &h));
        self.copied_settings = Some(s.clone());
        self.build_settings = s;
        self.status = format!("Kopierade {label} (Ctrl+V eller högerklick för att klistra in).");
    }
    pub(super) fn paste_copied_at(&mut self, spot: Spot) {
        let Some(s) = self.copied_settings.clone() else {
            self.status = "Ingen asset kopierad ännu (markera och tryck Ctrl+C).".into();
            return;
        };
        self.build_settings = s.clone();
        let plan = if let Some(tree) = &self.copied_woodland {
            tree.plan(&self.world, spot, s.turn, false)
                .map(|(_, plan)| plan)
        } else {
            building::design(&self.world, &s, spot, None)
        };
        match plan {
            Ok(plan) => {
                let cmd = self.world.place_stamp(&s, spot, plan, None);
                if !matches!(&cmd, Command::Build(changes, None) if changes.is_empty()) {
                    self.mesh = None;
                    self.record(cmd);
                    self.last_placed = Some((spot, s.clone()));
                    let label = match s.brush {
                        Brush::Library => s.preset.label(),
                        Brush::House => s.house_kind.label(),
                        _ => s.brush.label(),
                    };
                    self.status = format!("Klistrade in {label}.");
                }
            }
            Err(msg) => self.status = msg.to_string(),
        }
    }
    fn stamp_preset_at(&mut self, spot: Spot, preset: crate::presets::Preset) {
        let s = Settings {
            brush: Brush::Library,
            preset,
            ..self.build_settings.clone()
        };
        self.build_settings = s.clone();
        match building::design(&self.world, &s, spot, None) {
            Ok(plan) => {
                let cmd = self.world.place_stamp(&s, spot, plan, None);
                if !matches!(&cmd, Command::Build(changes, None) if changes.is_empty()) {
                    self.mesh = None;
                    self.record(cmd);
                    self.last_placed = Some((spot, s));
                    self.status = format!("Placerade {}.", preset.label());
                }
            }
            Err(msg) => self.status = msg.to_string(),
        }
    }
    pub(super) fn populate_current_map(&mut self) {
        if let Some(cmd) = crate::settlement::populate_map(&mut self.world) {
            self.mesh = None;
            self.record(cmd);
            self.suggestions = crate::settlement::suggest(&self.world);
            self.status = "Befolkade kartan med nya byggnader, gruvor och grottor.".into();
        } else {
            self.status = "Hittade inga lediga platser att befolka på kartan.".into();
        }
    }
    pub(super) fn show_context_menu(&mut self, ctx: &egui::Context) {
        let Some((pos, spot)) = self.context_menu else {
            return;
        };
        let mut close = false;
        let area = egui::Area::new(egui::Id::new("voxmap_context_menu"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(185.);
                    ui.label(egui::RichText::new("Snabbmeny · Bygg & slumpa").strong());
                    ui.separator();
                    if let Some(h) = self.selection().cloned() {
                        let name = if let Some(p) = h.preset {
                            p.label()
                        } else if h.canopy.is_some() {
                            "Marknadsstånd"
                        } else {
                            h.kind.label()
                        };
                        if ui.button(format!("📋 Kopiera {name} (Ctrl+C)")).clicked() {
                            self.copy_selected_house();
                            close = true;
                        }
                        if ui.button(format!("🗑 Ta bort {name} (Del)")).clicked() {
                            self.delete_selected_house();
                            close = true;
                        }
                    }
                    if let Some(copied) = &self.copied_settings {
                        let name = match copied.brush {
                            Brush::Library => copied.preset.label(),
                            Brush::House => copied.house_kind.label(),
                            _ => copied.brush.label(),
                        };
                        if ui
                            .button(format!("📌 Klistra in {name} (Ctrl+V)"))
                            .clicked()
                        {
                            self.paste_copied_at(spot);
                            close = true;
                        }
                    }
                    if self.selection().is_some() || self.copied_settings.is_some() {
                        ui.separator();
                    }
                    ui.menu_button("➕ Lägg till asset (blomma → borg)", |ui| {
                        for &(group_name, presets) in &crate::presets::Preset::GROUPS {
                            ui.menu_button(group_name, |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(320.)
                                    .show(ui, |ui| {
                                        for &preset in presets {
                                            if ui.button(preset.label()).clicked() {
                                                self.stamp_preset_at(spot, preset);
                                                close = true;
                                                ui.close_menu();
                                            }
                                        }
                                    });
                            });
                        }
                    });
                    ui.separator();
                    if ui.button("🎲 Slumpa byggnad här").clicked() {
                        self.stamp_random_group(spot, 0);
                    }
                    if ui.button("🏔 Slumpa grotta / gruva här").clicked() {
                        self.stamp_random_group(spot, 1);
                    }
                    if ui.button("🌿 Slumpa gård / detalj här").clicked() {
                        self.stamp_random_group(spot, 3);
                    }
                    if ui.button("🌉 Rita bro härifrån").clicked() {
                        self.change_tool(Tool::Build);
                        self.build_settings.brush = Brush::Bridge;
                        self.line_start = Some(spot);
                        self.status = "Bro: klicka på slutpunkten (Esc avbryter).".into();
                        close = true;
                    }
                    if ui.button("✨ Befolka hela kartan").clicked() {
                        self.populate_current_map();
                        close = true;
                    }
                    ui.separator();
                    let last_label = self.last_placed.as_ref().map(|(_, s)| match s.brush {
                        Brush::House => format!("🎲 Slumpa stil ({})", s.house_kind.label()),
                        Brush::Library => format!("🎲 Slumpa stil ({})", s.preset.label()),
                        _ => format!("🎲 Slumpa stil ({})", s.brush.label()),
                    });
                    if ui
                        .add_enabled(
                            last_label.is_some(),
                            egui::Button::new(
                                last_label.unwrap_or_else(|| "🎲 Slumpa stil på senaste".into()),
                            ),
                        )
                        .clicked()
                    {
                        self.reroll_last_or_pick();
                    }
                    if ui
                        .add_enabled(!self.undo.is_empty(), egui::Button::new("↩ Ångra senaste"))
                        .clicked()
                    {
                        self.history(false);
                        self.last_placed = None;
                    }
                    ui.separator();
                    if ui.button("Stäng").clicked() {
                        close = true;
                    }
                });
            });
        let fresh = std::mem::take(&mut self.context_menu_fresh);
        let interacting_with_popup = ctx.is_pointer_over_area();
        let clicked_outside = !fresh
            && ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary))
            && !interacting_with_popup
            && !area
                .response
                .rect
                .contains(ctx.input(|i| i.pointer.interact_pos()).unwrap_or(pos));
        if close || clicked_outside {
            self.context_menu = None;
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
        } else if s.brush == Brush::Torch {
            10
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
                    let h = crate::houses::layout(&self.build_settings, spot, &self.world)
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
        let mut bundled: Option<(&'static str, &'static [u8])> = None;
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
            ui.label("Inbyggda exempelkartor (ComfyUI)");
            ui.horizontal_wrapped(|ui| {
                for &(name, bytes) in [
                    (
                        "Nordisk Fjord",
                        include_bytes!("../../assets/maps/nordic_fjords.jpg").as_slice(),
                    ),
                    (
                        "Öken & Oas",
                        include_bytes!("../../assets/maps/desert_oasis.jpg").as_slice(),
                    ),
                    (
                        "Djungel & Vulkan",
                        include_bytes!("../../assets/maps/jungle_volcano.jpg").as_slice(),
                    ),
                    (
                        "Målat Kungarike",
                        include_bytes!("../../assets/maps/painted_kingdom.jpg").as_slice(),
                    ),
                ]
                .iter()
                {
                    if ui.button(name).clicked() {
                        bundled = Some((name, bytes));
                    }
                }
            });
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
                    ("Referensby", Scene::ReferenceMap),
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
        if let Some((name, bytes)) = bundled {
            self.new_seed = None;
            if self.may_leave() {
                self.import_dialog =
                    Some(super::import_ui::ImportDialog::open_bytes(ctx, name, bytes));
            }
            return;
        }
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
