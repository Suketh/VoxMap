use super::*;
use crate::{
    import::Terrain,
    materials::Surface,
    sculpt::{Mode, Operation},
    world::MAX_HEIGHT,
};

impl Editor {
    pub(super) fn terrain_operation(&self) -> Option<Operation> {
        match self.tool {
            Tool::Sculpt => Some(Operation::Shape(self.sculpt_mode)),
            Tool::Lake => Some(Operation::Lake),
            Tool::Biome => Some(Operation::Biome(self.biome)),
            _ => None,
        }
    }
    pub(super) fn terrain_panel(&mut self, ui: &mut Ui) {
        if self.tool == Tool::Biome {
            heading(ui, "Marktyp");
            egui::ComboBox::from_id_salt("terrangbiom")
                .width(ui.available_width())
                .selected_text(self.biome.map_or("Återställ grundbiom", Terrain::label))
                .show_ui(ui, |ui| {
                    for kind in Terrain::PALETTE {
                        if Surface::for_terrain(kind).sample_button(
                            ui,
                            self.materials.id(),
                            kind.color(),
                            kind.label(),
                            self.biome == Some(kind),
                        ) {
                            self.biome = Some(kind);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    ui.selectable_value(&mut self.biome, None, "Återställ grundbiom");
                });
        } else if self.tool == Tool::Sculpt {
            heading(ui, "Höjdverktyg");
            ui.horizontal_wrapped(|ui| {
                for mode in Mode::ALL {
                    ui.selectable_value(&mut self.sculpt_mode, mode, mode.label());
                }
            });
            match self.sculpt_mode {
                Mode::Raise | Mode::Lower => {
                    ui.add(egui::Slider::new(&mut self.land_brush.strength, 1..=48).text("Styrka"));
                }
                Mode::Ridge => {
                    ui.add(egui::Slider::new(&mut self.land_brush.strength, 1..=64).text("Styrka"));
                    ui.small("Dra längs kammen. Ett klick formar en enstaka topp.");
                }
                Mode::Flatten => {
                    ui.add(
                        egui::Slider::new(&mut self.land_brush.target, 0..=MAX_HEIGHT)
                            .text("Målhöjd"),
                    );
                }
                Mode::Terrace => {
                    ui.add(egui::Slider::new(&mut self.land_brush.step, 2..=24).text("Steghöjd"));
                }
                Mode::Smooth => {
                    ui.small("Jämnar ut höjdskillnader mellan grannrutor.");
                }
            }
        }
        heading(ui, "Pensel");
        let ridge = self.tool == Tool::Sculpt && self.sculpt_mode == Mode::Ridge;
        if !ridge {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.land_brush.square, false, "Rund");
                ui.selectable_value(&mut self.land_brush.square, true, "Fyrkantig");
            });
        }
        ui.add(
            egui::Slider::new(&mut self.land_brush.radius, 1.0..=120.)
                .logarithmic(true)
                .max_decimals(1)
                .text("Radie"),
        );
        if self.tool != Tool::Lake {
            if ridge {
                ui.add(egui::Slider::new(&mut self.land_brush.hardness, 0.0..=1.).text("Branthet"))
                    .on_hover_text("Högre värde ger brantare bergssidor vid foten.");
            } else {
                ui.add(egui::Slider::new(&mut self.land_brush.hardness, 0.0..=1.).text("Hårdhet"))
                    .on_hover_text("Högre värde ger en tydligare penselkant.");
            }
        }
        if self.show_original && !self.camera.voxel {
            ui.label("Avmarkera Kartbild för att måla i terrängen.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};

    #[test]
    fn dragging_a_voxel_ridge_keeps_the_input_plane_and_records_one_undo_step() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some("--borgfors".into()));
        let frame = Rect::from_min_size(Pos2::ZERO, vec2(840., 600.));
        let start = pos2(543.5, 382.5);
        let end = pos2(552.5, 382.5);
        let ground = ed.world.surface(start.x, start.y).0;
        ed.camera.scale = 14.;
        ed.camera.voxel = true;
        ed.camera.pin(frame, frame.center(), start, ground);
        ed.land_brush.radius = 3.;
        ed.land_brush.strength = 30;
        ed.tool = Tool::Sculpt;
        ed.sculpt_mode = Mode::Ridge;
        let before = ed.world.edits.clone();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let at = ed.camera.project(frame, start.x, start.y, ground);
        ed.brush_events(frame, &[button(at, true)], |_| true);
        let plane = ed.gesture.as_ref().unwrap().ridge_plane.unwrap();
        let to = ed.camera.project(frame, end.x, end.y, plane);
        assert!(ed.terrain_brush_point(frame, to).distance(end) < 0.001);
        ed.brush_events(frame, &[Event::PointerMoved(to), button(to, false)], |_| {
            true
        });
        assert!(ed.gesture.is_none() && ed.undo.len() == 1);
        assert_eq!(ed.world.cell(552, 382).biome, Some(Terrain::Granite));
        let after = ed.world.edits.clone();
        ed.history(false);
        assert_eq!(ed.world.edits, before);
        ed.history(true);
        assert_eq!(ed.world.edits, after);
    }
}
