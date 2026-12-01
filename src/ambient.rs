use crate::{
    building::{self, Material},
    import::Terrain,
    view::Camera,
    world::{World, MAX_HEIGHT},
};
use eframe::egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy)]
enum Effect {
    Ember,
    Flame,
    Surf(Vec2),
    Fish,
    Whale,
    PolarBear,
    Deer(bool),
    Bird(bool),
    /// Wood smoke rising from a chimney, in the style's colour.
    Smoke([u8; 3]),
    /// Warm light around a lantern, hearth or campfire, stronger in darkness.
    Glow { dark: f32 },
    /// A villager walking to `at + to` and back, in clothes of this colour.
    Walker {
        to: Vec2,
        clothes: [u8; 3],
    },
}
pub struct Emitter {
    at: Pos2,
    scale: f32,
    phase: f32,
    kind: Effect,
}

// Find emitters only when the visible geometry changes. Repainting particles does
// not rebuild the terrain mesh or add simulated objects to the saved world.
#[cfg(test)]
pub fn visible(r: Rect, cam: Camera, w: &World) -> Vec<Emitter> {
    visible_with_wildlife(r, cam, w, true)
}

pub fn visible_with_wildlife(r: Rect, cam: Camera, w: &World, wildlife: bool) -> Vec<Emitter> {
    let mut out = Vec::new();
    if !cam.voxel || cam.scale < 10. {
        return out;
    }
    let imported = w.base.imported.as_ref();
    if !wildlife
        && w.build.cells().is_empty()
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
    village_life(r, cam, w, bounds, &mut out);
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
                if column.cap != Material::Lava {
                    continue;
                }
                let target = (0..256).find_map(|i| {
                    let p = (16 * x + i % 16, 16 * y + i / 16);
                    w.build.get(0, p).filter(|c| c.cap == column.cap).map(|_| p)
                });
                let Some(p) = target else { continue };
                let (wx, wy) = building::center(p);
                xy = pos2(wx, wy);
                Effect::Ember
            } else if cam.scale >= 18. && !cell.lake && tile == Some(Terrain::Fire) {
                Effect::Flame
            } else if cam.scale >= 18.
                && !cell.lake
                && tile == Some(Terrain::Lava)
                && seed.is_multiple_of(3)
            {
                Effect::Ember
            } else if cam.scale >= 18. && tile == Some(Terrain::Beach) && !cell.lake {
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
            } else if wildlife {
                let open_sea = !cell.land()
                    && !cell.lake
                    && [(-3, 0), (3, 0), (0, -3), (0, 3)]
                        .into_iter()
                        .all(|(dx, dy)| !w.cell(x + dx, y + dy).land());
                let snow_or_north = cell.land()
                    && !cell.lake
                    && ((cell.rgb[0] > 185 && cell.rgb[1] > 185 && cell.rgb[2] > 190)
                        || (tile == Some(Terrain::Taiga) && y < w.base.level.h as i32 / 3));
                let meadow = cell.land()
                    && !cell.lake
                    && (matches!(tile, Some(Terrain::Plain | Terrain::Crops))
                        || (tile.is_none() && cell.rgb[1] > cell.rgb[0]));
                if open_sea && seed.is_multiple_of(193) {
                    Effect::Whale
                } else if cam.scale >= 14.
                    && (cell.lake || matches!(tile, Some(Terrain::Lake | Terrain::River)))
                    && seed.is_multiple_of(37)
                {
                    Effect::Fish
                } else if cam.scale >= 14. && snow_or_north && seed.is_multiple_of(67) {
                    Effect::PolarBear
                } else if cam.scale >= 16. && meadow && seed.is_multiple_of(53) {
                    Effect::Deer(seed.is_multiple_of(2))
                } else if (matches!(tile, Some(Terrain::Forest | Terrain::Beach)) || open_sea)
                    && seed.is_multiple_of(79)
                {
                    Effect::Bird(open_sea || tile == Some(Terrain::Beach))
                } else {
                    continue;
                }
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

/// What makes a village feel lived in, as its style package describes it:
/// smoke from chimneys, light from lanterns and forges, people on the streets.
fn village_life(r: Rect, cam: Camera, w: &World, bounds: Rect, out: &mut Vec<Emitter>) {
    use crate::style::BiomeStyle;
    if cam.scale < 14. || w.build.cells().is_empty() {
        return;
    }
    let sub = building::SUB as f32;
    let seen = |xy: Pos2, z: f32| {
        let at = cam.project(r, xy.x, xy.y, z);
        r.contains(at) && cam.pick(r, at, w).1 <= z + 0.65
    };
    let push = |out: &mut Vec<Emitter>, xy: Pos2, z: f32, seed: u32, kind: Effect| {
        let at = cam.project(r, xy.x, xy.y, z);
        if !r.contains(at) {
            return;
        }
        let (_, front) = cam.pick(r, at, w);
        if front > z + 0.65 {
            return;
        }
        out.push(Emitter {
            at,
            scale: cam.scale,
            phase: (seed % 991) as f32 / 991.,
            kind,
        });
    };
    let masonry = |m: Material| {
        matches!(
            m,
            Material::Stone
                | Material::Mortar
                | Material::Sandstone
                | Material::Limestone
                | Material::Granite
        )
    };
    let mut homes = Vec::new();
    for h in w.houses.values() {
        let c = h.center();
        let at = pos2(c.0 as f32 / sub, c.1 as f32 / sub);
        homes.push((at, h.style));
        if !bounds.contains(at)
            || h.canopy.is_some()
            || h.preset.is_some_and(|p| !p.is_building() || p.spans_water())
        {
            continue;
        }
        let warmth = BiomeStyle::of(h.style).warmth;
        let seed = building::noise(h.id as i32, 7177);
        if (seed % 1000) as f32 / 1000. >= warmth.smoke {
            continue;
        }
        // The chimney is the tallest masonry column, standing clear of the roof.
        let mut roof = 0u8;
        let mut chimney: Option<(building::Spot, building::Column)> = None;
        for q in h.cells() {
            let Some(col) = w.build.get(0, q) else {
                continue;
            };
            if masonry(col.cap) {
                if chimney.is_none_or(|(_, best)| col.top > best.top) {
                    chimney = Some((q, col));
                }
            } else {
                roof = roof.max(col.top);
            }
        }
        if let Some((q, col)) = chimney.filter(|(_, c)| c.top >= roof.saturating_add(3)) {
            let (x, y) = building::center(q);
            let top = col.heights(w.surface(x, y).0)[2];
            push(out, pos2(x, y), top, seed, Effect::Smoke(warmth.smoke_rgb));
        }
    }
    let style_near = |at: Pos2| {
        homes
            .iter()
            .filter(|(h, _)| h.distance(at) < 8.)
            .min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)))
            .map(|h| h.1)
    };
    // Eldar, lyktor och ässjor: mjukt varmt sken och naturlig låga.
    let mut lights = 0;
    for (&q, col) in w.build.cells() {
        if col.cap != Material::Flame || lights >= 256 {
            continue;
        }
        let (x, y) = building::center(q);
        if !bounds.contains(pos2(x, y)) {
            continue;
        }
        let dark = w.darkness_at(x);
        let top = col.heights(w.surface(x, y).0)[2];
        let seed = building::noise(q.0, q.1);
        push(out, pos2(x, y), top, seed, Effect::Glow { dark });
        push(out, pos2(x, y), top, seed, Effect::Flame);
        lights += 1;
    }
    if cam.scale < 24. {
        return;
    }
    // Villagers stroll short stretches of street, where the gravel is still there.
    let gravel = |q: [f32; 2]| {
        w.build
            .get(0, (q[0].round() as i32, q[1].round() as i32))
            .is_some_and(|c| c.is_path())
    };
    let mut walkers = 0;
    for (k, road) in w.roads.iter().enumerate() {
        let line = road.line();
        let tile = |q: [f32; 2]| pos2((q[0] + 0.5) / sub, (q[1] + 0.5) / sub);
        if !line.iter().any(|&q| bounds.contains(tile(q))) {
            continue;
        }
        let Some(style) =
            style_near(tile(line[0])).or_else(|| style_near(tile(line[line.len() - 1])))
        else {
            continue;
        };
        let warmth = BiomeStyle::of(style).warmth;
        let spacing = 100. / warmth.walkers;
        let stroll = 10.;
        // Walk the line, dropping a villager every `spacing` cells.
        let mut travelled = 0.;
        let mut next = spacing * 0.5;
        for (i, seg) in line.windows(2).enumerate() {
            let (a, b) = (seg[0], seg[1]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            while next < travelled + len {
                let t = (next - travelled) / len;
                let seed = building::noise(k as i32 * 131 + i as i32, next as i32);
                let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
                let side = ((seed >> 4) % 3) as f32 - 1.;
                let off = [
                    -dir[1] * side * road.width * 0.25,
                    dir[0] * side * road.width * 0.25,
                ];
                let from = [
                    a[0] + (b[0] - a[0]) * t + off[0],
                    a[1] + (b[1] - a[1]) * t + off[1],
                ];
                let to = [from[0] + dir[0] * stroll, from[1] + dir[1] * stroll];
                next += spacing * (0.7 + (seed % 60) as f32 / 100.);
                if !gravel(from) || !gravel(to) || walkers >= 160 {
                    continue;
                }
                let (pa, pb) = (tile(from), tile(to));
                let (za, zb) = (w.surface(pa.x, pa.y).0, w.surface(pb.x, pb.y).0);
                // The whole stroll must stay in view, not just where it starts.
                let mid = pa.lerp(pb, 0.5);
                if !seen(pb, zb) || !seen(mid, w.surface(mid.x, mid.y).0) {
                    continue;
                }
                let delta = cam.project(r, pb.x, pb.y, zb) - cam.project(r, pa.x, pa.y, za);
                let clothes = warmth.clothes[(seed >> 9) as usize % warmth.clothes.len()];
                push(out, pa, za, seed, Effect::Walker { to: delta, clothes });
                walkers += 1;
            }
            travelled += len;
        }
    }
}

