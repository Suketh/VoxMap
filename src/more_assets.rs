//! 52 extra högdetaljerade assets fördelade över alla sex kategorier i `Preset`.

use crate::building::{Column, Material, Plan, Spot, FOLLOW};

#[inline]
fn put(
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
        eave: eave.clamp(bottom, top),
        top,
        side,
        cap,
    };
    debug_assert!(col.valid(), "Ogiltig kolumn vid ({dx}, {dy}): {col:?}");
    plan.insert((at.0 + dx, at.1 + dy), Some(col));
}

#[inline]
fn pad(plan: &mut Plan, at: Spot, dx: i32, dy: i32, h: u8, side: Material, cap: Material) {
    put(plan, at, dx, dy, 0, h.saturating_sub(1), h, side, cap);
}

// === 1. BYGGNADER (12 st) ===

pub fn stamp_watermill(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -7i32..=5 {
            let top = (36 + (5 - y.abs()) * 4) as u8;
            let wall = x <= 4 && y.abs() <= 4;
            if !wall {
                put(plan, at, x, y, top - 4, top - 2, top, Timber, Tile);
            } else {
                let side = if y == 4 && x == -1 { Door } else if x == -7 { Timber } else { Plaster };
                put(plan, at, x, y, 0, 34, top, side, Tile);
            }
        }
    }
    // Vattenhjul på höger gavel + vattenränna
    for y in -3i32..=3 {
        for x in 5i32..=7 {
            let rim = y.abs() == 3 || x == 7;
            put(plan, at, x, y, if rim { 6 } else { 12 }, 22, 26, Timber, DockPlank);
        }
    }
}

pub fn stamp_bell_tower(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let edge = x.abs() == 3 || y.abs() == 3;
            let top = (68 + (3 - x.abs().max(y.abs())) * 6) as u8;
            put(plan, at, x, y, 0, 62, top, if edge { Timber } else { Plaster }, Slate);
        }
    }
}

pub fn stamp_timber_barn(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -9i32..=9 {
            let top = (38 + (6 - y.abs()) * 4) as u8;
            let side = if y == 6 && x.abs() <= 2 { Door } else { DockPlank };
            put(plan, at, x, y, 0, 34, top, side, Thatch);
        }
    }
}

pub fn stamp_granary(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -5i32..=5 {
            let post = x.abs() == 4 && y.abs() == 3;
            let top = (34 + (4 - y.abs()) * 4) as u8;
            let bot = if post { 0 } else { 10 };
            put(plan, at, x, y, bot, 30, top, Timber, Thatch);
        }
    }
}

pub fn stamp_gatehouse(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -9i32..=9 {
            if x.abs() <= 2 {
                put(plan, at, x, y, 24, 38, 44, Stone, Limestone);
            } else {
                let merlon = (x + y).rem_euclid(2) == 0;
                put(plan, at, x, y, 0, 52, if merlon { 60 } else { 54 }, Stone, Limestone);
            }
        }
    }
}

pub fn stamp_town_hall(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -7i32..=7 {
        for x in -10i32..=10 {
            let top = (48 + (7 - y.abs()) * 4) as u8;
            let side = if y == 7 && x.abs() <= 1 { Door } else if y == 7 && x.abs() == 5 { AmberGlass } else { Limestone };
            put(plan, at, x, y, 0, 44, top, side, Slate);
        }
    }
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            put(plan, at, x, y, 60, 90, 102, Limestone, IndigoLinen);
        }
    }
}

pub fn stamp_dock_warehouse(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -9i32..=9 {
            let top = (42 + (5 - y.abs()) * 4) as u8;
            let side = if y == 5 && x.abs() <= 2 { Door } else { DockPlank };
            put(plan, at, x, y, 0, 38, top, side, Tile);
        }
    }
}

pub fn stamp_boathouse_long(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -8i32..=8 {
        for x in -4i32..=4 {
            let top = (28 + (4 - x.abs()) * 4) as u8;
            let side = if y.abs() == 8 && x.abs() <= 2 { Door } else { DockPlank };
            put(plan, at, x, y, 0, 24, top, side, Thatch);
        }
    }
}

pub fn stamp_stone_keep_tall(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -7i32..=7 {
        for x in -7i32..=7 {
            let edge = x.abs() == 7 || y.abs() == 7;
            let merlon = edge && (x + y).rem_euclid(2) == 0;
            let top = if merlon { 88 } else if edge { 80 } else { 74 };
            let side = if y == 7 && x.abs() <= 1 { Door } else if edge { Granite } else { Stone };
            put(plan, at, x, y, 0, 72, top, side, Limestone);
        }
    }
}

