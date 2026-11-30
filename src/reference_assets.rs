//! 28 extra mysiga by- och gårdsassets i hög voxelupplösning för testkartan.

use crate::building::{Column, Material, Plan, Spot, FOLLOW};

#[inline]
pub(crate) fn put(
    plan: &mut Plan,
    at: Spot,
    dx: i32,
    dy: i32,
    bottom: u8,
    eave: u8,
    top: u8,
    side: Material,
    cap: Material,
) {
    let col = Column {
        owner: 0,
        floor: FOLLOW,
        bottom,
        eave,
        top,
        side,
        cap,
    };
    debug_assert!(col.valid(), "Ogiltig kolumn vid ({dx}, {dy}): {col:?}");
    plan.insert((at.0 + dx, at.1 + dy), Some(col));
}

#[inline]
pub(crate) fn pad(plan: &mut Plan, at: Spot, dx: i32, dy: i32, h: u8, side: Material, cap: Material) {
    put(plan, at, dx, dy, 0, h.saturating_sub(1), h, side, cap);
}

/// 8. Bageri med utomhusugn och varmt sken.
pub fn stamp_bakery(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 6i32..=9 {
        for x in -7i32..=7 {
            pad(plan, at, x, y, 2, Stone, Gravel);
        }
    }
    for y in -6i32..=6 {
        for x in -9i32..=7 {
            let ridge = y.abs();
            let top = (38 + (6 - ridge) * 5) as u8;
            let wall = (-8..=6).contains(&x) && (-5..=5).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Tile);
                continue;
            }
            let side = if y == 5 && (-1..=1).contains(&x) {
                Door
            } else if y == 5 && (matches!(x, -6 | -5 | 3 | 4)) {
                AmberGlass
            } else if matches!(x, -8 | -3 | 2 | 6) {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 35, top, side, Tile);
        }
    }
    // Kupolformad bakugn till höger med glöd
    for y in -2i32..=3 {
        for x in 7i32..=11 {
            let fire = x == 9 && y == 3;
            let cap = if x == 9 && y == 0 { Stone } else { Tile };
            put(plan, at, x, y, 0, if fire { 14 } else { 24 }, if fire { 20 } else { 30 }, Mortar, if fire { Flame } else { cap });
        }
    }
    // Skorsten
    for y in -3i32..=-1 {
        for x in 8i32..=10 {
            put(plan, at, x, y, 0, 56, 62, Stone, Mortar);
        }
    }
}

/// 9. Mysigt värdshus med bred veranda och uteservering.
pub fn stamp_tavern(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in 6i32..=11 {
        for x in -11i32..=11 {
            pad(plan, at, x, y, 2, Stone, Gravel);
        }
    }
    for y in -7i32..=6 {
        for x in -11i32..=11 {
            let ridge = y.abs();
            let top = (44 + (7 - ridge) * 5) as u8;
            let wall = (-10..=10).contains(&x) && (-6..=5).contains(&y);
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Thatch);
                continue;
            }
            let side = if y == 5 && (-1..=1).contains(&x) {
                Door
            } else if y == 5 && (matches!(x, -8..=-5 | 5..=8)) {
                AmberGlass
            } else if matches!(x, -10 | -4 | 4 | 10) {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 40, top, side, Thatch);
        }
    }
    // Uteserveringsbord och tunnor
    for bx in [-7i32, 6] {
        for y in 8i32..=9 {
            for x in bx - 1..=bx + 1 {
                pad(plan, at, x, y, 10, Timber, DockPlank);
            }
        }
    }
    pad(plan, at, -10, 8, 12, BarrelStave, Timber);
    pad(plan, at, 10, 8, 12, BarrelStave, Timber);
}

