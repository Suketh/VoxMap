use super::*;
use crate::presets::Preset;
use eframe::{egui::ViewportCommand, glow, App};
use std::{
    collections::{BTreeSet, VecDeque},
    path::Path,
    sync::OnceLock,
    time::{Duration, Instant},
};
use winit::platform::windows::EventLoopBuilderExtWindows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    Proposal,
    Before,
    Approved,
}

impl Shot {
    fn suffix(self) -> &'static str {
        match self {
            Self::Proposal => "forslag",
            Self::Before => "fore",
            Self::Approved => "godkant",
        }
    }
}

#[derive(Clone, Copy)]
struct Scenario {
    flag: &'static str,
    title: &'static str,
    prefix: &'static str,
    project: &'static str,
    parts: &'static [Preset],
    roles: &'static [&'static str],
    panel_height: f32,
}

const GROVE: Scenario = Scenario {
    flag: "--strandbryn",
    title: "Strandbryn",
    prefix: "Strandbryn",
    project: "Strandbrynet.voxmap",
    parts: &[Preset::ReedBed, Preset::SilverBirch, Preset::WindJuniper],
    roles: &[],
    panel_height: 1040.,
};
const HARBOR: Scenario = Scenario {
    flag: "--naturhamn",
    title: "Fiskeläge med strandbryn",
    prefix: "Naturhamn",
    project: "Naturhamnen.voxmap",
    parts: &[
        Preset::Boathouse,
        Preset::Pier,
        Preset::Crates,
        Preset::ReedBed,
        Preset::SilverBirch,
        Preset::WindJuniper,
    ],
    roles: &["Arkitekten · hamnen", "Naturvårdaren · strandbrynet"],
    panel_height: 1180.,
};

impl Scenario {
    fn file(self, shot: Shot) -> String {
        format!("{}-{}.png", self.prefix, shot.suffix())
    }
    fn preview_visible(self, ctx: &egui::Context) -> bool {
        [self.title, "Före", "Med förslag", APPROVE]
            .into_iter()
            .chain(self.roles.iter().copied())
            .chain(self.parts.iter().map(|preset| preset.label()))
            .all(|label| button(ctx, label).is_some())
    }
}

const APPROVE: &str = "Godkänn valda delar";

/// SidePanel paints to the background layer. Only use text actually visible inside its clip.
fn button(ctx: &egui::Context, label: &str) -> Option<Pos2> {
    ctx.graphics(|layers| {
        layers
            .get(egui::LayerId::background())?
            .all_entries()
            .find_map(|s| {
                let egui::Shape::Text(t) = &s.shape else {
                    return None;
                };
                let rect = Rect::from_min_size(t.pos, t.galley.size());
                (t.galley.job.text == label && s.clip_rect.contains_rect(rect))
                    .then(|| rect.center())
            })
    })
}

struct ShoreWindow {
    scenario: Scenario,
    editor: Editor,
    directory: PathBuf,
    shot: Shot,
    pending: VecDeque<Vec<egui::Event>>,
    capture_pending: bool,
    steady_frames: usize,
    scale_set: bool,
    start: Instant,
    original_houses: BTreeSet<u32>,
    camera: Option<Camera>,
    result: Arc<OnceLock<Result<[u32; 4], String>>>,
}

impl ShoreWindow {
    fn click(&mut self, ctx: &egui::Context, label: &str) -> Result<(), String> {
        let pos = button(ctx, label).ok_or_else(|| format!("Saknar synlig knapp: {label}"))?;
        let pointer = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.pending.extend([
            vec![egui::Event::PointerMoved(pos), pointer(true)],
            vec![pointer(false)],
            vec![egui::Event::PointerGone],
        ]);
        self.steady_frames = 0;
        Ok(())
    }

    fn reopen(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let path = self.directory.join(self.scenario.project);
        self.editor.path = Some(path.clone());
        if !self.editor.save(false) {
            return Err(self.editor.status.clone());
        }
        let (world, camera) = project::load(&path, self.editor.world.base.clone())
            .map_err(|error| error.to_string())?;
        if camera != self.editor.camera
            || world.build.cells() != self.editor.world.build.cells()
            || world.houses != self.editor.world.houses
            || world.regions != self.editor.world.regions
        {
            return Err("Den öppnade provvärlden skiljer sig från den godkända.".into());
        }
        let added: Vec<_> = world
            .houses
            .values()
            .filter(|house| !self.original_houses.contains(&house.id))
            .collect();
        if added.len() != self.scenario.parts.len()
            || !self
                .original_houses
                .iter()
                .all(|id| world.houses.contains_key(id))
        {
            return Err("Antalet nya objekt i den sparade världen stämmer inte.".into());
        }
        for &preset in self.scenario.parts {
            let matching: Vec<_> = added
                .iter()
                .filter(|house| house.preset == Some(preset))
                .collect();
            let [house] = matching.as_slice() else {
                return Err(format!(
                    "Förväntade ett separat objekt för {}.",
                    preset.label()
                ));
            };
            if !world
                .build
                .cells()
                .values()
                .any(|column| column.owner == house.id)
            {
                return Err(format!("{} saknar egna byggceller.", preset.label()));
            }
        }
        self.editor.replace_world(ctx, world, camera, Some(path));
        Ok(())
    }

