#[cfg(all(test, windows))]
mod agent_visual_tests;
#[cfg(test)]
mod atlas_tests;
mod atlas_ui;
mod build_ui;
mod house_ui;
mod import_ui;
#[cfg(test)]
mod integration_tests;
#[cfg(test)]
mod pan_tests;
#[cfg(all(test, unix))]
mod playground_tests;
#[cfg(test)]
mod recovery_tests;
mod recovery_ui;
mod shore_map;
mod shore_ui;
mod terrain_ui;
mod views_ui;
#[cfg(all(test, windows))]
mod visual_tests;
use crate::{
    building::{self, Brush, Settings, Spot},
    firstperson::{self, Walker},
    project,
    view::{self, Atlas, Camera},
    world::{Base, Command, Stroke as BrushStroke, Village, World},
};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui,
};
use std::{path::PathBuf, sync::Arc};

const PANEL: Color32 = Color32::from_rgb(27, 36, 42);
const ACCENT: Color32 = Color32::from_rgb(145, 215, 184);
const MUTED: Color32 = Color32::from_rgb(164, 185, 188);
const GOLD: Color32 = Color32::from_rgb(248, 198, 111);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pan,
    Sculpt,
    Biome,
    Lake,
    Village,
    Figure,
    Build,
    Select,
    Atlas,
    Shore,
}
impl Tool {
    fn label(self) -> &'static str {
        match self {
            Self::Pan => "Panorera",
            Self::Sculpt => "Forma mark",
            Self::Biome => "Måla biom",
            Self::Lake => "Sjö",
            Self::Village => "By / stad",
            Self::Figure => "Gubbe",
            Self::Build => "Bygg",
            Self::Select => "Markera objekt",
            Self::Atlas => "Atlas",
            Self::Shore => "Agenter",
        }
    }
}
struct Gesture {
    stroke: BrushStroke,
    last: Option<Pos2>,
    screen: Option<Pos2>,
    ridge_plane: Option<f32>,
}
/// Camera motion between map and voxel view, or between voxel headings.
#[derive(Clone, Copy)]
struct Motion {
    start: f64,
    /// Ground point held at `anchor` on screen while the camera moves.
    focus: Pos2,
    /// Height of the held point; a wall hit is lower than the roof above it.
    z: f32,
    anchor: Pos2,
    turn: (f32, f32),
    blend: (f32, f32),
}
const MOTION_SECONDS: f64 = 0.45;
const ZOOM_TILT_START: f32 = 4.5;
const ZOOM_TILT_END: f32 = 22.0;

fn zoom_blend(scale: f32) -> f32 {
    let t = ((scale.ln() - ZOOM_TILT_START.ln()) / (ZOOM_TILT_END.ln() - ZOOM_TILT_START.ln()))
        .clamp(0., 1.);
    t * t * (3. - 2. * t)
}
struct Entry {
    before: u64,
    after: u64,
    cmd: Command,
}

pub struct Editor {
    pub sunlight: Option<Arc<std::sync::Mutex<crate::sunlight::Sunlight>>>,
    sun_enabled: bool,
    atmosphere_enabled: bool,
    air: crate::sunlight::Air,
    bookmark_name: String,
    export_path: Option<PathBuf>,
    capture_started: Option<std::time::Instant>,
    emitters: Vec<crate::ambient::Emitter>,
    import_dialog: Option<import_ui::ImportDialog>,
    show_original: bool,
    house_preview: Option<house_ui::Preview>,
    selected_house: Option<u32>,
    selected_woodland: Option<crate::houses::WoodlandSelection>,
    moving_house: bool,
    house_drag: Option<egui::Vec2>,
    build_settings: Settings,
    show_build_grid: bool,
    show_grid: bool,
    show_coast: bool,
    show_relief: bool,
    show_places: bool,
    show_regions: bool,
    export_names: bool,
    gazetteer: atlas_ui::Gazetteer,
    shore: shore_ui::ShorePanel,
    show_suggestions: bool,
    show_wildlife: bool,
    suggestions: Vec<crate::settlement::Suggestion>,
    suggestions_dirty: bool,
    line_start: Option<Spot>,
    last_placed: Option<(Spot, Settings)>,
    copied_settings: Option<Settings>,
    copied_woodland: Option<crate::houses::WoodlandSelection>,
    context_menu: Option<(Pos2, Spot)>,
    context_menu_fresh: bool,
    random_seq: u32,
    build_drag: Option<BuildDrag>,
    new_seed: Option<u32>,
    populate_landscape: bool,
    detail: crate::detail::Detail,
    fine: crate::cartography::fine::FineMap,
    terrain_generation: u64,
    drape: Option<crate::drape::Drape>,
    world: World,
    atlas: Atlas,
    materials: egui::TextureHandle,
    camera: Camera,
    fit: bool,
    canvas: Rect,
    tool: Tool,
    land_brush: crate::sculpt::Brush,
    sculpt_mode: crate::sculpt::Mode,
    biome: Option<crate::import::Terrain>,
    woodland: crate::import::WoodlandProfile,
    village_name: String,
    village_buildings: bool,
    village_is_city: bool,
    asset_search: String,
    asset_preview: Option<build_ui::AssetPreview>,
    gesture: Option<Gesture>,
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    revision: u64,
    saved: u64,
    serial: u64,
    recovery: Option<recovery_ui::Recovery>,
    path: Option<PathBuf>,
    status: String,
    hovered: Option<Pos2>,
    close_ok: bool,
    show_changelog: bool,
    walker: Option<Walker>,
    first_person: bool,
    view_image: Option<(Walker, [usize; 2], u64, egui::TextureHandle)>,
    motion: Option<Motion>,
    mesh: Option<CachedMesh>,
}
struct CachedMesh {
    rect: Rect,
    camera: Camera,
    generation: u64,
    proposal: Option<Arc<building::Plan>>,
    /// Version of the draped fine map the mesh addresses, if any.
    drape: Option<u64>,
    geometry: Arc<egui::Mesh>,
    pan: Option<crate::terrain::pan::PanCache>,
}
#[derive(Default)]
struct BuildDrag {
    last: Option<Spot>,
    changes: std::collections::BTreeMap<Spot, (Option<building::Column>, Option<building::Column>)>,
}

