use super::*;
use crate::{
    atlas::Point,
    shore::{batch, ollama, Proposal, Search, ShoreArea},
};
use std::sync::mpsc::TryRecvError;
const FISHING_REQUEST: &str = "Skapa ett litet fiskeläge.";

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    Interpreting(ollama::Job),
    Searching(Search),
    Preview(Vec<Part>),
}

struct Part {
    proposal: Proposal,
    selected: bool,
}

pub(super) fn frame_parts<'a>(
    camera: &mut Camera,
    canvas: Rect,
    world: &World,
    parts: impl Iterator<Item = &'a Proposal> + Clone,
) {
    if !canvas.is_positive() || parts.clone().next().is_none() {
        return;
    }
    camera.scale = building::BUILD_ZOOM * 1.6;
    for _ in 0..2 {
        let mut bounds = Rect::NOTHING;
        for p in parts.clone() {
            for (&(cx, cy), col) in &p.plan {
                let (x, y) = building::center((cx, cy));
                let ground = world.surface(x, y).0;
                let top = col.map_or(ground, |c| c.heights(ground)[2]);
                bounds.extend_with(camera.project(canvas, x, y, ground));
                bounds.extend_with(camera.project(canvas, x, y, top));
            }
        }
        if !bounds.is_finite() {
            return;
        }
        camera.pan(canvas, canvas.center() - bounds.center());
        let fit = (canvas.width() / bounds.width().max(1.))
            .min(canvas.height() / bounds.height().max(1.))
            * 0.82;
        if fit >= 1. {
            break;
        }
        camera.scale *= fit;
    }
    camera.clamp(world);
}

pub(super) struct ShorePanel {
    first: Option<Point>,
    pub(super) area: Option<ShoreArea>,
    instruction: String,
    stage: Stage,
    revision: u64,
    message: String,
    focus_preview: bool,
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
            focus_preview: false,
        }
    }
}

impl ShorePanel {
    pub(super) fn fishing_demo(world: &World) -> Self {
        let area =
            ShoreArea::rectangle([495, 378], [512, 394], world).expect("Borgfors strandremsa");
        let stage = Stage::Searching(Search::fishing(&area));
        Self {
            area: Some(area),
            instruction: FISHING_REQUEST.into(),
            stage,
            focus_preview: true,
            ..Self::default()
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
        if self.shore.focus_preview && !self.canvas.is_positive() {
            ctx.request_repaint();
            return;
        }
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
                    .and_then(|i| i.search(area).map_err(str::to_owned))
                    .map(Stage::Searching),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err("Modelljobbet avbröts.".into()),
            },
            Stage::Searching(search) => match search.step(&self.world, area) {
                Ok(Some(proposals)) => {
                    if self.shore.focus_preview {
                        self.fit = false;
                        frame_parts(&mut self.camera, self.canvas, &self.world, proposals.iter());
                        self.shore.focus_preview = false;
                    }
                    Ok(Stage::Preview(
                        proposals
                            .into_iter()
                            .map(|proposal| Part {
                                proposal,
                                selected: true,
                            })
                            .collect(),
                    ))
                }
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
            let survey = area.survey;
            ui.small(format!("{} land · {} vatten\n{} landrutor nära vatten", survey.land, survey.water, survey.shore))
                .on_hover_text("Terrängrutor med centrum inom markeringen. Strandnära land ligger högst två rutor från vatten.");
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
        match &mut self.shore.stage {
            Stage::Idle => {
                ui.small("Be om ett fiskeläge, en sjöbod, en vassrugge eller en strandsten.");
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
                        area.survey,
                        ui.ctx().clone(),
                    ) {
                        Ok(job) => self.shore.stage = Stage::Interpreting(job),
                        Err(e) => self.shore.message = e,
                    }
                }
                if ui
                    .add_enabled(
                        self.shore.area.is_some(),
                        egui::Button::new("Planera fiskeläge"),
                    )
                    .on_hover_text(
                        "Placera ut sjöbod, brygga, lastlådor och vass i den valda strandremsan.",
                    )
                    .clicked()
                {
                    self.finish();
                    self.shore.revision = self.revision;
                    self.shore.message.clear();
                    let area = self.shore.area.as_ref().unwrap();
                    self.shore.stage = Stage::Searching(Search::fishing(area));
                    self.shore.instruction = FISHING_REQUEST.into();
                    ui.ctx().request_repaint();
                }
            }
            Stage::Interpreting(_) => {
                ui.label("Tolkar uppdraget lokalt…");
            }
            Stage::Searching(s) => {
                let (name, count) = s.progress();
                ui.label(format!("{name} · {count} rutor prövade"));
            }
            Stage::Preview(parts) => {
                let group = parts.len() > 1;
                if group {
                    heading(ui, "Fiskeläge");
                    for part in parts.iter_mut() {
                        ui.checkbox(&mut part.selected, part.proposal.preset.label());
                    }
                    let selected = parts.iter().filter(|p| p.selected).count();
                    ui.small(format!("{selected} av {} delar valda", parts.len()));
                } else {
                    let p = &parts[0].proposal;
                    ui.label(format!(
                        "{} · {} byggceller",
                        p.preset.label(),
                        p.plan.len()
                    ));
                }
                let has_selection = parts.iter().any(|p| p.selected);
                if ui
                    .add_enabled(has_selection, egui::Button::new("Visa förslaget").small())
                    .clicked()
                {
                    self.fit = false;
                    frame_parts(
                        &mut self.camera,
                        self.canvas,
                        &self.world,
                        parts.iter().filter(|p| p.selected).map(|p| &p.proposal),
                    );
                }
                let approve = if group {
                    "Godkänn valda delar"
                } else {
                    "Godkänn placering"
                };
                if ui
                    .add_enabled(has_selection, egui::Button::new(approve))
                    .clicked()
                {
                    let chosen: Vec<_> = std::mem::take(parts)
                        .into_iter()
                        .filter(|p| p.selected)
                        .map(|p| p.proposal)
                        .collect();
                    let count = chosen.len();
                    let label = chosen[0].preset.label();
                    self.shore.stage = Stage::Idle;
                    match batch::apply_selected(
                        &mut self.world,
                        self.shore.area.as_ref().unwrap(),
                        chosen,
                    ) {
                        Ok(cmd) => {
                            self.record(cmd);
                            self.shore.revision = self.revision;
                            self.shore.message = if group {
                                format!("{count} delar placerade. Ctrl+Z ångrar tillsammans.")
                            } else {
                                format!("{label} placerad. Ctrl+Z ångrar.")
                            };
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
        if let Stage::Preview(parts) = &self.shore.stage {
            for p in parts
                .iter()
                .filter(|part| part.selected)
                .map(|part| &part.proposal)
            {
                crate::terrain::ghost(painter, rect, self.camera, &self.world, &p.plan);
                let (x, y) = building::center(p.anchor);
                painter.circle_stroke(project(x, y), 6., Stroke::new(1.5_f32, GOLD));
            }
        }
    }
}
