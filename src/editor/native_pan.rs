use super::*;
use crate::example::Scene;
use std::sync::atomic::{AtomicBool, Ordering};

const SETTLE: usize = 6;
const STEPS: usize = 36;
const ROUTES: [&str; 3] = ["panorering framåt", "samma väg tillbaka", "zoom in och ut"];

struct NativePan {
    editor: Editor,
    start: Camera,
    scene: Scene,
    step: usize,
    // Each interval ends on the following update, after the previous image was submitted.
    pending: Option<(Instant, usize)>,
    samples: [Vec<f64>; 3],
    completed: Arc<AtomicBool>,
}

impl NativePan {
    fn report(&mut self, ctx: &egui::Context) {
        let px = self.editor.canvas.size() * ctx.pixels_per_point();
        for (route, times) in ROUTES.iter().zip(&mut self.samples) {
            assert_eq!(times.len(), STEPS);
            times.sort_by(f64::total_cmp);
            let mean = times.iter().sum::<f64>() / STEPS as f64;
            println!(
                "{} | {} | {:.0} × {:.0} px | skala {:.1} | {:.1} uppdateringar/s | median {:.2} ms | p95 {:.2} ms",
                self.scene.title(), route, px.x, px.y, self.start.scale, 1000. / mean,
                (times[STEPS/2-1] + times[STEPS/2]) / 2., times[(STEPS * 95).div_ceil(100) - 1]
            );
            times.clear();
        }
    }
}

impl App for NativePan {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.completed.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let now = Instant::now();
        if let Some((previous, route)) = self.pending.take() {
            self.samples[route].push(now.duration_since(previous).as_secs_f64() * 1000.);
        }
        if self.step == SETTLE + STEPS * ROUTES.len() {
            self.report(ctx);
            if self.scene == Scene::Village {
                self.completed.store(true, Ordering::Relaxed);
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            let (world, camera) = Scene::Village.build();
            self.editor.replace_world(ctx, world, camera, None);
            self.start = camera;
            self.scene = Scene::Village;
            self.step = 0;
        }
        let camera = &mut self.editor.camera;
        *camera = self.start;
        let mut offset = 0.;
        if self.step >= SETTLE {
            let route = (self.step - SETTLE) / STEPS;
            let i = (self.step - SETTLE) % STEPS;
            self.pending = Some((now, route));
            match route {
                0 => offset = (i + 1) as f32,
                1 => offset = (STEPS - 1 - i) as f32,
                _ => {
                    let ramp = (i + 1).min(STEPS - 1 - i) as f32 / (STEPS / 2) as f32;
                    camera.scale *= 1. + 0.30 * ramp;
                }
            }
        }
        camera.center[0] += (offset - STEPS as f32 * 0.5) * 10. / self.start.scale;
        self.step += 1;
        self.editor.update(ctx, frame);
        ctx.request_repaint();
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        self.editor.on_exit(gl);
    }
}

#[test]
#[ignore = "Mäter bildintervall i Windowsfönstret medan två täta byggvyer panoreras och zoomas"]
fn build_zoom_native_routes() {
    use glow::HasContext;
    // winit permits one event loop per process. Keep the monitoring window
    // independent of the export window when running the whole test suite.
    const CHILD: &str = "VOXMAP_NATIVE_PAN_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "editor::visual_tests::native_pan::build_zoom_native_routes",
                "--ignored",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(
            status.success(),
            "Byggzoomens provfönster avslutades med {status}"
        );
        return;
    }
    let completed = Arc::new(AtomicBool::new(false));
    let done = Arc::clone(&completed);
    let mut options = crate::options();
    options.persist_window = false;
    options.viewport = options.viewport.with_inner_size([2152., 980.]);
    options.event_loop_builder = Some(Box::new(|b| {
        b.with_any_thread(true);
    }));
    eframe::run_native(
        "VoxMap · mätning av byggzoom",
        options,
        Box::new(move |cc| {
            let gl = cc.gl.as_ref().unwrap();
            println!("OpenGL: {}", unsafe {
                gl.get_parameter_string(glow::RENDERER)
            });
            // Use the same saved world for both runs when comparing two revisions.
            let path = std::env::var_os("VOXMAP_BENCH_BORGFORS")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Borgfors.voxmap")
                });
            let editor = crate::create_editor(cc, Some(path));
            let start = editor
                .world
                .bookmarks
                .iter()
                .find(|v| v.name == "Gårdsgatan")
                .unwrap()
                .camera;
            Ok(Box::new(NativePan {
                editor,
                start,
                scene: Scene::Borgfors,
                step: 0,
                pending: None,
                samples: Default::default(),
                completed: done,
            }))
        }),
    )
    .unwrap();
    assert!(completed.load(Ordering::Relaxed));
}