impl Editor {
    pub fn new(ctx: &egui::Context, initial: Option<PathBuf>) -> Self {
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = PANEL;
        style.visuals.override_text_color = Some(Color32::from_rgb(230, 236, 231));
        style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(45, 59, 65);
        style.visuals.selection.bg_fill = Color32::from_rgb(55, 96, 85);
        style.spacing.button_padding = vec2(10., 6.);
        style.spacing.item_spacing = vec2(7., 8.);
        ctx.set_style(style);
        use crate::example::Scene;
        let initial_name = initial.as_deref().and_then(|p| p.to_str());
        let recipe = match initial_name {
            Some("--fiskelage") => Some(crate::shore::FishingRecipe::Landing),
            Some("--fiskeby") => Some(crate::shore::FishingRecipe::Village),
            _ => None,
        };
        let grove = match initial_name {
            Some("--strandbryn") => Some(crate::shore::Intent::ShoreGrove),
            Some("--naturhamn") => Some(crate::shore::Intent::HarborGrove),
            _ => None,
        };
        let shore_demo =
            grove.is_some() || recipe.is_some() || initial_name == Some("--strandassistent");
        let example = match initial_name {
            Some("--byggexempel") => Some(Scene::Village),
            Some("--kusthamn") => Some(Scene::Harbor),
            Some("--borgfors") => Some(Scene::Borgfors),
            _ if shore_demo => Some(Scene::Borgfors),
            Some("--referens") => Some(Scene::ReferenceMap),
            _ => None,
        };
        let import_dialog = initial
            .as_ref()
            .filter(|p| crate::import::is_image(p))
            .map(|p| import_ui::ImportDialog::open(ctx, p.clone()));
        let base = if example.is_some() {
            None
        } else {
            Some(Base::bellaria())
        };
        let mut status = String::from("Bellaria är redo.");
        let loaded = if let Some(scene) = example {
            status = scene.title().into();
            Some(scene.build())
        } else if import_dialog.is_some() {
            None
        } else {
            initial.as_ref().and_then(|path| {
                match project::load(path, base.as_ref().unwrap().clone()) {
                    Ok(p) => {
                        status = "Kartan öppnades.".into();
                        Some(p)
                    }
                    Err(e) => {
                        status = format!("Kunde inte öppna kartan. {e}");
                        None
                    }
                }
            })
        };
        let fit = loaded.is_none();
        let (world, camera) =
            loaded.unwrap_or_else(|| (World::new(base.unwrap()), Camera::default()));
        let atlas = Atlas::new(ctx, &world);
        let materials = crate::materials::load(ctx);
        let suggestions = crate::settlement::suggest(&world);
        Self {
            import_dialog,
            sunlight: None,
            sun_enabled: true,
            atmosphere_enabled: true,
            air: Default::default(),
            bookmark_name: String::new(),
            export_path: None,
            capture_started: None,
            emitters: Vec::new(),
            show_original: false,
            house_preview: None,
            selected_woodland: None,
            selected_house: if example == Some(Scene::Village) {
                world.houses.last_key_value().map(|(&id, _)| id)
            } else {
                None
            },
            moving_house: false,
            house_drag: None,
            build_settings: Settings {
                style: building::VillageStyle::Auto,
                ..Settings::default()
            },
            show_build_grid: false,
            show_grid: false,
            show_coast: true,
            show_relief: true,
            show_places: true,
            show_regions: true,
            export_names: false,
            gazetteer: Default::default(),
            shore: if let Some(intent) = grove {
                shore_ui::ShorePanel::grove_demo(&world, intent, 0)
            } else if let Some(recipe) = recipe {
                shore_ui::ShorePanel::fishing_demo(&world, recipe)
            } else {
                Default::default()
            },
            show_suggestions: true,
            show_wildlife: true,
            suggestions,
            suggestions_dirty: false,
            line_start: None,
            last_placed: None,
            copied_settings: None,
            copied_woodland: None,
            context_menu: None,
            context_menu_fresh: false,
            random_seq: 1,
            build_drag: None,
            new_seed: None,
            populate_landscape: true,
            detail: Default::default(),
            fine: Default::default(),
            terrain_generation: 0,
            drape: None,
            world,
            atlas,
            materials,
            camera,
            fit,
            canvas: Rect::NOTHING,
            tool: if shore_demo {
                Tool::Shore
            } else if example == Some(Scene::Village) {
                Tool::Select
            } else {
                Tool::Pan
            },
            land_brush: Default::default(),
            sculpt_mode: crate::sculpt::Mode::Raise,
            biome: Some(crate::import::Terrain::Forest),
            woodland: Default::default(),
            village_name: String::new(),
            village_buildings: true,
            village_is_city: false,
            asset_search: String::new(),
            asset_preview: None,
            gesture: None,
            undo: vec![],
            redo: vec![],
            revision: 0,
            saved: 0,
            serial: 0,
            recovery: None,
            path: if fit || example.is_some() {
                None
            } else {
                initial
            },
            status,
            hovered: None,
            close_ok: false,
            show_changelog: false,
            mesh: None,
            walker: None,
            first_person: false,
            view_image: None,
            motion: None,
        }
    }
    fn finish(&mut self) {
        if let Some(d) = self.build_drag.take() {
            let changes: building::Changes = d
                .changes
                .into_iter()
                .filter(|(_, v)| v.0 != v.1)
                .map(|(p, (a, b))| (p, a, b))
                .collect();
            if !changes.is_empty() {
                self.record(Command::Build(changes, None));
            }
        }
        if let Some(g) = self.gesture.take() {
            if let Some(cmd) = self.world.finish(g.stroke) {
                self.record(cmd);
                self.status = match self.terrain_operation() {
                    Some(crate::sculpt::Operation::Lake) => "Sjön målades.".into(),
                    Some(crate::sculpt::Operation::Biome(Some(kind))) => {
                        format!("{} målades.", kind.label())
                    }
                    Some(crate::sculpt::Operation::Biome(None)) => {
                        "Grundbiomen återställdes.".into()
                    }
                    Some(crate::sculpt::Operation::Woodland(_, profile)) if profile.density == 0 => {
                        "Gläntan målades.".into()
                    }
                    Some(crate::sculpt::Operation::Woodland(kind, profile)) => {
                        format!("{} målades med {} % täthet.", kind.label(), profile.density)
                    }
                    Some(crate::sculpt::Operation::Shape(crate::sculpt::Mode::Ridge)) => {
                        "Bergsryggen formades.".into()
                    }
                    _ => "Terrängens höjd ändrades.".into(),
                };
            } else {
                self.status = "Inga rutor ändrades.".into();
            }
        }
    }
    fn invalidate_suggestions(&mut self, cmd: &Command) {
        if let Command::Batch(parts) = cmd {
            for part in parts {
                self.invalidate_suggestions(part);
            }
        }
        self.suggestions_dirty |= matches!(
            cmd,
            Command::Region(_, _, _)
                | Command::Paint(_)
                | Command::Village(_)
                | Command::Build(_, Some(_))
                | Command::Houses(_, _, _, Some(_))
        );
    }
    fn record(&mut self, cmd: Command) {
        self.invalidate_suggestions(&cmd);
        self.last_placed = None;
        self.serial += 1;
        self.undo.push(Entry {
            before: self.revision,
            after: self.serial,
            cmd,
        });
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.revision = self.serial;
        self.redo.clear();
    }
    fn history(&mut self, forward: bool) {
        self.finish();
        let entry = if forward {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some(e) = entry {
            self.last_placed = None;
            self.world.replay(&e.cmd, forward);
            self.selected_woodland = None;
            self.invalidate_suggestions(&e.cmd);
            self.gazetteer = Default::default();
            if self.selected_house.is_some() && self.selection().is_none() {
                self.selected_house = None;
            }
            self.moving_house = false;
            self.house_drag = None;
            self.mesh = None;
            self.line_start = None;
            self.revision = if forward { e.after } else { e.before };
            if forward {
                self.undo.push(e);
            } else {
                self.redo.push(e);
            }
            self.status = if forward {
                "Ändringen gjordes om."
            } else {
                "Ändringen ångrades."
            }
            .into();
        }
    }
    fn file_dialog(&self) -> rfd::FileDialog {
        let dialog = rfd::FileDialog::new().add_filter("VoxMap", &["voxmap"]);
        let source = self.path.clone().or_else(|| std::env::current_exe().ok());
        if let Some(folder) = source.as_ref().and_then(|p| p.parent()) {
            dialog.set_directory(folder)
        } else {
            dialog
        }
    }
    fn save(&mut self, as_new: bool) -> bool {
        self.finish();
        let path = if as_new { None } else { self.path.clone() }.or_else(|| {
            let default_name = if self.recovery.as_ref().is_some_and(|r| r.restored_name.is_some()) {
                "Återställd karta.voxmap"
            } else if self.world.base.imported.is_some() {
                "Kartbild.voxmap"
            } else if self.world.base.seed.is_some() {
                "Landskap.voxmap"
            } else {
                "Bellaria.voxmap"
            };
            self.file_dialog()
                .set_file_name(
                    self.path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or(default_name),
                )
                .save_file()
        });
        let Some(mut p) = path else {
            return false;
        };
        if p.extension().is_none() {
            p.set_extension("voxmap");
        }
        match project::save(&p, &self.world, self.camera) {
            Ok(()) => {
                self.status = format!("Sparad i {}", p.display());
                self.path = Some(p);
                self.saved = self.revision;
                self.clear_checkpoint();
                true
            }
            Err(e) => {
                self.status = format!("Kunde inte spara. {e}");
                false
            }
        }
    }
    fn may_leave(&mut self) -> bool {
        self.finish();
        if self.revision == self.saved {
            return true;
        }
        use rfd::{MessageButtons, MessageDialog, MessageDialogResult};
        match MessageDialog::new()
            .set_title("Osparade ändringar")
            .set_description("Vill du spara kartan innan du fortsätter?")
            .set_buttons(MessageButtons::YesNoCancel)
            .show()
        {
            MessageDialogResult::Yes => self.save(false),
            MessageDialogResult::No => true,
            _ => false,
        }
    }
    fn open(&mut self, ctx: &egui::Context) {
        self.finish();
        let Some(path) = self
            .file_dialog()
            .add_filter("Kartbilder", &["png", "jpg", "jpeg"])
            .pick_file()
        else {
            return;
        };
        if crate::import::is_image(&path) {
            self.import_dialog = Some(import_ui::ImportDialog::open(ctx, path));
            return;
        }
        if !self.may_leave() {
            return;
        }
        match project::load(&path, self.world.base.clone()) {
            Ok((world, cam)) => {
                self.replace_world(ctx, world, cam, Some(path));
                self.status = "Kartan öppnades.".into();
            }
            Err(e) => self.status = format!("Kunde inte öppna kartan. {e}"),
        }
    }
    fn replace_world(
        &mut self,
        ctx: &egui::Context,
        world: World,
        cam: Camera,
        path: Option<PathBuf>,
    ) {
        self.finish();
        self.clear_checkpoint();
        self.line_start = None;
        self.atlas = Atlas::new(ctx, &world);
        self.detail = Default::default();
        self.fine = Default::default();
        self.drape = None;
        self.context_menu = None;
        self.last_placed = None;
        self.world = world;
        self.shore = Default::default();
        self.air.clear();
        self.gazetteer = Default::default();
        self.village_is_city = false;
        self.suggestions = crate::settlement::suggest(&self.world);
        self.suggestions_dirty = false;
        self.walker = None;
        self.first_person = false;
        self.motion = None;
        self.view_image = None;
        self.show_original = false;
        self.house_preview = None;
        self.selected_house = None;
        self.selected_woodland = None;
        self.moving_house = false;
        self.house_drag = None;
        self.camera = cam;
        self.fit = false;
        self.path = path;
        self.bookmark_name.clear();
        self.mesh = None;
        self.revision = 0;
        self.saved = 0;
        self.undo.clear();
        self.redo.clear();
        self.tool = Tool::Pan;
        self.village_name.clear();
    }
    fn change_tool(&mut self, t: Tool) {
        self.finish();
        if self.tool != t {
            self.selected_woodland = None;
            self.gazetteer = Default::default();
            if self.tool == Tool::Shore {
                self.shore = Default::default();
            }
        }
        self.first_person = false;
        self.moving_house = false;
        self.house_drag = None;
        self.line_start = None;
        if t == Tool::Build
            && self.tool != Tool::Build
            && !self.camera.voxel
            && self.canvas.is_positive()
        {
            self.toggle();
        }
        self.tool = t;
        if self.terrain_operation().is_some() {
            self.show_original = false;
        }
    }
    /// Tips between map and voxel view. The view animates; the point at the centre stays.
    fn toggle(&mut self) {
        self.finish();
        self.house_drag = None;
        if !self.canvas.is_positive() {
            return;
        }
        // A selected house stays where it is on screen; otherwise the centre of the view.
        let r = self.canvas;
        let house = self
            .selection()
            .filter(|_| self.tool == Tool::Select)
            .map(|h| {
                let (x, y) = building::center(h.center());
                pos2(x, y)
            })
            .and_then(|focus| {
                let z = self.camera.display_height(focus, &self.world);
                let at = self.camera.project(r, focus.x, focus.y, z);
                r.contains(at).then_some((at, focus))
            });
        let blend = self.camera.blend;
        let to_voxel = !self.camera.voxel || self.motion.is_some_and(|m| m.blend.1 == 0.);
        if to_voxel && !self.camera.voxel {
            let hold = house
                .unwrap_or_else(|| (r.center(), self.camera.pick(r, r.center(), &self.world).0));
            self.camera.voxel = true;
            self.camera.blend = 0.;
            self.camera.pin(r, hold.0, hold.1, 0.);
            self.motion = None;
            self.animate(self.camera.turn, (0., 1.), Some(hold));
        } else {
            let target = if to_voxel { 1. } else { 0. };
            self.animate(self.camera.turn, (blend, target), house);
        }
    }
    /// Turns the voxel view to the heading `target` (degrees).
    fn turn_view(&mut self, target: f32) {
        if !self.camera.voxel {
            return;
        }
        let blend = self.motion.map_or(1., |m| m.blend.1);
        self.animate(target, (self.camera.blend, blend), None);
    }
    /// Starts a camera motion holding the ground point `hold.1` at screen point `hold.0`;
    /// by default whatever is at the centre (or what a running motion already holds).
    fn animate(&mut self, turn: f32, blend: (f32, f32), hold: Option<(Pos2, Pos2)>) {
        let r = self.canvas;
        let (anchor, focus, z) = match (hold, self.motion) {
            (Some((anchor, focus)), _) => (
                anchor,
                focus,
                self.camera.display_height(focus, &self.world),
            ),
            (None, Some(m)) => (m.anchor, m.focus, m.z),
            (None, None) => {
                let (focus, z) = self.camera.pick(r, r.center(), &self.world);
                let z = if self.camera.voxel && self.camera.relief() > 1e-4 {
                    z
                } else {
                    self.camera.display_height(focus, &self.world)
                };
                (r.center(), focus, z)
            }
        };
        self.motion = Some(Motion {
            start: f64::NAN,
            focus,
            z,
            anchor,
            turn: (self.camera.turn, turn),
            blend,
        });
    }
    /// Advances the camera motion one frame and keeps the centre of the view in place.
    fn step_motion(&mut self, ctx: &egui::Context, r: Rect) {
        let Some(m) = &mut self.motion else { return };
        let now = ctx.input(|i| i.time);
        if m.start.is_nan() {
            m.start = now;
        }
        let m = *m;
        let t = ((now - m.start) / MOTION_SECONDS).clamp(0., 1.) as f32;
        let ease = if t < 0.5 {
            4. * t * t * t
        } else {
            1. - (-2. * t + 2.).powi(3) / 2.
        };
        let focus = m.focus;
        self.camera.turn = m.turn.0 + (m.turn.1 - m.turn.0) * ease;
        self.camera.blend = m.blend.0 + (m.blend.1 - m.blend.0) * ease;
        if t >= 1. {
            self.motion = None;
            self.camera.turn = m.turn.1.rem_euclid(360.);
            if m.blend.1 == 0. {
                self.camera.voxel = false;
                self.camera.blend = 1.;
            }
        } else {
            ctx.request_repaint();
        }
        self.camera.pin(r, m.anchor, focus, m.z);
        self.camera.clamp(&self.world);
    }
    fn zoom(&mut self, r: Rect, screen: Pos2, scale: f32) {
        let (point, _) = self.camera.pick(r, screen, &self.world);
        self.motion = None;
        let old_scale = self.camera.scale;
        self.camera.scale = scale.clamp(0.06, building::MAX_ZOOM);
        if !self.camera.voxel && self.camera.scale > ZOOM_TILT_START {
            self.camera.voxel = true;
            self.camera.blend = zoom_blend(self.camera.scale);
        } else if self.camera.voxel && (self.camera.blend < 1. || old_scale >= ZOOM_TILT_START) {
            if self.camera.scale <= ZOOM_TILT_START {
                self.camera.voxel = false;
                self.camera.blend = 1.;
            } else {
                self.camera.blend = zoom_blend(self.camera.scale);
            }
        }
        let z = self.camera.display_height(point, &self.world);
        self.camera.pin(r, screen, point, z);
        self.camera.clamp(&self.world);
    }
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.new_seed.is_some() || self.import_dialog.is_some() {
            return;
        }
        use egui::Key;
        let key = |k| ctx.input(|i| i.key_pressed(k));
        let command = ctx.input(|i| i.modifiers.command);
        let shift = ctx.input(|i| i.modifiers.shift);
        if command && key(Key::S) {
            self.save(shift);
        }
        if command && key(Key::O) {
            self.open(ctx);
        }
        let focused = ctx.memory(|m| m.focused());
        if focused.is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some()) {
            return;
        }
        if self.first_person {
            if key(Key::Escape) || key(Key::F) {
                self.first_person = false;
            }
            return;
        }
        if command {
            if key(Key::Z) {
                self.history(shift);
            } else if key(Key::Y) {
                self.history(true);
            } else if key(Key::C) {
                self.copy_selected_house();
            } else if key(Key::V) {
                let spot = ctx
                    .input(|i| i.pointer.hover_pos())
                    .filter(|p| self.canvas.contains(*p))
                    .map(|p| {
                        let (hit, _) = self.camera.pick(self.canvas, p, &self.world);
                        building::snapped(hit.x, hit.y, 1)
                    })
                    .unwrap_or_else(|| {
                        building::snapped(self.camera.center[0], self.camera.center[1], 1)
                    });
                self.paste_copied_at(spot);
            }
            return;
        }
        for (k, t) in [
            (Key::Num1, Tool::Pan),
            (Key::Num2, Tool::Sculpt),
            (Key::Num3, Tool::Lake),
            (Key::Num4, Tool::Village),
            (Key::Num5, Tool::Biome),
            (Key::Num6, Tool::Atlas),
            (Key::Num7, Tool::Figure),
        ] {
            if key(k) {
                self.change_tool(t);
            }
        }
        if key(Key::Tab) {
            self.toggle();
        }
        if (key(Key::Delete) || key(Key::Backspace))
            && (self.selected_house.is_some() || self.selected_woodland.is_some())
        {
            self.delete_selected_house();
        }
        if self.camera.voxel {
            let base = self.motion.map_or(self.camera.turn, |m| m.turn.1);
            if key(Key::Q) {
                self.turn_view(base - 90.);
            }
            if key(Key::E) {
                self.turn_view(base + 90.);
            }
        }
        if key(Key::V) {
            self.change_tool(Tool::Select);
        }
        if self.tool == Tool::Select {
            if key(Key::Escape) {
                if self.moving_house || self.house_drag.is_some() {
                    self.moving_house = false;
                    self.house_drag = None;
                } else {
                    self.selected_house = None;
                    self.selected_woodland = None;
                }
            }
            if let Some(h) = self.selection().cloned() {
                if key(Key::R) {
                    self.commit_house(h.door, h.turn + 1, h.slate);
                }
                let sx = i32::from(key(Key::ArrowRight)) - i32::from(key(Key::ArrowLeft));
                let sy = i32::from(key(Key::ArrowDown)) - i32::from(key(Key::ArrowUp));
                // Arrows follow the screen, also when the voxel view is turned.
                let (c, s) = if self.camera.voxel {
                    let q = (self.camera.heading() / 90.).round() as i32;
                    [(1, 0), (0, 1), (-1, 0), (0, -1)][q.rem_euclid(4) as usize]
                } else {
                    (1, 0)
                };
                let (dx, dy) = (sx * c + sy * s, -sx * s + sy * c);
                if dx != 0 || dy != 0 {
                    self.commit_house((h.door.0 + dx, h.door.1 + dy), h.turn, h.slate);
                }
            }
        }
        if key(Key::B) {
            self.change_tool(if self.tool == Tool::Build {
                Tool::Pan
            } else {
                Tool::Build
            });
        }
        if self.tool == Tool::Build {
            if key(Key::R) {
                self.build_settings.turn = (self.build_settings.turn + 1) % 4;
            }
            if key(Key::Escape) {
                self.line_start = None;
                self.finish();
            }
            if key(Key::Enter) {
                self.line_start = None;
            }
        }
        if key(Key::Home) {
            self.fit = true;
        }
        if key(Key::F) && self.walker.is_some() {
            self.first_person = true;
        }
    }
    fn top(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("verktygsrad")
            .exact_height(56.)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(8.);
                    let (mark, _) = ui.allocate_exact_size(vec2(25., 28.), Sense::hover());
                    let p = ui.painter();
                    let c = mark.center();
                    for (dy, ink) in [(5., Color32::from_rgb(65, 118, 110)), (0., ACCENT)] {
                        p.add(egui::Shape::convex_polygon(
                            vec![
                                c + vec2(-12., dy),
                                c + vec2(0., dy - 7.),
                                c + vec2(12., dy),
                                c + vec2(0., dy + 7.),
                            ],
                            ink,
                            Stroke::NONE,
                        ));
                    }
                    ui.label(RichText::new("VoxMap").size(23.).strong());
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(env!("CARGO_PKG_VERSION"))
                                    .size(14.)
                                    .color(if self.show_changelog { ACCENT } else { MUTED }),
                            )
                            .frame(false),
                        )
                        .on_hover_text("Visa ändringslogg (CHANGELOG)")
                        .clicked()
                    {
                        self.show_changelog = !self.show_changelog;
                    }
                    ui.separator();
                    ui.add_space(5.);
                    let title = self.map_title();
                    let width = (ui.available_width() - 425.).clamp(50., 195.);
                    ui.add_sized(
                        [width, 25.],
                        egui::Label::new(RichText::new(title).size(16.)).truncate(),
                    )
                    .on_hover_text(title);
                    if self.revision != self.saved || self.gesture.is_some() {
                        ui.label(RichText::new("•").color(GOLD))
                            .on_hover_text("Osparade ändringar");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Spara som…").clicked() {
                            self.save(true);
                        }
                        if ui.button("Spara").on_hover_text("Ctrl+S").clicked() {
                            self.save(false);
                        }
                        if ui.button("Öppna…").on_hover_text("Ctrl+O").clicked() {
                            self.open(ctx);
                        }
                        if ui.button("Ny värld…").clicked() {
                            self.new_seed = Some(
                                std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_millis() as u32,
                            );
                        }
                        ui.separator();
                        if ui
                            .add_enabled(!self.redo.is_empty(), egui::Button::new("Gör om"))
                            .on_hover_text("Ctrl+Y")
                            .clicked()
                        {
                            self.history(true);
                        }
                        if ui
                            .add_enabled(!self.undo.is_empty(), egui::Button::new("Ångra"))
                            .on_hover_text("Ctrl+Z")
                            .clicked()
                        {
                            self.history(false);
                        }
                    });
                });
            });
        if self.show_changelog {
            let mut open = self.show_changelog;
            egui::Window::new("Ändringslogg – VoxMap")
                .open(&mut open)
                .default_size([520., 420.])
                .resizable(true)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(include_str!("../CHANGELOG.md")).size(13.),
                            )
                            .wrap(),
                        );
                    });
                });
            self.show_changelog = open;
        }
    }
    fn navigator(&mut self, ui: &mut Ui) {
        let (r, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), 129.), Sense::click_and_drag());
        let p = ui.painter_at(r);
        p.rect_filled(r, 4., view::SEA);
        let mut nav = Camera::default();
        nav.fit(r, self.world.base.bounds);
        let l = &self.world.base.level;
        let min = nav.project(r, 0., 0., 0.);
        p.image(
            self.atlas.small.id(),
            Rect::from_min_size(min, vec2(l.w as f32, l.h as f32) * nav.scale),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        for v in &self.world.villages {
            let at = nav.project(r, v.x as f32 + 0.5, v.y as f32 + 0.5, 0.);
            p.circle_filled(at, 2., GOLD);
        }
        if self.canvas.is_positive() {
            let points = self
                .camera
                .footprint(self.canvas)
                .map(|pt| nav.project(r, pt.x, pt.y, 0.));
            p.add(egui::Shape::closed_line(
                points.to_vec(),
                Stroke::new(1_f32, ACCENT),
            ));
            let (focus, _) = self
                .camera
                .pick(self.canvas, self.canvas.center(), &self.world);
            let c = nav.project(r, focus.x, focus.y, 0.);
            p.circle_stroke(c, 3., Stroke::new(1_f32, Color32::WHITE));
        }
        p.rect_stroke(
            r,
            4.,
            Stroke::new(1_f32, Color32::from_rgb(64, 83, 88)),
            StrokeKind::Inside,
        );
        if resp.is_pointer_button_down_on() || resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                self.finish();
                self.motion = None;
                let target = pos2((pos.x - min.x) / nav.scale, (pos.y - min.y) / nav.scale);
                let height = self.camera.display_height(target, &self.world);
                if self.canvas.is_positive() {
                    self.camera
                        .pin(self.canvas, self.canvas.center(), target, height);
                }
                self.camera.clamp(&self.world);
            }
        }
        resp.on_hover_text("Klicka eller dra för att flytta kartans fokus.");
    }
    fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("panel").exact_width(232.).resizable(false)
            .frame(egui::Frame::new().inner_margin(14).fill(PANEL)).show(ctx,|ui| {
            egui::ScrollArea::vertical().show(ui,|ui| {
                heading(ui,"Navigator"); self.navigator(ui);
                ui.horizontal(|ui| {
                    if ui.button("Hela kartan").on_hover_text("Home").clicked() {self.fit=true;}
                    let local=matches!(self.tool,Tool::Build|Tool::Select);
                    if ui.button(if local{"Byggzoom"}else{"Närbild"}).on_hover_text("Zooma in på kartans mitt").clicked() && self.canvas.is_positive() {
                        if local{self.build_zoom(self.canvas,self.canvas.center());}else{self.zoom(self.canvas,self.canvas.center(),8.);}
                    }
                });
                ui.add_space(4.);ui.separator();
                ui.horizontal_wrapped(|ui|{
                    if ui.selectable_label(!matches!(self.tool,Tool::Build|Tool::Select|Tool::Atlas|Tool::Shore),"Terräng").clicked(){self.change_tool(Tool::Pan);}
                    if ui.selectable_label(self.tool==Tool::Build,"Bygg").on_hover_text("Byggläge (B)").clicked(){self.change_tool(Tool::Build);}
                    if ui.selectable_label(self.tool==Tool::Select,"Markera").on_hover_text("Markera byggnader och objekt (V)").clicked(){self.change_tool(Tool::Select);}
                    if ui.selectable_label(self.tool==Tool::Atlas,"Atlas").on_hover_text("Namn på världen, orter och områden (6)").clicked(){self.change_tool(Tool::Atlas);}
                    if ui.selectable_label(self.tool==Tool::Shore,"Agenter").on_hover_text("Föreslå en placering vid stranden").clicked(){self.change_tool(Tool::Shore);}
                });
                if self.tool==Tool::Shore{self.shore_panel(ui);}else if self.tool==Tool::Atlas{self.atlas_panel(ui);}else if self.tool==Tool::Select{self.house_panel(ui);}else if self.tool==Tool::Build{self.building_panel(ui);}else{
                for (tool,k) in [(Tool::Pan,"1"),(Tool::Sculpt,"2"),(Tool::Lake,"3"),(Tool::Village,"4"),(Tool::Biome,"5"),(Tool::Figure,"7")] {
                    if tool_button(ui,tool,k,self.tool==tool) { self.change_tool(tool); }
                }
                ui.add_space(4.);ui.separator();
                match self.tool {
                    Tool::Sculpt|Tool::Lake|Tool::Biome=> self.terrain_panel(ui),
                    Tool::Village=>{
                        heading(ui,"Ny ort");
                        atlas_ui::settlement_type(ui, &mut self.village_is_city);
                        ui.add(egui::TextEdit::singleline(&mut self.village_name).char_limit(64).hint_text("Ortnamn"));
                        ui.checkbox(&mut self.village_buildings, "Placera byhus");
                        if self.village_buildings {
                        ui.label("Bystorlek");
                        ui.horizontal_wrapped(|ui| {
                            for size in building::VillageSize::ALL {
                                ui.selectable_value(&mut self.build_settings.village_size, size, size.label());
                            }
                        });
                        ui.checkbox(&mut self.build_settings.enclosure, "Mur / staket / pålar");
                        ui.label("Bystil");
                        ui.horizontal_wrapped(|ui| {
                            for style in building::VillageStyle::ALL {
                                ui.selectable_value(&mut self.build_settings.style, style, style.label());
                            }
                        });
                        }
                        ui.small("Klicka på torr mark eller på ett byförslag för att placera orten.");
                    }
                    Tool::Pan=>{ui.label(RichText::new("Dra för att panorera. Dubbelklicka för att utforska en plats i närbild.").color(MUTED));}
                    Tool::Figure=>{
                        heading(ui,"Gubbe");
                        ui.label(RichText::new("Klicka där gubben ska stå. Vyn växlar till förstapersonsvy och gubben tittar åt samma håll som kartan.").color(MUTED));
                    }
                    Tool::Build|Tool::Select|Tool::Atlas|Tool::Shore=>{}
                }
                }
                if self.walker.is_some() {
                    ui.add_space(4.);
                    if ui.button("Förstapersonsvy").on_hover_text("Se världen genom gubbens ögon (F)").clicked() {self.first_person=true;}
                }
                if matches!(self.tool, Tool::Pan | Tool::Village) && !self.suggestions.is_empty() {
                    ui.add_space(4.);
                    if ui
                        .button(format!("Bygg alla byförslag ({})", self.suggestions.len()))
                        .on_hover_text("Bygger hus och torg på alla föreslagna platser")
                        .clicked()
                    {
                        self.build_all_suggestions();
                    }
                }
                if self.tool != Tool::Atlas && !self.world.villages.is_empty() {
                    ui.add_space(4.);ui.separator();heading(ui,"Orter");
                    if self.world.villages.len() >= 2
                        && ui
                            .button("Bygg vägar mellan byar")
                            .on_hover_text("Anlägger naturliga vägar längs terrängen mellan alla byar")
                            .clicked()
                    {
                        if let Some((cmd, count)) = crate::settlement::build_road_network(&mut self.world) {
                            self.mesh = None;
                            self.record(cmd);
                            self.status = format!("Byggde {count} naturliga landsvägar mellan byarna.");
                        } else {
                            self.status = "Kunde inte hitta någon ny landväg mellan byarna.".into();
                        }
                    }
                    let mut go=None;
                    for v in &self.world.villages {
                        if ui.selectable_label(false,&v.name).on_hover_text("Visa orten i närbild").clicked() { go=Some(pos2(v.x as f32+0.5,v.y as f32+0.5)); }
                    }
                    if let Some(pt)=go { self.motion=None; self.camera.scale=if self.tool==Tool::Build{building::BUILD_ZOOM}else{8.};self.camera.pin(self.canvas,self.canvas.center(),pt,self.camera.display_height(pt,&self.world)); }
                }
            });
        });
    }
    fn paint_to(&mut self, point: Pos2, screen: Pos2) {
        let Some(operation) = self.terrain_operation() else {
            return;
        };
        let Some(g) = self.gesture.as_mut() else {
            return;
        };
        if g.screen == Some(screen) {
            return;
        }
        let prev = g.last.unwrap_or(point);
        if matches!(
            operation,
            crate::sculpt::Operation::Shape(crate::sculpt::Mode::Ridge)
        ) {
            self.world
                .ridge_segment(&mut g.stroke, prev, point, self.land_brush);
        } else {
            let steps = (prev.distance(point) / (self.land_brush.radius * 0.4).max(0.5))
                .ceil()
                .max(1.) as usize;
            for n in 1..=steps {
                let c = prev.lerp(point, n as f32 / steps as f32);
                self.world
                    .dab(&mut g.stroke, [c.x, c.y], self.land_brush, operation);
            }
        }
        g.last = Some(point);
        g.screen = Some(screen);
    }
    fn terrain_brush_point(&self, rect: Rect, screen: Pos2) -> Pos2 {
        if let Some(z) = self.gesture.as_ref().and_then(|g| g.ridge_plane) {
            self.camera.plane(rect, screen, z)
        } else {
            crate::terrain::pick_ground(self.camera, rect, screen, &self.world)
        }
    }
    fn brush_events(&mut self, rect: Rect, events: &[egui::Event], exposed: impl Fn(Pos2) -> bool) {
        use egui::{Event, PointerButton};
        for event in events {
            let (pos, start, end) = match *event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    ..
                } => (pos, pressed, !pressed),
                Event::PointerMoved(pos) => (pos, false, false),
                Event::PointerGone => {
                    self.finish();
                    continue;
                }
                _ => continue,
            };
            let on_ground = rect.contains(pos) && exposed(pos);
            if start && on_ground {
                self.finish();
                self.gesture = Some(Gesture {
                    stroke: BrushStroke::default(),
                    last: None,
                    screen: None,
                    ridge_plane: None,
                });
            }
            if self.gesture.is_some() && on_ground {
                let point = self.terrain_brush_point(rect, pos);
                if self.camera.voxel
                    && self.tool == Tool::Sculpt
                    && self.sculpt_mode == crate::sculpt::Mode::Ridge
                {
                    // Keep the crest under a steady hand while the rock rises beneath it.
                    self.gesture
                        .as_mut()
                        .unwrap()
                        .ridge_plane
                        .get_or_insert_with(|| self.world.surface(point.x, point.y).0);
                }
                self.paint_to(point, pos);
            } else if let Some(g) = self.gesture.as_mut() {
                g.last = None;
                g.screen = None;
                g.ridge_plane = None;
            }
            if end {
                self.finish();
            }
        }
    }
    fn sync(&mut self) {
        if let Some(a) = self.world.flush() {
            self.terrain_generation = self.terrain_generation.wrapping_add(1);
            self.air.clear();
            self.atlas.update(&self.world, a);
            self.detail.update(&self.world, a);
            self.mesh = None;
        }
    }
    fn canvas(&mut self, ui: &mut Ui) {
        if self.first_person && self.walker.is_some() {
            self.first_person_canvas(ui);
            return;
        }
        self.first_person = false;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(9.);
            self.views_menu(ui);
            for (voxel, label) in [(false, "Kartvy"), (true, "Voxelvy")] {
                if ui
                    .selectable_label(self.camera.voxel == voxel, RichText::new(label).strong())
                    .on_hover_text("Växla vy med Tab")
                    .clicked()
                    && self.camera.voxel != voxel
                {
                    self.toggle();
                }
            }
            ui.separator();
            if !self.camera.voxel {
                if self.world.base.imported.is_some() {
                    ui.checkbox(&mut self.show_original, "Kartbild")
                        .on_hover_text("Jämför med den importerade bilden");
                }
                ui.label(RichText::new("Kartlager").color(MUTED).size(12.));
                ui.checkbox(&mut self.show_coast, "Kust");
                ui.checkbox(&mut self.show_relief, "Höjdrelief");
                ui.checkbox(&mut self.show_places, "Orter");
                ui.checkbox(&mut self.show_suggestions, "Byförslag");
                if ui.checkbox(&mut self.show_wildlife, "Djurliv").changed() {
                    self.mesh = None;
                }
                ui.checkbox(&mut self.show_regions, "Områden");
                ui.checkbox(&mut self.show_grid, "Havsrutnät");
            } else {
                let base = self.motion.map_or(self.camera.turn, |m| m.turn.1);
                if ui
                    .button("⟲")
                    .on_hover_text("Vrid vyn åt vänster (Q)")
                    .clicked()
                {
                    self.turn_view(base - 90.);
                }
                if ui
                    .button("⟳")
                    .on_hover_text("Vrid vyn åt höger (E)")
                    .clicked()
                {
                    self.turn_view(base + 90.);
                }
                let skew = base.rem_euclid(90.);
                let mut slanted = skew > 1.;
                if ui
                    .checkbox(&mut slanted, "Snett")
                    .on_hover_text("Vrid vyn 25° så att två husväggar syns. Av: norr rakt upp.")
                    .changed()
                {
                    let square = base - skew;
                    self.turn_view(if slanted { square + view::SKEW } else { square });
                }
                ui.add_enabled(
                    self.sunlight.is_some(),
                    egui::Checkbox::new(&mut self.sun_enabled, "Solljus"),
                )
                .on_hover_text(
                    "Varmare högdagrar, svalare skuggor och mjukt ljus runt ljusa ytor.",
                );
                ui.add_enabled(
                    self.sunlight.is_some(),
                    egui::Checkbox::new(&mut self.atmosphere_enabled, "Dis i fjärran"),
                )
                .on_hover_text("Ljusare berg och dalar på avstånd. Diset avtar när du zoomar in för att bygga.");
                ui.label(
                    RichText::new("Rulla för zoom  ·  Högerdra för panorering  ·  Q/E vrider")
                        .color(MUTED)
                        .size(12.),
                );
            }
        });
        let (r, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.canvas = r;
        if self.fit {
            self.motion = None;
            self.camera.fit(r, self.world.base.bounds);
            self.camera.clamp(&self.world);
            self.fit = false;
        } else {
            self.step_motion(ui.ctx(), r);
        }
        let ctx = ui.ctx();
        let exposed = |p| ctx.layer_id_at(p) == Some(ui.layer_id());
        let point = ctx.input(|i| i.pointer.hover_pos()).filter(|p| {
            r.contains(*p) && exposed(*p) && self.new_seed.is_none() && self.import_dialog.is_none()
        });
        let (primary, right, middle, delta, origin, scroll, pinch, space) = ctx.input(|i| {
            (
                i.pointer.primary_down(),
                i.pointer.secondary_down(),
                i.pointer.middle_down(),
                i.pointer.delta(),
                i.pointer.press_origin(),
                i.raw_scroll_delta.y,
                i.zoom_delta(),
                i.key_down(egui::Key::Space),
            )
        });
        let began_here = self.new_seed.is_none()
            && self.import_dialog.is_none()
            && origin.is_some_and(|p| r.contains(p) && exposed(p));
        let translating = right || middle || (primary && (space || self.tool == Tool::Pan));
        if translating && began_here {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            self.finish();
            self.motion = None;
            self.camera.pan(r, delta);
            self.camera.clamp(&self.world);
        } else if point.is_some() && self.tool == Tool::Pan {
            ctx.set_cursor_icon(egui::CursorIcon::Grab);
        }
        if let Some(screen) = point {
            if scroll != 0. || (pinch - 1.).abs() > 1e-4 {
                self.finish();
                self.zoom(
                    r,
                    screen,
                    self.camera.scale * (scroll * 0.0045).exp() * pinch,
                );
            }
            let (hit, _) = self.camera.pick(r, screen, &self.world);
            self.hovered = Some(hit);
            let hovered_suggestion = if !self.camera.voxel
                && self.camera.scale < 6.0
                && self.show_suggestions
                && matches!(self.tool, Tool::Pan | Tool::Village)
            {
                self.suggestions
                    .iter()
                    .find(|s| {
                        let at = self
                            .camera
                            .project(r, s.x as f32 + 0.5, s.y as f32 + 0.5, 0.);
                        at.distance(screen) < 14.
                    })
                    .cloned()
            } else {
                None
            };
            if let Some(sugg) = hovered_suggestion {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                egui::show_tooltip_at_pointer(
                    ctx,
                    ui.layer_id(),
                    egui::Id::new("suggestion_tip"),
                    |ui| {
                        ui.label(format!(
                            "{} {} – {} ({})",
                            sugg.kind.icon(),
                            sugg.name,
                            sugg.kind.label(),
                            sugg.style.label()
                        ));
                        ui.small(sugg.reason);
                        ui.small("Klicka för att grunda by här.");
                    },
                );
                if !translating && response.clicked() {
                    self.found_suggested_village(
                        &sugg,
                        self.tool != Tool::Village || self.village_buildings,
                    );
                    return;
                }
            }
            if self.tool == Tool::Pan && response.double_clicked() {
                self.zoom(
                    r,
                    screen,
                    (self.camera.scale * 3.).clamp(ZOOM_TILT_END, building::MAX_ZOOM),
                );
            } else if !translating && self.tool == Tool::Figure && response.clicked() {
                let (w, h) = (
                    self.world.base.level.w as f32,
                    self.world.base.level.h as f32,
                );
                if (0. ..w).contains(&hit.x) && (0. ..h).contains(&hit.y) {
                    self.walker = Some(Walker::new(hit, view::looking(self.camera)));
                    self.first_person = true;
                    self.status = "Gubben står på plats. Esc går tillbaka till kartan.".into();
                } else {
                    self.status = "Ställ gubben inom kartan.".into();
                }
            } else if self.tool == Tool::Shore && !space && !translating && response.clicked() {
                self.shore_click(crate::terrain::pick_ground(
                    self.camera,
                    r,
                    screen,
                    &self.world,
                ));
            } else if self.tool == Tool::Atlas && !space && !translating && response.clicked() {
                self.atlas_click(r, screen);
            } else if !translating && self.tool == Tool::Village && response.clicked() {
                let name = self.village_name.trim();
                if hit.x >= 0. && hit.y >= 0. {
                    let village = Village {
                        city: self.village_is_city,
                        name: if name.is_empty() {
                            format!(
                                "{} {}",
                                if self.village_is_city { "Stad" } else { "By" },
                                self.world.villages.len() + 1
                            )
                        } else {
                            name.into()
                        },
                        x: hit.x.floor() as u32,
                        y: hit.y.floor() as u32,
                    };
                    let spot = building::snapped(hit.x, hit.y, 1);
                    if self.found_settlement(village, spot, self.village_buildings, None) {
                        self.village_name.clear();
                    }
                } else {
                    self.status = "Placera orten på torr mark.".into();
                }
            }
        } else {
            self.hovered = None;
        }
        let right_click = response.secondary_clicked();
        if right_click && self.new_seed.is_none() && self.import_dialog.is_none() {
            if let Some(screen) = ctx
                .input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()))
                .filter(|p| r.contains(*p))
            {
                let (hit, _) = self.camera.pick(r, screen, &self.world);
                let hit_house = self.house_hit(r, screen).or_else(|| {
                    let near_village = self
                        .world
                        .villages
                        .iter()
                        .any(|v| pos2(v.x as f32 + 0.5, v.y as f32 + 0.5).distance(hit) < 4.5);
                    if !near_village {
                        return None;
                    }
                    self.world
                        .houses
                        .iter()
                        .filter(|(_, h)| h.live(&self.world))
                        .min_by(|(_, a), (_, b)| {
                            let ca = building::center(a.center());
                            let cb = building::center(b.center());
                            pos2(ca.0, ca.1)
                                .distance(hit)
                                .total_cmp(&pos2(cb.0, cb.1).distance(hit))
                        })
                        .filter(|(_, h)| {
                            let c = building::center(h.center());
                            pos2(c.0, c.1).distance(hit) < 5.0
                        })
                        .map(|(&id, _)| id)
                });
                let spot = building::snapped(hit.x, hit.y, 1);
                if let Some(id) = hit_house {
                    self.change_tool(Tool::Select);
                    self.selected_woodland = None;
                    self.selected_house = Some(id);
                    self.status = "Redigerar vald byggnad/by (Ctrl+C för att kopiera).".into();
                }
                self.context_menu = Some((screen, spot));
                self.context_menu_fresh = true;
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.context_menu = None;
        }
        if self.tool == Tool::Build && self.new_seed.is_none() && self.import_dialog.is_none() {
            self.build_input(r, &response, ctx, translating);
        }
        if self.tool == Tool::Select
            && !translating
            && self.new_seed.is_none()
            && self.import_dialog.is_none()
        {
            self.house_input(r, &response);
        }
        if self.terrain_operation().is_some()
            && (self.camera.voxel || !self.show_original)
            && !translating
            && !space
            && self.new_seed.is_none()
            && self.import_dialog.is_none()
        {
            // Query layer ownership outside the input lock.
            let events = ctx.input(|i| i.events.clone());
            self.brush_events(r, &events, exposed);
        }
        if !primary {
            self.finish();
        }
        self.sync();
        let p = ui.painter_at(r);
        self.paint_world(&p, r, ctx, false);
        let occupied = if self.show_regions || matches!(self.tool, Tool::Atlas | Tool::Shore) {
            self.region_layer(&p, r, false)
        } else {
            Vec::new()
        };
        if self.camera.voxel
            || self.show_places
            || self.show_suggestions
            || self.tool == Tool::Atlas
        {
            self.markers(&p, r, false, occupied);
        }
        self.figure_marker(&p, r);
        self.show_context_menu(ctx);
        if self.tool == Tool::Select {
            self.house_overlay(&p, r, point);
        }
        if self.tool == Tool::Shore {
            self.shore_overlay(&p, r, point);
        }
        if let Some(screen) = point {
            if self.tool == Tool::Build && !translating {
                self.build_cursor(&p, r, screen);
            }
            if self.terrain_operation().is_some()
                && (self.camera.voxel || !self.show_original)
                && !translating
            {
                let hit = self.terrain_brush_point(r, screen);
                let z = self.world.surface(hit.x, hit.y).0;
                let tint = match self.tool {
                    Tool::Biome => ACCENT,
                    Tool::Lake => Color32::from_rgb(133, 227, 245),
                    _ => GOLD,
                };
                let radius = self.land_brush.radius;
                let ridge =
                    self.tool == Tool::Sculpt && self.sculpt_mode == crate::sculpt::Mode::Ridge;
                let corners = self.land_brush.square && !ridge;
                let count = if corners { 4 } else { 48 };
                let ring = (0..count)
                    .map(|i| {
                        let (dx, dy) = if corners {
                            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i]
                        } else {
                            let (dy, dx) =
                                (i as f32 * std::f32::consts::TAU / count as f32).sin_cos();
                            (dx, dy)
                        };
                        self.camera
                            .project(r, hit.x + radius * dx, hit.y + radius * dy, z)
                    })
                    .collect::<Vec<_>>();
                p.add(egui::Shape::closed_line(
                    ring.clone(),
                    Stroke::new(3_f32, Color32::from_black_alpha(150)),
                ));
                p.add(egui::Shape::closed_line(ring, Stroke::new(1.3_f32, tint)));
                if ridge && self.camera.voxel && self.gesture.is_none() {
                    if let Some((point, peak)) = self.world.ridge_tip(hit, self.land_brush) {
                        let tip = self.camera.project(r, point.x, point.y, peak);
                        let base = self.camera.project(
                            r,
                            point.x,
                            point.y,
                            self.world.surface(point.x, point.y).0,
                        );
                        p.line_segment([base, tip], Stroke::new(1.3_f32, GOLD));
                        p.circle_filled(tip, 3., GOLD);
                    }
                }
                p.circle_filled(screen, 1.6, tint);
            }
            ctx.set_cursor_icon(if translating {
                egui::CursorIcon::Grabbing
            } else if self.tool == Tool::Pan {
                egui::CursorIcon::Grab
            } else {
                egui::CursorIcon::Crosshair
            });
        }
        let length = 2f32.powf((95. / self.camera.scale).log2().round());
        let at = r.left_bottom() + vec2(19., -16.);
        let bar = vec2(length * self.camera.scale, 0.);
        let ink = Stroke::new(1.5_f32, Color32::WHITE);
        p.line_segment([at, at + bar], ink);
        for a in [at, at + bar] {
            p.line_segment([a - vec2(0., 4.), a + vec2(0., 1.)], ink);
        }
        p.text(
            at - vec2(0., 7.),
            Align2::LEFT_BOTTOM,
            if length < 1. {
                format!("1/{:.0} ruta", 1. / length)
            } else if length == 1. {
                "1 ruta".into()
            } else {
                format!("{length:.0} rutor")
            },
            FontId::proportional(12.),
            Color32::WHITE,
        );
    }
    fn figure_marker(&self, p: &Painter, r: Rect) {
        let Some(me) = self.walker else { return };
        let z = self.camera.display_height(me.at(), &self.world);
        let feet = self.camera.project(r, me.pos[0], me.pos[1], z);
        if !r.expand(20.).contains(feet) {
            return;
        }
        let [fx, fy] = me.forward();
        let ahead = self.camera.project(r, me.pos[0] + fx, me.pos[1] + fy, z) - feet;
        let ahead = ahead.normalized() * 15.;
        let ink = Color32::from_rgb(43, 48, 48);
        let line = |a: Pos2, b: Pos2| {
            p.line_segment([a, b], Stroke::new(4.5_f32, ink));
            p.line_segment([a, b], Stroke::new(2.2_f32, GOLD));
        };
        line(feet, feet + ahead);
        let hip = feet - vec2(0., 9.);
        let neck = hip - vec2(0., 9.);
        line(hip, neck);
        line(hip, feet + vec2(-4., 0.));
        line(hip, feet + vec2(4., 0.));
        line(neck + vec2(0., 2.), neck + vec2(-5., 7.));
        line(neck + vec2(0., 2.), neck + vec2(5., 7.));
        p.circle(neck - vec2(0., 4.), 4., GOLD, Stroke::new(1.5_f32, ink));
    }
    fn first_person_canvas(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add_space(9.);
            ui.label(RichText::new("Förstapersonsvy").strong());
            ui.separator();
            ui.label(
                RichText::new(
                    "W A S D går  ·  Skift springer  ·  Dra för att se dig om  ·  Esc avslutar",
                )
                .color(MUTED)
                .size(12.),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Tillbaka till kartan").clicked() {
                    self.first_person = false;
                }
            });
        });
        let (r, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.canvas = r;
        let Some(mut me) = self.walker else { return };
        let ctx = ui.ctx().clone();
        use egui::Key;
        let (dt, ahead, right, turn, run, delta) = ctx.input(|i| {
            let down = |k| f32::from(u8::from(i.key_down(k)));
            (
                i.stable_dt.min(0.1),
                down(Key::W) + down(Key::ArrowUp) - down(Key::S) - down(Key::ArrowDown),
                down(Key::D) - down(Key::A),
                down(Key::ArrowRight) - down(Key::ArrowLeft),
                i.modifiers.shift,
                i.pointer.delta(),
            )
        });
        if response.dragged() {
            me.yaw += delta.x * 0.005;
            me.pitch = (me.pitch - delta.y * 0.005).clamp(-1.2, 1.2);
        }
        if turn != 0. {
            me.yaw += turn * 1.8 * dt;
        }
        if ahead != 0. || right != 0. {
            let speed = firstperson::WALK * if run { 6. } else { 1. } * dt;
            let norm = ahead.hypot(right);
            me.walk(&self.world, ahead / norm * speed, right / norm * speed);
        }
        if ahead != 0. || right != 0. || turn != 0. {
            ctx.request_repaint();
        }
        self.walker = Some(me);
        if !self.first_person {
            return;
        }
        // Render at reduced resolution and let the GPU scale it up.
        let width = ((r.width() / 1.6) as usize).clamp(160, 800);
        let height = ((width as f32 * r.height() / r.width().max(1.)) as usize).max(90);
        let stamp = self.revision ^ self.world.build.generation.rotate_left(32);
        let fresh = self
            .view_image
            .as_ref()
            .is_some_and(|(m, size, s, _)| *m == me && *size == [width, height] && *s == stamp);
        if !fresh {
            let image = firstperson::render(&self.world, &me, width, height);
            match &mut self.view_image {
                Some((m, size, s, texture)) => {
                    texture.set(image, egui::TextureOptions::LINEAR);
                    (*m, *size, *s) = (me, [width, height], stamp);
                }
                None => {
                    let texture =
                        ctx.load_texture("Förstapersonsvy", image, egui::TextureOptions::LINEAR);
                    self.view_image = Some((me, [width, height], stamp, texture));
                }
            }
        }
        let p = ui.painter_at(r);
        let texture = &self.view_image.as_ref().unwrap().3;
        p.image(
            texture.id(),
            r,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        let c = r.center();
        for (a, b) in [(vec2(-7., 0.), vec2(7., 0.)), (vec2(0., -7.), vec2(0., 7.))] {
            p.line_segment(
                [c + a, c + b],
                Stroke::new(1.2_f32, Color32::from_white_alpha(170)),
            );
        }
        p.text(
            r.left_top() + vec2(14., 12.),
            Align2::LEFT_TOP,
            format!("{}   X {:.2}   Y {:.2}", me.compass(), me.pos[0], me.pos[1]),
            FontId::monospace(13.),
            Color32::WHITE,
        );
        if response.hovered() {
            ctx.set_cursor_icon(if response.dragged() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            });
        }
        self.hovered = None;
    }
    fn ground_drape_alpha(&self) -> Option<f32> {
        let t = ((self.camera.scale - 12.) / 22.).clamp(0., 1.);
        let alpha = 1. - t * t * (3. - 2. * t);
        let level = crate::terrain::world_lod(self.camera, &self.world);
        (self.camera.voxel && alpha > 0.01 && (1..=4).contains(&level)).then_some(alpha)
    }
    fn paint_world(&mut self, p: &Painter, r: Rect, ctx: &egui::Context, exporting: bool) {
        p.rect_filled(r, 0., view::SEA);
        if self.show_grid {
            view::grid(p, r, self.camera);
        }
        if !self.camera.voxel {
            if let Some(texture) = self.atlas.original.as_ref().filter(|_| self.show_original) {
                let (w, h) = (self.world.base.level.w, self.world.base.level.h);
                let at = self.camera.project(r, 0., 0., 0.);
                p.image(
                    texture.id(),
                    Rect::from_min_size(at, vec2(w as f32, h as f32) * self.camera.scale),
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
            } else {
                view::map(p, r, self.camera, &self.world, &self.atlas);
                let key = self.terrain_generation;
                self.fine
                    .paint(p, r, self.camera, &self.world, key, exporting);
            }
            if self.world.base.is_bellaria() {
                self.detail.paint(
                    p,
                    r,
                    self.camera,
                    &self.world,
                    self.show_grid,
                    if exporting { usize::MAX } else { 2 },
                );
            }
            let from = self.camera.project(r, 0., 0., 0.);
            let l = &self.world.levels[1];
            let bounds = Rect::from_min_size(
                from,
                vec2(l.w as f32, l.h as f32) * (2. * self.camera.scale),
            );
            let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
            let fade = (2.5 / self.camera.scale).min(1.);
            let margin = crate::cartography::SHORE_MARGIN as f32 * 2. * self.camera.scale;
            let overlays = p.with_clip_rect(if self.world.base.polar {
                bounds.intersect(r)
            } else {
                r
            });
            for (visible, layer, bounds) in [
                (self.show_coast, &self.atlas.coast, bounds.expand(margin)),
                (self.show_relief, &self.atlas.relief, bounds),
            ] {
                if visible && !self.show_original && fade > 0.03 {
                    overlays.image(
                        layer.id(),
                        bounds,
                        uv,
                        Color32::from_white_alpha((255. * fade) as u8),
                    );
                }
            }
        }
        let generation = self.world.build.generation;
        // Between the flat map and the voxel materials the tipped ground wears
        // the fine map, fading out as the build cells become legible.
        let drape = self.ground_drape_alpha().and_then(|alpha| {
            let key = self.terrain_generation;
            let d = self
                .drape
                .get_or_insert_with(|| crate::drape::Drape::new(ctx));
            d.ensure_fine(ctx, &self.world, self.camera, r, key, exporting)
                .then(|| (d.mapping(), alpha, d.version))
        });
        let drape_version = drape.map(|d| d.2);
        let proposal = (self.camera.voxel && self.tool == Tool::Shore && !exporting)
            .then(|| self.shore.visible_plan())
            .flatten()
            .cloned();
        let fresh = self.mesh.as_ref().is_some_and(|m| {
            let same_plan = match (&m.proposal, &proposal) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            m.rect == r
                && m.camera == self.camera
                && m.generation == generation
                && m.drape == drape_version
                && same_plan
        });
        if !fresh {
            self.emitters = crate::ambient::visible_with_wildlife(
                r,
                self.camera,
                &self.world,
                self.show_wildlife,
            );
            // Sub-tile terrain uses the same projected columns at every detailed zoom.
            let mut pan = if self.camera.voxel && crate::terrain::lod(self.camera) < 4 {
                let previous = self.mesh.take().filter(|m| m.generation == generation);
                Some(previous.and_then(|m| m.pan).unwrap_or_default())
            } else {
                None
            };
            let drape_input = drape.map(|(mapping, alpha, _)| (mapping, alpha));
            let mut geometry = if let Some(cache) = &mut pan {
                cache.mesh_scene(
                    r,
                    self.camera,
                    &self.world,
                    proposal.as_deref(),
                    drape_input,
                )
            } else if self.camera.voxel {
                crate::terrain::mesh_scene(
                    r,
                    self.camera,
                    &self.world,
                    proposal.as_deref(),
                    drape_input,
                )
            } else {
                crate::terrain::map_mesh(r, self.camera, &self.world)
            };
            if let Some((mapping, _)) = drape_input {
                mapping.rescale(&mut geometry);
            }
            geometry.texture_id = match (&drape, &self.drape) {
                (Some(_), Some(d)) => d.id(),
                _ => self.materials.id(),
            };
            self.mesh = Some(CachedMesh {
                rect: r,
                camera: self.camera,
                generation,
                proposal,
                drape: drape_version,
                geometry: Arc::new(geometry),
                pan,
            });
        }
        if self.camera.voxel || !self.show_original {
            p.add(egui::Shape::Mesh(
                self.mesh.as_ref().unwrap().geometry.clone(),
            ));
            let time = if exporting {
                0.0
            } else {
                ctx.input(|i| i.time)
            };
            crate::ambient::paint(p, &self.emitters, time);
        }
        crate::roads::paint(p, r, self.camera, &self.world);
        if self.camera.voxel {
            if let Some(pass) = &self.sunlight {
                let air = (self.atmosphere_enabled || self.sun_enabled)
                    .then(|| self.air.view(&self.world, r, self.camera))
                    .flatten();
                if self.sun_enabled || air.is_some() || self.world.night_after_x.is_some() {
                    let lights =
                        crate::ambient::fire_lights(r, &self.emitters, ctx.input(|i| i.time));
                    crate::sunlight::Sunlight::paint(
                        pass,
                        p,
                        r,
                        self.sun_enabled,
                        self.atmosphere_enabled,
                        air,
                        self.camera,
                        self.world.night_after_x,
                        lights,
                    );
                }
            }
        }
    }
    fn markers(&self, p: &Painter, r: Rect, exporting: bool, mut occupied: Vec<Rect>) {
        let places = exporting || self.show_places || self.camera.voxel || self.tool == Tool::Atlas;
        if places && !self.camera.voxel && self.camera.scale < 12. {
            self.homesteads(p, r);
        }
        let ivory = Color32::from_rgb(255, 235, 191);
        let ink = Color32::from_rgb(43, 48, 48);
        for v in self.world.villages.iter().filter(|_| places) {
            let xy = pos2(v.x as f32 + 0.5, v.y as f32 + 0.5);
            let at =
                self.camera
                    .project(r, xy.x, xy.y, self.camera.display_height(xy, &self.world));
            if !r.expand(8.).contains(at) {
                continue;
            }
            if !exporting
                && matches!(self.tool, Tool::Build | Tool::Select)
                && self.camera.scale >= 32.
                && !p
                    .ctx()
                    .pointer_hover_pos()
                    .is_some_and(|pt| pt.distance(at) < 22.)
            {
                continue;
            }
            let center = at - vec2(0., 9.);
            p.add(egui::Shape::convex_polygon(
                vec![at, center + vec2(-4., 3.), center + vec2(4., 3.)],
                ivory,
                Stroke::NONE,
            ));
            p.circle(center, 7.2, ink, Stroke::new(1.4_f32, ivory));
            if v.city {
                p.circle_stroke(center, 9.6, Stroke::new(1.5_f32, GOLD));
            }
            p.add(egui::Shape::convex_polygon(
                vec![
                    center + vec2(-4.8, -0.3),
                    center + vec2(0., -4.2),
                    center + vec2(4.8, -0.3),
                ],
                GOLD,
                Stroke::NONE,
            ));
            p.rect_filled(
                Rect::from_min_max(center + vec2(-3., 0.4), center + vec2(3., 3.3)),
                0.,
                ivory,
            );
            p.rect_filled(
                Rect::from_min_size(center + vec2(-0.7, 1.4), vec2(1.4, 2.)),
                0.,
                ink,
            );
            let label = p.layout_no_wrap(v.name.clone(), FontId::proportional(14.), ivory);
            let size = label.size();
            let candidates = [
                vec2(11., -size.y / 2.),
                vec2(-11. - size.x, -size.y / 2.),
                vec2(-size.x / 2., -size.y - 9.),
                vec2(-size.x / 2., 12.),
            ];
            if let Some(bounds) = candidates
                .into_iter()
                .map(|offset| Rect::from_min_size(center + offset, size))
                .find(|box_| {
                    r.contains_rect(*box_) && occupied.iter().all(|b| !b.intersects(*box_))
                })
            {
                occupied.push(bounds.expand(3.));
                for offset in [vec2(-1., -1.), vec2(1., -1.), vec2(-1., 1.), vec2(1., 1.)] {
                    p.galley_with_override_text_color(bounds.min + offset, label.clone(), ink);
                }
                p.galley(bounds.min, label, ivory);
            }
        }
        if !exporting && !self.camera.voxel && self.camera.scale < 6.0 && self.show_suggestions {
            let teal = Color32::from_rgb(132, 206, 224);
            let bg = Color32::from_rgba_unmultiplied(21, 32, 38, 190);
            for s in &self.suggestions {
                let xy = pos2(s.x as f32 + 0.5, s.y as f32 + 0.5);
                let at = self.camera.project(r, xy.x, xy.y, 0.);
                if !r.expand(8.).contains(at) {
                    continue;
                }
                p.add(egui::Shape::convex_polygon(
                    vec![
                        at + vec2(0., -7.),
                        at + vec2(7., 0.),
                        at + vec2(0., 7.),
                        at + vec2(-7., 0.),
                    ],
                    bg,
                    Stroke::new(1.5_f32, teal),
                ));
                let text = format!("{} {}", s.kind.icon(), s.name);
                let label = p.layout_no_wrap(text, FontId::proportional(12.), teal);
                let size = label.size();
                let box_ = Rect::from_min_size(at + vec2(10., -size.y / 2.), size);
                if r.contains_rect(box_) && occupied.iter().all(|b| !b.intersects(box_)) {
                    occupied.push(box_.expand(2.));
                    p.galley_with_override_text_color(box_.min + vec2(1., 1.), label.clone(), ink);
                    p.galley(box_.min, label, teal);
                }
            }
        }
    }
    fn found_settlement(
        &mut self,
        village: Village,
        spot: Spot,
        buildings: bool,
        suggestion: Option<&crate::settlement::Suggestion>,
    ) -> bool {
        if suggestion.is_some()
            && !crate::settlement::permits_marker(&self.world, village.x, village.y)
        {
            self.status = "Förslaget berör ett skyddat område.".into();
            return false;
        }
        let style = self.build_settings.style;
        let settings = Settings {
            brush: Brush::Village,
            style: suggestion
                .filter(|_| style == building::VillageStyle::Auto)
                .map_or(style, |s| s.style),
            village_size: self.build_settings.village_size,
            enclosure: self.build_settings.enclosure,
            ..Settings::default()
        };
        let mut status = format!("{} fick en ortmarkör.", village.name);
        let plan = if buildings {
            match building::design(&self.world, &settings, spot, None) {
                Ok(plan)
                    if suggestion.is_some()
                        && !crate::settlement::permits_settlement(
                            &self.world,
                            &settings,
                            spot,
                            &plan,
                        ) =>
                {
                    self.status =
                        "Byn ryms inte här utanför skyddade områden och upptagna tomter.".into();
                    return false;
                }
                Ok(plan) => Some(plan),
                Err(reason) if suggestion.is_some() => {
                    self.status = reason.into();
                    return false;
                }
                Err(reason) => {
                    status = format!("{status} {reason}");
                    None
                }
            }
        } else {
            None
        };
        let marker = match self.world.add_village(village.clone()) {
            Ok(marker) => marker,
            Err(reason) => {
                self.status = reason.into();
                return false;
            }
        };
        let cmd = if let Some(plan) = plan {
            status = format!("Grundade {} och placerade byhusen.", village.name);
            self.mesh = None;
            self.world.place_stamp(&settings, spot, plan, Some(village))
        } else {
            marker
        };
        self.status = status;
        let placed_houses = buildings && !matches!(&cmd, Command::Village(_));
        self.record(cmd);
        if placed_houses {
            self.last_placed = Some((spot, settings));
        }
        true
    }

    fn found_suggested_village(
        &mut self,
        s: &crate::settlement::Suggestion,
        buildings: bool,
    ) -> bool {
        let village = Village {
            city: if self.tool == Tool::Village {
                self.village_is_city
            } else {
                s.kind == crate::settlement::SettlementKind::Harbor
            },
            name: s.name.clone(),
            x: s.x,
            y: s.y,
        };
        let spot = building::snapped(s.x as f32 + 0.5, s.y as f32 + 0.5, 1);
        self.found_settlement(village, spot, buildings, Some(s))
    }

    fn build_all_suggestions(&mut self) {
        let list = self.suggestions.clone();
        let count = list
            .iter()
            .filter(|s| self.found_suggested_village(s, true))
            .count();
        self.status = format!("Grundade {count} föreslagna orter.");
    }
}