/// Samlar skärmkoordinater för varma ljuskällor till GLSL-shadern i `sunlight.rs`.
/// Returnerar `[uv_x, uv_y_gl, radius_uv, intensity]` (max 64 st).
pub fn fire_lights(r: Rect, emitters: &[Emitter], time: f64) -> Vec<[f32; 4]> {
    let w = r.width().max(1.0);
    let h = r.height().max(1.0);
    let t = (time % 3600.) as f32;
    let mut out = Vec::new();
    for e in emitters {
        if out.len() >= 64 {
            break;
        }
        let Effect::Glow { dark, .. } = e.kind else {
            continue;
        };
        let flicker = 1.0 + 0.07 * (t * 7.1 + e.phase * 37.0).sin();
        let uv_x = (e.at.x - r.left()) / w;
        let uv_y = 1.0 - (e.at.y - r.top()) / h;
        let radius_px = (e.scale * (0.55 + dark * 0.65)).clamp(26.0, 210.0) * flicker;
        let intensity = (0.35 + dark * 1.15) * flicker;
        out.push([uv_x, uv_y, radius_px / h, intensity]);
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
                let t = time * 4.2 + e.phase * 28.;
                if matches!(e.kind, Effect::Flame) {
                    let r = (size * 0.036).clamp(1.3, 8.5);
                    // Mjuk svärm av stigande glöd- och eldpartiklar (inga skarpa polygoner).
                    for i in 0..16 {
                        let fi = i as f32;
                        let u = (time * 0.95 + e.phase + fi * 0.0625).fract();
                        let sway = (u * 7.5 + fi * 2.1 + t * 0.65).sin() * r * (0.45 + u * 0.9);
                        let spread = ((fi * 1.618).fract() - 0.5) * r * 1.3 * (1.0 - u * 0.4);
                        let pos = e.at + vec2(spread + sway, -u * r * 5.2);
                        let pr = r * (0.85 - u * 0.55).max(0.22);
                        let color = if u < 0.25 {
                            Color32::from_rgba_unmultiplied(255, 240, 182, 215)
                        } else if u < 0.55 {
                            Color32::from_rgba_unmultiplied(255, 148, 42, (205. * (1. - (u - 0.25) * 0.8)) as u8)
                        } else if u < 0.85 {
                            Color32::from_rgba_unmultiplied(228, 68, 22, (165. * (1. - u) * 2.5) as u8)
                        } else {
                            Color32::from_rgba_unmultiplied(150, 48, 20, (110. * (1. - u) * 6.0) as u8)
                        };
                        p.circle_filled(pos, pr, color);
                    }
                    // Diskret, mjuk rök ovanför partikelsvärmen
                    for s_idx in [0.0_f32, 0.5] {
                        let sc = (cycle + s_idx).fract();
                        let smoke = e.at
                            + vec2((sc * 3.1 + e.phase + s_idx * 4.).sin() * 0.11, -0.18 - sc * 0.58) * size;
                        p.circle_filled(
                            smoke,
                            (0.024 + sc * 0.045) * size,
                            Color32::from_black_alpha((26. * (1. - sc)) as u8),
                        );
                    }
                }
                // Finstämda stigande gnistor
                for sp in [0.0_f32, 0.45] {
                    let sc = (cycle * 1.2 + sp).fract();
                    let spark = e.at
                        + vec2(
                            (sc * 4.5 + e.phase * 9. + sp * 7.).sin() * 0.08,
                            -0.07 - sc * 0.48,
                        ) * size;
                    p.circle_filled(
                        spark,
                        (size * 0.010).clamp(0.7, 2.0),
                        Color32::from_rgba_unmultiplied(255, 198, 92, (190. * (1. - sc)) as u8),
                    );
                }
            }
            Effect::Fish => {
                // Periodic splash & leaping silver fish arc.
                let t = (time * 0.42 + e.phase).fract();
                if t < 0.45 {
                    let u = t / 0.45;
                    let arc_y = -(std::f32::consts::PI * u).sin() * size * 0.24;
                    let arc_x = (u - 0.5) * size * 0.26;
                    let pos = e.at + vec2(arc_x, arc_y);
                    let ring_r = (0.04 + u * 0.16) * size;
                    p.circle_stroke(
                        e.at,
                        ring_r,
                        Stroke::new(
                            1.2_f32,
                            Color32::from_rgba_unmultiplied(210, 245, 255, (140. * (1. - u)) as u8),
                        ),
                    );
                    p.circle_filled(
                        pos,
                        (size * 0.045).clamp(2.0, 5.5),
                        Color32::from_rgb(176, 214, 232),
                    );
                }
            }
            Effect::Whale => {
                // Slow gliding whale silhouette with periodic water blow spout.
                let drift = (time * 0.18 + e.phase * std::f32::consts::TAU).sin() * size * 0.45;
                let bob = (time * 0.55 + e.phase * std::f32::consts::TAU).cos() * size * 0.05;
                let pos = e.at + vec2(drift, bob);
                let body_r = (size * 0.16).clamp(4.0, 14.0);
                p.circle_filled(
                    pos,
                    body_r,
                    Color32::from_rgba_unmultiplied(36, 58, 76, 210),
                );
                p.circle_filled(
                    pos + vec2(body_r * 0.9, body_r * 0.15),
                    body_r * 0.62,
                    Color32::from_rgba_unmultiplied(44, 70, 90, 200),
                );
                // Water spout cycle!
                let spout = (time * 0.28 + e.phase).fract();
                if spout < 0.35 {
                    let u = spout / 0.35;
                    let spray_y = -u * size * 0.38;
                    let alpha = (180. * (1. - u)) as u8;
                    p.circle_filled(
                        pos + vec2(-body_r * 0.3, spray_y),
                        (size * (0.03 + u * 0.06)).clamp(2.0, 7.0),
                        Color32::from_rgba_unmultiplied(230, 248, 255, alpha),
                    );
                }
            }
            Effect::PolarBear => {
                // Chunky white polar bear wandering slowly on snow/ice.
                let walk = (time * 0.30 + e.phase * std::f32::consts::TAU).sin() * size * 0.24;
                let pos = e.at + vec2(walk, 0.);
                let s = (size * 0.08).clamp(2.5, 8.5);
                p.circle_filled(pos + vec2(0., 2.), s * 1.1, Color32::from_black_alpha(55));
                p.circle_filled(pos, s, Color32::from_rgb(242, 246, 250));
                let dir = (time * 0.30 + e.phase * std::f32::consts::TAU)
                    .cos()
                    .signum();
                p.circle_filled(
                    pos + vec2(dir * s * 0.85, -s * 0.2),
                    s * 0.62,
                    Color32::from_rgb(248, 250, 252),
                );
            }
            Effect::Deer(sheep) => {
                // Grazing deer or sheep moving gently across meadows.
                let step = (time * 0.45 + e.phase * std::f32::consts::TAU).sin() * size * 0.18;
                let hop = (time * 1.8 + e.phase * 9.).sin().abs() * size * 0.03;
                let pos = e.at + vec2(step, -hop);
                let s = (size * 0.06).clamp(2.0, 6.5);
                let color = if sheep {
                    Color32::from_rgb(236, 231, 218)
                } else {
                    Color32::from_rgb(154, 102, 62)
                };
                p.circle_filled(pos + vec2(0., 2.), s * 0.9, Color32::from_black_alpha(50));
                p.circle_filled(pos, s, color);
                p.circle_filled(pos + vec2(s * 0.7, -s * 0.4), s * 0.5, color);
            }
            Effect::Smoke(rgb) => {
                // Puffs that rise, swell, drift with the wind and thin out.
                for i in 0..6 {
                    let c = (time * 0.16 + e.phase + i as f32 / 6.).fract();
                    let rise = c * size * 0.5;
                    let drift = c * c * size * 0.2 + (time * 0.7 + i as f32).sin() * size * 0.008;
                    let radius = (size * (0.016 + 0.05 * c)).max(1.5);
                    let alpha = 175. * (1. - c).powf(1.4) * (c * 8.).min(1.);
                    p.circle_filled(
                        e.at + vec2(drift, -rise - size * 0.01),
                        radius,
                        Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], alpha as u8),
                    );
                }
            }
            Effect::Glow { .. } => {
                // Mjukt ljussken hanteras av GLSL-shadern i `sunlight.rs` (inga hårda 2D-ringar).
            }
            Effect::Walker { to, clothes } => {
                // Ease along the stretch and back, pausing at each end.
                let u = (time * 0.07 + e.phase).fract() * 2.;
                let along = if u < 1. { u } else { 2. - u };
                let along = (along * 1.25 - 0.125).clamp(0., 1.);
                let along = along * along * (3. - 2. * along);
                // About as tall as a door: 3.6 build cells.
                let h = (size * 0.27).clamp(3., 52.);
                let step = (time * 5. + e.phase * 30.).sin();
                let foot = e.at + to * along;
                let skin = Color32::from_rgb(224, 186, 150);
                let cloth = Color32::from_rgb(clothes[0], clothes[1], clothes[2]);
                let dark = Color32::from_rgb(clothes[0] / 2, clothes[1] / 2, clothes[2] / 2);
                p.circle_filled(
                    foot + vec2(0., h * 0.04),
                    h * 0.22,
                    Color32::from_black_alpha(50),
                );
                let leg = Stroke::new((h * 0.09).max(1.), dark);
                p.line_segment(
                    [
                        foot + vec2(-h * 0.06 + step * h * 0.05, 0.),
                        foot - vec2(0., h * 0.38),
                    ],
                    leg,
                );
                p.line_segment(
                    [
                        foot + vec2(h * 0.06 - step * h * 0.05, 0.),
                        foot - vec2(0., h * 0.38),
                    ],
                    leg,
                );
                p.rect_filled(
                    Rect::from_min_max(
                        foot + vec2(-h * 0.15, -h * 0.78),
                        foot + vec2(h * 0.15, -h * 0.34),
                    ),
                    h * 0.06,
                    cloth,
                );
                p.circle_filled(foot - vec2(0., h * 0.88), h * 0.12, skin);
            }
            Effect::Bird(gull) => {
                // Circling bird / seagull with flapping wings and ground shadow.
                let angle = time * 0.85 + e.phase * std::f32::consts::TAU;
                let orbit = vec2(angle.cos(), angle.sin() * 0.6) * size * 0.55;
                let flap = (time * 7.5 + e.phase * 12.).sin() * size * 0.05;
                let ground = e.at + orbit;
                let sky = ground - vec2(0., size * 0.65);
                let w = (size * 0.09).clamp(2.5, 9.0);
                p.circle_filled(
                    ground,
                    (w * 0.35).clamp(1.2, 3.5),
                    Color32::from_black_alpha(45),
                );
                let wing_color = if gull {
                    Color32::from_rgb(242, 246, 248)
                } else {
                    Color32::from_rgb(62, 54, 48)
                };
                p.line_segment(
                    [sky + vec2(-w, flap), sky],
                    Stroke::new((size * 0.016).clamp(1.2, 2.4), wing_color),
                );
                p.line_segment(
                    [sky, sky + vec2(w, flap)],
                    Stroke::new((size * 0.016).clamp(1.2, 2.4), wing_color),
                );
            }
        }
    }
    p.ctx()
        .request_repaint_after(std::time::Duration::from_millis(65));
}

