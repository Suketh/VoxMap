use super::{pitched, roof_profile, Camera, Mesh, Prism, Sample};
use crate::{building::Plan, presets::Preset};
use eframe::egui::{pos2, Pos2, Rect};

/// Build at full cell resolution, then frame the projected silhouette. This keeps
/// both small reeds and bridges legible in the same library panel.
pub fn mesh(preset: Preset, turn: i32, rect: Rect) -> Mesh {
    let mut plan = Plan::new();
    preset.stamp(&mut plan, (0, 0), turn, 0);
    let mut cells: Vec<_> = plan.keys().copied().collect();
    cells.sort_unstable_by_key(|&(x, y)| (y, x));
    let column = |x, y| {
        plan.get(&(x, y)).copied().flatten().map(|mut c| {
            c.owner = 1;
            c
        })
    };
    let sample = |x, y| Sample {
        object: column(x, y),
        ..Sample::default()
    };
    let cam = Camera {
        center: [0.; 2],
        scale: 128.,
        voxel: true,
        ..Camera::default()
    };
    let origin = Rect::from_min_max(Pos2::ZERO, Pos2::ZERO);
    let step = 1. / crate::building::SUB as f32;
    let mut mesh = Mesh::default();
    for (x, y) in cells {
        let Some(c) = column(x, y) else { continue };
        let world = pos2(x as f32 * step, y as f32 * step);
        let base = [(0., 0.), (step, 0.), (step, step), (0., step)]
            .map(|(dx, dy)| cam.project(origin, world.x + dx, world.y + dy, 0.));
        let neighbors = [
            sample(x + 1, y),
            sample(x, y + 1),
            sample(x - 1, y),
            sample(x, y - 1),
        ];
        let profile = pitched(c, 0).then(|| roof_profile(c, x, y, column));
        Prism {
            mesh: &mut mesh,
            base,
            world,
            step,
            rise: cam.scale * cam.relief(),
            detailed: true,
            ground_contact: [0.; 4],
        }
        .object(
            sample(x, y),
            neighbors,
            c,
            (x, y, crate::building::noise(x, y)),
            1.,
            profile,
        );
    }
    let bounds = mesh.calc_bounds();
    if bounds.is_positive() {
        let scale = (rect.width() / bounds.width()).min(rect.height() / bounds.height());
        for vertex in &mut mesh.vertices {
            vertex.pos = rect.center() + (vertex.pos - bounds.center()) * scale;
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    #[test]
    fn every_library_rotation_fits_its_panel_and_uses_the_material_atlas() {
        let frame = Rect::from_min_size(pos2(21., 304.), vec2(168., 94.));
        for (_, group) in Preset::GROUPS {
            for &preset in group {
                for turn in 0..4 {
                    let mesh = mesh(preset, turn, frame);
                    let bounds = mesh.calc_bounds();
                    assert!(mesh.is_valid() && bounds.is_positive(), "{preset:?}");
                    assert!(frame.expand(0.001).contains_rect(bounds), "{preset:?}");
                    assert!(mesh.vertices.iter().all(|v| v.uv.is_finite()), "{preset:?}");
                    assert!(mesh.vertices.iter().any(|v| v.uv.x > 0.02), "{preset:?}");
                }
            }
        }
    }
}
