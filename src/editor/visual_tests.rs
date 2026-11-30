use super::*;
use eframe::{egui::ViewportCommand, glow, App};
use std::{path::Path, time::Instant};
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

#[derive(Clone, Copy)]
struct Shot {
    file: &'static str,
    view: &'static str,
    sun: bool,
    haze: bool,
}
impl Shot {
    const fn view(file: &'static str, view: &'static str) -> Self {
        Self {
            file,
            view,
            sun: true,
            haze: true,
        }
    }
    const fn valley(file: &'static str, sun: bool, haze: bool) -> Self {
        Self {
            file,
            view: "Floddalen",
            sun,
            haze,
        }
    }
}
const SHOTS: [Shot; 10] = [
    Shot::view(VALLEY, "Floddalen"),
    Shot::view("Borgfors-byn.png", "Bron och byn"),
    Shot::view("Borgfors-skogen.png", "Skogsbrynet"),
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
];

struct Probe {
    editor: Editor,
    dir: PathBuf,
    frame: usize,
    last: Instant,
    intervals: Vec<f64>,
    have_baseline: bool,
    capture_index: usize,
    started: Instant,
}
impl Probe {
    fn capture(&mut self, shot: Shot) {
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
        self.editor.camera = self
            .editor
            .world
            .bookmarks
            .iter()
            .find(|b| b.name == shot.view)
            .unwrap()
            .camera;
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
        if self.frame < 36 {
            if self.frame >= 4 {
                self.intervals
                    .push(now.duration_since(self.last).as_secs_f64() * 1000.);
            }
            self.editor.camera = self.editor.world.bookmarks[0].camera;
            self.editor.camera.center[0] +=
                (self.frame as f32 - 17.) * 10. / self.editor.camera.scale;
        } else if self.frame == 36 {
            self.intervals.sort_by(f64::total_cmp);
            let mean = self.intervals.iter().sum::<f64>() / self.intervals.len() as f64;
            println!("Borgfors native camera, {:.0} × {:.0} pt at {:.2} px/pt: {:.1} updates/s, median {:.2} ms, p95 {:.2} ms",
                self.editor.canvas.width(), self.editor.canvas.height(), ctx.pixels_per_point(), 1000./mean,
                (self.intervals[15]+self.intervals[16])*0.5, self.intervals[30]);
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
                self.capture(SHOTS[0]);
            }
        } else if self.dir.join(SHOTS[self.capture_index].file).is_file() {
            self.capture_index += 1;
            if let Some(&shot) = SHOTS.get(self.capture_index) {
                self.capture(shot);
            } else {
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

fn verify_exports(dir: &Path) {
    let load = |name| image::open(dir.join(name)).unwrap().into_rgb8();
    let changed = |a: &image::RgbImage, b: &image::RgbImage| {
        assert_eq!(a.dimensions(), b.dimensions());
        a.pixels()
            .zip(b.pixels())
            .filter(|(a, b)| a.0.iter().zip(b.0).any(|(x, y)| x.abs_diff(y) > 3))
            .count()
    };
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
}

#[test]
#[ignore = "Verifierar luftperspektiv, grundljus, atlas och ren PNG-export i Windowsfönstret"]
fn borgfors_native_exports() {
    use glow::HasContext;
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().to_owned();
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
            }))
        }),
    )
    .unwrap();
    verify_exports(dir.path());
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual-check");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::copy(
        dir.path().join("Borgfors.voxmap"),
        target.join("Borgfors.voxmap"),
    )
    .unwrap();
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
