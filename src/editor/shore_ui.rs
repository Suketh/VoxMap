use super::*;
use crate::{
    atlas::Point,
    shore::{batch, ollama, FishingRecipe, Intent, Proposal, Search, ShoreArea},
};
use std::sync::mpsc::TryRecvError;

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    Interpreting(ollama::Job),
    Searching(Search),
    Preview(Preview),
}

struct Part {
    proposal: Proposal,
    selected: bool,
    label: String,
    site_note: Option<String>,
}

struct Preview {
    title: &'static str,
    joint: bool,
    parts: Vec<Part>,
    selected_plan: Arc<building::Plan>,
    mesh: Option<PreviewMesh>,
    visible: bool,
    focus: Option<usize>,
    inspected: Option<usize>,
}

struct PreviewMesh {
    rect: Rect,
    camera: Camera,
    revision: u64,
    generation: u64,
    map_geometry: Option<Arc<egui::Mesh>>,
    path_outline: Option<(usize, Vec<[Pos2; 2]>)>,
}

fn path_outline(
    path: &building::Plan,
    world: &World,
    camera: Camera,
    rect: Rect,
) -> Vec<[Pos2; 2]> {
    let mut edges = Vec::new();
    for (&(x, y), col) in path {
        let Some(col) = col else { continue };
        let (cx, cy) = building::center((x, y));
        let z = col.heights(world.surface(cx, cy).0)[2];
        let screen = |(dx, dy)| {
            camera.project(
                rect,
                (x + dx) as f32 / building::SUB as f32,
                (y + dy) as f32 / building::SUB as f32,
                z,
            )
        };
        for (neighbour, a, b) in [
            ((x - 1, y), (0, 0), (0, 1)),
            ((x + 1, y), (1, 0), (1, 1)),
            ((x, y - 1), (0, 0), (1, 0)),
            ((x, y + 1), (0, 1), (1, 1)),
        ] {
            if !path.contains_key(&neighbour) {
                edges.push([screen(a), screen(b)]);
            }
        }
    }
    edges
}

impl Preview {
    fn update_selection(&mut self) {
        let mut plan = building::Plan::new();
        for part in self.parts.iter().filter(|p| p.selected) {
            plan.extend(&part.proposal.access);
            plan.extend(&part.proposal.plan);
        }
        self.selected_plan = Arc::new(plan);
        self.mesh = None;
    }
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
    camera.blend = 1.;
    camera.scale = building::BUILD_ZOOM * 1.6;
    for _ in 0..2 {
        let mut bounds = Rect::NOTHING;
        for p in parts.clone() {
            for (&(cx, cy), col) in p.plan.iter().chain(&p.access) {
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
    field_map: super::shore_map::FieldMap,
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
            field_map: Default::default(),
        }
    }
}

impl ShorePanel {
    pub(super) fn visible_plan(&self) -> Option<&Arc<building::Plan>> {
        match &self.stage {
            Stage::Preview(p) if p.visible && !p.selected_plan.is_empty() => Some(&p.selected_plan),
            _ => None,
        }
    }

    pub(super) fn grove_demo(world: &World, intent: Intent, revision: u64) -> Self {
        let area = if intent == Intent::HarborGrove {
            harbor_demo_area(world)
        } else {
            FishingRecipe::Landing.demo_area(world)
        };
        let search = intent.search(&area).expect("Lokalt stranduppdrag");
        Self {
            area: Some(area),
            instruction: if intent == Intent::HarborGrove {
                "Skapa ett fiskeläge med strandbryn."
            } else {
                "Plantera ett strandbryn."
            }
            .into(),
            stage: Stage::Searching(search),
            focus_preview: true,
            revision,
            ..Self::default()
        }
    }