pub fn stamp_log_cabin(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -7i32..=7 {
            let top = (30 + (5 - y.abs()) * 4) as u8;
            let side = if y == 5 && x == 0 { Door } else if y == 5 && x.abs() == 4 { AmberGlass } else { Timber };
            put(plan, at, x, y, 0, 28, top, side, Thatch);
        }
    }
}

pub fn stamp_timber_gable_house(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -6i32..=6 {
            let top = (44 + (6 - x.abs()) * 5) as u8;
            let side = if y == 6 && x == 0 { Door } else if x.abs() == 6 { Timber } else { Plaster };
            put(plan, at, x, y, 0, 40, top, side, Tile);
        }
    }
}

pub fn stamp_apothecary(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -6i32..=6 {
            let top = (36 + (5 - y.abs()) * 4) as u8;
            let side = if y == 5 && x == 0 { Door } else if y == 5 && x.abs() == 3 { AmberGlass } else { Plaster };
            put(plan, at, x, y, 0, 34, top, side, Verdigris);
        }
    }
    for x in -5i32..=5 {
        pad(plan, at, x, 7, 6, Timber, Leaf);
    }
}

// === 2. BERG, GROTTOR, GRUVOR & ELDAR (8 st) ===

pub fn stamp_torch(plan: &mut Plan, at: Spot) {
    put(plan, at, 0, 0, 0, 18, 20, Material::Timber, Material::Flame);
}

pub fn stamp_brazier(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            pad(plan, at, x, y, 10, Basalt, Stone);
        }
    }
    put(plan, at, 0, 0, 0, 12, 14, Coal, Flame);
}

pub fn stamp_bonfire(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            if x * x + y * y <= 5 {
                pad(plan, at, x, y, 6, Timber, Coal);
            }
        }
    }
    put(plan, at, 0, 0, 0, 8, 10, Coal, Flame);
}

pub fn stamp_mine_elevator(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let post = x.abs() == 3 && y.abs() == 3;
            let top = if post { 54 } else { 44 };
            put(plan, at, x, y, if post { 0 } else { 40 }, top - 2, top, Timber, DockPlank);
        }
    }
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            pad(plan, at, x, y, 2, Coal, Coal);
        }
    }
}

pub fn stamp_quarry_cut(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -6i32..=6 {
            let h = if y < 0 { 28 } else { 10 };
            pad(plan, at, x, y, h, Granite, Stone);
        }
    }
    put(plan, at, 3, 2, 0, 42, 46, Timber, DockPlank);
}

pub fn stamp_lava_fissure(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -5i32..=5 {
            if y.abs() <= 1 && x.abs() <= 3 {
                pad(plan, at, x, y, 3, Basalt, Lava);
            } else if x.abs() + y.abs() <= 6 {
                pad(plan, at, x, y, 10, Basalt, Coal);
            }
        }
    }
}

pub fn stamp_ice_cave(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -5i32..=5 {
            if y >= 0 && x.abs() <= 2 {
                pad(plan, at, x, y, 2, Coal, SeaIce);
            } else if x * x + y * y <= 25 {
                let h = (32 - (x.abs() + y.abs()) * 2).max(10) as u8;
                put(plan, at, x, y, 0, h - 4, h, Stone, SeaIce);
            }
        }
    }
}

pub fn stamp_cliff_shrine(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let h = if y <= -1 { 26 } else { 6 };
            pad(plan, at, x, y, h, Limestone, Stone);
        }
    }
    put(plan, at, 0, 1, 0, 10, 12, Coal, Flame);
}

// === 3. TRÄD, BUSKAR & STRANDVÄXTER (8 st) ===

pub fn stamp_pine_tree(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let d2 = x * x + y * y;
            if d2 <= 9 {
                let h = (64 - d2 * 4) as u8;
                put(plan, at, x, y, if d2 == 0 { 0 } else { 18 }, h - 4, h, if d2 == 0 { Timber } else { Pine }, Pine);
            }
        }
    }
}

pub fn stamp_ancient_pine(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let d2 = x * x + y * y;
            if d2 <= 16 {
                let h = (76 - d2 * 3) as u8;
                let bot = if d2 <= 1 { 0 } else { 20 };
                put(plan, at, x, y, bot, (h - 5).max(bot), h, if d2 <= 1 { Timber } else { Pine }, Juniper);
            }
        }
    }
}