/// 10. Liten stubbkvarn (väderkvarn) med trävingar.
pub fn stamp_windmill(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -6i32..=6 {
            if x * x + y * y <= 36 {
                pad(plan, at, x, y, 2, Stone, Gravel);
            }
        }
    }
    // Fot + kvarnhus
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let top = (58 + (4 - y.abs()) * 4) as u8;
            let side = if y == 4 && x == 0 {
                Door
            } else if x.abs() == 4 || y.abs() == 4 {
                Timber
            } else {
                DockPlank
            };
            put(plan, at, x, y, 0, 54, top, side, Thatch);
        }
    }
    // Kvarnvingar framtill (y = 5)
    for d in -7i32..=7 {
        put(plan, at, d, 5, 42, 44, 46, Timber, Linen);
        put(plan, at, 0, 5, (44 + d).clamp(20, 74) as u8 - 2, (44 + d).clamp(20, 74) as u8, (44 + d).clamp(20, 74) as u8 + 2, Timber, Linen);
    }
    for dy in -7i32..=7 {
        let h = (44 + dy).max(18) as u8;
        put(plan, at, if dy == 0 { 0 } else { 1 }, 5, h - 2, h, h + 2, Timber, Linen);
    }
}

/// 11. Växthus / orangeri i glas och trä.
pub fn stamp_greenhouse(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -8i32..=8 {
            let edge = x.abs() == 8 || y.abs() == 6;
            let ridge = (34 + (6 - y.abs()) * 4) as u8;
            if edge {
                let side = if y == 6 && (-1..=1).contains(&x) {
                    Door
                } else if x.abs() == 8 && y.abs() == 6 {
                    Timber
                } else {
                    Glass
                };
                put(plan, at, x, y, 0, 26, ridge, side, Glass);
            } else {
                let mat = if (x + y).rem_euclid(3) == 0 { Apples } else { Leaf };
                put(plan, at, x, y, 0, 12, 16, Earth, mat);
            }
        }
    }
}

/// 12. Litet hönshus / duvslag.
pub fn stamp_coop(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -5i32..=5 {
            let top = (24 + (4 - y.abs()) * 4) as u8;
            let side = if y == 4 && x == 0 { Door } else { DockPlank };
            put(plan, at, x, y, 0, 20, top, side, Thatch);
        }
    }
    // Liten inhägnad med halm
    for y in 5i32..=8 {
        for x in -4i32..=4 {
            let fence = y == 8 || x.abs() == 4;
            pad(plan, at, x, y, if fence { 9 } else { 3 }, Wicker, if fence { Timber } else { Thatch });
        }
    }
}

/// 13. Liten välvd träbro över en bäck.
pub fn stamp_footbridge(plan: &mut Plan, at: Spot) {
    use Material::*;
    // Vattenbäck under bron
    for y in -7i32..=7 {
        for x in -4i32..=4 {
            pad(plan, at, x, y, 2, SeaIce, SeaIce);
        }
    }
    // Välvd träbro
    for y in -3i32..=3 {
        for x in -8i32..=8 {
            let arch = (14 - x.abs()).max(0) as u8;
            let rail = y.abs() == 3;
            let h = 6 + arch + if rail { 5 } else { 0 };
            put(plan, at, x, y, 3, h - 2, h, Timber, if rail { Timber } else { DockPlank });
        }
    }
}

/// 14. Låg, bred bystuga med halmtak.
pub fn stamp_thatch_cottage(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -10i32..=10 {
            let top = (34 + (6 - y.abs()) * 5) as u8;
            let wall = x.abs() <= 9 && y.abs() <= 5;
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Thatch);
                continue;
            }
            let side = if y == 5 && (-1..=1).contains(&x) {
                Door
            } else if y == 5 && (matches!(x, -6 | -5 | 5 | 6)) {
                AmberGlass
            } else if matches!(x, -9 | -3 | 3 | 9) {
                Timber
            } else {
                Plaster
            };
            put(plan, at, x, y, 0, 32, top, side, Thatch);
        }
    }
    for y in -2i32..=0 {
        for x in -6i32..=-4 {
            put(plan, at, x, y, 0, 62, 66, Stone, Mortar);
        }
    }
}

