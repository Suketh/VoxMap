use super::*;
use crate::atlas::{Point, Region, RegionKind, MAX_CORNERS};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    List,
    World,
    Settlement(usize),
    Region(Option<usize>),
}

#[derive(Default)]
pub(super) struct Gazetteer {
    page: Page,
    search: String,
    name: String,
    city: bool,
    kind: RegionKind,
    // A border being drawn stays separate until the user saves a valid polygon.
    border: Option<Vec<Point>>,
    error: Option<&'static str>,
}

pub(super) fn settlement_type(ui: &mut Ui, city: &mut bool) {
    ui.horizontal(|ui| {
        ui.selectable_value(city, false, "By");
        ui.selectable_value(city, true, "Stad");
    });
}

impl Editor {
    pub(super) fn map_title(&self) -> &str {
        self.world
            .name
            .as_deref()
            .or_else(|| self.path.as_deref()?.file_stem()?.to_str())
            .or_else(|| self.recovery.as_ref()?.restored_name.as_deref())
            .or_else(|| {
                self.world
                    .base
                    .imported
                    .as_ref()
                    .map(|m| m.source.name.as_str())
            })
            .unwrap_or(if self.world.base.seed.is_some() {
                "Landskap"
            } else {
                "Bellaria"
            })
    }

    fn atlas_select(&mut self, page: Page) {
        let mut draft = Gazetteer {
            page,
            search: std::mem::take(&mut self.gazetteer.search),
            ..Default::default()
        };
        match page {
            Page::List => {}
            Page::World => draft.name = self.map_title().to_owned(),
            Page::Settlement(i) => {
                let v = &self.world.villages[i];
                draft.name = v.name.clone();
                draft.city = v.city;
            }
            Page::Region(Some(i)) => {
                let region = &self.world.regions[i];
                draft.name = region.name.clone();
                draft.kind = region.kind;
            }
            Page::Region(None) => draft.border = Some(Vec::new()),
        }
        self.gazetteer = draft;
    }

    pub(super) fn atlas_panel(&mut self, ui: &mut Ui) {
        ui.separator();
        let page = self.gazetteer.page;
        if page == Page::List {
            self.atlas_list(ui);
            return;
        }
        if ui
            .small_button("‹ Till atlasen")
            .on_hover_text("Stäng utan att spara utkastet")
            .clicked()
        {
            self.atlas_select(Page::List);
            return;
        }
        heading(
            ui,
            match page {
                Page::World => "Världens namn",
                Page::Settlement(_) => "Redigera ort",
                Page::Region(Some(_)) => "Redigera område",
                Page::Region(None) => "Nytt område",
                Page::List => unreachable!(),
            },
        );
        ui.label("Namn");
        let field = ui.add(
            egui::TextEdit::singleline(&mut self.gazetteer.name)
                .id_salt("atlas_name")
                .char_limit(64)
                .desired_width(f32::INFINITY),
        );
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        match page {
            Page::Settlement(i) => {
                settlement_type(ui, &mut self.gazetteer.city);
                if ui.button("Visa orten").clicked() {
                    let v = &self.world.villages[i];
                    let pos = pos2(v.x as f32 + 0.5, v.y as f32 + 0.5);
                    self.motion = None;
                    self.camera.blend = 1.;
                    self.camera.scale = 24.;
                    self.camera.pin(
                        self.canvas,
                        self.canvas.center(),
                        pos,
                        self.camera.display_height(pos, &self.world),
                    );
                    self.fit = false;
                }
            }
            Page::Region(index) => {
                ui.horizontal_wrapped(|ui| {
                    for k in [
                        RegionKind::Landscape,
                        RegionKind::Country,
                        RegionKind::District,
                        RegionKind::Reserve,
                    ] {
                        ui.selectable_value(&mut self.gazetteer.kind, k, k.label());
                    }
                });
                if self.gazetteer.kind == RegionKind::Reserve {
                    ui.small("Strandassistenten håller byggförslagen utanför gränsen. Du kan bygga här för hand.");
                }
                if let Some(points) = &mut self.gazetteer.border {
                    ui.label(format!("{} hörn · Klicka längs gränsen.", points.len()));
                    if ui
                        .add_enabled(!points.is_empty(), egui::Button::new("Ångra hörn"))
                        .clicked()
                    {
                        points.pop();
                        self.gazetteer.error = None;
                    }
                } else if let Some(i) = index {
                    if ui.button("Visa området").clicked() {
                        let mut bounds = Rect::NOTHING;
                        for &[x, y] in &self.world.regions[i].border {
                            bounds.extend_with(pos2(x as f32, y as f32));
                        }
                        self.motion = None;
                        self.camera.voxel = false;
                        self.camera.blend = 1.;
                        self.camera.fit(
                            self.canvas,
                            crate::world::Area {
                                x0: bounds.left() as usize,
                                y0: bounds.top() as usize,
                                x1: bounds.right() as usize,
                                y1: bounds.bottom() as usize,
                            },
                        );
                        self.camera.clamp(&self.world);
                        self.fit = false;
                    }
                    if ui.button("Rita om gränsen").clicked() {
                        self.gazetteer.border = Some(Vec::new());
                    }
                    if ui.small_button("Ta bort området").clicked() {
                        let previous = self.world.regions.remove(i);
                        self.status = format!("{} togs bort. Ctrl+Z ångrar.", previous.name);
                        self.record(Command::Region(i, Some(previous), None));
                        self.atlas_select(Page::List);
                        return;
                    }
                }
            }
            _ => {}
        }
        let ready = !self.gazetteer.name.trim().is_empty()
            && self.gazetteer.border.as_ref().is_none_or(|v| v.len() >= 3);
        if ui
            .add_enabled(ready, egui::Button::new("Spara ändring"))
            .clicked()
            || (enter && ready)
        {
            self.apply_atlas_edit();
        }
        if let Some(error) = self.gazetteer.error {
            ui.colored_label(GOLD, error);
        }
    }

