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
    Villages,
    Catalog,
    Reference,
}
impl Scene {
    fn name(self) -> &'static str {
        match self {
            Self::Borgfors => "borgfors",
            Self::Network => "vagnat",
            Self::Kingdom => "kungarike",
            Self::Villages => "byar",
            Self::Catalog => "forlagor",
            Self::Reference => "referens",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Borgfors-tomten, mitten av vägnätet eller kartans centrum.
    Centre,
    /// En bit ut längs den första vägen, eller ett skogsbryn på kartan.
    Detail,
    /// En av byarna i byscenen.
    Town(usize),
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
    shot("4b-gata-max.png", Borgfors, Centre, 320., true),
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
    shot("16-byar-karta.png", Villages, Centre, 3.2, false),
    shot("17-byar-region.png", Villages, Centre, 7., false),
    shot("18-by-1.png", Villages, Town(0), 30., true),
    shot("19-by-2.png", Villages, Town(1), 30., true),
    shot("20-by-3.png", Villages, Town(2), 30., true),
    shot("21-by-4.png", Villages, Town(3), 30., true),
    shot("22-by-gata.png", Villages, Town(4), 90., true),
    shot("23-forlagor-1.png", Catalog, Town(0), 75., true),
    shot("24-forlagor-2.png", Catalog, Town(1), 75., true),
    shot("25-forlagor-3.png", Catalog, Town(2), 75., true),
    shot("26-forlagor-4.png", Catalog, Town(3), 75., true),
    shot("27-gardar.png", Catalog, Town(4), 110., true),
    shot("28-referens-oversikt.png", Reference, Centre, 13., true),
    shot("29-referens-ovre.png", Reference, Town(0), 110., true),
    shot("30-referens-nedre.png", Reference, Town(1), 55., true),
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
            let d = |v: &crate::world::Village| (v.x as f32 - mx).hypot(v.y as f32 - my);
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

/// Sex byar av olika storlek på torr mark i ett genererat landskap, byggda
/// som verktyget bygger dem. Ger världen, mitten och byarnas lägen.
fn villages() -> (World, Pos2, Vec<Pos2>) {
    use crate::building::{Brush, Settings, VillageSize, SUB};
    let mut world = World::new(Base::generated(84219));
    let (w, h) = (world.base.level.w as i32, world.base.level.h as i32);
    let dry = |world: &World, x: i32, y: i32| {
        (-7..=7).all(|d: i32| {
            let (a, b) = (world.cell(x + d, y), world.cell(x, y + d));
            a.land() && !a.lake && b.land() && !b.lake
        })
    };
    let sizes = [VillageSize::Medium, VillageSize::Small, VillageSize::Large];
    let mut at = Vec::new();
    for y in (h / 3..h * 2 / 3).step_by(19) {
        for x in (40..w - 40).step_by(17) {
            if at.len() >= 6 || !dry(&world, x, y) {
                continue;
            }
            if at
                .iter()
                .any(|p: &Pos2| p.distance(pos2(x as f32, y as f32)) < 16.)
            {
                continue;
            }
            let near = at
                .first()
                .is_none_or(|p: &Pos2| p.distance(pos2(x as f32, y as f32)) < 60.);
            if !near {
                continue;
            }
            let s = Settings {
                brush: Brush::Village,
                village_size: sizes[at.len() % 3],
                turn: at.len() as i32,
                ..Settings::default()
            };
            let spot = (x * SUB + 8, y * SUB + 8);
            if let Ok(plan) = crate::building::design(&world, &s, spot, None) {
                let v = crate::building::village_name(&world, spot, "");
                if world.add_village(v.clone()).is_ok() {
                    world.place_stamp(&s, spot, plan, Some(v));
                    at.push(pos2(x as f32 + 0.5, y as f32 + 0.5));
                }
            }
        }
    }
    world.flush();
    let n = at.len().max(1) as f32;
    let centre = at.iter().fold(Pos2::ZERO, |c, p| c + p.to_vec2() / n);
    (world, centre, at)
}

/// Alla landmärken och all gårdsrekvisita i rader på slät mark, för att
/// granska förlagorna en och en. Ger världen och en punkt per bild.
fn catalog() -> (World, Pos2, Vec<Pos2>) {
    use crate::building::{Plan, VillageStyle, SUB};
    use crate::village::assets::{self, Landmark, Site, Yard};
    let mut world = World::new(Base::generated(84219));
    let (w, h) = (world.base.level.w as i32, world.base.level.h as i32);
    // A flat dry stretch near the middle.
    let origin = (h / 3..h * 2 / 3)
        .flat_map(|y| (w / 4..w * 3 / 4).map(move |x| (x, y)))
        .find(|&(x, y)| {
            (0..14).all(|dx| {
                (0..6).all(|dy| {
                    let c = world.cell(x + dx, y + dy);
                    c.land() && !c.lake && c.height == world.cell(x, y).height
                })
            })
        })
        .unwrap_or((w / 2, h / 2));
    use Landmark::*;
    let all = [
        Church, Chapel, Well, Fountain, Market, Maypole, Statue, Pond, Oak, Hearth, Runestone,
        Beacon, Shrine,
    ];
    let mut rng = crate::village::Rng::new(7);
    let mut plan = Plan::new();
    let at = |i: i32, row: i32| (origin.0 * SUB + 24 + i * 40, origin.1 * SUB + 24 + row * 44);
    for (i, &kind) in all.iter().enumerate() {
        let (i, row) = (i as i32 % 4, i as i32 / 4);
        assets::landmark(
            &mut Site {
                plan: &mut plan,
                at: at(i, row),
                turn: 0,
                style: VillageStyle::Medieval,
            },
            kind,
            &mut rng,
        );
    }
    for (i, &kind) in Yard::ALL.iter().enumerate() {
        let spot = (
            origin.0 * SUB + 24 + i as i32 * 16,
            origin.1 * SUB + 24 + 4 * 44,
        );
        assets::yard(
            &mut Site {
                plan: &mut plan,
                at: spot,
                turn: 0,
                style: VillageStyle::Medieval,
            },
            kind,
            &mut rng,
        );
    }
    world.build.apply(plan);
    let tile = |q: (i32, i32)| {
        pos2(
            (q.0 as f32 + 0.5) / SUB as f32,
            (q.1 as f32 + 0.5) / SUB as f32,
        )
    };
    let rows: Vec<Pos2> = (0..4)
        .map(|row| tile((at(1, row).0 + 20, at(1, row).1)))
        .chain([tile((
            origin.0 * SUB + 24 + 56,
            origin.1 * SUB + 24 + 4 * 44,
        ))])
        .collect();
    (world, rows[0], rows)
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
    scene: Option<(Scene, Pos2, Pos2, Vec<Pos2>)>,
}
impl Playground {
    /// Siktar på nästa bild. Byter värld först om bilden hör till en annan
    /// scen; då får den nya världen landa några bildrutor innan exporten.
    fn aim(&mut self, ctx: &egui::Context) {
        let shot = self.shots[self.next];
        if self.scene.as_ref().is_none_or(|s| s.0 != shot.scene) {
            let (world, centre, detail, spots) = match shot.scene {
                Borgfors => (
                    crate::example::Scene::Borgfors.build().0,
                    BORGFORS,
                    BORGFORS,
                    vec![],
                ),
                Network => {
                    let (w, c, d) = network();
                    (w, c, d, vec![])
                }
                Kingdom => {
                    let (w, c, d) = kingdom();
                    (w, c, d, vec![])
                }
                Villages => {
                    let (w, c, v) = villages();
                    (w, c, c, v)
                }
                Catalog => {
                    let (w, c, v) = catalog();
                    (w, c, c, v)
                }
                Reference => {
                    let (w, _) = crate::example::Scene::ReferenceMap.build();
                    let centre = pos2(24.5, 16.0);
                    let dark_mines = pos2(34.0, 15.2);
                    let dark_caves = pos2(35.5, 22.8);
                    (w, centre, centre, vec![dark_mines, dark_caves])
                }
            };
            let camera = camera(&self.editor, centre, shot.scale, shot.voxel);
            self.editor.replace_world(ctx, world, camera, None);
            self.scene = Some((shot.scene, centre, detail, spots));
            self.warmup = 10;
            return;
        }
        let (_, centre, detail, spots) = self.scene.as_ref().unwrap();
        let point = match shot.spot {
            Centre => *centre,
            Detail => *detail,
            Town(i) => spots.get(i).copied().unwrap_or(*centre),
        };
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
