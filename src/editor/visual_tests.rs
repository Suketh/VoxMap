use super::*;
use eframe::{egui::ViewportCommand, glow, App};
use std::{path::Path, sync::OnceLock, time::Instant};
use winit::platform::windows::EventLoopBuilderExtWindows;

#[path = "native_pan.rs"]
mod native_pan;

const VALLEY: &str = "Borgfors-floddalen.png";
const CLEAR: &str = "Borgfors-utan-dis.png";
const BASE: &str = "Borgfors-grundljus.png";
const HAZE: &str = "Borgfors-dis-grundljus.png";
const NAMED: &str = "Borgfors-atlas.png";
const RESTORED: &str = "Borgfors-aterstalld.png";
const STREET: &str = "Borgfors-gardsgatan.png";
const STREET_CLEAR: &str = "Borgfors-gardsgatan-utan-dis.png";
const GRASS: &str = "Borgfors-grasmark.png";
const BANK: &str = "Borgfors-strandtomt.png";
const STONE: &str = "Borgfors-strandsten.png";
const STONE_PROJECT: &str = "Borgfors-strandsten.voxmap";
const FISH_BEFORE: &str = "Borgfors-fiskelage-fore.png";
const FISH_AFTER: &str = "Borgfors-fiskelage.png";
const FISH_PROJECT: &str = "Borgfors-fiskelage.voxmap";
const VILLAGE_BEFORE: &str = "Borgfors-fiskeby-fore.png";
const VILLAGE_AFTER: &str = "Borgfors-fiskeby.png";
const VILLAGE_PROJECT: &str = "Borgfors-fiskeby.voxmap";
const SMITHY: [f32; 2] = [509.7, 388.35];

