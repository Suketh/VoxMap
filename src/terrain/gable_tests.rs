use super::*;
use crate::{building::Plan, presets::Preset};

fn covers(mesh: &Mesh, probe: Pos2) -> bool {
    let cross = |a: Pos2, b: Pos2| (b.x - a.x) * (probe.y - a.y) - (b.y - a.y) * (probe.x - a.x);
    mesh.indices.as_chunks::<3>().0.iter().any(|indices| {
        let [a, b, c] = indices.map(|index| mesh.vertices[index as usize].pos);
        let edges = [cross(a, b), cross(b, c), cross(c, a)];
        edges.iter().sum::<f32>().abs() > 1e-4
            && (edges.iter().all(|&e| e >= -1e-4) || edges.iter().all(|&e| e <= 1e-4))
    })
}

#[test]
fn gables_are_closed_behind_projecting_eaves() {
    for (preset, (x, y), edge) in [
        (Preset::TimberHall, (15, 0), 0),
        (Preset::Smithy, (-5, 5), 1),
    ] {
        let mut plan = Plan::new();
        preset.stamp(&mut plan, (0, 0), 0, 0);
        let column = |x, y| plan.get(&(x, y)).copied().flatten();
        let sample = |x, y| Sample {
            land: true,
            object: column(x, y),
            ..Default::default()
        };
        // Orthographic elevation, looking straight at the gable's outward face.
        let l = pos2(0., 0.);
        let r = pos2(4., 0.);
        let base = if edge == 0 {
            [l, l, r, r]
        } else {
            [l, r, r, l]
        };
        let visible = |x, y, probe| {
            let sample_at = sample(x, y);
            let near = [
                sample(x + 1, y),
                sample(x, y + 1),
                sample(x - 1, y),
                sample(x, y - 1),
            ];
            let c = sample_at.object.unwrap();
            let profile = roof_profile(c, x, y, column);
            let mut mesh = Mesh::default();
            Prism {
                mesh: &mut mesh,
                base,
                world: Pos2::ZERO,
                step: 1. / 16.,
                rise: 16.,
                detailed: true,
                ground_contact: [0.; 4],
            }
            .object(
                sample_at,
                near,
                c,
                (x, y, crate::building::noise(x, y)),
                1.,
                Some(profile),
            );
            covers(&mesh, probe)
        };
        let (dx, dy) = if edge == 0 { (1, 0) } else { (0, 1) };
        let wall = column(x, y).unwrap();
        let eave = column(x + dx, y + dy).unwrap();
        assert!(same_roof(wall, eave) && eave.bottom > wall.eave + 8);
        let probe = pos2(1.8, -0.5 * f32::from(wall.eave + eave.bottom));
        assert!(
            visible(x, y, probe),
            "missing {preset:?} gable below the roof"
        );
        assert!(!visible(x + dx, y + dy, probe), "solid {preset:?} overhang");
    }
}
