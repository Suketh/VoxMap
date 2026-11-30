use crate::{
    building::{self, Material},
    import::Terrain,
    view::Camera,
    world::{World, MAX_HEIGHT},
};
use eframe::egui::{self, pos2, vec2, Color32, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy)]
enum Effect {
    Ember,
    Flame,
    Surf(Vec2),
}
pub struct Emitter {
    at: Pos2,
    scale: f32,
    phase: f32,
    kind: Effect,
}

// Find emitters only when the visible geometry changes. Repainting particles does
// not rebuild the terrain mesh or add simulated objects to the saved world.
pub fn visible(r: Rect, cam: Camera, w: &World) -> Vec<Emitter> {
    let mut out = Vec::new();
    if !cam.voxel || cam.scale < 18. {
        return out;
    }
    let imported = w.base.imported.as_ref();
    if w.build.cells().is_empty()
        && imported.is_none_or(|m| {
            !m.present
                .iter()
                .any(|k| matches!(k, Terrain::Fire | Terrain::Lava | Terrain::Beach))
        })
    {
        return out;
    }
    let mut bounds = Rect::NOTHING;
    for corner in [
        r.left_top(),
        r.right_top(),
        r.left_bottom(),
        r.right_bottom(),
    ] {
        for z in [0., f32::from(MAX_HEIGHT) + 16.] {
            bounds.extend_with(cam.plane(r, corner, z));
        }
    }
    let stride = (40. / cam.scale).ceil().max(1.) as i32;
    let first = |v: f32| (v.max(0.) as i32 / stride) * stride;
    for y in (first(bounds.top())..(bounds.bottom().ceil() as i32).min(w.base.level.h as i32))
        .step_by(stride as usize)
    {
        for x in (first(bounds.left())..(bounds.right().ceil() as i32).min(w.base.level.w as i32))
            .step_by(stride as usize)
        {
            let mut xy = pos2(x as f32 + 0.5, y as f32 + 0.5);
            let seed = building::noise(x, y);
            let cell = w.cell(x, y);
            let tile = cell.biome.or_else(|| imported.and_then(|m| m.at(x, y)));
            let effect = if let Some(column) = w.build.get(4, (x, y)) {
                if !matches!(column.cap, Material::Flame | Material::Lava) {
                    continue;
                }
                let target = (0..256).find_map(|i| {
                    let p = (16 * x + i % 16, 16 * y + i / 16);
                    w.build.get(0, p).filter(|c| c.cap == column.cap).map(|_| p)
                });
                let Some(p) = target else { continue };
                let (wx, wy) = building::center(p);
                xy = pos2(wx, wy);
                if column.cap == Material::Flame {
                    Effect::Flame
                } else {
                    Effect::Ember
                }
            } else if !cell.lake && tile == Some(Terrain::Fire) {
                Effect::Flame
            } else if !cell.lake && tile == Some(Terrain::Lava) && seed.is_multiple_of(3) {
                Effect::Ember
            } else if tile == Some(Terrain::Beach) && !cell.lake {
                let Some((dx, dy)) =
                    [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .into_iter()
                        .find(|&(dx, dy)| {
                            imported
                                .and_then(|m| m.at(x + dx, y + dy))
                                .is_some_and(|kind| {
                                    matches!(kind, Terrain::Sea | Terrain::Lake | Terrain::River)
                                })
                                && {
                                    let neighbor = w.cell(x + dx, y + dy);
                                    !neighbor.land() || neighbor.lake
                                }
                        })
                else {
                    continue;
                };
                xy += vec2(dx as f32, dy as f32) * 0.58;
                let tangent = cam.project(r, xy.x + dy as f32, xy.y - dx as f32, 0.)
                    - cam.project(r, xy.x, xy.y, 0.);
                Effect::Surf(tangent)
            } else {
                continue;
            };
            let z = cam.display_height(xy, w);
            let at = cam.project(r, xy.x, xy.y, z);
            if !r.contains(at) {
                continue;
            }
            let (_, front) = cam.pick(r, at, w);
            if front > z + 0.65 {
                continue;
            }
            out.push(Emitter {
                at,
                scale: cam.scale,
                phase: (seed % 991) as f32 / 991.,
                kind: effect,
            });
            if out.len() >= 320 {
                return out;
            }
        }
    }
    out
}

pub fn paint(p: &Painter, emitters: &[Emitter], time: f64) {
    if emitters.is_empty() {
        return;
    }
    let time = (time % 3600.) as f32;
    for e in emitters {
        let cycle = (time * 0.56 + e.phase).fract();
        let size = e.scale;
        match e.kind {
            Effect::Surf(tangent) => {
                let alpha = (96. * (std::f32::consts::PI * cycle).sin()) as u8;
                let at = e.at + vec2(0., (cycle - 0.5) * size * 0.05);
                p.line_segment(
                    [at - tangent * 0.28, at + tangent * 0.28],
                    Stroke::new(
                        (size * 0.015).clamp(1., 2.8),
                        Color32::from_rgba_unmultiplied(221, 244, 231, alpha),
                    ),
                );
            }
            Effect::Ember | Effect::Flame => {
                let flicker = (time * 8. + e.phase * 28.).sin();
                if matches!(e.kind, Effect::Flame) {
                    let w = size * 0.10;
                    let h = size * (0.24 + 0.05 * flicker);
                    for (factor, color) in [
                        (1., Color32::from_rgb(243, 106, 36)),
                        (0.52, Color32::from_rgb(255, 213, 95)),
                    ] {
                        p.add(egui::Shape::convex_polygon(
                            vec![
                                e.at - vec2(w * factor, 0.),
                                e.at + vec2(w * 0.42 * flicker, -h) * factor,
                                e.at + vec2(w * factor, 0.),
                            ],
                            color,
                            Stroke::NONE,
                        ));
                    }
                    let smoke = e.at
                        + vec2((cycle * 2.9 + e.phase).sin() * 0.13, -0.22 - cycle * 0.7) * size;
                    p.circle_filled(
                        smoke,
                        (0.035 + cycle * 0.055) * size,
                        Color32::from_black_alpha((49. * (1. - cycle)) as u8),
                    );
                }
                let spark = e.at
                    + vec2(
                        (cycle * 4. + e.phase * 9.).sin() * 0.09,
                        -0.09 - cycle * 0.53,
                    ) * size;
                p.circle_filled(
                    spark,
                    (size * 0.014).clamp(0.8, 2.8),
                    Color32::from_rgba_unmultiplied(255, 189, 80, (210. * (1. - cycle)) as u8),
                );
            }
        }
    }
    p.ctx()
        .request_repaint_after(std::time::Duration::from_millis(65));
}