#[derive(Clone, Copy)]
enum Framing {
    Bookmark(&'static str),
    Plot {
        center: [f32; 2],
        scale: f32,
        voxel: bool,
    },
    Island { voxel: bool },
}
impl Framing {
    fn camera(self, editor: &Editor) -> Camera {
        match self {
            Self::Island { voxel } => Camera {
                center: [128., 88.],
                scale: 3.,
                voxel,
                ..Camera::default()
            },
            Self::Bookmark(name) => {
                editor
                    .world
                    .bookmarks
                    .iter()
                    .find(|b| b.name == name)
                    .unwrap()
                    .camera
            }
            Self::Plot {
                center,
                scale,
                voxel,
            } => {
                let point = pos2(center[0], center[1]);
                let mut camera = Camera {
                    center,
                    scale,
                    voxel,
                    ..Camera::default()
                };
                let z = editor.world.surface(point.x, point.y).0 + 0.6;
                let frame = Rect::from_min_max(Pos2::ZERO, Pos2::ZERO);
                camera.pin(frame, Pos2::ZERO, point, z);
                camera
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Shot {
    file: &'static str,
    view: Framing,
    sun: bool,
    haze: bool,
}
impl Shot {
    const fn new(file: &'static str, view: Framing) -> Self {
        Self {
            file,
            view,
            sun: true,
            haze: true,
        }
    }
    const fn view(file: &'static str, name: &'static str) -> Self {
        Self::new(file, Framing::Bookmark(name))
    }
    const fn valley(file: &'static str, sun: bool, haze: bool) -> Self {
        Self {
            file,
            view: Framing::Bookmark("Floddalen"),
            sun,
            haze,
        }
    }
    const fn plot(file: &'static str, scale: f32, voxel: bool) -> Self {
        Self::new(
            file,
            Framing::Plot {
                center: SMITHY,
                scale,
                voxel,
            },
        )
    }
    const fn island(file: &'static str, voxel: bool) -> Self {
        Self::new(file, Framing::Island { voxel })
    }
}
const SHOTS: &[Shot] = &[
    Shot::view(VALLEY, "Floddalen"),
    Shot::view("Borgfors-byn.png", "Bron och byn"),
    Shot::view("Borgfors-skogen.png", "Skogsbrynet"),
    Shot::new(
        GRASS,
        Framing::Plot {
            center: [520.5, 382.9],
            scale: 310.,
            voxel: true,
        },
    ),
    Shot::view(STREET, "Gårdsgatan"),
    Shot {
        haze: false,
        ..Shot::view(STREET_CLEAR, "Gårdsgatan")
    },
    Shot::valley(CLEAR, true, false),
    Shot::valley(BASE, false, false),
    Shot::valley(HAZE, false, true),
    Shot::valley(NAMED, true, true),
    Shot::valley(RESTORED, true, true),
    Shot::plot("Borgfors-karta-kontinent.png", 0.85, false),
    Shot::plot("Borgfors-voxel-kontinent.png", 0.85, true),
    Shot::plot("Borgfors-karta-region.png", 5.2, false),
    Shot::plot("Borgfors-voxel-region.png", 5.2, true),
    Shot::plot("Borgfors-karta-terrang-fore.png", 10.35, false),
    Shot::plot("Borgfors-karta-terrang-efter.png", 10.45, false),
    Shot::plot("Borgfors-voxel-terrang-fore.png", 10.35, true),
    Shot::plot("Borgfors-voxel-terrang-efter.png", 10.45, true),
    Shot::plot("Borgfors-karta-dal.png", 20., false),
    Shot::plot("Borgfors-voxel-dal.png", 20., true),
    Shot::plot("Borgfors-karta-bygg.png", 165., false),
    Shot::plot("Borgfors-voxel-bygg.png", 165., true),
    Shot::view(BANK, "Vid sjöboden"),
    Shot::view(STONE, "Vid sjöboden"),
    Shot::view(FISH_BEFORE, "Fiskeläget"),
    Shot::view(FISH_AFTER, "Fiskeläget"),
    Shot::view(VILLAGE_BEFORE, "Fiskebyn"),
    Shot::view(VILLAGE_AFTER, "Fiskebyn"),
    Shot::island("Biomon-kartmaterial.png", false),
    Shot::island("Biomon-voxelmaterial.png", true),
    Shot::island("Biomon-original.png", false),
];

const ROUTES: [(&str, Framing); 3] = [
    (
        "Region i kartvy",
        Framing::Plot {
            center: SMITHY,
            scale: 5.2,
            voxel: false,
        },
    ),
    (
        "Region i voxelvy",
        Framing::Plot {
            center: SMITHY,
            scale: 5.2,
            voxel: true,
        },
    ),
    ("Floddalen", Framing::Bookmark("Floddalen")),
];

struct Probe {
    editor: Editor,
    dir: PathBuf,
    frame: usize,
    last: Instant,
    intervals: Vec<f64>,
    have_baseline: bool,
    capture_index: usize,
    capture_density: Arc<OnceLock<f32>>,
    started: Instant,
}
impl Probe {
    fn prepare_fishing_shots(&mut self, ctx: &egui::Context, recipe: crate::shore::FishingRecipe) {
        use crate::shore::{batch, FishingRecipe};
        let (mut world, mut camera) = crate::example::Scene::Borgfors.build();
        let area = recipe.demo_area(&world);
        let mut search = recipe.search(&area);
        let parts = loop {
            if let Some(found) = search.step(&world, &area).unwrap() {
                break found;
            }
        };
        let (name, count) = match recipe {
            FishingRecipe::Landing => ("Fiskeläget", 4),
            FishingRecipe::Village => ("Fiskebyn", 6),
        };
        assert_eq!(parts.len(), count);
        super::shore_ui::frame_parts(&mut camera, self.editor.canvas, &world, parts.iter());
        world.bookmarks.push(crate::view::Bookmark {
            name: name.into(),
            camera,
        });
        self.editor.replace_world(ctx, world, camera, None);
        let cmd = batch::apply_selected(&mut self.editor.world, &area, parts).unwrap();
        self.editor.record(cmd);
        self.editor.history(false);
    }

    fn capture(&mut self, shot: Shot, ctx: &egui::Context) {
        use crate::atlas::{Region, RegionKind};
        if shot.file == NAMED {
            self.editor
                .world
                .edit_region(
                    None,
                    Region {
                        name: "Västerlid".into(),
                        kind: RegionKind::Landscape,
                        border: vec![[503, 373], [514, 374], [514, 381], [507, 382]],
                    },
                )
                .unwrap();
            self.editor
                .world
                .edit_settlement(0, "Älvhamn", true)
                .unwrap();
        }
        if shot.file == BANK {
            let (mut world, mut camera) = crate::example::Scene::Borgfors.build();
            let focus = pos2(515.5, 388.8);
            let canvas = self.editor.canvas;
            camera.scale = 236.;
            camera.pin(
                canvas,
                canvas.center(),
                focus,
                world.surface(focus.x, focus.y).0 + 0.7,
            );
            world.bookmarks.push(crate::view::Bookmark {
                name: "Vid sjöboden".into(),
                camera,
            });
            self.editor.replace_world(ctx, world, camera, None);
        }
        match shot.file {
            FISH_BEFORE => self.prepare_fishing_shots(ctx, crate::shore::FishingRecipe::Landing),
            VILLAGE_BEFORE => self.prepare_fishing_shots(ctx, crate::shore::FishingRecipe::Village),
            FISH_AFTER | VILLAGE_AFTER => self.editor.history(true),
            _ => (),
        }
        let camera = shot.view.camera(&self.editor);
        if shot.file == STONE {
            let settings = building::Settings {
                brush: building::Brush::Library,
                preset: crate::presets::Preset::ShoreStone,
                ..Default::default()
            };
            let world = &mut self.editor.world;
            // Walk up the bank by the boathouse until the entire rock rests on unoccupied land.
            let (at, plan) = (66..=78)
                .find_map(|dy| {
                    let at = (512 * building::SUB + 66, 384 * building::SUB + dy);
                    let plan = building::design(world, &settings, at, None).ok()?;
                    plan.keys()
                        .all(|&p| world.build.get(0, p).is_none())
                        .then_some((at, plan))
                })
                .expect("Ledig torr strand vid sjöboden");
            let cmd = world.place_stamp(&settings, at, plan, None);
            self.editor.record(cmd);
        }
        let project = match shot.file {
            STONE => Some(STONE_PROJECT),
            FISH_AFTER => Some(FISH_PROJECT),
            VILLAGE_AFTER => Some(VILLAGE_PROJECT),
            _ => None,
        };
        if let Some(file) = project {
            let path = self.dir.join(file);
            crate::project::save(&path, &self.editor.world, camera).unwrap();
            let (copy, view) = crate::project::load(&path, self.editor.world.base.clone()).unwrap();
            assert_eq!(copy.build.cells(), self.editor.world.build.cells());
            assert_eq!(copy.houses, self.editor.world.houses);
            assert_eq!(copy.bookmarks, self.editor.world.bookmarks);
            assert_eq!(view, camera);
            self.editor.replace_world(ctx, copy, view, None);
        }
        if matches!(shot.view, Framing::Island { .. }) && self.editor.world.base.imported.is_none()
        {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Biomon.png");
            let source = crate::import::read(&path).unwrap();
            let world = World::new(crate::import::interpret(source, vec![]));
            self.editor.replace_world(ctx, world, camera, None);
        }
        self.editor.camera = camera;
        self.editor.show_original = shot.file == "Biomon-original.png";
        self.editor.sun_enabled = shot.sun;
        self.editor.atmosphere_enabled = shot.haze;
        self.editor.export_names = shot.file == NAMED;
        self.editor.export_path = Some(self.dir.join(shot.file));
    }
}
impl App for Probe {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.capture_index == SHOTS.len() || self.started.elapsed().as_secs() > 60 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let now = Instant::now();
        const FRAMES: usize = 36;
        if self.frame < ROUTES.len() * FRAMES {
            let i = self.frame % FRAMES;
            let (name, route) = ROUTES[self.frame / FRAMES];
            if i >= 4 {
                self.intervals
                    .push(now.duration_since(self.last).as_secs_f64() * 1000.);
            }
            self.editor.camera = route.camera(&self.editor);
            self.editor.camera.center[0] += (i as f32 - 17.) * 10. / self.editor.camera.scale;
            if i + 1 == FRAMES {
                self.intervals.sort_by(f64::total_cmp);
                let mean = self.intervals.iter().sum::<f64>() / self.intervals.len() as f64;
                println!("{name}, {:.0} × {:.0} pt at {:.2} px/pt: {:.1} updates/s, median {:.2} ms, p95 {:.2} ms",
                    self.editor.canvas.width(), self.editor.canvas.height(), ctx.pixels_per_point(), 1000./mean,
                    (self.intervals[15]+self.intervals[16])*0.5, self.intervals[30]);
                self.intervals.clear();
            }
        } else if self.frame == ROUTES.len() * FRAMES {
            self.editor.camera = self.editor.world.bookmarks[0].camera;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::new(())));
        } else if !self.have_baseline {
            let shot = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot {
                        image, user_data, ..
                    } if user_data.data.as_ref()?.is::<()>() => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(screen) = shot {
                super::views_ui::Capture::new(
                    self.dir.join("with-overlays.png"),
                    self.editor.canvas,
                    ctx,
                )
                .save(&screen)
                .unwrap();
                self.have_baseline = true;
                self.capture(SHOTS[0], ctx);
            }
        } else if self.dir.join(SHOTS[self.capture_index].file).is_file() {
            self.capture_index += 1;
            if let Some(&shot) = SHOTS.get(self.capture_index) {
                self.capture(shot, ctx);
            } else {
                self.capture_density.set(ctx.pixels_per_point()).unwrap();
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
        }
        self.last = now;
        self.frame += 1;
        self.editor.update(ctx, frame);
        ctx.request_repaint();
    }
    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        self.editor.on_exit(gl);
    }
}

fn verify_exports(dir: &Path, pixels_per_point: f32) {
    let load = |name: &str| image::open(dir.join(name)).unwrap().into_rgb8();
    // Sample open ground between the birches at a fixed image resolution.
    // A blurred meadow still has variation between patches, but very few
    // adjacent pixels show the transition from a blade to its shadow.
    let grass = load(GRASS);
    let (w, h) = grass.dimensions();
    let patch = image::imageops::crop_imm(
        &grass,
        w * 34 / 100,
        h * 28 / 100,
        w * 34 / 100,
        h * 36 / 100,
    );
    let patch = image::imageops::resize(
        &patch.to_image(),
        240,
        160,
        image::imageops::FilterType::Triangle,
    );
    let mut edges = 0;
    for y in 1..patch.height() {
        for x in 1..patch.width() {
            let a = patch[(x, y)][1].abs_diff(patch[(x - 1, y - 1)][1]);
            let b = patch[(x - 1, y)][1].abs_diff(patch[(x, y - 1)][1]);
            edges += u32::from(u16::from(a) + u16::from(b) >= 20);
        }
    }
    assert!(
        edges * 3 > (patch.width() - 1) * (patch.height() - 1),
        "Grässtråna måste synas i byggzoom"
    );
    let changed = |a: &image::RgbImage, b: &image::RgbImage| {
        assert_eq!(a.dimensions(), b.dimensions());
        a.pixels()
            .zip(b.pixels())
            .filter(|(a, b)| a.0.iter().zip(b.0).any(|(x, y)| x.abs_diff(y) > 3))
            .count()
    };
    assert!(
        changed(&load(BANK), &load(STONE)) > 300,
        "Strandstenen syns inte i närbild"
    );
    for (before, after) in [(FISH_BEFORE, FISH_AFTER), (VILLAGE_BEFORE, VILLAGE_AFTER)] {
        let scene = load(after);
        assert!(
            changed(&load(before), &scene) > scene.pixels().len() / 100,
            "{after}"
        );
    }
    let clean = load(VALLEY);
    let count = clean.pixels().len();
    let baseline = load("with-overlays.png");
    assert_eq!(baseline.dimensions(), clean.dimensions());
    // The scale bar at the lower left belongs to the editor.
    let scale_pixels = (clean.height() - 38..clean.height())
        .flat_map(|y| (6..160).map(move |x| (x, y)))
        .filter(|&(x, y)| baseline.get_pixel(x, y) != clean.get_pixel(x, y))
        .count();
    assert!(
        scale_pixels > 40,
        "the editor scale survived the clean export"
    );

    let clear = load(CLEAR);
    let base = load(BASE);
    let haze = load(HAZE);
    assert!(
        changed(&clean, &clear) > count / 100,
        "diset saknas när solljuset är tänt"
    );
    // The far ridgeline occupies the upper third of this fixed camera.
    let band = (clean.height() / 3 * clean.width() * 3) as usize;
    let color_shift = |offset: usize| -> u64 {
        clean.as_raw()[offset..offset + band]
            .iter()
            .zip(&clear.as_raw()[offset..offset + band])
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum()
    };
    assert!(
        color_shift(0) > color_shift(clean.as_raw().len() - band) * 2,
        "fjärrberget behöver mer dis än förgrunden"
    );
    assert!(
        changed(&haze, &base) > count / 100,
        "diset saknas när solljuset är släckt"
    );
    assert!(
        changed(&base, &clear) > count / 100,
        "solljuset saknas utan dis"
    );
    assert_eq!(
        changed(&load(STREET), &load(STREET_CLEAR)),
        0,
        "byggzoom färgas av diset"
    );
    let restored = load(RESTORED);
    assert!(
        changed(&restored, &load(NAMED)) > 300,
        "ort- och områdesnamnen saknas"
    );
    assert_eq!(
        changed(&restored, &clean),
        0,
        "ren export återställs inte efter lägesbyte"
    );
    assert_eq!(changed(&load("Borgfors-voxel-bygg.png"), &load(STREET)), 0,
        "byggzoomens kartpunkt måste överensstämma med Gårdsgatan efter växling av skala och projektion");
    for scale in ["kontinent", "region", "dal", "bygg"] {
        let map = load(&format!("Borgfors-karta-{scale}.png"));
        let voxel = load(&format!("Borgfors-voxel-{scale}.png"));
        assert!(
            changed(&map, &voxel) > count / 8,
            "projektionerna sammanfaller vid {scale}"
        );
    }
    for mode in ["karta", "voxel"] {
        let lower = load(&format!("Borgfors-{mode}-terrang-fore.png"));
        let upper = load(&format!("Borgfors-{mode}-terrang-efter.png"));
        let shift = zoom_color_shift(&lower, &upper);
        println!(
            "{mode}, skala 10,35 → 10,45: {shift:.1} stegs genomsnittlig lokal färgändring av 255"
        );
        assert!(
            shift < 9.0,
            "materialens områdesfärger växlar abrupt vid byte av detaljnivå ({mode}: {shift:.1})"
        );
    }
    let original = load("Biomon-original.png");
    let interpreted = load("Biomon-kartmaterial.png");
    assert!(changed(&interpreted, &original) > count / 8);
    assert!(changed(&interpreted, &load("Biomon-voxelmaterial.png")) > count / 8);
    let reference = image::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Biomon.png"))
        .unwrap()
        .into_rgb8();
    // The importer uses a linear sampler. Sample opaque texel centres well
    // inside each biome, accounting for the monitor's physical pixel density.
    let pitch = 3. * pixels_per_point;
    let x0 = (original.width() as f32 - pitch * reference.width() as f32) * 0.5;
    let y0 = (original.height() as f32 - pitch * reference.height() as f32) * 0.5;
    for (x, y) in [
        (42, 19),
        (56, 90),
        (83, 46),
        (126, 112),
        (193, 90),
        (97, 74),
        (124, 54),
        (115, 55),
    ] {
        let sx = (x0 + (x as f32 + 0.5) * pitch).floor() as u32;
        let sy = (y0 + (y as f32 + 0.5) * pitch).floor() as u32;
        let pixel = original.get_pixel(sx, sy);
        assert!(
            pixel
                .0
                .iter()
                .zip(reference.get_pixel(x, y).0)
                .all(|(a, b)| a.abs_diff(b) <= 3),
            "kartbildens färg ändrades vid ({x},{y})"
        );
    }
}

// Compare mean colour per neighbourhood. This measures broad palette jumps across
// a LOD boundary while permitting a one-percent movement of roof and canopy edges.
fn zoom_color_shift(a: &image::RgbImage, b: &image::RgbImage) -> f32 {
    assert_eq!(a.dimensions(), b.dimensions());
    let (w, h) = a.dimensions();
    let (bw, bh) = (w / 2 / 12, h / 2 / 8);
    let mut total = 0;
    for row in 0..8 {
        for col in 0..12 {
            let x0 = w / 4 + col * bw;
            let y0 = h / 4 + row * bh;
            let mut delta = [0i32; 3];
            for y in y0..y0 + bh {
                for x in x0..x0 + bw {
                    for (channel, (&lower, &upper)) in delta
                        .iter_mut()
                        .zip(a.get_pixel(x, y).0.iter().zip(&b.get_pixel(x, y).0))
                    {
                        *channel += i32::from(upper) - i32::from(lower);
                    }
                }
            }
            total += delta.map(i32::abs).into_iter().max().unwrap();
        }
    }
    total as f32 / (96 * bw * bh) as f32
}

#[test]
#[ignore = "Verifierar material från kontinent till byggzoom, ljus och ren PNG-export i Windowsfönstret"]
fn borgfors_native_exports() {
    use glow::HasContext;
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().to_owned();
    let density = Arc::new(OnceLock::new());
    let capture_density = Arc::clone(&density);
    let mut options = crate::options();
    options.persist_window = false;
    options.event_loop_builder = Some(Box::new(|b| {
        b.with_any_thread(true);
    }));
    eframe::run_native(
        "VoxMap exportkontroll",
        options,
        Box::new(move |cc| {
            let gl = cc.gl.as_ref().unwrap();
            println!("OpenGL: {}", unsafe {
                gl.get_parameter_string(glow::RENDERER)
            });
            let file = output.join("Borgfors.voxmap");
            let (world, camera) = crate::example::Scene::Borgfors.build();
            crate::project::save(&file, &world, camera).unwrap();
            let editor = crate::create_editor(cc, Some(file));
            assert!(editor.sunlight.is_some() && editor.atmosphere_enabled);
            Ok(Box::new(Probe {
                editor,
                dir: output,
                frame: 0,
                last: Instant::now(),
                started: Instant::now(),
                intervals: Vec::new(),
                have_baseline: false,
                capture_index: 0,
                capture_density,
            }))
        }),
    )
    .unwrap();
    verify_exports(
        dir.path(),
        *density.get().expect("samtliga vyer ska ha exporterats"),
    );
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual-check");
    std::fs::create_dir_all(&target).unwrap();
    for name in [
        "Borgfors.voxmap",
        STONE_PROJECT,
        FISH_PROJECT,
        VILLAGE_PROJECT,
    ] {
        std::fs::copy(dir.path().join(name), target.join(name)).unwrap();
    }
    for shot in SHOTS {
        let path = dir.path().join(shot.file);
        let rgb = image::open(&path).unwrap().into_rgb8();
        assert!(rgb.width() > 500 && rgb.height() > 300);
        assert!(rgb
            .pixels()
            .step_by(100)
            .any(|px| px != rgb.get_pixel(0, 0)));
        std::fs::copy(path, target.join(shot.file)).unwrap();
    }
}
