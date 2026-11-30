//! Berg, grottöppningar, gruvor med vagnar och bergsslott för testkartan.
//!
//! Skulpterar riktiga bergsryggar i terrängen och bygger slott, grottor och
//! gruvor direkt in i bergssidorna, med naturliga eldar (låg glödbädd +
//! flammande ljus/värme-effekt) i både den ljusa och den mörka delen av kartan.

use crate::{
    building::{Column, Material, Plan, Spot, SUB},
    import::Terrain,
    reference_assets::{pad, put},
    sculpt::{Brush as LandBrush, Operation},
    view::{Bookmark, Camera},
    world::{Stroke, World},
};
use eframe::egui::{pos2, vec2, Pos2, Rect};

#[inline]
fn at_cell(cx: f32, cy: f32) -> Spot {
    ((cx * SUB as f32).round() as i32, (cy * SUB as f32).round() as i32)
}

/// Skulpterar bergsryggar och placerar grottor, gruvor, bergsslott och lägereldar.
pub fn build_mountains_and_caves(world: &mut World, plan: &mut Plan) {
    let base_h = world.cell(24, 16).height;

    let mut raise_ridge = |pts: &[(f32, f32)], radius: f32, strength: u8, hardness: f32| {
        let brush = LandBrush {
            radius,
            hardness,
            target: base_h,
            strength,
            ..Default::default()
        };
        let mut stroke = Stroke::default();
        for pair in pts.windows(2) {
            world.ridge_segment(
                &mut stroke,
                pos2(pair[0].0, pair[0].1),
                pos2(pair[1].0, pair[1].1),
                brush,
            );
        }
    };

    // 1. Liten solig bergskulle uppe till vänster (ljusa zonen) för kontrast
    raise_ridge(&[(7.5, 5.5), (11.5, 5.0), (15.0, 6.0)], 3.2, 20, 0.42);
    // 2. Tre terrasserade bergsryggar på mörka halvan (högst längst bak så inget skymmer!)
    raise_ridge(&[(28.5, 5.5), (34.0, 5.0), (40.5, 6.0)], 3.6, 24, 0.40);
    raise_ridge(&[(29.0, 13.0), (35.0, 12.5), (41.0, 13.5)], 3.0, 15, 0.42);
    raise_ridge(&[(30.0, 21.5), (36.0, 21.0), (41.5, 22.0)], 2.8, 12, 0.42);

    // Måla berg- och granit/basalt-biom på höjderna (inga skymda granskogar över gruvorna)
    for (cx, cy, r, kind) in [
        (11.5, 5.5, 4.5, Terrain::Mountain),
        (34.0, 5.5, 6.5, Terrain::Mountain),
        (40.5, 6.2, 4.8, Terrain::Granite),
        (35.0, 12.0, 6.0, Terrain::Granite),
        (36.0, 21.0, 6.0, Terrain::Basalt),
    ] {
        let brush = LandBrush {
            radius: r,
            hardness: 0.65,
            target: base_h,
            strength: 12,
            ..Default::default()
        };
        world.dab(&mut Stroke::default(), [cx, cy], brush, Operation::Biome(Some(kind)));
    }
    world.flush();

    // --- LJUSA ZONEN (x < 24.5): Soligt bergsslott & grotta ---
    stamp_mountain_castle(world, plan, at_cell(11.5, 6.8), false);
    stamp_moss_cave(plan, at_cell(15.2, 7.6));

    // --- MÖRKA ZONEN (x > 24.5): Bergsslott, grottor, gruvor med vagnar & eldar ---
    // Norra bergsryggen: Stort bergsslott byggt in i klippan + vårdkase på toppen
    stamp_mountain_castle(world, plan, at_cell(34.0, 7.2), true);
    stamp_signal_beacon(plan, at_cell(40.5, 6.4));

    // Mellersta bergsryggen: Gruva med vagnar, gruvgård & kristall-/malmgrotta
    stamp_mine_shaft(plan, at_cell(29.8, 13.8));
    stamp_mine_yard(plan, at_cell(35.2, 15.6));
    stamp_crystal_cave(plan, at_cell(40.5, 14.0));

    // Södra bergsryggen: Passfästning, bäckgrotta, skogsgrotta, lägerplats & bergsstuga
    stamp_pass_bastion(plan, at_cell(30.5, 22.8));
    stamp_stream_cave(plan, at_cell(36.0, 23.0));
    stamp_moss_cave(plan, at_cell(41.0, 23.2));
    stamp_campfire_site(plan, at_cell(27.8, 17.5));
    stamp_mountain_cabin(plan, at_cell(27.5, 10.2));

    // Extra flyttbara facklor längs övergången mellan ljust och mörkt
    let torch_settings = crate::building::Settings {
        brush: crate::building::Brush::Library,
        preset: crate::presets::Preset::Torch,
        ..Default::default()
    };
    for ty in [9.5_f32, 13.5, 17.5, 21.5] {
        let spot = at_cell(26.0, ty);
        if let Ok(tplan) = crate::building::design(world, &torch_settings, spot, None) {
            world.place_stamp(&torch_settings, spot, tplan, None);
        }
    }

    // Lägg till bokmärken för de nya vyerna (ljus vs mörk, gruvor, grottor, bergsslott)
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.));
    for (name, cx, cy, scale) in [
        ("Ljus & mörker (översikt)", 24.5, 16.0, 24.0),
        ("Bergsslott i mörkret", 34.0, 7.2, 85.0),
        ("Gruvor & vagnar (mörker)", 33.5, 15.2, 88.0),
        ("Grottor & lägereldar", 36.0, 22.8, 88.0),
    ] {
        let focus = pos2(cx, cy);
        let mut cam = Camera {
            center: [focus.x, focus.y],
            scale,
            voxel: true,
            ..Camera::default()
        };
        cam.pin(
            rect,
            pos2(rect.center().x, rect.top() + 0.55 * rect.height()),
            focus,
            world.surface(focus.x, focus.y).0 + 1.5,
        );
        world.bookmarks.push(Bookmark {
            name: name.into(),
            camera: cam,
        });
    }
}

