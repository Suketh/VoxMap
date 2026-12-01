//! Testkarta med 7 mysiga referensbyggnader (från `assets/pictures for AI/`)
//! samt 28 extra by- och gårdsassets samlade på samma lilla karta.

use crate::{
    building::{self, Brush, Material, Plan, Settings, Spot},
    import::{self, ImportRules, Source},
    presets::Preset,
    reference_assets::{self as extra, pad, put},
    view::{Bookmark, Camera},
    world::World,
};
use eframe::egui::{pos2, vec2, Pos2, Rect};
use std::sync::Arc;

/// Skapar en kompakt, platt testkarta med ljus/mörk-zon, berg, grottor, gruvor,
/// bergsslott samt alla 35 mysiga bybyggnader och assets.
pub fn build() -> (World, Camera) {
    // 48x32 terrängceller (= 768x512 delceller): vänstra halvan ljus, högra halvan mörk.
    let source = Source {
        name: "Referensby".into(),
        original_size: [48, 32],
        image: image::RgbaImage::from_pixel(48, 32, image::Rgba([148, 157, 94, 255])),
    };
    let mut world = World::new(import::interpret_with(
        Arc::new(source),
        vec![],
        ImportRules::CleanBiomes,
    ));
    world.night_after_x = Some(24.5);

    // Mysigt gatunät på den ljusa byhalvan samt väg österut in i bergen/gruvorna.
    let road = Settings {
        brush: Brush::Road,
        width: 5,
        ..Default::default()
    };
    let place_road = |w: &mut World, a: Spot, b: Spot| {
        if let Ok(plan) = building::design(w, &road, b, Some(a)) {
            w.place_road(road.width, a, b, plan);
        }
    };
    place_road(&mut world, (72, 226), (412, 226));
    place_road(&mut world, (88, 334), (412, 334));
    place_road(&mut world, (224, 178), (224, 334));
    for x in [104, 172, 240, 308] {
        place_road(&mut world, (x, 226), (x, 176));
    }

    let mut plan = Plan::new();

    // Skulptera berg och placera grottor, gruvor med vagnar, bergsslott & lägereldar
    crate::reference_caves::build_mountains_and_caves(&mut world, &mut plan);

    // Rad 2 (y = 204): Torg & byliv längs norra sidan av huvudgatan
    extra::stamp_signpost(&mut plan, (84, 204));
    extra::stamp_fruit_stall(&mut plan, (112, 204));
    extra::stamp_well(&mut plan, (148, 204));
    extra::stamp_noticeboard(&mut plan, (184, 204));
    extra::stamp_maypole(&mut plan, (216, 204));
    extra::stamp_fountain(&mut plan, (250, 204));
    extra::stamp_cloth_stall(&mut plan, (286, 204));
    extra::stamp_lantern_post(&mut plan, (320, 204));
    extra::stamp_picnic_table(&mut plan, (352, 204));

    // Rad 3 (y = 254): Småbyggnader, verkstäder & vagnar söder om huvudgatan
    extra::stamp_woodshed(&mut plan, (88, 254));
    extra::stamp_cart(&mut plan, (124, 254));
    extra::stamp_bakery(&mut plan, (160, 254));
    extra::stamp_tavern(&mut plan, (202, 254));
    extra::stamp_barrel_rack(&mut plan, (244, 254));
    extra::stamp_greenhouse(&mut plan, (276, 254));
    extra::stamp_chapel(&mut plan, (316, 254));
    extra::stamp_windmill(&mut plan, (356, 254));
    extra::stamp_haystacks(&mut plan, (388, 254));

    // Rad 4 höger (y = 308): Bystuga, köksträdgård & damm
    extra::stamp_thatch_cottage(&mut plan, (292, 308));
    extra::stamp_kitchen_garden(&mut plan, (340, 308));
    extra::stamp_pond(&mut plan, (380, 308));

    // Rad 5 (y = 358): Gård, natur & bro
    extra::stamp_coop(&mut plan, (104, 358));
    extra::stamp_beehives(&mut plan, (146, 358));
    extra::stamp_orchard_patch(&mut plan, (186, 358));
    extra::stamp_pergola(&mut plan, (228, 358));
    extra::stamp_oak_bench(&mut plan, (272, 358));
    extra::stamp_stone_gate(&mut plan, (318, 358));
    extra::stamp_footbridge(&mut plan, (366, 358));

    world.build.apply(plan);

    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.));
    let overview_focus = pos2(24.5, 16.0);
    let mut overview = Camera {
        center: [overview_focus.x, overview_focus.y],
        scale: 24.,
        voxel: true,
        ..Camera::default()
    };
    overview.pin(
        rect,
        pos2(rect.center().x, rect.top() + 0.54 * rect.height()),
        overview_focus,
        world.surface(overview_focus.x, overview_focus.y).0 + 1.6,
    );
    world.bookmarks.insert(
        0,
        Bookmark {
            name: "Hela kartan (ljus & mörker)".into(),
            camera: overview,
        },
    );

    for (name, at, preset) in [
        (
            "1. Korsvirkeshus (skorsten)",
            (104, 160),
            Preset::ChimneyTimber,
        ),
        (
            "2. Liten borg (tvillingtorn)",
            (172, 160),
            Preset::TwinTowerKeep,
        ),
        (
            "3. Rött gathus med sidobod",
            (240, 160),
            Preset::RedTownhouse,
        ),
        (
            "4. Stentorn med takterrass",
            (308, 160),
            Preset::StuccoTower,
        ),
        ("5. Blå smedja (L-form)", (104, 308), Preset::BlueForge),
        ("6. Blommig stuga", (166, 308), Preset::FlowerCottage),
        (
            "7. Skifferstuga med veranda",
            (232, 308),
            Preset::SlateDwelling,
        ),
    ] {
        let settings = Settings {
            brush: Brush::Library,
            preset,
            ..Default::default()
        };
        let mut plan = building::design(&world, &settings, at, None)
            .unwrap_or_else(|err| panic!("Placering av {name} i Referensbyn: {err}"));
        // Behåll markhöjden under varje kolumn på byns ursprungliga tomter.
        for column in plan.values_mut().flatten() {
            column.floor = building::FOLLOW;
        }
        world.place_stamp(&settings, at, plan, None);

        let focus = pos2(
            (at.0 as f32 + 0.5) / building::SUB as f32,
            (at.1 as f32 + 0.5) / building::SUB as f32,
        );
        let mut cam = Camera {
            center: [focus.x, focus.y],
            scale: 100.,
            voxel: true,
            ..Camera::default()
        };
        cam.pin(
            rect,
            pos2(rect.center().x, rect.top() + 0.56 * rect.height()),
            focus,
            world.surface(focus.x, focus.y).0 + 1.2,
        );
        world.bookmarks.push(Bookmark {
            name: name.into(),
            camera: cam,
        });
    }

    (world, overview)
}

