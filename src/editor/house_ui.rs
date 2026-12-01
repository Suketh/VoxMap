use super::*;
use crate::houses::House;
use crate::houses::WoodlandSelection;

#[cfg(test)]
mod woodland_tests;

pub(super) struct Preview {
    id: u32,
    rect: Rect,
    generation: u64,
    revision: u64,
    camera: Camera,
    mesh: Arc<egui::Mesh>,
}

impl Editor {
    /// At atlas scale co-located cottages read as one place. Named villages have their own pin.
    pub(super) fn homesteads(&self, p: &Painter, r: Rect) {
        let mut occupied = std::collections::HashSet::new();
        let bin = |at: Pos2| ((at.x / 19.).floor() as i32, (at.y / 19.).floor() as i32);
        for v in &self.world.villages {
            let at = self
                .camera
                .project(r, v.x as f32 + 0.5, v.y as f32 + 0.5, 0.);
            let (x, y) = bin(at);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    occupied.insert((x + dx, y + dy));
                }
            }
        }
        for h in self.world.houses.values() {
            if h.preset.is_some_and(|p| !p.is_building()) {
                continue;
            }
            let (x, y) = building::center(h.center());
            let at = self.camera.project(r, x, y, 0.);
            if !r.contains(at) || occupied.contains(&bin(at)) || !h.live(&self.world) {
                continue;
            }
            occupied.insert(bin(at));
            p.circle(at, 4.5, PANEL, Stroke::new(1_f32, GOLD));
            p.add(egui::Shape::convex_polygon(
                vec![at + vec2(-3., 0.), at + vec2(0., -2.8), at + vec2(3., 0.)],
                GOLD,
                Stroke::NONE,
            ));
            p.rect_filled(
                Rect::from_center_size(at + vec2(0., 1.2), vec2(3.8, 2.)),
                0.,
                Color32::from_rgb(244, 224, 184),
            );
        }
    }
    fn preview_house(&mut self, ui: &mut Ui, h: &House) {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 102.), Sense::click());
        let voxel = !self.camera.voxel;
        let fresh = self.house_preview.as_ref().is_some_and(|p| {
            p.id == h.id
                && p.rect == rect
                && p.generation == self.world.build.generation
                && p.revision == self.revision
                && p.camera.voxel == voxel
        });
        if !fresh {
            let (x, y) = building::center(h.center());
            let depth = if h.turn % 2 == 0 {
                2 * h.half_depth() + 1
            } else {
                2 * h.half_width() + 1
            };
            let scale = if voxel {
                46.
            } else {
                ((rect.height() - 16.) * 16. / depth as f32).min(91.)
            };
            let mut camera = Camera {
                center: [x, y],
                scale,
                voxel,
                ..Camera::default()
            };
            camera.pin(rect, rect.center(), pos2(x, y), h.floor as f32 / 16. + 2.2);
            let mut mesh = if voxel {
                crate::terrain::mesh(rect, camera, &self.world)
            } else {
                crate::terrain::map_mesh(rect, camera, &self.world)
            };
            mesh.texture_id = self.materials.id();
            self.house_preview = Some(Preview {
                id: h.id,
                rect,
                generation: self.world.build.generation,
                revision: self.revision,
                camera,
                mesh: Arc::new(mesh),
            });
        }
        let preview = self.house_preview.as_ref().unwrap();
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 3., view::SEA);
        if !voxel {
            view::map(&p, rect, preview.camera, &self.world, &self.atlas);
        }
        p.add(egui::Shape::Mesh(preview.mesh.clone()));
        let at = rect.left_top() + vec2(4., 4.);
        p.rect_filled(
            Rect::from_min_size(at, vec2(47., 17.)),
            3.,
            Color32::from_black_alpha(175),
        );
        p.text(
            at + vec2(4., 2.),
            Align2::LEFT_TOP,
            if voxel { "Voxelvy" } else { "Kartvy" },
            FontId::proportional(11.),
            Color32::WHITE,
        );
        if response.on_hover_text("Växla till den här vyn").clicked() {
            self.toggle();
        }
    }
    pub(super) fn selection(&self) -> Option<&House> {
        if let Some(tree) = &self.selected_woodland {
            return Some(&tree.house);
        }
        self.world
            .houses
            .get(&self.selected_house?)
            .filter(|h| h.live(&self.world))
    }
    fn focus_house(&mut self) {
        let Some(h) = self.selection() else { return };
        let (x, y) = building::center(h.center());
        self.camera.scale = self.camera.scale.max(building::BUILD_ZOOM);
        let at = pos2(x, y);
        self.camera.pin(
            self.canvas,
            self.canvas.center(),
            at,
            self.camera.display_height(at, &self.world),
        );
        self.camera.clamp(&self.world);
    }
    pub(super) fn house_panel(&mut self, ui: &mut Ui) {
        let Some(h) = self.selection().cloned() else {
            heading(ui, "Markera objekt");
            ui.label("Klicka på ett hus, ett skogsträd eller ett annat objekt.");
            return;
        };
        let stall = h.canopy.is_some();
        heading(
            ui,
            if let Some(preset) = h.preset {
                preset.label()
            } else if stall {
                "Marknadsstånd"
            } else {
                h.kind.label()
            },
        );
        self.preview_house(ui, &h);
        ui.label(
            RichText::new(format!(
                "{}   {:.4}  ·  {:.4}",
                if h.preset.is_some() {
                    "Fästpunkt"
                } else if stall {
                    "Diskens framkant"
                } else {
                    "Tröskel"
                },
                h.door.0 as f32 / 16.,
                h.door.1 as f32 / 16.
            ))
            .color(MUTED),
        );
        ui.horizontal(|ui| {
            if ui
                .selectable_label(
                    self.moving_house,
                    if h.preset.is_some() {
                        "Flytta objekt"
                    } else if stall {
                        "Flytta ståndet"
                    } else {
                        "Flytta tröskeln"
                    },
                )
                .clicked()
            {
                self.moving_house = !self.moving_house;
            }
            if ui
                .button(if h.preset.is_some() {
                    "Visa objekt"
                } else if stall {
                    "Visa ståndet"
                } else {
                    "Visa huset"
                })
                .clicked()
            {
                self.focus_house();
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Rotera 90° (R)").clicked() {
                self.commit_house(h.door, h.turn + 1, h.slate);
            }
            ui.label(format!("{}°", h.turn * 90));
        });
        if let Some(current) = h.canopy {
            ui.label("Tygtak");
            ui.horizontal(|ui| {
                for (dye, label) in building::Dye::ALL {
                    if ui.selectable_label(current == dye, label).clicked() {
                        if let Some(cmd) = self.world.dye_canopy(h.id, dye) {
                            self.record(cmd);
                            self.mesh = None;
                        }
                    }
                }
            });
        } else if h.preset.is_none() {
            if h.style.has_roof_options(h.kind) {
                ui.label("Takmaterial");
                ui.horizontal(|ui| {
                    for (alternate, (_, label)) in [false, true].into_iter().zip(h.style.roofs()) {
                        if ui.selectable_label(h.slate == alternate, label).clicked() {
                            self.commit_house(h.door, h.turn, alternate);
                        }
                    }
                });
            }
            ui.label("Byggnadsstil");
            ui.horizontal_wrapped(|ui| {
                for style in building::VillageStyle::CONCRETE {
                    if ui
                        .selectable_label(h.style == style, style.label())
                        .clicked()
                    {
                        match self.world.restyle_house(h.id, style) {
                            Ok(Some(cmd)) => {
                                self.record(cmd);
                                self.status = format!("Ändrade stil till {}.", style.label());
                            }
                            Ok(None) => {}
                            Err(e) => self.status = e.into(),
                        }
                    }
                }
            });
            ui.label("Byggnadsstil");
            ui.horizontal_wrapped(|ui| {
                for style in building::VillageStyle::CONCRETE {
                    if ui
                        .selectable_label(h.style == style, style.label())
                        .clicked()
                    {
                        match self.world.restyle_house(h.id, style) {
                            Ok(Some(cmd)) => {
                                self.record(cmd);
                                self.status = format!("Ändrade stil till {}.", style.label());
                            }
                            Ok(None) => {}
                            Err(e) => self.status = e.into(),
                        }
                    }
                }
            });
        }
        let hint = if self.moving_house {
            "Klicka på den nya platsen. Esc avbryter."
        } else if h.preset.is_some() {
            "Dra objektet eller finjustera med piltangenterna."
        } else if stall {
            "Dra ståndet för att flytta det. Guldpunkten visar var diskens framkant hamnar."
        } else {
            "Dra huset för att flytta det. Piltangenterna flyttar en byggcell. Guldpunkten visar tröskeln."
        };
        ui.label(RichText::new(hint).color(MUTED));
        ui.separator();
        if ui
            .button("🗑 Ta bort (Delete)")
            .on_hover_text("Tar bort markerad byggnad eller asset (kan ångras med Ctrl+Z)")
            .clicked()
        {
            self.delete_selected_house();
        }
    }
    pub(super) fn delete_selected_house(&mut self) {
        if let Some(tree) = self.selected_woodland.take() {
            if let Some(cmd) = tree.remove(&mut self.world) {
                self.record(cmd);
                self.mesh = None;
                self.moving_house = false;
                self.status = "Trädet togs bort.".into();
            }
            return;
        }
        let Some(id) = self.selected_house else {
            return;
        };
        match self.world.delete_house(id) {
            Ok(cmd) => {
                self.selected_house = None;
                self.moving_house = false;
                self.mesh = None;
                self.record(cmd);
                self.status = "Objektet togs bort (Ctrl+Z ångrar).".into();
            }
            Err(e) => self.status = e.into(),
        }
    }
    pub(super) fn commit_house(&mut self, door: Spot, turn: i32, slate: bool) -> bool {
        if let Some(tree) = &self.selected_woodland {
            return match tree.move_to(&mut self.world, door, turn) {
                Ok(Some((id, cmd))) => {
                    self.selected_woodland = None;
                    self.selected_house = Some(id);
                    self.record(cmd);
                    self.mesh = None;
                    self.status = "Trädet flyttades.".into();
                    true
                }
                Ok(None) => true,
                Err(msg) => {
                    self.status = msg.into();
                    false
                }
            };
        }
        let Some(id) = self.selected_house else {
            return false;
        };
        match self.world.edit_house(id, door, turn, slate) {
            Ok(command) => {
                if let Some(cmd) = command {
                    self.record(cmd);
                    self.mesh = None;
                }
                self.status = "Objektet uppdaterades.".into();
                true
            }
            Err(msg) => {
                self.status = msg.into();
                false
            }
        }
    }
    pub(super) fn house_hit(&self, r: Rect, screen: Pos2) -> Option<u32> {
        let p = self.camera.pick(r, screen, &self.world).0;
        let level = crate::terrain::world_lod(self.camera, &self.world);
        self.owner_at(level, p)
    }
    fn owner_at(&self, level: usize, p: Pos2) -> Option<u32> {
        let scale = 16. / (1_u32 << level) as f32;
        let cell = self.world.build.get(
            level,
            ((p.x * scale).floor() as i32, (p.y * scale).floor() as i32),
        )?;
        (cell.owner != 0).then_some(cell.owner)
    }
    pub(super) fn ground_anchor(&self, r: Rect, door: Spot) -> Pos2 {
        let (x, y) = (door.0 as f32 / 16., door.1 as f32 / 16.);
        self.camera.project(r, x, y, self.world.surface(x, y).0)
    }
    fn select_at(&mut self, r: Rect, screen: Pos2) {
        let (p, z) = self.camera.pick(r, screen, &self.world);
        let level = crate::terrain::world_lod(self.camera, &self.world);
        self.selected_house = self.owner_at(level, p);
        self.selected_woodland = if self.selected_house.is_none()
            && (!self.camera.voxel
                || z > crate::terrain::probe(&self.world, level, p).ground + 0.0001)
        {
            let step = (1_u32 << level) as f32 / 16.;
            let sample = |v: f32| ((v / step).floor() + 0.5) * step;
            WoodlandSelection::hit(&self.world, sample(p.x), sample(p.y), step)
        } else {
            None
        };
        self.house_preview = None;
    }
    fn target_door(&self, r: Rect, pos: Pos2) -> Spot {
        let screen = pos + self.house_drag.unwrap_or_default();
        let at = crate::terrain::pick_ground(self.camera, r, screen, &self.world);
        ((at.x * 16.).round() as i32, (at.y * 16.).round() as i32)
    }
    pub(super) fn house_input(&mut self, r: Rect, resp: &egui::Response) {
        use egui::PointerButton::Primary;
        let pos = resp.interact_pointer_pos();
        if self.camera.scale < 12. {
            if resp.clicked() {
                if let Some(pos) = pos {
                    if self
                        .selection()
                        .is_some_and(|h| self.ground_anchor(r, h.door).distance(pos) < 15.)
                    {
                        self.focus_house();
                    } else {
                        self.build_zoom(r, pos);
                    }
                }
            }
            self.house_drag = None;
            return;
        }
        if resp.drag_started_by(Primary) && !self.moving_house {
            if let Some(origin) = resp.ctx.input(|i| i.pointer.press_origin()) {
                self.select_at(r, origin);
                self.house_drag = self
                    .selection()
                    .map(|h| self.ground_anchor(r, h.door) - origin);
            }
        }
        let drop = resp.drag_stopped_by(Primary) && self.house_drag.is_some();
        if drop || (resp.clicked() && self.moving_house) {
            if let Some(pos) = pos.filter(|pos| r.contains(*pos)) {
                if let Some(h) = self.selection().cloned() {
                    let door = self.target_door(r, pos);
                    if self.commit_house(door, h.turn, h.slate) {
                        self.moving_house = false;
                    }
                }
            }
            self.house_drag = None;
        } else if resp.clicked() {
            if let Some(pos) = pos {
                self.select_at(r, pos);
            }
        }
    }
    pub(super) fn house_overlay(&self, p: &Painter, r: Rect, point: Option<Pos2>) {
        let Some(h) = self.selection() else {
            return;
        };
        let anchor = self.ground_anchor(r, h.door);
        if self.camera.scale < 12. {
            p.circle_stroke(anchor, 8., Stroke::new(2_f32, GOLD));
            p.circle_filled(anchor, 2.5, GOLD);
            return;
        }
        if let Some(pointer) = point.filter(|_| self.moving_house || self.house_drag.is_some()) {
            let door = self.target_door(r, pointer);
            let at = self.ground_anchor(r, door);
            let next = if let Some(tree) = &self.selected_woodland {
                tree.plan(&self.world, door, h.turn, true)
            } else {
                self.world.house_plan(h.id, door, h.turn, h.slate)
            };
            match next {
                Ok((_, mut plan)) => {
                    plan.retain(|_, c| c.is_some_and(|c| c.owner == h.id));
                    crate::terrain::ghost(p, r, self.camera, &self.world, &plan);
                    p.circle(at, 4., GOLD, Stroke::new(1.5_f32, PANEL));
                }
                Err(_) => {
                    p.circle_stroke(at, 9., Stroke::new(2_f32, Color32::LIGHT_RED));
                    p.line_segment(
                        [at - vec2(6., 6.), at + vec2(6., 6.)],
                        Stroke::new(2_f32, Color32::LIGHT_RED),
                    );
                }
            }
        }
        // Trace actual crown and roof columns, including gaps and edited edges.
        let level = crate::terrain::world_lod(self.camera, &self.world);
        if level <= 2 {
            let step = (1i32 << level) as f32 / 16.;
            let tile = |(x, y): Spot| (x >> level, y >> level);
            let outline: std::collections::BTreeSet<_> = if let Some(tree) = &self.selected_woodland
            {
                tree.occupied().map(tile).collect()
            } else {
                h.cells()
                    .map(tile)
                    .filter(|&p| {
                        self.world
                            .build
                            .get(level, p)
                            .is_some_and(|c| c.owner == h.id)
                    })
                    .collect()
            };
            for &(x, y) in &outline {
                for ((dx, dy), (ax, ay), (bx, by)) in [
                    ((0, -1), (0, 0), (1, 0)),
                    ((1, 0), (1, 0), (1, 1)),
                    ((0, 1), (1, 1), (0, 1)),
                    ((-1, 0), (0, 1), (0, 0)),
                ] {
                    if outline.contains(&(x + dx, y + dy)) {
                        continue;
                    }
                    let vertex = |ix: i32, iy: i32| {
                        let (wx, wy) = ((x + ix) as f32 * step, (y + iy) as f32 * step);
                        let inside = pos2(
                            wx + (0.5 - ix as f32) * step * 0.02,
                            wy + (0.5 - iy as f32) * step * 0.02,
                        );
                        self.camera.project(
                            r,
                            wx,
                            wy,
                            self.camera.display_height(inside, &self.world),
                        )
                    };
                    p.line_segment(
                        [vertex(ax, ay), vertex(bx, by)],
                        Stroke::new(1.6_f32, ACCENT),
                    );
                }
            }
        }
        if matches!(h.preset, Some(crate::presets::Preset::WoodlandTree { .. })) {
            p.circle(anchor, 4.3, GOLD, Stroke::new(1.4_f32, PANEL));
            return;
        }
        let outward = building::offset(h.door, 0, 3, h.turn);
        let threshold = [anchor, self.ground_anchor(r, outward)];
        p.line_segment(threshold, Stroke::new(3.2_f32, PANEL));
        p.line_segment(threshold, Stroke::new(1.7_f32, GOLD));
        p.circle(anchor, 4.3, GOLD, Stroke::new(1.4_f32, PANEL));
    }
}
