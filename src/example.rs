use crate::{
    building::{self, Brush, Dye, Settings},
    view::Camera,
    world::{Base, World},
};
use eframe::egui::{pos2, vec2, Pos2, Rect};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Village,
    Harbor,
    Borgfors,
    ReferenceMap,
}
impl Scene {
    pub fn build(self) -> (World, Camera) {
        match self {
            Self::Village => village(),
            Self::Harbor => harbor(),
            Self::Borgfors => borgfors(),
            Self::ReferenceMap => crate::reference_map::build(),
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Village => "Lindeby · byggexempel",
            Self::Harbor => "Kusthamn",
            Self::Borgfors => "Borgfors",
            Self::ReferenceMap => "Referensby · 7 byggnader",
        }
    }
}

// A regional composition authored entirely through public terrain, stamp and camera operations.
fn borgfors() -> (World, Camera) {
    use crate::{
        import::{Terrain, WoodlandMix, WoodlandProfile},
        presets::Preset,
        sculpt::{Brush as LandBrush, Mode, Operation},
        view::Bookmark,
        world::Stroke,
    };
    let mut world = World::new(Base::generated(84219));
    let (x, y) = (512., 384.);
    let floor = world.cell(x as i32, y as i32).height;
    let mut dab = |dx, dy, radius, hardness, op| {
        let brush = LandBrush {
            radius,
            hardness,
            target: floor,
            strength: 13,
            ..Default::default()
        };
        world.dab(&mut Stroke::default(), [x + dx, y + dy], brush, op);
    };
    dab(0., 0., 18., 0.78, Operation::Shape(Mode::Flatten));
    for (dx, dy, r, edge, kind) in [
        (0., 0., 21., 0.9, Terrain::Forest),
        (-8., -7., 7., 0.48, Terrain::Taiga),
        (8., -5., 5., 0.45, Terrain::Taiga),
        (-3.2, -3.8, 3.2, 0.75, Terrain::Plain),
        (1., 5.3, 6.1, 0.78, Terrain::Plain),
        (4.7, 6.5, 2.6, 0.8, Terrain::Crops),
    ] {
        dab(dx, dy, r, edge, Operation::Biome(Some(kind)));
    }
    // The Skogsbrynet view looks across the water. The fringe of birches
    // gives way to spruce and oak on either side of the opening upslope.
    for (dx, dy, radius, density, mix) in [
        (8.5, -2.7, 4.0, 88, WoodlandMix::Mixed),
        (4.5, -2.4, 2.4, 84, WoodlandMix::Spruce),
        (10.5, -2.8, 2.2, 81, WoodlandMix::Oak),
        (7.5, -0.5, 2.8, 58, WoodlandMix::Birch),
        (8.6, -1.3, 1.1, 0, WoodlandMix::Mixed),
    ] {
        dab(
            dx,
            dy,
            radius,
            0.72,
            Operation::Woodland(Terrain::Forest, WoodlandProfile { density, mix }),
        );
    }
    // Three brush strokes leave a pass behind the keep. The wider, higher
    // range behind it and the nearer buttresses remain independently editable.
    for (radius, strength, hardness, route) in [
        (
            5.9,
            44,
            0.37,
            &[
                (-8., -14.),
                (-5.5, -16.),
                (-2.5, -15.),
                (0., -14.),
                (3., -16.),
                (7., -17.),
                (12.5, -15.),
            ][..],
        ),
        (
            5.9,
            35,
            0.36,
            &[(-16., -5.5), (-11.5, -8.), (-9., -6.5), (-6.5, -9.)][..],
        ),
        (4.8, 25, 0.31, &[(12., -4.5), (14., -7.), (17., -10.)][..]),
    ] {
        let brush = LandBrush {
            radius,
            strength,
            hardness,
            ..Default::default()
        };
        let mut ridge = Stroke::default();
        for pair in route.windows(2) {
            world.ridge_segment(
                &mut ridge,
                pos2(x + pair[0].0, y + pair[0].1),
                pos2(x + pair[1].0, y + pair[1].1),
                brush,
            );
        }
    }
    let mut river = Stroke::default();
    let water = LandBrush {
        radius: 1.28,
        ..Default::default()
    };
    world.dab(&mut river, [x, y + 1.5], water, Operation::Lake);
    for n in -72..=72 {
        let dx = n as f32 * 0.3;
        world.dab(
            &mut river,
            [x + dx, y + 1.5 + (dx / 5.8).sin() * 1.3],
            water,
            Operation::Lake,
        );
    }
    world.flush();
    let origin = (x as i32 * building::SUB, y as i32 * building::SUB);
    let at = |a: i32, b: i32| (origin.0 + a, origin.1 + b);
    let road = Settings {
        brush: Brush::Road,
        width: 5,
        ..Default::default()
    };
    for line in [
        &[(0, -10), (-5, -30), (-32, -40), (-49, -42)][..],
        &[(0, 54), (2, 75), (21, 91), (50, 91), (88, 102)][..],
        &[(2, 75), (-22, 82), (-58, 93), (-91, 89)][..],
        &[(-46, 77), (-46, 89)][..],
        &[(-17, 73), (-17, 81)][..],
    ] {
        for pair in line.windows(2) {
            let (ax, ay) = pair[0];
            let (bx, by) = pair[1];
            let p = at(bx, by);
            let plan =
                building::design(&world, &road, p, Some(at(ax, ay))).expect("Borgfors bygata");
            world.place_road(road.width, at(ax, ay), p, plan);
        }
    }
    let mut place = |settings: Settings, dx, dy| {
        let p = at(dx, dy);
        let plan = building::design(&world, &settings, p, None)
            .unwrap_or_else(|e| panic!("Borgfors ({dx}, {dy}): {e}"));
        world.place_stamp(&settings, p, plan, None);
    };
    for (preset, dx, dy, turn) in [
        (Preset::Keep, -49, -62, 0),
        (Preset::ArchBridge, 0, -10, 0),
        (Preset::Boathouse, 48, 76, 0),
        (Preset::Cairn, -14, -33, 1),
        (Preset::Barrels, 29, 77, 0),
        (Preset::Crates, 15, 74, 1),
        (Preset::TimberHall, -46, 66, 0),
        (Preset::Smithy, -17, 66, 0),
        (Preset::WattleFence, 46, 123, 0),
        (Preset::WattleFence, 66, 123, 0),
        (Preset::ReedBed, 145, 76, 0),
        (Preset::ReedBed, 105, 9, 1),
    ] {
        place(
            Settings {
                brush: Brush::Library,
                preset,
                turn,
                ..Default::default()
            },
            dx,
            dy,
        );
    }
    for (dx, dy, turn, slate) in [
        (-80, 75, 0, true),
        (-30, 100, 2, false),
        (22, 108, 2, true),
        (65, 108, 2, false),
    ] {
        place(
            Settings {
                brush: Brush::House,
                turn,
                slate,
                plain_village: true,
                ..Default::default()
            },
            dx,
            dy,
        );
    }
    place(
        Settings {
            brush: Brush::MarketStall,
            ..Default::default()
        },
        -7,
        92,
    );
    world
        .add_village(building::village_name(&world, at(14, 87), "Borgfors"))
        .expect("Byn vid bron");
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
    for (name, dx, dy, scale, frame_y) in [
        ("Floddalen", -2.6, -10.7, 22.5, 0.435),
        ("Bron och byn", 0.5, 4.2, 86., 0.5),
        ("Skogsbrynet", 7.5, 0.7, 100., 0.5),
        ("Gårdsgatan", -2.3, 4.35, 165., 0.5),
    ] {
        let focus = pos2(x + dx, y + dy);
        let mut camera = Camera {
            center: [focus.x, focus.y],
            scale,
            voxel: true,
            ..Camera::default()
        };
        camera.pin(
            rect,
            pos2(rect.center().x, rect.top() + frame_y * rect.height()),
            focus,
            world.surface(focus.x, focus.y).0 + 0.6,
        );
        world.bookmarks.push(Bookmark {
            name: name.into(),
            camera,
        });
    }
    let camera = world.bookmarks[0].camera;
    (world, camera)
}