/// Låg glödbädd med `Material::Flame` (1–2 enheter hög) så den naturliga elden
/// och ljuseffekten från `ambient.rs` syns utan att se ut som en stor orange kloss.
#[inline]
fn fire_bed(plan: &mut Plan, at: Spot, dx: i32, dy: i32, base: u8) {
    use Material::*;
    put(
        plan,
        at,
        dx,
        dy,
        0,
        base.max(1),
        base + 2,
        Coal,
        Flame,
    );
}

/// Slott byggt direkt in i berget: nedre portmur vid klippfoten, trappor uppför
/// sluttningen samt övre kärntorn och vakttorn uppe på bergstoppen.
fn stamp_mountain_castle(world: &World, plan: &mut Plan, at: Spot, dark_side: bool) {
    use Material::*;
    let stone = if dark_side { Basalt } else { Stone };
    let trim = if dark_side { Stone } else { Limestone };
    let roof = if dark_side { Slate } else { Tile };

    // Förankra övre kärntornets golv till bergskammen strax bakom
    let peak_h = world.surface(at.0 as f32 / SUB as f32, (at.1 - 24) as f32 / SUB as f32).0;
    let peak_floor = (peak_h * 16.).round().clamp(16., 96. * 16.) as u16;

    // Nedre portmur & borggård vid klippfoten (FOLLOW följer bergssluttningen)
    for y in 2i32..=10 {
        for x in -14i32..=14 {
            let wall = y >= 8 || x.abs() >= 12;
            if !wall {
                pad(plan, at, x, y, 2, stone, Gravel);
                continue;
            }
            if y >= 8 && (-2..=2).contains(&x) {
                if y == 8 {
                    put(plan, at, x, y, 0, 24, 28, Door, trim);
                }
                continue;
            }
            let merlon = (x + y).rem_euclid(3) != 0;
            put(plan, at, x, y, 0, 32, if merlon { 40 } else { 35 }, stone, trim);
        }
    }
    // Två nedre hörntorn med fyrfat (naturlig eld)
    for &(tx, ty) in &[(-13, 9), (13, 9)] {
        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                if dx * dx + dy * dy <= 10 {
                    let edge = dx * dx + dy * dy >= 6;
                    put(plan, at, tx + dx, ty + dy, 0, 50, if edge { 56 } else { 52 }, stone, trim);
                }
            }
        }
        fire_bed(plan, at, tx, ty, 54);
    }

    // Stentrappa som klättrar uppför bergssidan till övre borgen
    for y in -10i32..=1 {
        for x in -3i32..=3 {
            let rail = x.abs() == 3;
            pad(plan, at, x, y, if rail { 16 } else { 8 }, stone, trim);
        }
    }

    // Övre kärntorn och sidomurar uppe på bergstoppen (ankrade mot bergets höjd)
    for y in -24i32..=-11 {
        for x in -11i32..=11 {
            let in_keep = x.abs() <= 6 && (-22..=-13).contains(&y);
            let in_wing = y >= -15 && x.abs() >= 7;
            if !in_keep && !in_wing {
                continue;
            }
            let win = (y == -13 && matches!(x, -3 | 0 | 3)) || (x.abs() == 6 && y == -18);
            let h = if in_keep { 58 } else { 38 };
            let col = Column {
                owner: 0,
                floor: peak_floor,
                bottom: 0,
                eave: h - 4,
                top: if in_keep { h + (6 - x.abs().min(6)) as u8 * 3 } else { h },
                side: if win { AmberGlass } else { stone },
                cap: if in_keep { roof } else { trim },
            };
            plan.insert((at.0 + x, at.1 + y), Some(col));
        }
    }
    // Fyrfat framför övre porten
    fire_bed(plan, at, -5, -11, 22);
    fire_bed(plan, at, 5, -11, 22);
}

