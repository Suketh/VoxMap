use super::Brush;
use crate::building::noise;
use eframe::egui::Pos2;

fn field(x: f32, y: f32, salt: i32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (smooth(x - ix as f32), smooth(y - iy as f32));
    let at = |dx, dy| (noise((ix + dx) ^ salt, iy + dy) >> 8) as f32 / ((1u32 << 24) - 1) as f32;
    let row = |dy| at(0, dy) * (1. - u) + at(1, dy) * u;
    row(0) * (1. - v) + row(1) * v
}

// All variation is fixed in world space. Taking the strongest contribution
// along the painted polyline gives the same crest for fast and slow drags.
pub(super) fn weight(p: Pos2, distance: f32, brush: Brush, seed: i32) -> Option<f32> {
    let d = distance / brush.radius;
    if d >= 1. {
        return None;
    }
    let scale = 1. / brush.radius.max(2.);
    let u = (p.x * 0.92 + p.y * 0.39) * scale;
    let v = (p.y * 0.92 - p.x * 0.39) * scale;
    let relief = field(u * 1.18, v * 1.18, seed ^ 0x7a9);
    let fold = 1. - (2. * field(2.7 * u + v, 1.6 * v, seed ^ 0x3c5) - 1.).abs();
    let width = 0.72 + 0.28 * fold;
    let foot = (1. - d / width).max(0.);
    // Soften the toe and the last step over the crest, while preserving the
    // steeper broken middle face. Adjacent cells cannot make sheer pin tops.
    let shoulder = foot * foot * (3. - 2. * foot);
    let flank = shoulder * (1. - (1. - foot) * (1. - brush.hardness) * 0.73);
    let crest = 0.39 + 0.53 * (relief * 1.35 - 0.15).clamp(0., 1.) + 0.08 * fold;
    (foot > 0.).then_some(flank * crest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        import::{interpret, Source, Swatch, Terrain},
        project,
        sculpt::Operation,
        view::Camera,
        world::{Stroke, World},
    };
    use eframe::egui::pos2;
    use std::sync::Arc;

    #[test]
    fn floddalen_frames_both_the_back_range_and_the_settlement() {
        use eframe::egui::{vec2, Rect};
        let (world, camera) = crate::example::Scene::Borgfors.build();
        let frame = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
        let mut subject = Rect::NOTHING;
        let width = world.base.level.w;
        for (&i, e) in &world.edits {
            if e.biome == Some(Terrain::Granite) {
                subject.extend_with(camera.project(
                    frame,
                    (i % width) as f32 + 0.5,
                    (i / width) as f32 + 0.5,
                    e.height as f32,
                ));
            }
        }
        for (&at, c) in world.build.cells() {
            let (x, y) = crate::building::center(at);
            let ground = world.surface(x, y).0;
            subject.extend_with(camera.project(frame, x, y, c.heights(ground)[2]));
        }
        assert!(
            frame.shrink(12.).contains_rect(subject),
            "subject {subject:?}, camera {camera:?}"
        );
    }

    #[test]
    fn ridge_drag_has_stable_saddles_protected_water_and_one_roundtrippable_edit() {
        let forest = [81, 132, 77, 255];
        let basalt = [73, 69, 79, 255];
        let image = image::RgbaImage::from_fn(64, 40, |x, _| {
            image::Rgba(match x {
                0..=1 => [0; 4],
                45.. => basalt,
                _ => forest,
            })
        });
        let base = interpret(
            Arc::new(Source {
                name: "Bergpasset".into(),
                original_size: [64, 40],
                image,
            }),
            vec![
                Swatch {
                    rgb: [81, 132, 77],
                    terrain: Terrain::Forest,
                },
                Swatch {
                    rgb: [73, 69, 79],
                    terrain: Terrain::Basalt,
                },
            ],
        );
        let mut world = World::new(base.clone());
        world.dab(
            &mut Stroke::default(),
            [32.5, 20.5],
            Brush {
                radius: 1.1,
                ..Brush::default()
            },
            Operation::Lake,
        );
        let lake = world.cell(32, 20);
        let before = world.edits.clone();
        let brush = Brush {
            radius: 5.5,
            strength: 36,
            hardness: 0.4,
            ..Brush::default()
        };
        let p = |x| pos2(x, 20.5);
        let tip = world.ridge_tip(p(12.5), brush).unwrap().1;
        let mut drag = Stroke::default();
        world.ridge_segment(&mut drag, p(-0.5), p(59.5), brush);
        let change = world.finish(drag).unwrap();
        let after = world.edits.clone();
        assert_eq!(world.cell(12, 20).height as f32, tip);
        assert_eq!(world.cell(12, 20).biome, Some(Terrain::Granite));
        assert_eq!(world.cell(50, 20).biome, Some(Terrain::Basalt));
        assert_eq!(world.cell(32, 20).height, lake.height);
        assert!(world.cell(32, 20).lake && !world.cell(0, 20).land());
        assert!(!world.edits.contains_key(&(10 * 64 + 12)));
        let lifts: Vec<_> = (5..30)
            .map(|x| world.cell(x, 20).height - base.level.get(x, 20).height)
            .collect();
        assert!(lifts.iter().min().unwrap() + 6 < *lifts.iter().max().unwrap());
        world.replay(&change, false);
        assert_eq!(world.edits, before);
        world.replay(&change, true);
        assert_eq!(world.edits, after);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Bergpasset.voxmap");
        project::save(&path, &world, Camera::default()).unwrap();
        let (copy, _) = project::load(&path, base).unwrap();
        assert_eq!(copy.edits, after);

        world.replay(&change, false);
        let mut fine = Stroke::default();
        for n in 0..120 {
            let start = -0.5 + n as f32 * 0.5;
            world.ridge_segment(&mut fine, p(start), p(start + 0.5), brush);
        }
        assert_eq!(world.edits, after);
    }
}
