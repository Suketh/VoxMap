//! Lekplatsen: samma platser fotograferade på flera zoomnivåer.
//!
//! - Borgfors: tomten vid smedjan, från karta till gatunivå.
//! - Vägnät: ett genererat landskap med byar och landsvägar.
//! - Kungarike: en importerad målad karta (`assets/maps/painted_kingdom.jpg`),
//!   provet på att en godtycklig 2D-karta blir levande.
//!
//! Körs osynligt på Linux under en virtuell skärm:
//! `xvfb-run -a env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 cargo test --release lekplats -- --ignored`
//! Bilderna hamnar i `target/lekplats/<VOXMAP_LEKPLATS eller "senaste">/`, så att
//! en tidigare omgång kan sparas under eget namn och jämföras sida vid sida.
//! `VOXMAP_LEKPLATS_SCEN=kungarike` fotograferar bara en scen, och
//! `VOXMAP_LEKPLATS_KARTA=nordic_fjords` byter kartan i den scenen.
use super::*;
use eframe::{egui::ViewportCommand, App};
use std::{path::Path, time::Instant};
use winit::platform::x11::EventLoopBuilderExtX11;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scene {
    Borgfors,
    Network,
    Kingdom,
}
impl Scene {
    fn name(self) -> &'static str {
        match self {
            Self::Borgfors => "borgfors",
            Self::Network => "vagnat",
            Self::Kingdom => "kungarike",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Borgfors-tomten, mitten av vägnätet eller kartans centrum.
    Centre,
    /// En bit ut längs den första vägen, eller ett skogsbryn på kartan.
    Detail,
}

struct Shot {
    file: &'static str,
    scene: Scene,
    spot: Place,
    scale: f32,
    voxel: bool,
}
const fn shot(file: &'static str, scene: Scene, spot: Place, scale: f32, voxel: bool) -> Shot {
    Shot {
        file,
        scene,
        spot,
        scale,
        voxel,
    }
}
use Place::*;
use Scene::*;
const SHOTS: &[Shot] = &[
    shot("1-oversikt.png", Borgfors, Centre, 0.85, false),
    shot("2-region.png", Borgfors, Centre, 5.2, false),
    shot("3-by.png", Borgfors, Centre, 20., true),
    shot("4-gata.png", Borgfors, Centre, 165., true),
    shot("5-vagnat-karta.png", Network, Centre, 1.6, false),
    shot("6-vagnat-region.png", Network, Centre, 5., false),
    shot("7-vagnat-voxel.png", Network, Centre, 12., true),
    shot("8-vag-30.png", Network, Detail, 30., true),
    shot("9-vag-60.png", Network, Detail, 60., true),
    shot("10-vag-120.png", Network, Detail, 120., true),
    shot("11-kungarike-karta.png", Kingdom, Centre, 1.2, false),
    shot("12-kungarike-region.png", Kingdom, Detail, 4., false),
    shot("13-kungarike-nara.png", Kingdom, Detail, 9., false),
    shot("14-kungarike-voxel.png", Kingdom, Detail, 14., true),
    shot("15-kungarike-by.png", Kingdom, Detail, 28., true),
];
const BORGFORS: Pos2 = pos2(509.7, 388.35);

fn wanted() -> Vec<&'static Shot> {
    let only = std::env::var("VOXMAP_LEKPLATS_SCEN").ok();
    SHOTS
        .iter()
        .filter(|s| only.as_deref().is_none_or(|n| n == s.scene.name()))
        .collect()
}

/// Ett genererat landskap där byarna har förbundits med landsvägar. Ger
/// världen, byn närmast mitten och en punkt längs den första vägen.
fn network() -> (World, Pos2, Pos2) {
    let mut world = World::new(Base::generated(84219));
    crate::settlement::populate(&mut world, 9);
    crate::settlement::build_road_network(&mut world).expect("landsvägar");
    let n = world.villages.len() as f32;
    let (sx, sy) = world
        .villages
        .iter()
        .fold((0., 0.), |(x, y), v| (x + v.x as f32, y + v.y as f32));
    let (mx, my) = (sx / n, sy / n);
    let v = world
        .villages
        .iter()
        .min_by(|a, b| {
            let d = |v: &Village| (v.x as f32 - mx).hypot(v.y as f32 - my);
            d(a).total_cmp(&d(b))
        })
        .unwrap();
    let centre = pos2(v.x as f32 + 0.5, v.y as f32 + 0.5);
    let line = world.roads[0].line();
    let q = line[line.len() / 3];
    let sub = crate::building::SUB as f32;
    (world, centre, pos2((q[0] + 0.5) / sub, (q[1] + 0.5) / sub))
}