    pub(super) fn fishing_demo(world: &World, recipe: FishingRecipe) -> Self {
        let area = recipe.demo_area(world);
        let stage = Stage::Searching(recipe.search(&area));
        Self {
            area: Some(area),
            instruction: recipe.request().into(),
            stage,
            focus_preview: true,
            ..Self::default()
        }
    }
}

pub(super) fn harbor_demo_area(world: &World) -> ShoreArea {
    ShoreArea::rectangle([526, 378], [539, 396], world).expect("Borgfors östra flodstrand")
}

impl FishingRecipe {
    pub(super) fn demo_area(self, world: &World) -> ShoreArea {
        let (from, to) = match self {
            Self::Landing => ([495, 378], [512, 394]),
            Self::Village => ([506, 377], [535, 396]),
        };
        ShoreArea::rectangle(from, to, world).expect("Borgfors strandremsa")
    }

    fn request(self) -> &'static str {
        match self {
            Self::Landing => "Skapa ett litet fiskeläge.",
            Self::Village => "Bygg en fiskeby med bostäder och gångvägar till bryggan.",
        }
    }
}

impl Editor {
    fn set_shore_area(&mut self, area: Result<ShoreArea, &'static str>) {
        self.shore.stage = Stage::Idle;
        self.shore.focus_preview = false;
        match area {
            Ok(area) => {
                self.shore.first = None;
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
                        self.motion = None;
                        self.fit = false;
                        frame_parts(&mut self.camera, self.canvas, &self.world, proposals.iter());
                        self.shore.focus_preview = false;
                    }
                    let mut preview = Preview {
                        title: search.title(),
                        joint: matches!(search, Search::HarborGrove(_)),
                        selected_plan: Default::default(),
                        mesh: None,
                        visible: true,
                        focus: None,
                        inspected: None,
                        parts: proposals
                            .into_iter()
                            .map(|proposal| {
                                let name = proposal.preset.label();
                                let label = if proposal.access.is_empty() {
                                    name.into()
                                } else {
                                    format!("{name} med stig")
                                };
                                let site_note = proposal.water_steps(&self.world).map(|d| {
                                    format!("{d} byggceller från plantans mitt till närmaste vatten, räknat längs rutnätet. En terrängruta är {} byggceller bred.", building::SUB)
                                });
                                Part {
                                    proposal,
                                    selected: true,
                                    label,
                                    site_note,
                                }
                            })
                            .collect(),
                    };
                    preview.update_selection();
                    Ok(Stage::Preview(preview))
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
            if !matches!(self.shore.stage, Stage::Preview(_)) {
                self.shore
                    .field_map
                    .show(ui, &self.world, area, self.revision, &[], None);
            }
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
        match &mut self.shore.stage {
            Stage::Idle => {
                ui.label("Uppdrag");
                ui.add(
                    egui::TextEdit::multiline(&mut self.shore.instruction)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .char_limit(320),
                );
                ui.small(format!("Lokal Ollama · {}", ollama::MODEL));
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
                ui.small("Planera utan språkmodell");
                ui.horizontal_wrapped(|ui| {
                    for (label, intent, request) in [
                        (
                            "Planera fiskeläge",
                            Intent::FishingLanding,
                            FishingRecipe::Landing.request(),
                        ),
                        (
                            "Planera fiskeby",
                            Intent::FishingVillage,
                            FishingRecipe::Village.request(),
                        ),
                        (
                            "Planera strandbryn",
                            Intent::ShoreGrove,
                            "Plantera ett strandbryn med vass, björk och en.",
                        ),
                        (
                            "Fiskeläge med strandbryn",
                            Intent::HarborGrove,
                            "Skapa ett fiskeläge med strandbryn.",
                        ),
                    ] {
                        if ui
                            .add_enabled(self.shore.area.is_some(), egui::Button::new(label))
                            .on_hover_text(request)
                            .clicked()
                        {
                            self.finish();
                            self.shore.revision = self.revision;
                            self.shore.message.clear();
                            let area = self.shore.area.as_ref().unwrap();
                            match intent.search(area) {
                                Ok(search) => self.shore.stage = Stage::Searching(search),
                                Err(e) => self.shore.message = e.into(),
                            }
                            self.shore.instruction = request.into();
                            ui.ctx().request_repaint();
                        }
                    }
                });
            }
            Stage::Interpreting(_) => {
                ui.label(format!("Tolkar uppdraget med {}…", ollama::MODEL));
            }
            Stage::Searching(s) => {
                let (name, count) = s.progress();
                ui.label(format!("{name} · {count} rutor prövade"));
            }
            Stage::Preview(preview) => {
                let group = preview.parts.len() > 1;
                let mut hovered = None;
                let mut focused = None;
                if group {
                    heading(ui, preview.title);
                    let mut changed = false;
                    for (index, part) in preview.parts.iter_mut().enumerate() {
                        if preview.joint {
                            match index {
                                0 => {
                                    ui.small("Arkitekten · hamnen");
                                }
                                3 => {
                                    ui.small("Naturvårdaren · strandbrynet");
                                }
                                _ => {}
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new((index + 1).to_string())
                                    .monospace()
                                    .color(MUTED),
                            );
                            let response = ui.checkbox(&mut part.selected, &part.label);
                            let response = if let Some(note) = &part.site_note {
                                response.on_hover_text(note)
                            } else {
                                response
                            };
                            changed |= response.changed();
                            if response.hovered() {
                                hovered = Some(index);
                            }
                            if response.has_focus() {
                                focused = Some(index);
                            }
                        });
                    }
                    if changed {
                        preview.update_selection();
                    }
                    let selected = preview.parts.iter().filter(|p| p.selected).count();
                    ui.small(format!("{selected} av {} delar valda", preview.parts.len()));
                } else {
                    let p = &preview.parts[0].proposal;
                    ui.label(format!(
                        "{} · {} byggceller",
                        p.preset.label(),
                        p.plan.len()
                    ));
                }
                preview.focus = hovered.or(focused).or(preview.inspected);
                if let Some(area) = &self.shore.area {
                    let pins: Vec<_> = preview
                        .parts
                        .iter()
                        .map(|p| (&p.proposal, p.selected))
                        .collect();
                    if let Some(index) = self.shore.field_map.show(
                        ui,
                        &self.world,
                        area,
                        self.revision,
                        &pins,
                        preview.focus,
                    ) {
                        preview.inspected = Some(index);
                        preview.focus = Some(index);
                        self.fit = false;
                        self.motion = None;
                        frame_parts(
                            &mut self.camera,
                            self.canvas,
                            &self.world,
                            std::iter::once(pins[index].0),
                        );
                    }
                }
                if let Some(part) = preview.inspected.map(|i| &preview.parts[i]) {
                    if let Some(note) = &part.site_note {
                        ui.small(format!("{} · {note}", part.label));
                    }
                }
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut preview.visible, false, "Före");
                    ui.selectable_value(&mut preview.visible, true, "Med förslag");
                });
                let parts = &mut preview.parts;
                let has_selection = parts.iter().any(|p| p.selected);
                if ui
                    .add_enabled(has_selection, egui::Button::new("Visa förslaget").small())
                    .clicked()
                {
                    preview.inspected = None;
                    preview.focus = None;
                    self.fit = false;
                    self.motion = None;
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
            self.shore.focus_preview = false;
            self.shore.message = "Uppdraget avbröts.".into();
        }
        if !self.shore.message.is_empty() {
            ui.label(&self.shore.message);
        }
    }

    pub(super) fn shore_overlay(&mut self, painter: &Painter, rect: Rect, pointer: Option<Pos2>) {
        let project = |x: f32, y: f32| {
            self.camera.project(
                rect,
                x,
                y,
                self.camera.display_height(pos2(x, y), &self.world),
            )
        };
        let outline = |points: Vec<Pos2>, color| {
            painter.add(egui::Shape::closed_line(
                points.clone(),
                Stroke::new(3.5_f32, Color32::from_black_alpha(150)),
            ));
            painter.add(egui::Shape::closed_line(
                points,
                Stroke::new(1.5_f32, color),
            ));
        };
        if let Some(area) = &self.shore.area {
            outline(
                area.region
                    .border
                    .iter()
                    .map(|&[x, y]| project(x as f32, y as f32))
                    .collect(),
                ACCENT,
            );
        } else if let Some([x, y]) = self.shore.first {
            let a = pos2(x as f32, y as f32);
            painter.circle_filled(project(a.x, a.y), 3., ACCENT);
            if let Some(pointer) = pointer {
                let b =
                    crate::terrain::pick_ground(self.camera, rect, pointer, &self.world).floor();
                let min = a.min(b);
                let max = a.max(b) + vec2(1., 1.);
                let size = max - min;
                let outside = b.x < 0.
                    || b.y < 0.
                    || b.x >= self.world.base.level.w as f32
                    || b.y >= self.world.base.level.h as f32;
                let too_large = size.x.max(size.y) > ShoreArea::MAX_SIDE as f32;
                let color = if too_large || outside { GOLD } else { ACCENT };
                outline(
                    vec![
                        project(min.x, min.y),
                        project(max.x, min.y),
                        project(max.x, max.y),
                        project(min.x, max.y),
                    ],
                    color,
                );
                let limit = if outside {
                    " · utanför kartan".to_owned()
                } else if too_large {
                    format!(" · max {} × {}", ShoreArea::MAX_SIDE, ShoreArea::MAX_SIDE)
                } else {
                    String::new()
                };
                let font = FontId::proportional(13.);
                let text = painter.layout_no_wrap(
                    format!("{} × {} rutor{limit}", size.x as i32, size.y as i32),
                    font,
                    color,
                );
                let origin = rect
                    .shrink(5.)
                    .clamp(pointer + vec2(12., 16.) + text.size())
                    - text.size();
                painter.rect_filled(
                    Rect::from_min_size(origin, text.size()).expand(3.),
                    3.,
                    PANEL,
                );
                painter.galley(origin, text, color);
            }
        }
        if let Stage::Preview(preview) = &mut self.shore.stage {
            if !preview.visible || preview.selected_plan.is_empty() {
                return;
            }
            let generation = self.world.build.generation;
            if preview.mesh.as_ref().is_none_or(|m| {
                m.rect != rect
                    || m.camera != self.camera
                    || m.generation != generation
                    || m.revision != self.revision
            }) {
                let map_geometry = (!self.camera.voxel).then(|| {
                    let mut mesh = crate::terrain::proposal_mesh(
                        rect,
                        self.camera,
                        &self.world,
                        &preview.selected_plan,
                    );
                    mesh.texture_id = self.materials.id();
                    Arc::new(mesh)
                });
                preview.mesh = Some(PreviewMesh {
                    rect,
                    camera: self.camera,
                    revision: self.revision,
                    generation,
                    map_geometry,
                    path_outline: None,
                });
            }
            let mesh = preview.mesh.as_mut().unwrap();
            if let Some(map) = &mesh.map_geometry {
                painter.add(egui::Shape::Mesh(Arc::clone(map)));
            }
            if let Some(i) = preview.focus.filter(|&i| preview.parts[i].selected) {
                let part = &preview.parts[i];
                if !part.proposal.access.is_empty() {
                    if mesh
                        .path_outline
                        .as_ref()
                        .is_none_or(|(index, _)| *index != i)
                    {
                        mesh.path_outline = Some((
                            i,
                            path_outline(&part.proposal.access, &self.world, self.camera, rect),
                        ));
                    }
                    for &edge in &mesh.path_outline.as_ref().unwrap().1 {
                        painter.line_segment(edge, Stroke::new(1.25_f32, GOLD));
                    }
                }
                let (x, y) = building::center(part.proposal.anchor);
                let anchor = project(x, y);
                painter.circle_stroke(anchor, 10., Stroke::new(2_f32, GOLD));
                painter.text(
                    anchor + vec2(0., 15.),
                    Align2::CENTER_TOP,
                    &part.label,
                    FontId::proportional(13.),
                    GOLD,
                );
            }
        }
    }
}
