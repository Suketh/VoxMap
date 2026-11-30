use super::Section;
use crate::building::Material::*;

pub(super) fn fisher_cottage(x: i32, y: i32) -> Option<Section> {
    // Three granite steps meet the front gable. The path can begin at (0, 8).
    if y >= 5 {
        return (x.abs() <= 2).then(|| {
            let top = ((8 - y) * 2) as u8;
            (0, top - 1, top, Stone, Granite)
        });
    }
    // A terracotta chimney pierces the landward slope and ends in an open flue.
    if (1..=3).contains(&x) && (-4..=-2).contains(&y) {
        if (x, y) == (2, -3) {
            return Some((0, 71, 72, Tile, Coal));
        }
        return Some((0, 76, 79, Tile, Stone));
    }
    let top = (36 + (8 - x.abs()) * 4) as u8;
    if x.abs() > 6 || y < -5 {
        return Some((top - 4, top - 2, top, Timber, Slate));
    }
    let side = if y == 4 && x.abs() <= 1 {
        Door
    } else if (y == 4 && matches!(x.abs(), 4 | 5)) || (x.abs() == 6 && (-2..=0).contains(&y)) {
        Glass
    } else if x.abs() == 6 || (y == 4 && x.abs() == 2) {
        Plaster
    } else {
        DockPlank
    };
    Some((0, 35, top, side, Slate))
}

pub(super) fn timber_hall(x: i32, y: i32) -> Option<Section> {
    // A cross-gable projects through the long thatched roof over the entrance bay.
    let bay = (x - 5).abs();
    let in_bay = bay <= 5 && (0..=8).contains(&y);
    if y.abs() <= 6 || in_bay {
        let main_ridge = 54 + (6 - y.abs()) * 6;
        let porch_ridge = 55 + (5 - bay) * 7;
        let top = if in_bay {
            main_ridge.max(porch_ridge)
        } else {
            main_ridge
        } as u8;
        let porch_wall = bay <= 4 && (0..=8).contains(&y);
        let braced_bay = (-15..=-8).contains(&x) && y == 6;
        let wall = (x.abs() <= 15 && y.abs() <= 5) || porch_wall || braced_bay;
        if (-9..=-7).contains(&x) && (-2..=0).contains(&y) {
            let rim = x == -9 || x == -7 || y != -1;
            return Some((
                0,
                top,
                if rim { 109 } else { 106 },
                Limestone,
                if rim { Stone } else { Coal },
            ));
        }
        if !wall {
            return Some((top - 7, top - 3, top, Timber, Thatch));
        }
        let side = if y == 8 && (4..=6).contains(&x) {
            Door
        } else if (matches!(y, -5 | 5) && matches!(x, -12 | -11 | -5 | -4 | 10 | 11))
            || (x.abs() == 15 && y.abs() <= 1)
        {
            Glass
        } else if x.abs() == 15 || matches!(x, -8 | -1 | 1 | 9 | 13) || (porch_wall && bay == 4) {
            Timber
        } else {
            Plaster
        };
        return Some((0, 51, top, side, Thatch));
    }
    // A raised diagonal timber crosses the plaster between two full-height posts.
    if y == 7 && (-15..=-8).contains(&x) {
        if matches!(x, -15 | -8) {
            return Some((0, 49, 51, Timber, Timber));
        }
        let bottom = (12 + (x + 14) * 6) as u8;
        return Some((bottom, bottom + 6, bottom + 7, Timber, Timber));
    }
    if (9..=11).contains(&y) && bay <= 3 {
        let height = (12 - y) as u8 * 3;
        return Some((0, height - 1, height, Limestone, Granite));
    }
    // Deep planters run under two bays of the southern facade.
    if (7..=8).contains(&y) && ((-14..=-4).contains(&x) || (11..=14).contains(&x)) {
        let end = matches!(x, -14 | -4 | 11 | 14);
        let (height, cap) = if end {
            (8, Timber)
        } else {
            (10 + x.rem_euclid(3) as u8, Leaf)
        };
        return Some((0, 7, height, DockPlank, cap));
    }
    None
}

pub(super) fn smithy(x: i32, y: i32) -> Option<Section> {
    // A battered masonry chimney narrows above the roof and ends in a hollow lip.
    if (-4..=0).contains(&x) && (-7..=-3).contains(&y) {
        let rim = (-3..=-1).contains(&x) && (-6..=-4).contains(&y);
        let (top, cap) = if x == -2 && y == -5 {
            (92, Coal)
        } else if rim {
            (99, Basalt)
        } else {
            (72, Stone)
        };
        return Some((0, top - 4, top, Mortar, cap));
    }
    if (-12..=2).contains(&x) && (-7..=6).contains(&y) {
        let ridge = (x + 5).abs();
        let top = (44 + (7 - ridge) * 4) as u8;
        let doorway = y == 6 && (-8..=-6).contains(&x);
        let eaves = ridge == 7 || y == -7 || (y == 6 && !doorway);
        if eaves {
            return Some((top - 5, top - 2, top, Timber, Slate));
        }
        let side = if doorway {
            Door
        } else if y == 5 && (-3..=-2).contains(&x) {
            Glass
        } else if matches!(x, -11 | -5 | 1) {
            Timber
        } else {
            Limestone
        };
        return Some((0, 41, top, side, Slate));
    }
    // The lean-to is open on three sides, with two oak posts under its lower edge.
    if (3..=12).contains(&x) && (-6..=2).contains(&y) {
        let top = (51 - (x - 2) * 2) as u8;
        let post = x == 11 && matches!(y, -5 | 1);
        return Some((
            if post { 0 } else { top - 4 },
            top - 2,
            top,
            Timber,
            DockPlank,
        ));
    }
    // The iron head and projecting horn sit on a wider oak stump outside the eaves.
    if (4..=11).contains(&x) && (4..=6).contains(&y) {
        return match x {
            5..=8 => Some((0, 13, 18, Timber, Basalt)),
            4 | 9 => Some((14, 15, 18, Basalt, Basalt)),
            _ if y == 5 => Some((15, 16, 17, Basalt, Basalt)),
            _ => None,
        };
    }
    if (-9..=-5).contains(&x) && (7..=8).contains(&y) {
        let height = if y == 7 { 6 } else { 3 };
        return Some((0, height - 1, height, Stone, Gravel));
    }
    None
}