    fn capture(&mut self, ctx: &egui::Context) -> Result<Option<[u32; 4]>, String> {
        if self.start.elapsed() > Duration::from_secs(90) {
            return Err(format!(
                "Tidsgräns i {:?}, status: {}",
                self.shot, self.editor.status
            ));
        }
        let shot = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Screenshot {
                    image, user_data, ..
                } if user_data.data.as_ref()?.downcast_ref::<Shot>() == Some(&self.shot) => {
                    Some(Arc::clone(image))
                }
                _ => None,
            })
        });
        if let Some(image) = shot {
            let full_window = ctx.screen_rect();
            views_ui::Capture::new(
                self.directory.join(self.scenario.file(self.shot)),
                full_window,
                ctx,
            )
            .save(&image)
            .map_err(|error| error.to_string())?;
            self.capture_pending = false;
            match self.shot {
                Shot::Proposal => {
                    self.click(ctx, "Före")?;
                    self.shot = Shot::Before;
                }
                Shot::Before => {
                    self.click(ctx, APPROVE)?;
                    self.shot = Shot::Approved;
                }
                Shot::Approved => {
                    // Exclude the toolbar, sidebar, scale and canvas status line from comparisons.
                    let canvas = self.editor.canvas.shrink2(vec2(12., 44.));
                    let px = |n: f32| (n * ctx.pixels_per_point()).round() as u32;
                    let crop = [
                        px(canvas.left()),
                        px(canvas.top()),
                        px(canvas.right()),
                        px(canvas.bottom()),
                    ];
                    self.reopen(ctx)?;
                    return Ok(Some(crop));
                }
            }
            return Ok(None);
        }
        if self.capture_pending || !self.pending.is_empty() {
            return Ok(None);
        }
        let ready = match self.shot {
            Shot::Proposal | Shot::Before => {
                self.editor.undo.is_empty()
                    && self.editor.world.houses.len() == self.original_houses.len()
                    && self.scenario.preview_visible(ctx)
            }
            Shot::Approved => {
                self.editor.undo.len() == 1
                    && self.editor.world.houses.len()
                        == self.original_houses.len() + self.scenario.parts.len()
            }
        };
        if !ready {
            self.steady_frames = 0;
            return Ok(None);
        }
        self.steady_frames += 1;
        if self.steady_frames < 2 {
            return Ok(None);
        }
        let previous = *self.camera.get_or_insert(self.editor.camera);
        if self.editor.camera != previous {
            return Err("Kameran ändrades mellan jämförelsebilderna.".into());
        }
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::new(self.shot)));
        self.capture_pending = true;
        Ok(None)
    }
}

