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
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.land_brush.square, false, "Rund");
            ui.selectable_value(&mut self.land_brush.square, true, "Fyrkantig");
        });
        ui.add(
            egui::Slider::new(&mut self.land_brush.radius, 1.0..=120.)
                .logarithmic(true)
                .max_decimals(1)
                .text("Radie"),
        );
        if self.tool != Tool::Lake {
            ui.add(egui::Slider::new(&mut self.land_brush.hardness, 0.0..=1.).text("Hårdhet"))
                .on_hover_text("Högre värde ger en tydligare penselkant.");
        }
        if self.show_original && !self.camera.voxel {
            ui.label("Avmarkera Kartbild för att måla i terrängen.");
        }
    }
}