/// 1. `d8utxti-...png`: Bredare, mysigare korsvirkeshus med hög stenskorsten & blomlådor.
pub(crate) fn stamp_chimney_timber(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 9i32..=12 {
        for x in -5i32..=7 {
            pad(plan, at, x, y, 2, Limestone, Gravel);
        }
    }
    // Sidoutbyggnad till vänster
    for y in -7i32..=3 {
        for x in -15i32..=-10 {
            let top = (28 + (x + 15) * 4) as u8;
            let wall = x >= -14 && (-6..=2).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 4, top - 2, top, Timber, Tile);
            } else {
                let side = if x == -14 && y == -2 {
                    AmberGlass
                } else {
                    Plaster
                };
                put(plan, at, x, y, 0, 26, top, side, Tile);
            }
        }
    }
    // Bredare, lägre huvudkropp (22x17 delceller, takfot 40)
    for y in -8i32..=8 {
        for x in -11i32..=12 {
            let ridge = y.abs();
            let top = (44 + (8 - ridge) * 4) as u8;
            let wall = (-10..=11).contains(&x) && (-7..=7).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Tile);
                continue;
            }
            let post = matches!(x, -10 | -5 | 0 | 6 | 11);
            let side = if y == 7 && (2..=4).contains(&x) {
                Door
            } else if (y == 7 && (matches!(x, -8 | -7 | 8 | 9)))
                || (x == 11 && (matches!(y, -4 | -3 | 2 | 3)))
            {
                AmberGlass
            } else if post {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 40, top, side, Tile);
        }
    }
    // Blomlåda under framfönstren
    for x in [-8i32, -7, 8, 9] {
        pad(plan, at, x, 8, 9, Timber, Leaf);
    }
    // Hög stenskorsten på vänstra framhörnet
    for y in 2i32..=6 {
        for x in -13i32..=-9 {
            let inner = x == -11 && y == 4;
            let (top, cap) = if inner {
                (96, Coal)
            } else if x == -13 || x == -9 || y == 2 || y == 6 {
                (102, Limestone)
            } else {
                (100, Stone)
            };
            put(plan, at, x, y, 0, top - 4, top, Stone, cap);
        }
    }
}