/// 15. Litet bykapell med klockgavel.
pub fn stamp_chapel(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -7i32..=7 {
        for x in -8i32..=8 {
            let ridge = x.abs();
            let top = (44 + (8 - ridge) * 4) as u8;
            let wall = x.abs() <= 7 && y.abs() <= 6;
            if !wall {
                put(plan, at, x, y, top - 5, top - 2, top, Timber, Slate);
                continue;
            }
            let side = if y == 6 && (-1..=1).contains(&x) {
                Door
            } else if x.abs() == 7 && matches!(y, -3 | 0 | 3) {
                AmberGlass
            } else {
                Limestone
            };
            put(plan, at, x, y, 0, 42, top, side, Slate);
        }
    }
    // Liten klockstapel ovanför entrégaveln
    for y in 4i32..=6 {
        for x in -2i32..=2 {
            put(plan, at, x, y, 66, 86, 92, Limestone, Slate);
        }
    }
}

/// 16. Marknadsstånd – frukt och grönt.
pub fn stamp_fruit_stall(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -5i32..=5 {
            let post = y.abs() == 3 && x.abs() == 5;
            let roof = (26 + (3 - y.abs()) * 2) as u8;
            let stripe = if (x + 5) % 2 == 0 { MadderLinen } else { Linen };
            if y <= 0 {
                put(plan, at, x, y, if post { 0 } else { roof - 4 }, roof - 2, roof, Timber, stripe);
            } else {
                let goods = if x < 0 { Apples } else { Leaf };
                put(plan, at, x, y, 0, 10, 14, DockPlank, goods);
            }
        }
    }
}

/// 17. Marknadsstånd – tyg och keramik.
pub fn stamp_cloth_stall(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -5i32..=5 {
            let post = y.abs() == 3 && x.abs() == 5;
            let roof = (26 + (3 - y.abs()) * 2) as u8;
            let stripe = if (x + 5) % 2 == 0 { IndigoLinen } else { Linen };
            if y <= 0 {
                put(plan, at, x, y, if post { 0 } else { roof - 4 }, roof - 2, roof, Timber, stripe);
            } else {
                let goods = if x < 0 { Verdigris } else { Sandstone };
                put(plan, at, x, y, 0, 10, 14, DockPlank, goods);
            }
        }
    }
}

/// 18. Bybrunn med litet tegeltak.
pub fn stamp_well(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let rim = x.abs() == 3 || y.abs() == 3;
            let post = x.abs() == 3 && y == 0;
            let roof = (30 + (3 - y.abs()) * 4) as u8;
            if post {
                put(plan, at, x, y, 0, 28, roof, Timber, Tile);
            } else if rim {
                pad(plan, at, x, y, 12, Stone, Limestone);
            } else {
                pad(plan, at, x, y, 5, SeaIce, SeaIce);
            }
            if !post && y.abs() <= 2 && x.abs() <= 3 {
                put(plan, at, x, y, roof - 4, roof - 2, roof, Timber, Tile);
            }
        }
    }
}

/// 19. Stenfontän med vattenkar.
pub fn stamp_fountain(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let d2 = x * x + y * y;
            if d2 > 18 {
                continue;
            }
            if d2 <= 2 {
                pad(plan, at, x, y, 22, Limestone, SeaIce);
            } else if x.abs() == 4 || y.abs() == 4 || d2 >= 13 {
                pad(plan, at, x, y, 10, Stone, Limestone);
            } else {
                pad(plan, at, x, y, 6, SeaIce, SeaIce);
            }
        }
    }
}

/// 20. Majstång med gröna kransar.
pub fn stamp_maypole(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            pad(plan, at, x, y, 3, Stone, Gravel);
        }
    }
    put(plan, at, 0, 0, 0, 62, 66, Timber, Apples);
    for x in -4i32..=4 {
        if x != 0 {
            put(plan, at, x, 0, 44, 47, 50, Leaf, Birch);
        }
    }
    for &(dx, dy) in &[(-2, -1), (2, -1), (-2, 1), (2, 1)] {
        put(plan, at, dx, dy, 38, 41, 44, Leaf, Apples);
    }
}

