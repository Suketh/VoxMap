use super::*;
use crate::{
    atlas::Point,
    shore::{ollama, Proposal, ShoreArea, SiteSearch},
};
use std::sync::mpsc::TryRecvError;

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    Interpreting(ollama::Job),
    Searching(SiteSearch),
    Preview(Proposal),
}

pub(super) struct ShorePanel {
    first: Option<Point>,
    pub(super) area: Option<ShoreArea>,
    instruction: String,
    stage: Stage,
    revision: u64,
    message: String,
}

impl Default for ShorePanel {
    fn default() -> Self {
        Self {
            first: None,
            area: None,
            instruction: "Placera en sjöbod nära vattnet.".into(),
            stage: Stage::Idle,
            revision: 0,
            message: String::new(),
        }
    }
}

impl Editor {
    fn set_shore_area(&mut self, area: Result<ShoreArea, &'static str>) {
        self.shore.stage = Stage::Idle;
        self.shore.first = None;
        match area {
            Ok(area) => {
                self.shore.area = Some(area);
                self.shore.revision = self.revision;
                self.shore.message.clear();
            }
            Err(e) => {
                self.shore.area = None;
                self.shore.message = e.into();
            }
        }
    }

    pub(super) fn shore_click(&mut self, ground: Pos2) {
        if self.shore.area.is_some() {
            return;
        }
        let map = &self.world.base.level;
        if ground.x < 0. || ground.y < 0. || ground.x >= map.w as f32 || ground.y >= map.h as f32 {
            self.shore.message = "Välj en ruta inne på kartan.".into();
            return;
        }
        let p = [ground.x.floor() as u32, ground.y.floor() as u32];
        if let Some(a) = self.shore.first {
            self.set_shore_area(ShoreArea::rectangle(a, p, &self.world));
        } else {
            self.shore.first = Some(p);
            self.shore.message.clear();
        }
    }

    fn update_shore_job(&mut self, ctx: &egui::Context) {
        if self.shore.area.is_some() && self.revision != self.shore.revision {
            self.shore.stage = Stage::Idle;
            self.shore.area = None;
            self.shore.first = None;
            self.shore.message = "Världen har ändrats. Välj området igen.".into();
            return;
        }
        let Some(area) = &self.shore.area else { return };
        let next = match &mut self.shore.stage {
            Stage::Interpreting(job) => match job.result.try_recv() {
                Ok(result) => result
                    .and_then(|i| i.preset().map_err(str::to_owned))
                    .map(|preset| Stage::Searching(SiteSearch::new(area, preset))),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err("Modelljobbet avbröts.".into()),
            },
            Stage::Searching(search) => match search.step(&self.world, area) {
                Ok(Some(proposal)) => Ok(Stage::Preview(proposal)),
                Ok(None) => {
                    ctx.request_repaint();
                    return;
                }
                Err(e) => Err(e.into()),
            },
            _ => return,
        };
        self.shore.stage = next.unwrap_or_else(|e| {
            self.shore.message = e;
            Stage::Idle
        });
        ctx.request_repaint();
    }

