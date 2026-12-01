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

// Erosion exposes bands in a tilted bed. The fold moves several world cells
// before changing direction, so a single band crosses multiple voxel faces.
// The two fracture families cut across the beds at different inclinations.
struct Outcrop {
    bed: f32,
    joint: f32,
    lip: f32,
    drift: f32,
}

fn outcrop(pos: Pos2, height: f32, footprint: f32) -> Outcrop {
    let fold = (0.25 * pos.x + 0.19 * pos.y).sin() + 0.55 * (0.12 * pos.y - 0.31 * pos.x).cos();
    let bedding = 0.38 * height + 0.51 * pos.x - 0.36 * pos.y + 1.65 * fold;
    let course = bedding.sin();
    let fracture = |phase: f32, sharpness: f32| (1. - sharpness * phase.sin().abs()).max(0.);
    let cleft = fracture(
        0.91 * pos.x + 0.38 * pos.y + 0.055 * height + 1.2 * fold,
        2.8,
    );
    let cross = fracture(0.31 * pos.x - 0.73 * pos.y - 0.08 * height + fold, 3.8);
    // Narrow lips and joints disappear first as the terrain pyramid coarsens.
    let fine = (1. - (footprint - 0.5) * 0.45).clamp(0., 1.);
    let broad = (1. - (footprint - 1.) * 0.16).clamp(0., 1.);
    Outcrop {
        bed: course * broad,
        joint: fine * cleft.max(0.65 * cross) * (0.74 - 0.26 * course),
        lip: fine * (1. - (course - 0.55).abs() * 3.1).max(0.) * (0.6 + 0.25 * fold),
        drift: fold,
    }
}

/// Terrain colours in the map pyramid already include cartographic hillshade.
/// Establish a rock albedo here so the voxel lighting doesn't shade it twice.
pub(super) fn exposed(
    sample: Sample,
    ground: Surface,
    pos: Pos2,
    dx: f32,
    dy: f32,
    footprint: f32,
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
    let outcrop = outcrop(pos, sample.z, footprint);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    // World-space aspect: exposed, warm mineral on the sunny facets and
    // cooler, damp stone on the lee. A vertical joint stays darker until snow fills it.
    let aspect = (dx * 0.82 - dy * 0.45) / (1. + slope_sq).sqrt();
    // Olive lichen follows sheltered granite shelves below the snow line.
    // Steep, fresh cuts and the other geological materials keep their own hue.
    let lichen = if face == Surface::Granite {
        let shelf = (1. - slope / 1.65).clamp(0., 1.);
        let low = ((39. - sample.z) / 13.).clamp(0., 1.);
        low * shelf * (0.32 - 0.43 * outcrop.bed + 0.2 * outcrop.joint).clamp(0., 0.65)
    } else {
        0.
    };
    let rock_rgb: [u8; 3] = std::array::from_fn(|i| {
        let mineral = base[i] - [13., 11., 9.][i]
            + [17., 13., 9.][i] * outcrop.bed
            + [28., 23., 15.][i] * outcrop.lip
            - [53., 45., 33.][i] * outcrop.joint
            + [25., 11., -7.][i] * aspect;
        let weathered = mix(mineral, [96., 111., 80.][i], lichen);
        mix(f32::from(sample.rgb[i]), weathered, exposure * 0.96) as u8
    });
    let snow = if ground == Surface::Snow {
        1.
    } else if face == Surface::Granite {
        // Wind-scoured cliffs expose rock below the snow on shelves and summits.
        let line = if upland { 54. } else { 37. } + 3.1 * outcrop.drift;
        ((sample.z - line) / 10. - 0.42 * slope - 0.21 * aspect + 0.25 * outcrop.joint)
            .clamp(0., 1.)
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
        face_rgb: snow_tint(snow * (0.80 - 0.40 * (slope / 1.6).min(1.))),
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
    let rock = exposed(s, s.ground_skin(true), pos, dx, dy, 1.)?;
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
    fn distant_bedding_keeps_its_direction_after_fine_joints_fade() {
        let mut joints = 0;
        let mut bed_min = 1.0_f32;
        let mut bed_max = -1.0_f32;
        for x in 0..48 {
            let p = pos2(x as f32 * 0.41, 12.3);
            let near = outcrop(p, 32., 0.25);
            let mid = outcrop(p, 32., 3.);
            let far = outcrop(p, 32., 8.);
            joints += usize::from(near.joint > 0.35);
            assert_eq!(mid.joint, 0.);
            assert_eq!(mid.lip, 0.);
            assert_eq!(mid.bed.signum(), near.bed.signum());
            assert_eq!(far.bed, 0.);
            bed_min = bed_min.min(mid.bed);
            bed_max = bed_max.max(mid.bed);
        }
        assert!(joints > 0);
        assert!(bed_min < -0.5 && bed_max > 0.5);
    }

    #[test]
    fn snow_settles_on_high_shelves_and_low_flat_fields_keep_their_material() {
        let surface = |terrain, height, slope| {
            let s = Sample {
                kind: Some(terrain),
                rgb: [130, 140, 133],
                z: height,
                ..Default::default()
            };
            exposed(s, s.ground_skin(true), pos2(0., 0.), slope, 0., 1.)
        };
        assert!(surface(Terrain::Granite, 51., 0.).unwrap().top == Surface::Snow);
        assert!(surface(Terrain::Granite, 51., 2.3).unwrap().top == Surface::Granite);
        assert!(surface(Terrain::Sandstone, 51., 0.).unwrap().top == Surface::Sandstone);
        assert!(surface(Terrain::Forest, 14., 0.).is_none());
    }
}
