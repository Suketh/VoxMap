use super::{Sample, Surface};
use crate::import::Terrain;
use eframe::egui::Pos2;

pub(super) struct Rock {
    pub face: Surface,
    pub face_rgb: [u8; 3],
    pub top: Surface,
    pub top_rgb: [u8; 3],
    pub exposure: f32,
}

/// Terrain colours in the map pyramid already include cartographic hillshade.
/// Establish a rock albedo here so the voxel lighting doesn't shade it twice.
pub(super) fn exposed(
    sample: Sample,
    ground: Surface,
    pos: Pos2,
    dx: f32,
    dy: f32,
) -> Option<Rock> {
    if sample.lake || ground == Surface::Plain {
        return None;
    }
    let slope_sq = dx * dx + dy * dy;
    let upland =
        sample.natural_upland && matches!(sample.kind, Some(Terrain::Plain | Terrain::Mountain));
    if upland && (sample.z <= 30. || sample.ice) {
        return None;
    }
    let (face, base, green_slope) = match sample.kind {
        _ if upland => (Surface::Granite, [151., 157., 145.], true),
        Some(Terrain::Granite | Terrain::Mountain) => (Surface::Granite, [150., 159., 157.], false),
        Some(Terrain::Basalt) => (Surface::Basalt, [103., 106., 112.], false),
        Some(Terrain::Sandstone) => (Surface::Sandstone, [184., 148., 110.], false),
        Some(Terrain::Forest | Terrain::Tree | Terrain::Taiga | Terrain::Hill | Terrain::Plain)
        | None
            if slope_sq > 0.06 && sample.z > 15. && !sample.ice && sample.sediment.is_none() =>
        {
            (Surface::Granite, [143., 154., 144.], true)
        }
        _ => return None,
    };
    let slope = slope_sq.sqrt();
    let exposure = if upland {
        let height = ((sample.z - 30.) / 28.).clamp(0., 1.);
        height * height * (3. - 2. * height) * (0.72 + 0.28 * slope.min(1.))
    } else if green_slope {
        ((sample.z - 15.) / 9.).clamp(0., 1.) * ((slope - 0.24) / 0.85).clamp(0., 1.)
    } else {
        ((sample.z - 18.) / 20. + 0.52 * slope).clamp(0., 1.)
    };
    if exposure == 0. && ground != Surface::Snow {
        return None;
    }
    // Bedding cuts across the cliff at a shallow angle. Broad changes in the
    // outcrop are still legible when the finer material texture is minified.
    let shift = (pos.x * 0.34 - pos.y * 0.20).sin();
    let band = (sample.z * 0.89 + pos.x * 0.46 + pos.y * 0.22 + shift * 1.7).sin();
    let grain = (sample.z * 0.24 + pos.y * 0.65 - pos.x * 0.36).cos();
    let vein = 8. * band + 6. * grain + 12. * ((band - 0.55) / 0.45).clamp(0., 1.);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let sky = (dy * 0.36 - dx * 0.64).clamp(-1., 1.);
    let rock_rgb: [u8; 3] = std::array::from_fn(|i| {
        mix(
            f32::from(sample.rgb[i]),
            base[i] + vein + [-6., 0., 8.][i] * sky,
            exposure * 0.96,
        ) as u8
    });
    let snow = if ground == Surface::Snow {
        1.
    } else if face == Surface::Granite {
        // Wind-scoured cliffs expose rock below the snow on shelves and summits.
        let line = if upland { 54. } else { 36. } + 4.0 * shift + 2.5 * grain;
        ((sample.z - line) / 12. - 0.36 * slope + 0.15 * (dy - dx).clamp(-1., 1.)).clamp(0., 1.)
    } else {
        0.
    };
    let snow_tint =
        |t| std::array::from_fn(|i| mix(f32::from(rock_rgb[i]), [222., 232., 232.][i], t) as u8);
    let stone = if green_slope && exposure < 0.45 {
        ground
    } else {
        face
    };
    Some(Rock {
        face: stone,
        face_rgb: snow_tint(snow * 0.40),
        top: if snow > 0.58 { Surface::Snow } else { stone },
        top_rgb: snow_tint(snow),
        exposure,
    })
}

/// Orthographic relief uses the same exposed stone and snow as the voxel view.
/// Recover the stone's albedo before applying one directional hillshade.
pub(crate) fn map_rock(
    world: &crate::world::World,
    kind: Option<Terrain>,
    rgb: [u8; 3],
    pos: Pos2,
    height: f32,
) -> Option<(Surface, [u8; 3])> {
    let (x, y) = (pos.x.floor() as i32, pos.y.floor() as i32);
    let upland = world.base.seed.is_some()
        && height > 30.
        && world.cell(x, y).biome.is_none()
        && matches!(kind, Some(Terrain::Plain | Terrain::Mountain));
    if !upland
        && !matches!(
            kind,
            Some(Terrain::Mountain | Terrain::Granite | Terrain::Basalt | Terrain::Sandstone)
        )
    {
        return None;
    }
    let s = Sample {
        kind,
        rgb,
        z: height,
        natural_upland: upland,
        ..Default::default()
    };
    let elevation = |x, y| {
        let c = world.cell(x, y);
        if c.land() {
            f32::from(c.height)
        } else {
            height
        }
    };
    let dx = (elevation(x + 1, y) - elevation(x - 1, y)) * 0.125;
    let dy = (elevation(x, y + 1) - elevation(x, y - 1)) * 0.125;
    let rock = exposed(s, s.ground_skin(true), pos, dx, dy)?;
    let sun = (0.75 + 0.60 * dx - 0.33 * dy) / (1. + dx * dx + dy * dy).sqrt();
    let light = 0.78 + 0.32 * sun.clamp(-0.28, 1.);
    Some((
        rock.top,
        rock.top_rgb.map(|v| (f32::from(v) * light).round() as u8),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn snow_settles_on_high_shelves_and_low_flat_fields_keep_their_material() {
        let surface = |terrain, height, slope| {
            let s = Sample {
                kind: Some(terrain),
                rgb: [130, 140, 133],
                z: height,
                ..Default::default()
            };
            exposed(s, s.ground_skin(true), pos2(0., 0.), slope, 0.)
        };
        assert!(surface(Terrain::Granite, 51., 0.).unwrap().top == Surface::Snow);
        assert!(surface(Terrain::Granite, 51., 2.3).unwrap().top == Surface::Granite);
        assert!(surface(Terrain::Sandstone, 51., 0.).unwrap().top == Surface::Sandstone);
        assert!(surface(Terrain::Forest, 14., 0.).is_none());
    }
}