fn harbor() -> (World, Camera) {
    use crate::presets::Preset::*;
    let mut world = World::new(Base::generated(84219));
    let origin = (563 * building::SUB, 660 * building::SUB);
    let at = |x, y| (origin.0 + x, origin.1 + y);
    let road = Settings {
        brush: Brush::Road,
        width: 7,
        ..Default::default()
    };
    for (a, b) in [
        ((-57, -24), (-20, -5)),
        ((-20, -5), (13, 6)),
        ((13, 6), (40, 11)),
    ] {
        let plan =
            building::design(&world, &road, at(b.0, b.1), Some(at(a.0, a.1))).expect("Hamngata");
        world.place_road(road.width, at(a.0, a.1), at(b.0, b.1), plan);
    }
    for (preset, x, y, turn) in [
        (Beacon, 40, 16, 0),
        (Boathouse, -9, -17, 0),
        (Boathouse, -40, -12, 1),
        (Barrels, -19, 7, 0),
        (Crates, -6, 10, 3),
        (Barrels, 5, -5, 1),
        (SilverBirch, 14, -26, 1),
        (SilverBirch, -60, 2, 2),
        (WindJuniper, 54, -12, 0),
        (Boulder, 18, 22, 0),
        (Cairn, 3, 28, 1),
        (Pier, -9, 42, 0),
        (WindJuniper, -42, 12, 2),
    ] {
        let settings = Settings {
            brush: Brush::Library,
            preset,
            turn,
            ..Default::default()
        };
        let p = at(x, y);
        let plan = building::design(&world, &settings, p, None).expect("Kusthamnens tomt");
        world.place_stamp(&settings, p, plan, None);
    }
    world
        .add_village(building::village_name(&world, origin, "Kusthamn"))
        .expect("Kusthamn");
    let mut cam = Camera {
        center: [563., 660.],
        scale: 113.,
        voxel: true,
        ..Camera::default()
    };
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
    let focus = pos2(563., 660.85);
    cam.pin(
        r,
        r.center(),
        focus,
        world.surface(focus.x, focus.y).0 + 1.8,
    );
    (world, cam)
}