/// Passfästning insprängd i bergssidan i mörka zonen med portvalv & facklor.
pub(crate) fn stamp_pass_bastion(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -11i32..=11 {
            let tower = x.abs() >= 6 && y.abs() <= 4;
            let wall = y.abs() <= 2;
            if !tower && !wall {
                continue;
            }
            if wall && x.abs() <= 2 {
                if y == 0 {
                    put(plan, at, x, y, 0, 26, 32, Door, Stone);
                }
                continue;
            }
            let h = if tower { 54 } else { 36 };
            let merlon = (x + y).rem_euclid(2) == 0;
            let win = tower && y == 4 && x.abs() == 8;
            put(plan, at, x, y, 0, h - 4, if merlon { h + 5 } else { h }, if win { AmberGlass } else { Basalt }, Stone);
        }
    }
    fire_bed(plan, at, -4, 3, 18);
    fire_bed(plan, at, 4, 3, 18);
}

/// Gruva i bergssidan med timmerstöttor, räls och två lastade gruvvagnar.
pub(crate) fn stamp_mine_shaft(plan: &mut Plan, at: Spot) {
    use Material::*;
    // Stentröskel & gruvgång in i berget
    for y in -8i32..=10 {
        for x in -6i32..=6 {
            let in_cliff = y <= 0;
            if in_cliff && x.abs() <= 3 && y >= -5 {
                // Mörkt gruvvalv med timmerbågar
                let beam = x.abs() == 3 || y == -5;
                if beam {
                    put(plan, at, x, y, 0, 28, 34, Timber, Stone);
                } else {
                    pad(plan, at, x, y, 3, Coal, Coal);
                }
            } else if in_cliff {
                put(plan, at, x, y, 0, 32, 38, Basalt, Stone);
            } else {
                pad(plan, at, x, y, 2, Stone, Gravel);
            }
        }
    }
    // Överliggande bergsklippa ovanför gruvöppningen
    for y in -6i32..=-1 {
        for x in -5i32..=5 {
            if x.abs() >= 3 || y <= -4 {
                put(plan, at, x, y, 28, 42, 48, Basalt, MossRock);
            }
        }
    }
    // Järnvägsräls som löper ut ur gruvan
    for y in -3i32..=12 {
        pad(plan, at, -1, y, 4, Basalt, IronOre);
        pad(plan, at, 1, y, 4, Basalt, IronOre);
        if y.rem_euclid(2) == 0 {
            pad(plan, at, 0, y, 3, Timber, Timber);
        }
    }
    // Gruvvagn 1 (kol) och Gruvvagn 2 (järnmalm) på rälsen
    for &(wy, ore) in &[(4, Coal), (9, IronOre)] {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                put(plan, at, dx, wy + dy, 4, 11, 14, Basalt, ore);
            }
        }
    }
    // Värmande fyrfat & fackla vid gruventrén
    fire_bed(plan, at, -5, 2, 10);
    fire_bed(plan, at, 5, 2, 10);
}

/// Gruvgård med tre parallella spår, malmvagnar och en glödande smältässja.
pub(crate) fn stamp_mine_yard(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=8 {
        for x in -10i32..=10 {
            pad(plan, at, x, y, 2, Stone, Gravel);
        }
    }
    // Tre parallella spår med olika malmvagnar (kol, järnmalm, kopparmalm)
    for &(tx, wy, ore) in &[(-6, 2, Coal), (0, -1, IronOre), (6, 4, CopperOre)] {
        for y in -5i32..=7 {
            pad(plan, at, tx - 1, y, 4, Basalt, IronOre);
            pad(plan, at, tx + 1, y, 4, Basalt, IronOre);
        }
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                put(plan, at, tx + dx, wy + dy, 4, 11, 14, Timber, ore);
            }
        }
    }
    // Liten smältugn / värmeeld vid gruvgården
    for y in -5i32..=-3 {
        for x in -9i32..=-7 {
            put(plan, at, x, y, 0, 14, 18, Stone, Mortar);
        }
    }
    fire_bed(plan, at, -8, -3, 14);
}