impl eframe::App for Editor {
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let (Some(pass), Some(gl)) = (self.sunlight.take(), gl) {
            pass.lock().unwrap().destroy(gl);
        }
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.close_ok {
            if self.may_leave() {
                self.close_ok = true;
                self.clear_checkpoint();
                return;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }
        if self.recovery_prompt(ctx) {
            return;
        }
        self.receive_export(ctx);
        if self.export_frame(ctx) {
            return;
        }
        self.shortcuts(ctx);
        if self.suggestions_dirty {
            self.suggestions = crate::settlement::suggest(&self.world);
            self.suggestions_dirty = false;
        }
        self.top(ctx);
        egui::TopBottomPanel::bottom("status")
            .exact_height(30.)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(6.);
                    ui.label(RichText::new(&self.status).color(MUTED).size(12.));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(pt) = self.hovered {
                            let (x, y) = (pt.x.floor() as i32, pt.y.floor() as i32);
                            let cell = self.world.cell(x, y);
                            let kind = if cell.lake && !self.world.base.level.get(x, y).lake {
                                Some(crate::import::Terrain::Lake)
                            } else {
                                cell.biome.or_else(|| {
                                    self.world.base.imported.as_ref().and_then(|m| m.at(x, y))
                                })
                            };
                            if let Some(kind) = kind {
                                ui.label(kind.label());
                            }
                            if self.terrain_operation().is_some() {
                                ui.label(format!("Höjd {}", cell.height));
                            }
                            if self.tool == Tool::Build {
                                let q = building::snapped(pt.x, pt.y, self.build_settings.snap);
                                ui.monospace(format!(
                                    "X {:.3}   Y {:.3}",
                                    q.0 as f32 / 16.,
                                    q.1 as f32 / 16.
                                ));
                            } else {
                                ui.monospace(format!(
                                    "X {:4.0}   Y {:4.0}",
                                    pt.x.floor(),
                                    pt.y.floor()
                                ));
                            }
                        }
                    });
                });
            });
        self.sidebar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PANEL))
            .show(ctx, |ui| self.canvas(ui));
        self.new_world_dialog(ctx);
        self.import_window(ctx);
        self.recovery_tick(ctx, std::time::Instant::now());
    }
}
fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).strong().size(16.));
}
fn tool_button(ui: &mut Ui, tool: Tool, key: &str, selected: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
    let p = ui.painter();
    let bg = if selected {
        Color32::from_rgb(47, 79, 73)
    } else if resp.hovered() {
        Color32::from_rgb(47, 62, 68)
    } else {
        Color32::from_rgb(34, 46, 52)
    };
    p.rect_filled(r, 4., bg);
    let icon = pos2(r.left() + 18., r.center().y);
    let tint = if selected { ACCENT } else { MUTED };
    let line = Stroke::new(1.5_f32, tint);
    let path = |pts: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            pts.iter().map(|&(x, y)| icon + vec2(x, y)).collect(),
            line,
        ))
    };
    match tool {
        Tool::Sculpt => {
            path(&[
                (-8., 5.),
                (-2., -5.),
                (1., 0.),
                (4., -4.),
                (9., 5.),
                (-8., 5.),
            ]);
        }
        Tool::Biome => {
            path(&[
                (-7., 5.),
                (-6., -1.),
                (1., -7.),
                (8., -7.),
                (7., 0.),
                (2., 5.),
                (-7., 5.),
            ]);
            path(&[(-8., 7.), (4., -3.)]);
        }
        Tool::Lake => {
            for y in [-2., 3.] {
                path(&[(-8., y), (-4., y - 2.), (0., y), (4., y - 2.), (8., y)]);
            }
        }
        Tool::Village => {
            path(&[(-8., 0.), (0., -7.), (8., 0.)]);
            path(&[(-5., -1.), (-5., 6.), (5., 6.), (5., -1.)]);
        }
        Tool::Build | Tool::Select | Tool::Atlas | Tool::Shore => {}
        Tool::Figure => {
            p.circle_stroke(icon + vec2(0., -6.), 2.6, line);
            path(&[(0., -3.), (0., 3.)]);
            path(&[(-4., 8.), (0., 3.), (4., 8.)]);
            path(&[(-5., 0.), (0., -2.), (5., 0.)]);
        }
        Tool::Pan => {
            path(&[(-7., 0.), (7., 0.)]);
            path(&[(0., -7.), (0., 7.)]);
            for s in [-1., 1.] {
                path(&[(s * 4., -3.), (s * 7., 0.), (s * 4., 3.)]);
                path(&[(-3., s * 4.), (0., s * 7.), (3., s * 4.)]);
            }
        }
    }
    p.text(
        pos2(r.left() + 37., r.center().y),
        Align2::LEFT_CENTER,
        tool.label(),
        FontId::proportional(14.),
        Color32::WHITE,
    );
    p.text(
        pos2(r.right() - 12., r.center().y),
        Align2::RIGHT_CENTER,
        key,
        FontId::monospace(11.),
        MUTED,
    );
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_png_previews_and_creates_an_unsaved_voxel_world() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Kust.png");
        image::RgbImage::from_fn(64, 32, |x, _| {
            if x < 20 {
                image::Rgb([50, 111, 159])
            } else {
                image::Rgb([158, 180, 112])
            }
        })
        .save(&path)
        .unwrap();
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some(path));
        assert!(ed.import_dialog.is_some());
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(1100., 750.));
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                },
                |ctx| ed.import_window(ctx),
            )
            .shapes
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(6);
        let mut ready_frames = 0;
        let at = loop {
            let shapes = frame(vec![]);
            let find = |label: &str| {
                shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                    }
                    _ => None,
                })
            };
            if find("Tolkad terräng").is_some() {
                ready_frames += 1;
                if ready_frames >= 3 {
                    break find("Skapa voxelkarta").unwrap();
                }
            }
            assert!(
                std::time::Instant::now() < deadline,
                "Förhandsvisningen öppnades inte"
            );
            std::thread::sleep(std::time::Duration::from_millis(4));
        };
        for pressed in [true, false] {
            frame(vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        assert!(ed.import_dialog.is_none() && ed.camera.voxel && ed.fit);
        assert!(ed.path.is_none() && ed.revision != ed.saved);
        assert_eq!(ed.world.base.imported.as_ref().unwrap().source.name, "Kust");
        assert!(ed.atlas.original.is_some());
    }

    #[test]
    fn lindeby_inspector_rotates_retiles_and_drags_in_both_views() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some("--byggexempel".into()));
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(1300., 820.));
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, events: Vec<egui::Event>| {
            time += 0.1;
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(rect),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    ed.shortcuts(ctx);
                    ed.sidebar(ctx);
                    egui::CentralPanel::default().show(ctx, |ui| ed.canvas(ui));
                },
            )
            .shapes
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        let label = |shapes: &[egui::epaint::ClippedShape], name: &str, sidebar: bool| {
            shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t)
                        if t.galley.job.text == name && (t.pos.x < 232.) == sidebar =>
                    {
                        Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Knappen {name} saknas"))
        };
        frame(&mut ed, vec![]);
        let mut shapes = frame(&mut ed, vec![]);
        let id = ed.selected_house.unwrap();
        let original = ed.world.houses[&id].clone();
        for name in ["Rotera 90° (R)", "Tegel", "Kartvy"] {
            let at = label(&shapes, name, name != "Kartvy");
            frame(
                &mut ed,
                vec![egui::Event::PointerMoved(at), button(at, true)],
            );
            frame(&mut ed, vec![button(at, false)]);
            shapes = frame(&mut ed, vec![]);
        }
        // Switching views animates for MOTION_SECONDS.
        for _ in 0..6 {
            shapes = frame(&mut ed, vec![]);
        }
        assert!(!ed.camera.voxel);
        assert_eq!(ed.world.houses[&id].turn, (original.turn + 1) % 4);
        assert_eq!(ed.world.houses[&id].door, original.door);
        assert!(!ed.world.houses[&id].slate);
        for voxel in [false, true] {
            if voxel {
                let at = label(&shapes, "Voxelvy", false);
                frame(
                    &mut ed,
                    vec![egui::Event::PointerMoved(at), button(at, true)],
                );
                frame(&mut ed, vec![button(at, false)]);
                for _ in 0..6 {
                    frame(&mut ed, vec![]);
                }
            }
            assert_eq!(ed.camera.voxel, voxel);
            ed.selected_house = None;
            let h = ed.world.houses[&id].clone();
            let (x, y) = building::center(h.center());
            let at = ed.camera.project(
                ed.canvas,
                x,
                y,
                ed.camera.display_height(pos2(x, y), &ed.world),
            );
            frame(
                &mut ed,
                vec![egui::Event::PointerMoved(at), button(at, true)],
            );
            frame(&mut ed, vec![button(at, false)]);
            assert_eq!(ed.selected_house, Some(id));
            let door = (h.door.0 + 2, h.door.1 + 4);
            let delta = ed.ground_anchor(ed.canvas, door) - ed.ground_anchor(ed.canvas, h.door);
            let count = ed.undo.len();
            frame(
                &mut ed,
                vec![egui::Event::PointerMoved(at), button(at, true)],
            );
            frame(&mut ed, vec![egui::Event::PointerMoved(at + delta)]);
            frame(&mut ed, vec![button(at + delta, false)]);
            assert_eq!(ed.world.houses[&id].door, door, "drag in voxel={voxel}");
            assert_eq!(ed.undo.len(), count + 1);
            ed.history(false);
            assert_eq!(ed.world.houses[&id].door, h.door);
            ed.history(true);
            shapes = frame(&mut ed, vec![]);
        }
    }

    #[test]
    fn road_clicks_through_voxel_canvas_can_be_undone_and_reopened() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some("--byggexempel".into()));
        ed.change_tool(Tool::Build);
        ed.build_settings.brush = Brush::Road;
        ed.build_settings.width = 1;
        ed.camera.center = [490., 370.];
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1100., 720.));
        let mut tick = 0;
        let mut frame = |ed: &mut Editor, events: Vec<egui::Event>| {
            tick += 1;
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(tick as f64 / 20.),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| ed.canvas(ui));
            });
        };
        frame(&mut ed, vec![]);
        let ground = pos2(490., 370.);
        ed.camera.pin(
            ed.canvas,
            ed.canvas.center(),
            ground,
            ed.world.surface(ground.x, ground.y).0,
        );
        frame(&mut ed, vec![]);
        let points = [(490 * 16 + 1, 370 * 16 + 1), (490 * 16 + 12, 370 * 16 + 3)];
        let count = ed.world.build.cells().len();
        for spot in points {
            let (x, y) = building::center(spot);
            let h = ed.camera.display_height(pos2(x, y), &ed.world);
            let pos = ed.camera.project(ed.canvas, x, y, h);
            assert!(ed.canvas.contains(pos));
            let event = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(&mut ed, vec![egui::Event::PointerMoved(pos), event(true)]);
            frame(&mut ed, vec![event(false)]);
        }
        assert_eq!(ed.undo.len(), 1);
        for p in points {
            assert!(ed.world.build.get(0, p).is_some());
        }
        ed.history(false);
        assert_eq!(ed.world.build.cells().len(), count);
        ed.history(true);
        let dir = tempfile::tempdir().unwrap();
        ed.path = Some(dir.path().join("Byggprov.voxmap"));
        assert!(ed.save(false));
        let loaded = Editor::new(&ctx, ed.path.clone());
        assert_eq!(ed.world.build.cells(), loaded.world.build.cells());
        assert_eq!(ed.world.villages, loaded.world.villages);
    }

    #[test]
    fn biome_brush_and_place_name_respect_the_canvas_and_history() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some("--borgfors".into()));
        ed.camera = Camera {
            center: [530.5, 380.5],
            scale: 22.,
            voxel: false,
            ..Camera::default()
        };
        ed.tool = Tool::Biome;
        ed.biome = Some(crate::import::Terrain::Desert);
        ed.land_brush.radius = 1.;
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(950., 680.));
        let frame = |ed: &mut Editor, events, cover: bool| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| ed.canvas(ui));
                    if cover {
                        egui::Area::new(egui::Id::new("cover"))
                            .order(egui::Order::Foreground)
                            .fixed_pos(screen.center() - vec2(90., 80.))
                            .show(ctx, |ui| {
                                ui.allocate_exact_size(vec2(180., 160.), Sense::click());
                            });
                    }
                },
            );
        };
        frame(&mut ed, vec![], false);
        let at = ed.canvas.center();
        let click = |ed: &mut Editor, cover: bool| {
            for pressed in [true, false] {
                frame(
                    ed,
                    vec![
                        egui::Event::PointerMoved(at),
                        egui::Event::PointerButton {
                            pos: at,
                            pressed,
                            button: egui::PointerButton::Primary,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    cover,
                );
            }
        };
        let original = ed.world.edits.clone();
        frame(&mut ed, vec![], true);
        frame(&mut ed, vec![], true);
        click(&mut ed, true);
        assert_eq!(ed.world.edits, original);
        frame(&mut ed, vec![], false);
        frame(&mut ed, vec![], false);
        click(&mut ed, false);
        assert_eq!(ed.world.cell(530, 380).biome, ed.biome);
        ed.history(false);
        assert_eq!(ed.world.edits, original);
        ed.history(true);
        ed.change_tool(Tool::Village);
        ed.village_buildings = false;
        ed.village_name = "Lunden".into();
        let before = ed.world.build.cells().clone();
        click(&mut ed, false);
        assert_eq!(ed.world.villages.last().unwrap().name, "Lunden");
        assert_eq!(ed.world.build.cells(), &before);
        ed.history(false);
        assert!(ed.world.villages.iter().all(|v| v.name != "Lunden"));
    }

    #[test]
    fn figure_placed_in_voxel_view_opens_first_person_and_walks_with_keys() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some("--byggexempel".into()));
        ed.change_tool(Tool::Figure);
        ed.camera = Camera {
            center: [512., 384.],
            scale: building::BUILD_ZOOM,
            voxel: true,
            ..Camera::default()
        };
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1100., 720.));
        let mut tick = 0;
        let mut frame = |ed: &mut Editor, events: Vec<egui::Event>| {
            tick += 1;
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(tick as f64 / 20.),
                predicted_dt: 1. / 20.,
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| ed.canvas(ui));
            });
        };
        frame(&mut ed, vec![]);
        let street = pos2(511., 384.);
        let z = ed.camera.display_height(street, &ed.world);
        ed.camera.pin(ed.canvas, ed.canvas.center(), street, z);
        let pos = ed.camera.project(ed.canvas, street.x, street.y, z);
        let click = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut ed, vec![egui::Event::PointerMoved(pos), click(true)]);
        frame(&mut ed, vec![click(false)]);
        let me = ed.walker.expect("gubben står på kartan");
        assert!(ed.first_person);
        // The figure stands on the first surface under the pointer, roofs included.
        let (expected, _) = ed.camera.pick(ed.canvas, pos, &ed.world);
        assert!(me.at().distance(expected) < 1e-3, "{:?}", me.pos);
        assert_eq!(me.yaw, view::looking(ed.camera));
        // Walk east along the village street.
        let me = Walker::new(street, 0.);
        ed.walker = Some(me);
        frame(&mut ed, vec![]);
        assert!(ed.view_image.is_some(), "vyn ritades");
        let key = |pressed| egui::Event::Key {
            key: egui::Key::W,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut ed, vec![key(true)]);
        for _ in 0..10 {
            frame(&mut ed, vec![]);
        }
        frame(&mut ed, vec![key(false)]);
        let moved = ed.walker.unwrap().at().distance(me.at());
        assert!(moved > 0.05, "W flyttar gubben framåt: {moved}");
        let esc = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events: vec![esc],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| ed.shortcuts(ctx));
        assert!(!ed.first_person, "Esc går tillbaka till kartan");
    }

    #[test]
    fn tab_tips_smoothly_between_views_and_q_turns_around_the_centre() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, Some("--byggexempel".into()));
        ed.change_tool(Tool::Pan);
        ed.camera = Camera {
            center: [512.3, 384.6],
            scale: 24.,
            voxel: false,
            ..Camera::default()
        };
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1100., 720.));
        let mut tick = 0;
        let mut frame = |ed: &mut Editor, events: Vec<egui::Event>| {
            tick += 1;
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(tick as f64 / 20.),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                ed.shortcuts(ctx);
                egui::CentralPanel::default().show(ctx, |ui| ed.canvas(ui));
            });
        };
        let press = |key| {
            vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]
        };
        frame(&mut ed, vec![]);
        let r = ed.canvas;
        // The focus point may hide behind a tree in some frames; its position must not move.
        let centred = |ed: &Editor, p: Pos2| {
            let z = ed.camera.display_height(p, &ed.world);
            ed.camera.project(r, p.x, p.y, z).distance(r.center())
        };
        let focus = ed.camera.pick(r, r.center(), &ed.world).0;
        frame(&mut ed, press(egui::Key::Tab));
        let mut blends = vec![];
        for _ in 0..14 {
            frame(&mut ed, vec![]);
            blends.push(ed.camera.blend);
            let off = centred(&ed, focus);
            assert!(off < 1., "mitten står still: {off} px");
        }
        assert!(ed.camera.voxel && ed.motion.is_none());
        assert_eq!(ed.camera.blend, 1.);
        assert!(
            blends.iter().any(|&b| b > 0.1 && b < 0.9),
            "mellanlägen: {blends:?}"
        );
        assert!(blends.windows(2).all(|w| w[0] <= w[1]));
        let (seen, height) = ed.camera.pick(r, r.center(), &ed.world);
        frame(&mut ed, press(egui::Key::Q));
        for _ in 0..14 {
            frame(&mut ed, vec![]);
        }
        assert!((ed.camera.turn - (view::SKEW - 90.).rem_euclid(360.)).abs() < 1e-3);
        let off = ed
            .camera
            .project(r, seen.x, seen.y, height)
            .distance(r.center());
        assert!(off < 1., "vridningen sker runt mitten: {off} px");
        // Back on the map, whatever was seen at the centre stays there.
        let seen = ed.camera.pick(r, r.center(), &ed.world).0;
        frame(&mut ed, press(egui::Key::Tab));
        for _ in 0..14 {
            frame(&mut ed, vec![]);
        }
        assert!(!ed.camera.voxel && ed.camera.blend == 1.);
        let here = ed.camera.pick(r, r.center(), &ed.world).0;
        assert!(here.distance(seen) < 0.05, "tillbaka på kartan: {here:?}");
    }

    #[test]
    fn fast_drag_between_two_frames_keeps_entire_path_as_one_undo_step() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new(&ctx, None);
        editor.camera = Camera {
            center: [700.5, 630.5],
            scale: 6.,
            voxel: false,
            ..Camera::default()
        };
        editor.tool = Tool::Sculpt;
        editor.land_brush.radius = 2.;
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(900., 650.));
        let points = [(690, 630), (703, 634), (718, 633)];
        let [start, turn, end] = points.map(|(x, y)| {
            editor
                .camera
                .project(rect, x as f32 + 0.5, y as f32 + 0.5, 0.)
        });
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        editor.brush_events(
            rect,
            &[
                button(start, true),
                egui::Event::PointerMoved(turn),
                button(end, false),
            ],
            |_| true,
        );
        assert_eq!(editor.undo.len(), 1);
        for (x, y) in points {
            assert!(editor
                .world
                .edits
                .contains_key(&(y * editor.world.base.level.w + x)));
        }
        editor.history(false);
        assert!(editor.world.edits.is_empty());
        editor.history(true);
        assert!(editor.world.edits.len() > 50);
    }

    #[test]
    fn zooming_into_map_tilts_smoothly_into_voxel_view_and_back() {
        let ctx = egui::Context::default();
        let mut ed = Editor::new(&ctx, None);
        let r = Rect::from_min_size(Pos2::ZERO, vec2(960., 720.));
        ed.camera = Camera {
            voxel: false,
            center: [700., 630.],
            scale: 1.5,
            ..Camera::default()
        };
        let cursor = pos2(480., 360.);
        ed.zoom(r, cursor, 4.0);
        assert!(!ed.camera.voxel);

        ed.zoom(r, cursor, 10.0);
        assert!(ed.camera.voxel);
        assert!(ed.camera.blend > 0. && ed.camera.blend < 1.);

        ed.zoom(r, cursor, 24.0);
        assert!(ed.camera.voxel && ed.camera.blend == 1.);

        ed.zoom(r, cursor, 10.0);
        assert!(ed.camera.voxel);
        assert!(ed.camera.blend > 0. && ed.camera.blend < 1.);

        ed.zoom(r, cursor, 4.0);
        assert!(!ed.camera.voxel && ed.camera.blend == 1.);
    }
}
