use crate::{building::Material, presets::Preset};

pub(super) fn section(preset: Preset, x: i32, y: i32) -> Option<(u8, u8, u8, Material, Material)> {
    use Material::*;
    match preset {
        Preset::WattleFence => {
            if y == 0 && x % 4 == 0 {
                let height = if x.abs() == 8 { 20 } else { 18 };
                Some((0, height - 2, height, Timber, DockPlank))
            } else if y == 0 {
                Some((2, 13, 15, Wicker, Wicker))
            } else if x.abs() == 8 {
                Some((0, 3, 5, MossRock, MossRock))
            } else {
                None
            }
        }
        Preset::ReedBed => {
            // Three uneven clumps with open ground between the tallest seed heads.
            let d = [(-3, -1), (2, -2), (1, 2)]
                .map(|(cx, cy)| (x - cx).pow(2) + (y - cy).pow(2))
                .into_iter()
                .min()?;
            let seed = crate::building::noise(x + 13, y + 29);
            if d > 8 || (d > 1 && seed % 5 < 3) {
                return None;
            }
            let height = (18 - 2 * d + (seed % 9) as i32) as u8;
            if d == 0 {
                Some((0, height + 7, height + 12, Juniper, BarrelStave))
            } else {
                Some((
                    0,
                    height - 2,
                    height,
                    Juniper,
                    if seed.is_multiple_of(9) { Crop } else { Birch },
                ))
            }
        }
        _ => None,
    }
}