    pub(super) fn shore_panel(&mut self, ui: &mut Ui) {
        self.update_shore_job(ui.ctx());
        ui.separator();
        heading(ui, "Strandassistent");
        if let Some(area) = &self.shore.area {
            let [w, h] = area.size();
            ui.label(format!("{} · {w} × {h} rutor", area.region.name));
            if ui.small_button("Markera på nytt").clicked() {
                self.shore.area = None;
                self.shore.stage = Stage::Idle;
                self.shore.message.clear();
            }
        } else {
            ui.label(if self.shore.first.is_some() {
                "Klicka på motsatt hörn."
            } else {
                "Klicka på två hörn runt en strandremsa."
            });
            if !self.world.regions.is_empty() {
                egui::ComboBox::from_id_salt("shore_atlas_region")
                    .selected_text("Välj från atlasen")
                    .show_ui(ui, |ui| {
                        for index in 0..self.world.regions.len() {
                            if ui
                                .selectable_label(false, &self.world.regions[index].name)
                                .clicked()
                            {
                                self.set_shore_area(ShoreArea::new(
                                    self.world.regions[index].clone(),
                                    &self.world,
                                ));
                            }
                        }
                    });
            }
        }
        ui.label("Uppdrag");
        let idle = matches!(self.shore.stage, Stage::Idle);
        ui.add_enabled(
            idle,
            egui::TextEdit::multiline(&mut self.shore.instruction)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .char_limit(320),
        );
        ui.small(format!("Lokal Ollama · {}", ollama::MODEL));
        match &self.shore.stage {
            Stage::Idle => {
                ui.small("Välj sjöbod, vassrugge eller strandsten.");
                if ui
                    .add_enabled(
                        self.shore.area.is_some() && !self.shore.instruction.trim().is_empty(),
                        egui::Button::new("Skapa förslag"),
                    )
                    .clicked()
                {
                    self.finish();
                    let area = self.shore.area.as_ref().unwrap();
                    self.shore.revision = self.revision;
                    self.shore.message.clear();
                    match ollama::Job::start(
                        self.shore.instruction.trim().into(),
                        area.size(),
                        ui.ctx().clone(),
                    ) {
                        Ok(job) => self.shore.stage = Stage::Interpreting(job),
                        Err(e) => self.shore.message = e,
                    }
                }
            }
            Stage::Interpreting(_) => {
                ui.label("Tolkar uppdraget lokalt…");
            }
            Stage::Searching(s) => {
                ui.label(format!(
                    "Söker tomt för {} · {} rutor prövade",
                    s.preset.label(),
                    s.checked
                ));
            }
            Stage::Preview(p) => {
                let (x, y) = building::center(p.anchor);
                ui.label(format!(
                    "{} · {} byggceller",
                    p.preset.label(),
                    p.plan.len()
                ));
                if ui.small_button("Visa förslaget").clicked() && self.canvas.is_positive() {
                    self.fit = false;
                    self.camera.scale = building::BUILD_ZOOM;
                    self.camera.pin(
                        self.canvas,
                        self.canvas.center(),
                        pos2(x, y),
                        self.camera.display_height(pos2(x, y), &self.world),
                    );
                    self.camera.clamp(&self.world);
                }
                if ui.button("Godkänn placering").clicked() {
                    let Stage::Preview(p) = std::mem::take(&mut self.shore.stage) else {
                        unreachable!()
                    };
                    let label = p.preset.label();
                    match p.apply(&mut self.world, self.shore.area.as_ref().unwrap()) {
                        Ok(cmd) => {
                            self.record(cmd);
                            self.shore.revision = self.revision;
                            self.shore.message = format!("{label} placerad. Ctrl+Z ångrar.");
                            self.status = self.shore.message.clone();
                        }
                        Err(e) => self.shore.message = e.into(),
                    }
                }
            }
        }
        if !matches!(self.shore.stage, Stage::Idle) && ui.button("Avbryt").clicked() {
            self.shore.stage = Stage::Idle;
            self.shore.message = "Uppdraget avbröts.".into();
        }
        if !self.shore.message.is_empty() {
            ui.label(&self.shore.message);
        }
    }

    pub(super) fn shore_overlay(&self, painter: &Painter, rect: Rect, pointer: Option<Pos2>) {
        let project = |x: f32, y: f32| {
            self.camera.project(
                rect,
                x,
                y,
                self.camera.display_height(pos2(x, y), &self.world),
            )
        };
        let outline = |points: Vec<Pos2>| {
            painter.add(egui::Shape::closed_line(
                points.clone(),
                Stroke::new(3.5_f32, Color32::from_black_alpha(150)),
            ));
            painter.add(egui::Shape::closed_line(
                points,
                Stroke::new(1.5_f32, ACCENT),
            ));
        };
        if let Some(area) = &self.shore.area {
            outline(
                area.region
                    .border
                    .iter()
                    .map(|&[x, y]| project(x as f32, y as f32))
                    .collect(),
            );
        } else if let Some([x, y]) = self.shore.first {
            let a = pos2(x as f32, y as f32);
            painter.circle_filled(project(a.x, a.y), 3., ACCENT);
            if let Some(pointer) = pointer {
                let b =
                    crate::terrain::pick_ground(self.camera, rect, pointer, &self.world).floor();
                let min = a.min(b);
                let max = a.max(b) + vec2(1., 1.);
                outline(vec![
                    project(min.x, min.y),
                    project(max.x, min.y),
                    project(max.x, max.y),
                    project(min.x, max.y),
                ]);
            }
        }
        if let Stage::Preview(p) = &self.shore.stage {
            crate::terrain::ghost(painter, rect, self.camera, &self.world, &p.plan);
            let (x, y) = building::center(p.anchor);
            painter.circle_stroke(project(x, y), 6., Stroke::new(1.5_f32, GOLD));
        }
    }
}