/// 21. Lyktstolpe med varmt sken.
pub fn stamp_lantern_post(plan: &mut Plan, at: Spot) {
    use Material::*;
    pad(plan, at, 0, 0, 28, Timber, Timber);
    put(plan, at, 1, 0, 24, 28, 30, Timber, Flame);
    put(plan, at, 1, 0, 20, 24, 28, AmberGlass, Flame);
}

/// 22. Anslagstavla med litet tak.
pub fn stamp_noticeboard(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -3i32..=3 {
        let post = x.abs() == 3;
        if post {
            put(plan, at, x, 0, 0, 24, 28, Timber, Tile);
        } else {
            put(plan, at, x, 0, 8, 22, 28, Linen, Tile);
        }
    }
}

/// 23. Vedbod med staplade vedträn.
pub fn stamp_woodshed(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -5i32..=5 {
            let post = (x.abs() == 5) && (y.abs() == 3);
            let roof = (24 + (3 - y) * 2) as u8;
            if y <= 1 {
                put(plan, at, x, y, 0, 14, 16, Timber, BarrelStave);
            }
            if post {
                put(plan, at, x, y, 0, roof - 2, roof, Timber, DockPlank);
            } else {
                put(plan, at, x, y, roof - 4, roof - 2, roof, Timber, DockPlank);
            }
        }
    }
}

/// 24. Hästvagn / träkärra med hölass.
pub fn stamp_cart(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -4i32..=3 {
            let wheel = x.abs() == 2 && y.abs() == 2;
            if wheel {
                pad(plan, at, x, y, 10, Timber, Basalt);
            } else {
                put(plan, at, x, y, 5, 11, 16, DockPlank, Thatch);
            }
        }
    }
    for x in 4i32..=6 {
        put(plan, at, x, -1, 5, 7, 8, Timber, Timber);
        put(plan, at, x, 1, 5, 7, 8, Timber, Timber);
    }
}

/// 25. Picknickbord med bänkar och lykta.
pub fn stamp_picnic_table(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -3i32..=3 {
        pad(plan, at, x, -2, 6, Timber, DockPlank);
        pad(plan, at, x, 2, 6, Timber, DockPlank);
        for y in -1i32..=1 {
            pad(plan, at, x, y, 10, Timber, DockPlank);
        }
    }
    put(plan, at, 0, 0, 10, 13, 15, AmberGlass, Flame);
}

/// 26. Köksträdgård med flätgärde.
pub fn stamp_kitchen_garden(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -6i32..=6 {
            let fence = x.abs() == 6 || y.abs() == 5;
            if fence && !(y == 5 && x.abs() <= 1) {
                pad(plan, at, x, y, 9, Wicker, Timber);
            } else if !fence {
                let row = if y % 2 == 0 { Crop } else { Leaf };
                pad(plan, at, x, y, 5, Earth, row);
            }
        }
    }
}

/// 27. Bikupor i rad med blommor.
pub fn stamp_beehives(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -4i32..=4 {
        pad(plan, at, x, 0, 5, Timber, DockPlank);
        if x % 3 == 0 {
            put(plan, at, x, 0, 5, 12, 16, Wicker, Thatch);
        }
    }
    for x in -4i32..=4 {
        pad(plan, at, x, 2, 4, Leaf, Apples);
    }
}

