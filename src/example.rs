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
}
impl Scene {
    pub fn build(self) -> (World, Camera) {
        match self {
            Self::Village => village(),
            Self::Harbor => harbor(),
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Village => "Lindeby · byggexempel",
            Self::Harbor => "Kusthamn",
        }
    }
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
        world.place_stamp(&road, at(b.0, b.1), plan, None);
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
        ..Settings::default()
    };
    let apply = |w: &mut World, s: &Settings, x, y, a: Option<(i32, i32)>| {
        let plan = building::design(w, s, at(x, y), a.map(|(xx, yy)| at(xx, yy)))
            .expect("Byggexemplets mark");
        w.place_stamp(s, at(x, y), plan, None);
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
    };
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1000., 700.));
    let focus = pos2(512., 384.);
    cam.pin(r, r.center(), focus, w.surface(focus.x, focus.y).0 + 1.2);
    (w, cam)
}
