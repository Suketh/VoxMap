use super::Surface;
use std::f32::consts::TAU;

/// Baked once into the material atlas. Long, broken wave fronts on open water
/// and shorter, crossing ripples on rivers have different reflective profiles.
pub(super) fn relief(surface: Surface, u: f32, v: f32) -> f32 {
    let wave = |phase: f32| (TAU * phase).sin();
    let bend = wave(u + v) * 0.18 + wave(2. * u - v) * 0.09;
    let swell = wave(2. * u + 3. * v + bend);
    let breeze = 0.5 + 0.5 * wave(u - 2. * v + 0.22 * swell);
    let (front, flash) = if surface == Surface::OpenWater {
        (wave(u + 6. * v + 0.28 * swell), 35.)
    } else {
        (wave(2. * u + 9. * v + bend + 0.12 * wave(4. * u + v)), 28.)
    };
    let cross = wave(5. * u - 3. * v + bend);
    let glint = ((front + 0.24 * cross - 0.63) * 2.1).clamp(0., 1.);
    8.5 * swell + 5. * front + 2. * cross + flash * (glint * glint * breeze - 0.065)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_fronts_tile_and_keep_their_average_when_minified() {
        for surface in [Surface::ShallowWater, Surface::OpenWater] {
            let mut sum = 0.;
            for y in 0..64 {
                for x in 0..64 {
                    let (u, v) = (x as f32 / 64., y as f32 / 64.);
                    let here = relief(surface, u, v);
                    sum += here;
                    assert!((here - relief(surface, u + 1., v - 1.)).abs() < 0.005);
                }
            }
            assert!((sum / 4096.).abs() < 2.);
        }
    }
}