/// 28. Liten äppellund med staket.
pub fn stamp_orchard_patch(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -5i32..=5 {
            if x.abs() == 5 || y.abs() == 5 {
                pad(plan, at, x, y, 7, Wicker, Timber);
            }
        }
    }
    for &(tx, ty) in &[(-2, -2), (2, 2)] {
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                let d2 = dx * dx + dy * dy;
                if d2 <= 5 {
                    let h = (34 - d2 * 2) as u8;
                    let fruit = (dx + dy).rem_euclid(3) == 0;
                    put(plan, at, tx + dx, ty + dy, if d2 == 0 { 0 } else { 14 }, h - 3, h, Timber, if fruit { Apples } else { Leaf });
                }
            }
        }
    }
}

/// 29. Blomsterpergola i trä och grönska.
pub fn stamp_pergola(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -5i32..=5 {
            let post = y.abs() == 3 && (x == -5 || x == 0 || x == 5);
            let roof = y.abs() == 3 || x.rem_euclid(2) == 0;
            if post {
                put(plan, at, x, y, 0, 26, 30, Timber, Leaf);
            } else if roof {
                let blossom = (x + y).rem_euclid(4) == 0;
                put(plan, at, x, y, 25, 28, 31, Timber, if blossom { Apples } else { Leaf });
            }
        }
    }
}

/// 30. Liten damm med träbrygga och vass.
pub fn stamp_pond(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -6i32..=6 {
            let d2 = x * x + y * y;
            if d2 <= 28 {
                pad(plan, at, x, y, 2, SeaIce, SeaIce);
            }
            if (18..=26).contains(&d2) && x > 0 {
                pad(plan, at, x, y, 9, Juniper, Juniper);
            }
        }
    }
    for y in -1i32..=1 {
        for x in -6i32..=-1 {
            pad(plan, at, x, y, 5, Timber, DockPlank);
        }
    }
}

/// 31. Stor gammal ek med bänk runt stammen.
pub fn stamp_oak_bench(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -5i32..=5 {
            let d2 = x * x + y * y;
            if d2 <= 22 {
                let h = (68 - d2 * 2) as u8;
                let trunk = d2 <= 2;
                let bot = if trunk { 0 } else { 20 };
                put(plan, at, x, y, bot, (h - 4).max(bot), h, if trunk { Timber } else { Leaf }, if d2 % 2 == 0 { Leaf } else { Birch });
            }
            if (4..=6).contains(&d2) {
                pad(plan, at, x, y, 7, Timber, DockPlank);
            }
        }
    }
}

/// 32. Höstackar vid ett staket.
pub fn stamp_haystacks(plan: &mut Plan, at: Spot) {
    use Material::*;
    for &(hx, hy) in &[(-2, -1), (3, 1)] {
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                let d2 = dx * dx + dy * dy;
                if d2 <= 5 {
                    let h = (20 - d2 * 3) as u8;
                    pad(plan, at, hx + dx, hy + dy, h, Thatch, Crop);
                }
            }
        }
    }
}

/// 33. Mossig stenmur med trägrind.
pub fn stamp_stone_gate(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -6i32..=6 {
        if x.abs() <= 1 {
            pad(plan, at, x, 0, 10, Timber, DockPlank);
        } else {
            let cap = if x % 2 == 0 { MossRock } else { Stone };
            pad(plan, at, x, 0, 14, Stone, cap);
        }
    }
}

/// 34. Staplade ekfat / tunnor.
pub fn stamp_barrel_rack(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -3i32..=3 {
        pad(plan, at, x, -1, 12, BarrelStave, Timber);
        pad(plan, at, x, 1, 12, BarrelStave, Timber);
    }
    for x in -1i32..=1 {
        put(plan, at, x, 0, 10, 18, 20, BarrelStave, Timber);
    }
}

/// 35. Vägvisare och milstolpe.
pub fn stamp_signpost(plan: &mut Plan, at: Spot) {
    use Material::*;
    pad(plan, at, -1, 0, 10, Stone, Limestone);
    pad(plan, at, 1, 0, 24, Timber, Timber);
    put(plan, at, 2, 0, 18, 21, 22, Timber, Linen);
    put(plan, at, 1, 1, 15, 18, 19, Timber, Linen);
}