pub fn stamp_weeping_willow(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let d2 = x * x + y * y;
            if d2 <= 16 {
                let h = (48 - d2 * 2) as u8;
                put(plan, at, x, y, if d2 <= 1 { 0 } else { 10 }, h - 4, h, if d2 <= 1 { Timber } else { Birch }, Leaf);
            }
        }
    }
}

pub fn stamp_autumn_maple(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let d2 = x * x + y * y;
            if d2 <= 9 {
                let h = (48 - d2 * 3) as u8;
                put(plan, at, x, y, if d2 == 0 { 0 } else { 18 }, h - 4, h, if d2 == 0 { Timber } else { Apples }, MadderLinen);
            }
        }
    }
}

pub fn stamp_palm_cluster(plan: &mut Plan, at: Spot) {
    use Material::*;
    for &(tx, ty) in &[(-2, -1), (2, 1)] {
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                if dx * dx + dy * dy <= 4 {
                    let h = (48 - (dx * dx + dy * dy) * 3) as u8;
                    put(plan, at, tx + dx, ty + dy, if dx == 0 && dy == 0 { 0 } else { 28 }, h - 3, h, Timber, Palm);
                }
            }
        }
    }
}

pub fn stamp_berry_bush(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            if x * x + y * y <= 4 {
                let berry = (x + y).rem_euclid(2) == 0;
                pad(plan, at, x, y, 8, Leaf, if berry { Apples } else { Leaf });
            }
        }
    }
}

pub fn stamp_mossy_log(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -4i32..=4 {
        for y in -1i32..=1 {
            let moss = (x + y).rem_euclid(3) == 0;
            pad(plan, at, x, y, 6, Timber, if moss { MossRock } else { Timber });
        }
    }
}

pub fn stamp_lily_pond(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -4i32..=4 {
            if x * x + y * y <= 14 {
                let pad_leaf = (x + y).rem_euclid(4) == 0;
                pad(plan, at, x, y, 2, SeaIce, if pad_leaf { Leaf } else { SeaIce });
            }
        }
    }
}

// === 4. BY- OCH GÅRDSDETALJER (12 st) ===

pub fn stamp_wagon_load(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -4i32..=4 {
            let wheel = x.abs() == 3 && y.abs() == 2;
            put(plan, at, x, y, if wheel { 0 } else { 4 }, 10, 14, if wheel { Basalt } else { DockPlank }, BarrelStave);
        }
    }
}

pub fn stamp_wood_pile(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -3i32..=3 {
            let h = 10 - y.abs() as u8 * 2;
            pad(plan, at, x, y, h, Timber, BarrelStave);
        }
    }
}

pub fn stamp_anvil_stand(plan: &mut Plan, at: Spot) {
    use Material::*;
    pad(plan, at, -1, 0, 10, Timber, Basalt);
    pad(plan, at, 1, 0, 8, Stone, Flame);
}

pub fn stamp_water_trough(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -1i32..=1 {
        for x in -3i32..=3 {
            let rim = x.abs() == 3 || y.abs() == 1;
            pad(plan, at, x, y, if rim { 7 } else { 5 }, Timber, if rim { Timber } else { SeaIce });
        }
    }
}

pub fn stamp_scarecrow(plan: &mut Plan, at: Spot) {
    use Material::*;
    pad(plan, at, 0, 0, 18, Timber, Thatch);
    put(plan, at, -1, 0, 11, 13, 14, Timber, Linen);
    put(plan, at, 1, 0, 11, 13, 14, Timber, Linen);
}

pub fn stamp_pumpkin_patch(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let p = (x + y * 2).rem_euclid(3) == 0;
            pad(plan, at, x, y, if p { 6 } else { 3 }, Earth, if p { Flame } else { Leaf });
        }
    }
}

pub fn stamp_flower_arch(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -3i32..=3 {
        let post = x.abs() == 3;
        put(plan, at, x, 0, if post { 0 } else { 20 }, 24, 26, Timber, if x % 2 == 0 { Apples } else { Leaf });
    }
}

pub fn stamp_bench_set(plan: &mut Plan, at: Spot) {
    use Material::*;
    for x in -3i32..=3 {
        pad(plan, at, x, 0, 7, Timber, DockPlank);
    }
}