/// Den målade kartan, importerad som en användare gör. Ger världen, kartans
/// mitt och det skogsbryn som ligger närmast mitten.
fn kingdom() -> (World, Pos2, Pos2) {
    use crate::import::Terrain;
    let map = std::env::var("VOXMAP_LEKPLATS_KARTA").unwrap_or_else(|_| "painted_kingdom".into());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/maps/{map}.jpg"));
    let source = crate::import::read(&path).unwrap();
    let world = World::new(crate::import::interpret(source, vec![]));
    let (w, h) = (world.base.level.w as i32, world.base.level.h as i32);
    let centre = pos2(w as f32 * 0.5, h as f32 * 0.5);
    let m = world.base.imported.as_ref().unwrap();
    let wood = |x, y| matches!(m.at(x, y), Some(Terrain::Forest | Terrain::Taiga));
    let edge = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| world.cell(x, y).land() && wood(x, y) && !wood(x + 6, y))
        .min_by_key(|&(x, y)| (x - w / 2).pow(2) + (y - h / 2).pow(2))
        .map_or(centre, |(x, y)| pos2(x as f32 + 3., y as f32 + 0.5));
    (world, centre, edge)
}

fn camera(editor: &Editor, point: Pos2, scale: f32, voxel: bool) -> Camera {
    let mut camera = Camera {
        center: [point.x, point.y],
        scale,
        voxel,
        turn: crate::view::SKEW,
        blend: if voxel { 1. } else { 0. },
    };
    let z = editor.world.surface(point.x, point.y).0 + 0.6;
    let frame = Rect::from_min_max(Pos2::ZERO, Pos2::ZERO);
    camera.pin(frame, Pos2::ZERO, point, z);
    camera
}

struct Playground {
    editor: Editor,
    dir: PathBuf,
    shots: Vec<&'static Shot>,
    next: usize,
    warmup: usize,
    started: Instant,
    /// Scenen som är laddad och dess två platser.
    scene: Option<(Scene, Pos2, Pos2)>,
}
impl Playground {
    /// Siktar på nästa bild. Byter värld först om bilden hör till en annan
    /// scen; då får den nya världen landa några bildrutor innan exporten.
    fn aim(&mut self, ctx: &egui::Context) {
        let shot = self.shots[self.next];
        if self.scene.is_none_or(|s| s.0 != shot.scene) {
            let (world, centre, detail) = match shot.scene {
                Borgfors => (
                    crate::example::Scene::Borgfors.build().0,
                    BORGFORS,
                    BORGFORS,
                ),
                Network => network(),
                Kingdom => kingdom(),
            };
            let camera = camera(&self.editor, centre, shot.scale, shot.voxel);
            self.editor.replace_world(ctx, world, camera, None);
            self.scene = Some((shot.scene, centre, detail));
            self.warmup = 10;
            return;
        }
        let (_, centre, detail) = self.scene.unwrap();
        let point = if shot.spot == Centre { centre } else { detail };
        self.editor.camera = camera(&self.editor, point, shot.scale, shot.voxel);
        self.editor.export_path = Some(self.dir.join(shot.file));
    }
}
impl App for Playground {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.next == self.shots.len() || self.started.elapsed().as_secs() > 180 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        // Låt fönstret och texturerna komma på plats innan exporten.
        if self.warmup > 0 {
            self.warmup -= 1;
            if self.warmup == 0 {
                self.aim(ctx);
            }
        } else if self.dir.join(self.shots[self.next].file).is_file() {
            self.next += 1;
            if self.next < self.shots.len() {
                self.aim(ctx);
            }
        }
        self.editor.update(ctx, frame);
        ctx.request_repaint();
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.editor.on_exit(gl);
    }
}

#[test]
#[ignore = "Fotograferar lekplatsen; kräver en (virtuell) X-skärm"]
fn lekplats() {
    let tag = std::env::var("VOXMAP_LEKPLATS").unwrap_or_else(|_| "senaste".into());
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/lekplats")
        .join(tag);
    std::fs::create_dir_all(&target).unwrap();
    let shots = wanted();
    for s in &shots {
        let _ = std::fs::remove_file(target.join(s.file));
    }
    let dir = target.clone();
    let list = shots.clone();
    let mut options = crate::options();
    options.persist_window = false;
    options.event_loop_builder = Some(Box::new(|b| {
        b.with_any_thread(true);
    }));
    eframe::run_native(
        "VoxMap lekplats",
        options,
        Box::new(move |cc| {
            let file = dir.join("Borgfors.voxmap");
            let (world, camera) = crate::example::Scene::Borgfors.build();
            crate::project::save(&file, &world, camera).unwrap();
            let editor = crate::create_editor(cc, Some(file));
            Ok(Box::new(Playground {
                editor,
                dir,
                shots: list,
                next: 0,
                warmup: 1,
                started: Instant::now(),
                scene: None,
            }))
        }),
    )
    .unwrap();
    for s in &shots {
        let rgb = image::open(target.join(s.file))
            .unwrap_or_else(|e| panic!("{} exporterades inte: {e}", s.file))
            .into_rgb8();
        assert!(
            rgb.width() > 300 && rgb.height() > 200,
            "{} är för liten",
            s.file
        );
        assert!(
            rgb.pixels().step_by(97).any(|px| px != rgb.get_pixel(0, 0)),
            "{} är enfärgad",
            s.file
        );
    }
    println!("Lekplatsen sparad i {}", target.display());
}