#[cfg(test)]
mod village_life_tests {
    use super::*;

    #[test]
    fn borgfors_street_has_chimney_smoke_and_villagers_on_the_gravel() {
        let (w, _) = crate::example::Scene::Borgfors.build();
        let r = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
        let point = pos2(509.7, 388.35);
        let mut cam = Camera {
            center: [point.x, point.y],
            scale: 165.,
            voxel: true,
            turn: crate::view::SKEW,
            blend: 1.,
        };
        let z = w.surface(point.x, point.y).0 + 0.6;
        cam.pin(
            Rect::from_min_max(Pos2::ZERO, Pos2::ZERO),
            Pos2::ZERO,
            point,
            z,
        );
        let e = visible(r, cam, &w);
        let smoke = e
            .iter()
            .filter(|e| matches!(e.kind, Effect::Smoke(_)))
            .count();
        let walkers = e
            .iter()
            .filter(|e| matches!(e.kind, Effect::Walker { .. }))
            .count();
        assert!(smoke >= 2, "chimneys smoke ({smoke})");
        assert!(walkers >= 2, "people on the streets ({walkers})");
        // Far out the village is quiet: no people drawn as specks.
        cam.scale = 12.;
        assert!(visible(r, cam, &w)
            .iter()
            .all(|e| !matches!(e.kind, Effect::Walker { .. } | Effect::Smoke(_))));
    }
}