/// 2. `d8vlic2-...png`: Mysig, bredare borg/herrgård med två runda hörntorn & gröna vimplar.
pub(crate) fn stamp_twin_tower_keep(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 2i32..=13 {
        for x in -10i32..=10 {
            pad(plan, at, x, y, 2, Stone, Gravel);
        }
    }
    for y in -11i32..=6 {
        for x in -17i32..=17 {
            let in_wing = x.abs() >= 6 || y <= 1;
            if !in_wing {
                continue;
            }
            let ridge = if y <= 1 {
                (y + 5).abs().min(6)
            } else {
                (x.abs() - 12).abs().min(5)
            };
            let top = (46 + (6 - ridge) * 4) as u8;
            let wall = x.abs() <= 16 && (-10..=5).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Tile);
                continue;
            }
            let side = if y == 1 && (-2..=2).contains(&x) {
                Door
            } else if (y == 1 && matches!(x, -4 | 4)) || (x.abs() == 16 && matches!(y, -6 | 1)) {
                AmberGlass
            } else if matches!(x.abs(), 6 | 11 | 16) || x == 0 {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 42, top, side, Tile);
        }
    }
    for cx in [-8i32, 8] {
        for y in -5i32..=-2 {
            for x in cx - 2..=cx + 2 {
                let roof = (66 + (2 - (x - cx).abs()) * 3) as u8;
                let side = if y == -2 && x == cx {
                    AmberGlass
                } else {
                    Plaster
                };
                put(plan, at, x, y, 0, 60, roof, side, Tile);
            }
        }
    }
    // Två runda hörntorn med lägre, mysigare proportioner
    for &(tx, ty) in &[(-10, 7), (10, 7)] {
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let d2 = dx * dx + dy * dy;
                if d2 > 27 {
                    continue;
                }
                let dist = (d2 as f32).sqrt();
                let roof = (64. + (5.2 - dist) * 5.0).round() as u8;
                let win = (dy >= 3 && dx.abs() <= 1) || (dx.abs() >= 3 && dy.abs() <= 1);
                let side = if win {
                    AmberGlass
                } else if (dx + dy).rem_euclid(2) == 0 {
                    Stone
                } else {
                    Limestone
                };
                put(plan, at, tx + dx, ty + dy, 0, 58, roof, side, Tile);
            }
        }
        put(plan, at, tx, ty, 88, 108, 110, Timber, Timber);
        for f in 1i32..=6 {
            let h = (109 - f / 2) as u8;
            put(plan, at, tx + f, ty, h - 3, h - 1, h, Leaf, Birch);
        }
    }
}

