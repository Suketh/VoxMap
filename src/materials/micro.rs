use super::Surface;
use std::f32::consts::TAU;

fn hash(x: i32, y: i32) -> f32 {
    (crate::building::noise(x, y) >> 8) as f32 / 16_777_215.
}

fn wave(phase: f32) -> f32 {
    (TAU * phase).sin()
}

/// Unlike loose gravel or turf, a course has an up and a down. These tiles
/// close at both ends and repeat without reflecting the eave or the bevel.
pub(super) fn has_courses(s: Surface) -> bool {
    matches!(
        s,
        Surface::Terracotta
            | Surface::Slate
            | Surface::Thatch
            | Surface::Stone
            | Surface::Limestone
            | Surface::Oak
            | Surface::DockPlank
    )
}

fn channels(t: f32, width: f32) -> f32 {
    (1. - t / width).clamp(0., 1.)
}

/// Low and middle frequencies of a finished surface. The high-frequency grain
/// from the raster source is added separately so it cannot impose a second bond.
pub(super) fn finish(s: Surface, u: f32, v: f32) -> f32 {
    match s {
        Surface::Slate | Surface::Terracotta => {
            let clay = s == Surface::Terracotta;
            let (cols, rows) = if clay { (12, 13) } else { (8, 14) };
            let roll = u * cols as f32;
            let course = v * rows as f32
                + if clay {
                    0.11 * wave(roll)
                } else {
                    0.07 * wave(u * 3.) + 0.045 * wave(11. * u + 2. * v)
                };
            let row = (course.floor() as i32).rem_euclid(rows);
            let along = roll
                + if clay {
                    0.
                } else {
                    0.5 * (row % 2) as f32 + 0.23 * hash(row, 38)
                };
            let tile = hash((along.floor() as i32).rem_euclid(cols), row);
            let pitch = course.rem_euclid(1.);
            let across = along.rem_euclid(1.);
            let joint = channels(across.min(1. - across), if clay { 0.10 } else { 0.053 });
            let lap = 9. * pitch - 43. * channels(pitch, 0.19) + 19. * channels(1. - pitch, 0.13);
            let crown = if clay {
                16. * wave(across - 0.15)
            } else {
                3. * across
            };
            lap + crown - 30. * joint + (tile - 0.5) * 31.
        }
        Surface::Thatch => {
            let wind = 0.13 * wave(3. * u + v) + 0.055 * wave(11. * u - v);
            let course = (5. * v + wind).rem_euclid(1.);
            let bundle = 12. * u + 0.10 * wave(3. * v + u);
            let straw = wave(69. * u + 0.62 * wave(bundle) + 0.20 * wave(u + v));
            8. * straw + 5. * wave(bundle) + 6. * course - 16. * channels(course, 0.22)
                + 9. * channels(1. - course, 0.11)
        }
        Surface::Stone | Surface::Limestone => {
            let dressed = s == Surface::Limestone;
            let (cols, rows) = if dressed { (4, 6) } else { (5, 8) };
            let roughness = if dressed { 0.038 } else { 0.14 };
            let course = v * rows as f32 + roughness * (wave(3. * u + v) + 0.4 * wave(8. * u - v));
            let row = (course.floor() as i32).rem_euclid(rows);
            let along = u * cols as f32
                + (row % 2) as f32 * 0.5
                + 0.25 * hash(row, 21)
                + 0.11 * wave(2. * u + hash(row, 17))
                + roughness * wave(u + v * 3.);
            let (a, b) = (along.rem_euclid(1.), course.rem_euclid(1.));
            let gap = (a.min(1. - a) * rows as f32 / cols as f32).min(b.min(1. - b));
            let stone = hash((along.floor() as i32).rem_euclid(cols), row);
            (stone - 0.5) * 30. - 37. * channels(gap, 0.12)
                + 13. * channels((gap - 0.14).abs(), 0.12)
        }
        Surface::Oak | Surface::DockPlank => {
            let (across, along) = if s == Surface::Oak { (u, v) } else { (v, u) };
            let plank = across * 7.;
            let phase = hash(plank.floor() as i32 % 7, 16);
            let bend = 0.18 * wave(along + phase) + 0.09 * wave(along * 3. + across);
            let board = plank.rem_euclid(1.);
            let grain = wave(across * 38. + bend + 0.16 * wave(12. * across + along));
            8. * grain + (phase - 0.5) * 25. - 27. * channels(board.min(1. - board), 0.070)
                + 8. * channels((board - 0.095).abs(), 0.07)
        }
        _ => 0.,
    }
}

/// Elongated wave fronts overlap in world space. Narrow glints merge into
/// their average as their mip level changes during a zoom.
pub(super) fn ripple(u: f32, v: f32) -> f32 {
    let swell = wave(4. * v + u + 0.24 * wave(2. * u));
    let cap = wave(13. * v + 2. * u + 0.48 * swell).max(0.);
    let patch = 0.5 + 0.5 * wave(u + 2. * v);
    4. * swell + (cap.powi(6) - 0.16) * (10. + 13. * patch)
}

pub(super) fn glass(u: f32, v: f32) -> u8 {
    // Two families of diagonal cames bind the small pieces of uneven glass.
    let (a, b) = ((5. * u + 4. * v).fract(), (5. * u - 4. * v).rem_euclid(1.));
    let seam = a.min(1. - a).min(b.min(1. - b));
    let light = 7. * wave(2. * u + v) + 14. * (1. - a) + 7. * b;
    (173. + light - 61. * channels(seam, 0.083) + 14. * channels((seam - 0.092).abs(), 0.06)) as u8
}

pub(super) fn bark(u: f32, v: f32) -> u8 {
    let furrow = 9. * u + 0.34 * wave(2. * v + 2. * u) + 0.18 * wave(4. * v - u);
    let ridge = furrow.rem_euclid(1.);
    let split = (0.45 + 0.55 * wave(3. * v + 2. * u)).max(0.);
    (180. + 9. * wave(furrow) + 8. * wave(27. * u + v + 0.22 * wave(v))
        - (16. + 25. * split) * channels(ridge.min(1. - ridge), 0.16)) as u8
}