impl App for ShoreWindow {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        // Test clicks only enter this viewport's egui stream, leaving the OS mouse alone.
        raw.events.retain(|e| {
            !matches!(
                e,
                egui::Event::PointerMoved(_)
                    | egui::Event::PointerButton { .. }
                    | egui::Event::PointerGone
                    | egui::Event::MouseWheel { .. }
            )
        });
        if let Some(batch) = self.pending.pop_front() {
            raw.events.extend(batch);
        }
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.result.get().is_some() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if !self.scale_set {
            // Keep the entire proposal and both action buttons visible on shorter desktops.
            let logical_height = ctx.screen_rect().height() * ctx.zoom_factor();
            ctx.set_zoom_factor((logical_height / self.scenario.panel_height).clamp(0.4, 1.));
            self.scale_set = true;
            ctx.request_repaint();
            return;
        }
        // Fire and surf can also animate even when wildlife is switched off. Wait for
        // geometry to settle, then clear the emitters between otherwise identical views.
        self.editor.emitters.clear();
        self.editor.update(ctx, frame);
        match self.capture(ctx) {
            Ok(None) => ctx.request_repaint_after(Duration::from_millis(32)),
            result => {
                self.result.set(result.map(|v| v.unwrap())).unwrap();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        self.editor.on_exit(gl);
    }
}

fn verify_world_pixels(scenario: Scenario, dir: &Path, [x0, y0, x1, y1]: [u32; 4]) {
    let load = |shot: Shot| {
        image::open(dir.join(scenario.file(shot)))
            .unwrap()
            .into_rgb8()
    };
    let before = load(Shot::Before);
    let shown = load(Shot::Proposal);
    let approved = load(Shot::Approved);
    assert_eq!(before.dimensions(), shown.dimensions());
    assert_eq!(before.dimensions(), approved.dimensions());
    assert!(x0 > 100 && y0 > 40 && x1 <= before.width() && y1 <= before.height());
    assert!(x1 - x0 > 300 && y1 - y0 > 200);
    let mut shared_changes = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let background = before.get_pixel(x, y);
            let visibly_changed = |pixel: &image::Rgb<u8>| {
                pixel
                    .0
                    .iter()
                    .zip(background.0)
                    .any(|(&a, b)| a.abs_diff(b) >= 12)
            };
            if visibly_changed(shown.get_pixel(x, y)) && visibly_changed(approved.get_pixel(x, y)) {
                shared_changes += 1;
            }
        }
    }
    let minimum = 64.max((x1 - x0) * (y1 - y0) / 2000);
    assert!(shared_changes >= minimum, "Förslaget och bygget syns tillsammans på bara {shared_changes} pixlar i samma kartutsnitt (minst {minimum}).");
    println!(
        "{} ändrar {shared_changes} gemensamma kartpixlar i förslag och godkänd värld.",
        scenario.prefix
    );
}

#[test]
#[ignore = "Öppnar ett Windowsfönster, jämför strandbrynets materialförslag med godkänt bygge och sparar arbetsytan"]
fn strandbryn_native_workflow() {
    run_scenario(
        GROVE,
        "editor::agent_visual_tests::strandbryn_native_workflow",
    );
}

#[test]
#[ignore = "Öppnar den sexdelade naturhamnen, verifierar båda yrkenas förslag och återöppnar det godkända bygget"]
fn naturhamn_native_workflow() {
    run_scenario(
        HARBOR,
        "editor::agent_visual_tests::naturhamn_native_workflow",
    );
}

fn run_scenario(scenario: Scenario, test_name: &str) {
    // winit accepts one event loop per process, including when several ignored tests are requested.
    const CHILD: &str = "VOXMAP_NATIVE_SHORE_SCENARIO";
    if std::env::var(CHILD).as_deref() != Ok(test_name) {
        // The portable editor must start without a repository or assets in its working directory.
        let launch_dir = tempfile::tempdir().unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test_name, "--ignored", "--nocapture"])
            .env(CHILD, test_name)
            .current_dir(launch_dir.path())
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let directory = dir.path().to_owned();
    let result = Arc::new(OnceLock::new());
    let signal = Arc::clone(&result);
    let mut options = crate::options();
    options.persist_window = false;
    options.viewport = options
        .viewport
        .with_inner_size([1120., 0.8 * scenario.panel_height]);
    options.event_loop_builder = Some(Box::new(|builder| {
        builder.with_any_thread(true);
    }));
    eframe::run_native(
        &format!("VoxMap · {}", scenario.prefix),
        options,
        Box::new(move |cc| {
            assert!(cc.gl.is_some(), "Kontrollen behöver OpenGL");
            let mut editor = crate::create_editor(cc, Some(scenario.flag.into()));
            assert!(editor.tool == Tool::Shore && editor.shore.area.is_some());
            editor.show_wildlife = false;
            let original_houses = editor.world.houses.keys().copied().collect();
            Ok(Box::new(ShoreWindow {
                scenario,
                editor,
                directory,
                original_houses,
                shot: Shot::Proposal,
                pending: [vec![egui::Event::PointerGone]].into(),
                steady_frames: 0,
                scale_set: false,
                capture_pending: false,
                start: Instant::now(),
                camera: None,
                result: signal,
            }))
        }),
    )
    .unwrap();
    let crop = result
        .get()
        .expect("Provfönstret avslutades tidigt")
        .as_ref()
        .unwrap();
    verify_world_pixels(scenario, dir.path(), *crop);
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual-check");
    std::fs::create_dir_all(&target).unwrap();
    for file in [
        scenario.file(Shot::Proposal),
        scenario.file(Shot::Before),
        scenario.file(Shot::Approved),
        scenario.project.to_owned(),
    ] {
        std::fs::copy(dir.path().join(&file), target.join(file)).unwrap();
    }
}