/// 3. `images.jpeg`: Bredare, mysigt rött gathus med balkong och gröntakig sidobod.
pub(crate) fn stamp_red_townhouse(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -9i32..=11 {
        for x in -13i32..=13 {
            pad(plan, at, x, y, 2, Limestone, Gravel);
        }
    }
    // Huvudhus (bredare än tidigare så det inte blir spinkigt)
    for y in -8i32..=7 {
        for x in -12i32..=2 {
            let ridge = (x + 5).abs();
            let top = (54 + (7 - ridge) * 6) as u8;
            let wall = (-11..=1).contains(&x) && (-7..=6).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, MadderLinen);
                continue;
            }
            let side = if y == 6 && (-7..=-4).contains(&x) {
                Door
            } else if y == 6 && (-2..=0).contains(&x) {
                AmberGlass
            } else if matches!(x, -11 | -5 | 1) {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 50, top, side, MadderLinen);
        }
    }
    for y in 0i32..=3 {
        for x in -7i32..=-3 {
            let roof = (84 + (2 - (x + 5).abs()) * 3) as u8;
            let side = if y == 3 && (-6..=-4).contains(&x) {
                AmberGlass
            } else {
                Timber
            };
            put(plan, at, x, y, 0, 76, roof, side, MadderLinen);
        }
    }
    for y in 7i32..=9 {
        for x in -10i32..=0 {
            let rail = y == 9 || x == -10 || x == 0;
            let post = y == 9 && (x == -10 || x == 0);
            let top = if rail { 38 } else { 32 };
            put(
                plan,
                at,
                x,
                y,
                if post { 0 } else { 28 },
                top - 2,
                top,
                Timber,
                DockPlank,
            );
        }
    }
    for y in -5i32..=7 {
        for x in 3i32..=12 {
            let top = (30 + (12 - x) * 3) as u8;
            let wall = x <= 11 && (-4..=6).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 4, top - 2, top, Timber, Verdigris);
            } else {
                let side = if y == 6 && (5..=7).contains(&x) {
                    Door
                } else if x == 11 && (-1..=2).contains(&y) {
                    AmberGlass
                } else {
                    Plaster
                };
                put(plan, at, x, y, 0, 28, top, side, Verdigris);
            }
        }
    }
    for x in 4i32..=8 {
        put(
            plan,
            at,
            x,
            7,
            22,
            24,
            26,
            Timber,
            if x % 2 == 0 { Leaf } else { Linen },
        );
    }
    for x in 5i32..=7 {
        pad(plan, at, x, 8, 6, Stone, Limestone);
        pad(plan, at, x, 9, 3, Stone, Limestone);
    }
    pad(plan, at, -11, 8, 10, BarrelStave, Timber);
    pad(plan, at, 11, 8, 10, BarrelStave, Timber);
}

/// 4. `images2.jpeg`: Bredare, jordnära stentorn med platt trätak och balkong.
pub(crate) fn stamp_stucco_tower(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 9i32..=12 {
        for x in -4i32..=4 {
            pad(plan, at, x, y, 2, Stone, Gravel);
        }
    }
    for y in -8i32..=8 {
        for x in -11i32..=11 {
            let side = if y == 8 && (-2..=2).contains(&x) {
                Door
            } else if (x.abs() == 11 && (-2..=2).contains(&y))
                || (y == 8 && (matches!(x, -7 | -6 | 6 | 7)))
            {
                AmberGlass
            } else if x.abs() == 11 || y.abs() == 8 {
                Limestone
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 32, 35, side, Timber);
        }
    }
    for y in -6i32..=6 {
        for x in -8i32..=8 {
            let edge = x.abs() == 8 || y.abs() == 6;
            let merlon = edge && ((x + y).rem_euclid(3) != 0);
            let top = if merlon {
                68
            } else if edge {
                62
            } else {
                56
            };
            let cap = if edge { Limestone } else { DockPlank };
            let win = (y == 6 && (-2..=2).contains(&x)) || (x == 8 && (-2..=1).contains(&y));
            let side = if win {
                AmberGlass
            } else if edge {
                Limestone
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 54, top, side, cap);
        }
    }
    for y in -2i32..=4 {
        for x in -11i32..=-9 {
            let rail = x == -11 || y == -2 || y == 4;
            let top = if rail { 44 } else { 38 };
            put(plan, at, x, y, 34, top - 2, top, Timber, DockPlank);
        }
    }
}

