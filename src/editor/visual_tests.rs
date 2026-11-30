use super::*;
use eframe::{egui::ViewportCommand, glow, App};
use std::{path::Path, time::Instant};
use winit::platform::windows::EventLoopBuilderExtWindows;

const SHOTS: [&str; 5] = [
    "Borgfors-floddalen.png",
    "Borgfors-byn.png",
    "Borgfors-skogen.png",
    "Borgfors-gardsgatan.png",
    "Borgfors-atlas.png",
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
                let path = self.dir.join("with-overlays.png");
                super::views_ui::Capture::new(path, self.editor.canvas, ctx)
                    .save(&screen)
                    .unwrap();
                self.have_baseline = true;
                self.editor.export_path = Some(self.dir.join(SHOTS[0]));
            }
        } else if self.dir.join(SHOTS[self.capture_index]).is_file() {
            self.capture_index += 1;
            if self.capture_index == SHOTS.len() {
                let baseline = image::open(self.dir.join("with-overlays.png"))
                    .unwrap()
                    .into_rgb8();
                let clean = image::open(self.dir.join(SHOTS[0])).unwrap().into_rgb8();
                assert_eq!(baseline.dimensions(), clean.dimensions());
                // The scale bar at the lower left belongs to the editor.
                let changed = (clean.height() - 38..clean.height())
                    .flat_map(|y| (6..160).map(move |x| (x, y)))
                    .filter(|&(x, y)| baseline.get_pixel(x, y) != clean.get_pixel(x, y))
                    .count();
                assert!(changed > 40, "the editor scale survived the clean export");
                let named = image::open(self.dir.join(SHOTS[SHOTS.len() - 1]))
                    .unwrap()
                    .into_rgb8();
                assert_eq!(named.dimensions(), clean.dimensions());
                assert!(
                    clean
                        .pixels()
                        .zip(named.pixels())
                        .filter(|(a, b)| a != b)
                        .count()
                        > 300,
                    "ort- och områdesnamnen saknas i atlasexporten"
                );
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            if self.capture_index == SHOTS.len() - 1 {
                use crate::atlas::{Region, RegionKind};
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
                self.editor.camera = self.editor.world.bookmarks[0].camera;
                self.editor.export_names = true;
            } else {
                self.editor.camera = self.editor.world.bookmarks[self.capture_index].camera;
            }
            self.editor.export_path = Some(self.dir.join(SHOTS[self.capture_index]));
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

#[test]
#[ignore = "Öppnar ett riktigt Windowsfönster och verifierar PNG med och utan kartnamn"]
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
            assert!(editor.sunlight.is_some() && editor.world.bookmarks.len() == SHOTS.len() - 1);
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
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual-check");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::copy(
        dir.path().join("Borgfors.voxmap"),
        target.join("Borgfors.voxmap"),
    )
    .unwrap();
    for name in SHOTS {
        let path = dir.path().join(name);
        let rgb = image::open(&path).unwrap().into_rgb8();
        assert!(rgb.width() > 500 && rgb.height() > 300);
        assert!(rgb
            .pixels()
            .step_by(100)
            .any(|px| px != rgb.get_pixel(0, 0)));
        std::fs::copy(path, target.join(name)).unwrap();
    }
}