/// Grottöppning 1: Naturlig mossig klipp- och skogsgrotta med lägereld.
pub(crate) fn stamp_moss_cave(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=5 {
        for x in -7i32..=7 {
            let d2 = x * x + y * y;
            if y >= 0 && x.abs() <= 2 {
                // Mörk grottöppning
                pad(plan, at, x, y, 2, Coal, Coal);
            } else if d2 <= 42 {
                let h = (42 - d2 / 2).max(12) as u8;
                put(plan, at, x, y, 0, h - 5, h, Stone, if (x + y).rem_euclid(2) == 0 { MossRock } else { Stone });
            }
        }
    }
    // Lägereld framför grottöppningen
    fire_bed(plan, at, 0, 4, 4);
    pad(plan, at, -2, 4, 5, Timber, Timber);
    pad(plan, at, 2, 4, 5, Timber, Timber);
}

/// Grottöppning 2: Fackelbelyst kristall-/malmgrotta i mörka berget.
pub(crate) fn stamp_crystal_cave(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=4 {
        for x in -6i32..=6 {
            let mouth = y >= -1 && x.abs() <= 2;
            if mouth {
                pad(plan, at, x, y, 2, Coal, Coal);
                continue;
            }
            let vein = (x + y).rem_euclid(4) == 0;
            let h = (38 - (x.abs() + y.abs()) * 2).max(14) as u8;
            let cap = if vein { CopperOre } else { Basalt };
            put(plan, at, x, y, 0, h - 4, h, Basalt, cap);
        }
    }
    // Två facklor + glimmande malm i grottmynningen
    fire_bed(plan, at, -4, 3, 14);
    fire_bed(plan, at, 4, 3, 14);
    pad(plan, at, -1, 1, 7, AmberGlass, AmberGlass);
    pad(plan, at, 1, 0, 8, CopperOre, CopperOre);
}

/// Grottöppning 3: Vattenfalls-/bäckgrotta med strömmande vatten och mossa.
pub(crate) fn stamp_stream_cave(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=7 {
        for x in -6i32..=6 {
            if x.abs() <= 2 && y >= -2 {
                pad(plan, at, x, y, 2, SeaIce, SeaIce);
            } else if y <= 2 {
                let h = (36 - (x.abs() + y.abs()) * 2).max(10) as u8;
                put(plan, at, x, y, 0, h - 4, h, Stone, MossRock);
            } else if x.abs() == 3 {
                pad(plan, at, x, y, 6, MossRock, Juniper);
            }
        }
    }
}

/// Lägerplats med stor naturlig lägereld, stockar och kokkärl.
pub(crate) fn stamp_campfire_site(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            if x * x + y * y <= 16 {
                pad(plan, at, x, y, 2, Earth, Gravel);
            }
        }
    }
    for &(dx, dy) in &[(-1, 0), (1, 0), (0, -1), (0, 1)] {
        pad(plan, at, dx, dy, 4, Stone, Mortar);
    }
    fire_bed(plan, at, 0, 0, 5);
    // Sittstockar runt elden
    for x in -2i32..=2 {
        pad(plan, at, x, 3, 6, Timber, DockPlank);
        pad(plan, at, x, -3, 6, Timber, DockPlank);
    }
}

/// Vårdkase / Signaleld uppe på bergstoppen.
pub(crate) fn stamp_signal_beacon(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            if x.abs() + y.abs() <= 4 {
                pad(plan, at, x, y, 10, Stone, Timber);
            }
        }
    }
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            fire_bed(plan, at, dx, dy, 12);
        }
    }
}

/// Mysig bergsstuga vid klippkanten med varmt fönster och eldstad.
fn stamp_mountain_cabin(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -7i32..=7 {
            let ridge = y.abs();
            let top = (32 + (5 - ridge) * 4) as u8;
            let wall = x.abs() <= 6 && y.abs() <= 4;
            if !wall {
                put(plan, at, x, y, top - 4, top - 2, top, Timber, Slate);
                continue;
            }
            let side = if y == 4 && (-1..=1).contains(&x) {
                Door
            } else if y == 4 && (matches!(x, -4 | -3 | 3 | 4)) {
                AmberGlass
            } else if x.abs() == 6 {
                Timber
            } else {
                Stone
            };
            put(plan, at, x, y, 0, 30, top, side, Slate);
        }
    }
    fire_bed(plan, at, -5, 6, 4);
}