/// 5. `Pasted image.png`: Bredare, mysig L-formad smedja med blått tak och öppen härd.
pub(crate) fn stamp_blue_forge(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 7i32..=12 {
        for x in -13i32..=13 {
            let h = if y <= 9 { 5 } else { 3 };
            pad(plan, at, x, y, h, Sandstone, Sand);
        }
    }
    for y in -9i32..=7 {
        for x in -11i32..=13 {
            let in_main = (-11..=2).contains(&x) && (-9..=7).contains(&y);
            let in_wing = (3..=13).contains(&x) && (-8..=2).contains(&y);
            if !in_main && !in_wing {
                continue;
            }
            let top = if in_main {
                (40 + (7 - (x + 4).abs()) * 4) as u8
            } else {
                (38 + (5 - (y + 3).abs()) * 4) as u8
            };
            let roof_mat = if (7..=8).contains(&x) && (-2..=-1).contains(&y) {
                MadderLinen
            } else {
                IndigoLinen
            };
            let side = if y == 2 && (6..=8).contains(&x) {
                Door
            } else if x == 13 && (-4..=0).contains(&y) {
                AmberGlass
            } else if matches!(x, -11 | 2 | 13) || matches!(y, -9 | 7) {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 36, top, side, roof_mat);
        }
    }
    for y in 5i32..=8 {
        for x in -9i32..=-3 {
            if (6..=7).contains(&y) && (-7..=-5).contains(&x) {
                put(plan, at, x, y, 0, 14, 20, Basalt, Flame);
            } else {
                put(plan, at, x, y, 0, 26, 30, Stone, Mortar);
            }
        }
    }
    for &(cx, cy) in &[(-6, -6), (7, -6)] {
        for dy in 0i32..=2 {
            for dx in 0i32..=2 {
                put(plan, at, cx + dx, cy + dy, 0, 72, 76, Stone, Limestone);
            }
        }
    }
    pad(plan, at, -12, 8, 10, BarrelStave, Timber);
    pad(plan, at, 12, 4, 10, BarrelStave, Timber);
    for y in -4i32..=4 {
        for x in -17i32..=-12 {
            let d2 = (x + 14) * (x + 14) + y * y;
            if d2 <= 9 {
                let h = (52 - d2 * 3) as u8;
                put(
                    plan,
                    at,
                    x,
                    y,
                    if d2 <= 1 { 0 } else { 20 },
                    h - 4,
                    h,
                    if d2 <= 1 { Timber } else { Leaf },
                    Leaf,
                );
            }
        }
    }
}

/// 6. `Pasted image (2).png`: Bredare, låg och mysig blommig stuga med trappa.
pub(crate) fn stamp_flower_cottage(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -10i32..=11 {
        for x in -12i32..=12 {
            pad(
                plan,
                at,
                x,
                y,
                2,
                Stone,
                if (x + y).rem_euclid(2) == 0 {
                    Gravel
                } else {
                    Stone
                },
            );
        }
    }
    for y in -8i32..=7 {
        for x in -10i32..=11 {
            let ridge = (x - 1).abs();
            let top = (40 + (11 - ridge) * 4) as u8;
            let wall = (-9..=10).contains(&x) && (-7..=6).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, MadderLinen);
                continue;
            }
            let cap = if x >= 3 && (x + y).rem_euclid(3) == 0 {
                Leaf
            } else if x >= 4 && (x * 3 + y).rem_euclid(5) == 0 {
                Apples
            } else if x == 1 && y.rem_euclid(3) == 0 {
                AmberGlass
            } else {
                MadderLinen
            };
            let corner = (x == -9 || x == 10) && (y == -7 || y == 6);
            let side = if y == 6 && (-1..=2).contains(&x) {
                Door
            } else if (y == 6 && matches!(x, -6 | -5 | 6 | 7)) || (x == 10 && (-3..=2).contains(&y))
            {
                AmberGlass
            } else if corner {
                Timber
            } else {
                BirchBark
            };
            put(plan, at, x, y, 0, 36, top, side, cap);
        }
    }
    for y in -3i32..=0 {
        for x in 3i32..=6 {
            let cap = if x == 4 && y == -2 { Coal } else { BirchBark };
            put(plan, at, x, y, 0, 86, 92, Limestone, cap);
        }
    }
    for y in 7i32..=10 {
        for x in -4i32..=4 {
            let h = (20 - (y - 7) * 4) as u8;
            pad(plan, at, x, y, h, Timber, DockPlank);
        }
    }
}