// A small, fully editable village assembled with the same tools as the editor.
pub fn village() -> (World, Camera) {
    let mut w = World::new(Base::generated(84219));
    let p = (512 * 16, 384 * 16);
    let at = |x, y| (p.0 + x, p.1 + y);
    let mut s = Settings {
        brush: Brush::Village,
        plain_village: true,
        ..Settings::default()
    };
    let apply = |w: &mut World, s: &Settings, x, y, a: Option<(i32, i32)>| {
        let plan = building::design(w, s, at(x, y), a.map(|(xx, yy)| at(xx, yy)))
            .expect("Byggexemplets mark");
        match a {
            Some((ax, ay)) if s.brush == Brush::Road => {
                w.place_road(s.width, at(ax, ay), at(x, y), plan);
            }
            _ => {
                w.place_stamp(s, at(x, y), plan, None);
            }
        }
    };
    apply(&mut w, &s, 0, 0, None);
    let marker = building::village_name(&w, p, "Lindeby");
    w.add_village(marker).expect("Byns centrum");
    s.brush = Brush::Road;
    s.width = 6;
    for (a, b) in [
        ((-34, 0), (-54, 9)),
        ((-54, 9), (-77, 28)),
        ((34, 0), (58, -4)),
        ((58, -4), (78, -20)),
        ((7, 0), (8, 28)),
        ((8, 28), (30, 48)),
    ] {
        apply(&mut w, &s, b.0, b.1, Some(a));
    }
    // The market lane meets the south road. Moving a stall uncovers the gravel.
    s.width = 13;
    apply(&mut w, &s, -21, 35, Some((8, 28)));
    apply(&mut w, &s, -19, 48, Some((-21, 35)));
    s.brush = Brush::Wall;
    s.width = 3;
    s.height = 25;
    for (a, b) in [
        ((-42, -27), (40, -27)),
        ((40, -27), (44, -10)),
        ((-42, -27), (-42, -7)),
    ] {
        apply(&mut w, &s, b.0, b.1, Some(a));
    }
    s.brush = Brush::MarketStall;
    apply(&mut w, &s, -20, 28, None);
    s.turn = 1;
    s.dye = Dye::Indigo;
    apply(&mut w, &s, -12, 47, None);
    s.brush = Brush::House;
    s.turn = 0;
    s.slate = true;
    // Leave room for rotating the demonstration cottage around its front door.
    apply(&mut w, &s, 31, 41, None);
    s.brush = Brush::Forest;
    s.radius = 23;
    s.spacing = 15;
    for (x, y, pine) in [
        (-51, -39, true),
        (47, -39, true),
        (-45, 31, false),
        (70, 18, false),
    ] {
        s.pine = pine;
        apply(&mut w, &s, x, y, None);
    }
    s.brush = Brush::Tree;
    s.pine = false;
    for (x, y) in [(-37, 17), (-2, 29), (47, 6)] {
        apply(&mut w, &s, x, y, None);
    }
    let mut cam = Camera {
        center: [512., 384.],
        scale: 98.,
        voxel: true,
        ..Camera::default()
    };
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1000., 700.));
    let focus = pos2(512., 384.);
    cam.pin(r, r.center(), focus, w.surface(focus.x, focus.y).0 + 1.2);
    (w, cam)
}