    fn atlas_list(&mut self, ui: &mut Ui) {
        if ui.button("Ändra världens namn…").clicked() {
            self.atlas_select(Page::World);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Ny ort").clicked() {
                self.change_tool(Tool::Village);
                self.village_buildings = false;
                self.village_name.clear();
            }
            if ui.button("Rita område").clicked() {
                self.atlas_select(Page::Region(None));
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.gazetteer.search)
                .hint_text("Sök i atlasen")
                .desired_width(f32::INFINITY),
        );
        let query = self.gazetteer.search.trim().to_lowercase();
        let mut open = None;
        ui.label(RichText::new("Byar och städer").strong());
        let mut any = false;
        for (i, v) in self.world.villages.iter().enumerate() {
            if v.name.to_lowercase().contains(&query) {
                any = true;
                let kind = if v.city { "Stad" } else { "By" };
                if ui
                    .selectable_label(false, format!("{} · {}", v.name, kind))
                    .clicked()
                {
                    open = Some(Page::Settlement(i));
                }
            }
        }
        if !any {
            ui.weak(if query.is_empty() {
                "Inga orter ännu."
            } else {
                "Inga träffar."
            });
        }
        ui.label(RichText::new("Länder och områden").strong());
        any = false;
        for (i, region) in self.world.regions.iter().enumerate() {
            if region.name.to_lowercase().contains(&query) {
                any = true;
                if ui
                    .selectable_label(false, format!("{} · {}", region.name, region.kind.label()))
                    .clicked()
                {
                    open = Some(Page::Region(Some(i)));
                }
            }
        }
        if !any {
            ui.weak(if query.is_empty() {
                "Inga områden ännu."
            } else {
                "Inga träffar."
            });
        }
        if let Some(page) = open {
            self.atlas_select(page);
        }
    }

    fn apply_atlas_edit(&mut self) {
        self.finish();
        let d = &self.gazetteer;
        let change = match d.page {
            Page::List => return,
            Page::World => self.world.rename(&d.name),
            Page::Settlement(i) => self.world.edit_settlement(i, &d.name, d.city),
            Page::Region(i) => {
                let border = d.border.as_ref().or_else(|| {
                    i.and_then(|idx| self.world.regions.get(idx))
                        .map(|r| &r.border)
                });
                let Some(border) = border else { return };
                self.world.edit_region(
                    i,
                    Region {
                        name: d.name.clone(),
                        kind: d.kind,
                        border: border.clone(),
                    },
                )
            }
        };
        match change {
            Ok(cmd) => {
                if let Some(cmd) = cmd {
                    self.record(cmd);
                }
                self.status = format!(
                    "{} · Uppgifterna är sparade i atlasen.",
                    self.gazetteer.name.trim()
                );
                self.atlas_select(Page::List);
            }
            Err(msg) => self.gazetteer.error = Some(msg),
        }
    }

    pub(super) fn atlas_click(&mut self, r: Rect, screen: Pos2) {
        let hit = crate::terrain::pick_ground(self.camera, r, screen, &self.world);
        if let Some(points) = &mut self.gazetteer.border {
            let m = &self.world.base.level;
            if hit.x < 0. || hit.y < 0. || hit.x > m.w as f32 || hit.y > m.h as f32 {
                self.gazetteer.error = Some("Välj en punkt inom kartan.");
                return;
            }
            let point = [hit.x.round() as u32, hit.y.round() as u32];
            if points.len() == MAX_CORNERS {
                self.gazetteer.error = Some("Gränsen har redan 128 hörn.");
            } else if points.contains(&point) {
                self.gazetteer.error = Some("Hörnet finns redan. Spara för att sluta gränsen.");
            } else {
                points.push(point);
                self.gazetteer.error = None;
            }
        } else if self.gazetteer.page == Page::List {
            let nearest = self
                .world
                .villages
                .iter()
                .enumerate()
                .filter_map(|(i, v)| {
                    let pos = pos2(v.x as f32 + 0.5, v.y as f32 + 0.5);
                    let anchor = self.camera.project(
                        r,
                        pos.x,
                        pos.y,
                        self.camera.display_height(pos, &self.world),
                    ) - vec2(0., 9.);
                    let distance = screen.distance(anchor);
                    (distance <= 14.).then_some((i, distance))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _)) = nearest {
                self.atlas_select(Page::Settlement(i));
            } else if let Some((i, _)) = self
                .world
                .regions
                .iter()
                .enumerate()
                .filter(|(_, region)| region.contains(hit.x, hit.y))
                .min_by_key(|(_, region)| region.double_area())
            {
                self.atlas_select(Page::Region(Some(i)));
            }
        }
    }

    pub(super) fn region_layer(&self, p: &Painter, r: Rect, exporting: bool) -> Vec<Rect> {
        let mut occupied = Vec::<Rect>::new();
        let mut labels = Vec::new();
        let project = |x: f32, y: f32| {
            let height = if self.camera.voxel {
                self.world.surface(x, y).0
            } else {
                0.
            };
            self.camera.project(r, x, y, height)
        };
        let to_screen = |points: &[Point]| {
            points
                .iter()
                .map(|&[x, y]| project(x as f32, y as f32))
                .collect::<Vec<_>>()
        };
        for (i, region) in self.world.regions.iter().enumerate() {
            if !exporting
                && self.tool == Tool::Shore
                && !self.show_regions
                && region.kind != RegionKind::Reserve
            {
                continue;
            }
            let editing = !exporting
                && self.tool == Tool::Atlas
                && self.gazetteer.page == Page::Region(Some(i));
            let tint = match region.kind {
                RegionKind::Landscape => Color32::from_rgb(201, 225, 170),
                RegionKind::Country => GOLD,
                RegionKind::District => Color32::from_rgb(173, 218, 232),
                RegionKind::Reserve => Color32::from_rgb(242, 165, 122),
            };
            if !self.camera.voxel
                || editing
                || (!exporting
                    && (self.tool == Tool::Atlas
                        || (self.tool == Tool::Shore && region.kind == RegionKind::Reserve)))
            {
                let points = to_screen(&region.border);
                if r.intersects(Rect::from_points(&points)) {
                    p.add(egui::Shape::closed_line(
                        points.clone(),
                        Stroke::new(
                            if editing { 4_f32 } else { 3_f32 },
                            Color32::from_black_alpha(140),
                        ),
                    ));
                    p.add(egui::Shape::closed_line(
                        points,
                        Stroke::new(if editing { 2_f32 } else { 1_f32 }, tint),
                    ));
                }
            }
            let [x, y] = region.label_point();
            let at = project(x, y);
            if r.contains(at) {
                let font = FontId::proportional(if region.kind == RegionKind::Country {
                    18.
                } else {
                    15.
                });
                let label = p.layout_no_wrap(region.name.clone(), font, tint);
                let base = Rect::from_center_size(at, label.size());
                let candidate = [0., -1., 1., -2., 2.]
                    .into_iter()
                    .map(|n| base.translate(vec2(0., n * (base.height() + 5.))))
                    .find(|b| {
                        r.contains_rect(*b) && occupied.iter().all(|old| !old.intersects(*b))
                    });
                if let Some(b) = candidate {
                    let background = b.expand2(vec2(4., 1.));
                    occupied.push(background.expand(1.));
                    labels.push((b.min, background, label, tint));
                }
            }
        }
        for (at, background, label, tint) in labels {
            p.rect_filled(background, 3., Color32::from_black_alpha(165));
            p.galley(at, label, tint);
        }
        if !exporting && self.tool == Tool::Atlas {
            if let Some(border) = &self.gazetteer.border {
                let points = to_screen(border);
                if points.len() >= 3 {
                    p.add(egui::Shape::closed_line(
                        points.clone(),
                        Stroke::new(1_f32, GOLD),
                    ));
                }
                p.add(egui::Shape::line(points.clone(), Stroke::new(2_f32, GOLD)));
                for corner in points {
                    p.circle_filled(corner, 3.5, GOLD);
                }
            }
        }
        occupied
    }
}