/// 7. `Pasted image (3).png`: Bredare, mysig skifferstuga med veranda, takkupa & trädgård.
pub(crate) fn stamp_slate_dwelling(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 7i32..=14 {
        for x in -15i32..=14 {
            pad(plan, at, x, y, 2, Stone, Gravel);
        }
    }
    for y in 9i32..=13 {
        for x in 2i32..=13 {
            let border = y == 9 || y == 13 || x == 2 || x == 13;
            pad(
                plan,
                at,
                x,
                y,
                if border { 8 } else { 6 },
                Timber,
                if border {
                    Timber
                } else if y == 11 {
                    Crop
                } else {
                    Leaf
                },
            );
        }
    }
    for y in -8i32..=7 {
        for x in -11i32..=11 {
            let ridge = y.abs();
            let top = (44 + (8 - ridge) * 4) as u8;
            let wall = (-10..=10).contains(&x) && (-7..=6).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Slate);
                continue;
            }
            let side = if y == 6 && (-8..=-6).contains(&x) {
                Door
            } else if y == 6 && (-3..=3).contains(&x) {
                AmberGlass
            } else if matches!(x, -10 | -4 | 4 | 10) {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 40, top, side, Slate);
        }
    }
    for y in 2i32..=6 {
        for x in -3i32..=1 {
            let roof = (66 + (2 - (x + 1).abs()) * 3) as u8;
            let side = if y == 6 && (-2..=0).contains(&x) {
                AmberGlass
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 60, roof, side, Slate);
        }
    }
    for y in -1i32..=6 {
        for x in -16i32..=-11 {
            let top = (36 - (x + 11).abs() * 3) as u8;
            let post = x == -16 && (y == -1 || y == 6);
            put(
                plan,
                at,
                x,
                y,
                if post { 0 } else { top - 4 },
                top - 2,
                top,
                Timber,
                Slate,
            );
        }
    }
    for y in 1i32..=6 {
        for x in 7i32..=12 {
            let core = (8..=11).contains(&x) && (2..=5).contains(&y);
            let top = if core { 96 } else { 82 };
            put(
                plan,
                at,
                x,
                y,
                0,
                top - 4,
                top,
                Stone,
                if x == 9 && y == 3 { Coal } else { Mortar },
            );
        }
    }
    for y in -13i32..=-6 {
        for x in -16i32..=-9 {
            let d2 = (x + 12) * (x + 12) + (y + 9) * (y + 9);
            if d2 <= 12 {
                let h = (56 - d2 * 2) as u8;
                put(
                    plan,
                    at,
                    x,
                    y,
                    if d2 <= 1 { 0 } else { 24 },
                    h - 4,
                    h,
                    if d2 <= 1 { Timber } else { Leaf },
                    Leaf,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_townhouse_keeps_its_original_heights_on_the_sloping_plot() {
        let (world, _) = build();
        let mut original = Plan::new();
        stamp_red_townhouse(&mut original, (240, 160));
        for (spot, column) in original {
            let (x, y) = building::center(spot);
            let ground = world.surface(x, y).0;
            let placed = world.build.get(0, spot).unwrap();
            assert_eq!(
                placed.heights(ground),
                column.unwrap().heights(ground),
                "{spot:?}"
            );
        }
    }

    #[test]
    fn reference_map_builds_all_seven_buildings() {
        let (world, camera) = build();
        assert!(camera.voxel);
        assert!(world.night_after_x.is_some());
        assert_eq!(world.bookmarks.len(), 12);
        assert!(world.build.cells().len() > 5000);
        assert!(world.build.cells().values().all(|c| c.valid()));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Referensbyn.voxmap");
        crate::project::save(&path, &world, camera).unwrap();
        let (copy, _) = crate::project::load(&path, world.base.clone()).unwrap();
        assert_eq!(copy.night_after_x, world.night_after_x);
        assert_eq!(copy.bookmarks, world.bookmarks);
        assert_eq!(copy.build.cells(), world.build.cells());
        assert_eq!(copy.houses, world.houses);
    }
}