pub fn stamp_gallows_sign(plan: &mut Plan, at: Spot) {
    use Material::*;
    pad(plan, at, 0, 0, 24, Timber, Timber);
    put(plan, at, 1, 0, 18, 22, 24, Timber, Linen);
}

pub fn stamp_flagpole(plan: &mut Plan, at: Spot) {
    use Material::*;
    pad(plan, at, 0, 0, 42, Timber, Timber);
    for f in 1i32..=4 {
        put(plan, at, f, 0, 34, 40, 42, MadderLinen, MadderLinen);
    }
}

pub fn stamp_stone_altar(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            pad(plan, at, x, y, 4, Stone, Limestone);
        }
    }
    pad(plan, at, 0, 0, 12, Limestone, MossRock);
}

pub fn stamp_market_tent(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -4i32..=4 {
            let corner = x.abs() == 4 && y.abs() == 3;
            let top = (24 + (4 - x.abs()) * 2) as u8;
            let stripe = if (x + y).rem_euclid(2) == 0 { MadderLinen } else { Linen };
            put(plan, at, x, y, if corner { 0 } else { top - 4 }, top - 2, top, Timber, stripe);
        }
    }
}

// === 5. STEN (6 st) ===

pub fn stamp_standing_stones(plan: &mut Plan, at: Spot) {
    use Material::*;
    for &(sx, sy, h) in &[(-4, 0, 20), (4, 0, 22), (0, -4, 24), (0, 4, 18)] {
        pad(plan, at, sx, sy, h, Granite, MossRock);
    }
}

pub fn stamp_cliff_pillar(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            let d2 = x * x + y * y;
            if d2 <= 5 {
                pad(plan, at, x, y, (44 - d2 * 4) as u8, Stone, Granite);
            }
        }
    }
}

pub fn stamp_boulder_cluster(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            let d2 = x * x + y * y;
            if d2 <= 9 {
                pad(plan, at, x, y, (18 - d2) as u8, Stone, MossRock);
            }
        }
    }
}

pub fn stamp_basalt_spire(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            let d2 = x * x + y * y;
            if d2 <= 4 {
                pad(plan, at, x, y, (52 - d2 * 8) as u8, Basalt, Basalt);
            }
        }
    }
}

pub fn stamp_mossy_steps(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -2i32..=2 {
            let h = (18 - (y + 4) * 2).max(2) as u8;
            pad(plan, at, x, y, h, Stone, MossRock);
        }
    }
}

pub fn stamp_rock_arch(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -5i32..=5 {
            if x.abs() <= 2 {
                put(plan, at, x, y, 22, 32, 36, Stone, MossRock);
            } else {
                pad(plan, at, x, y, 32, Stone, Granite);
            }
        }
    }
}

// === 6. HAMN OCH BROAR (6 st) ===

pub fn stamp_fishing_boat(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -2i32..=2 {
            if y.abs() + x.abs() <= 6 {
                put(plan, at, x, y, 2, 7, 10, Timber, DockPlank);
            }
        }
    }
    put(plan, at, 0, 0, 8, 28, 32, Timber, Linen);
}

pub fn stamp_row_boat(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -1i32..=1 {
            put(plan, at, x, y, 2, 5, 7, Timber, DockPlank);
        }
    }
}

pub fn stamp_harbor_crane(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            pad(plan, at, x, y, 34, Timber, Timber);
        }
    }
    for x in 1i32..=5 {
        put(plan, at, x, 0, 28, 32, 34, Timber, Timber);
    }
    put(plan, at, 5, 0, 12, 18, 20, BarrelStave, DockPlank);
}

pub fn stamp_stone_jetty(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -6i32..=6 {
        for x in -2i32..=2 {
            pad(plan, at, x, y, 6, Stone, Limestone);
        }
    }
}

pub fn stamp_timber_bridge_small(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -5i32..=5 {
            let arch = (6 - x.abs()).max(0) as u8;
            let rail = y.abs() == 2;
            let top = 6 + arch + if rail { 4 } else { 0 };
            put(plan, at, x, y, 2, top - 1, top, Timber, if rail { Timber } else { DockPlank });
        }
    }
}

pub fn stamp_lighthouse_small(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -3i32..=3 {
        for x in -3i32..=3 {
            if x * x + y * y <= 10 {
                pad(plan, at, x, y, 56, Limestone, Stone);
            }
        }
    }
    put(plan, at, 0, 0, 56, 62, 64, AmberGlass, Flame);
}
