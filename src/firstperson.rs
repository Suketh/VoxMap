// First-person view from a figure standing in the world. The height field the voxel
// view draws is ray-marched per screen column (voxel-space style) into an image.
use crate::{
    building::Material,
    materials::{walk, Surface},
    terrain,
    world::{World, MAX_HEIGHT},
};
use eframe::egui::{pos2, Color32, ColorImage, Pos2};

/// Map tiles per terrain height unit. Matches the voxel view at build zoom, where one
/// build cell is roughly half a metre and a house wall about three metres high.
pub const ZS: f32 = 0.18;
/// Eye height above the ground in terrain height units (about 1.7 m).
pub const EYE: f32 = 1.55;
/// Highest step the figure climbs without help, in height units (a kerb or a stair).
pub const STEP_UP: f32 = 0.7;
/// Walking speed in tiles per second (about 2 m/s).
pub const WALK: f32 = 0.25;
const FOV: f32 = 75. * std::f32::consts::PI / 180.;
const NEAR: f32 = 0.02;
const FAR: f32 = 240.;
const SKY_TOP: [f32; 3] = [86., 140., 198.];
const SKY_LOW: [f32; 3] = [200., 216., 222.];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    pub pos: [f32; 2],
    /// Heading in radians; 0 looks along +x, -π/2 looks north (up on the map).
    pub yaw: f32,
    /// Up/down look in radians, positive is up.
    pub pitch: f32,
}

impl Walker {
    pub fn new(pos: Pos2, yaw: f32) -> Self {
        Self {
            pos: [pos.x, pos.y],
            yaw,
            pitch: -0.08,
        }
    }
    pub fn at(self) -> Pos2 {
        pos2(self.pos[0], self.pos[1])
    }
    pub fn forward(self) -> [f32; 2] {
        let (s, c) = self.yaw.sin_cos();
        [c, s]
    }
    /// Height units of whatever the figure stands on (ground, road or roof).
    pub fn ground(self, w: &World) -> f32 {
        terrain::probe(w, 0, self.at()).top
    }
    /// Moves `ahead` and `right` tiles relative to the heading. Walls and anything higher
    /// than a step stop the figure; it slides along them instead of sticking.
    pub fn walk(&mut self, w: &World, ahead: f32, right: f32) {
        let [fx, fy] = self.forward();
        let (dx, dy) = (fx * ahead - fy * right, fy * ahead + fx * right);
        let steps = (dx.hypot(dy) * 64.).ceil().max(1.) as usize;
        let (sx, sy) = (dx / steps as f32, dy / steps as f32);
        let (wmax, hmax) = (w.base.level.w as f32, w.base.level.h as f32);
        for _ in 0..steps {
            let here = self.ground(w);
            let free = |x: f32, y: f32| {
                (0. ..wmax).contains(&x)
                    && (0. ..hmax).contains(&y)
                    && terrain::probe(w, 0, pos2(x, y)).top <= here + STEP_UP
            };
            let [x, y] = self.pos;
            if free(x + sx, y + sy) {
                self.pos = [x + sx, y + sy];
            } else if sx != 0. && free(x + sx, y) {
                self.pos[0] = x + sx;
            } else if sy != 0. && free(x, y + sy) {
                self.pos[1] = y + sy;
            }
        }
    }
    /// Compass heading as text, for the status line.
    pub fn compass(self) -> &'static str {
        // Map north is -y, so turn the heading to a bearing measured clockwise from north.
        let bearing = (self.yaw + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
        ["N", "NO", "O", "SO", "S", "SV", "V", "NV"]
            [((bearing / std::f32::consts::FRAC_PI_4).round() as usize) % 8]
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn ink(c: [f32; 3]) -> Color32 {
    let [r, g, b] = c.map(|v| v.clamp(0., 255.) as u8);
    Color32::from_rgb(r, g, b)
}
fn gradient(w: &World, p: Pos2) -> [f32; 2] {
    let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
    let h = |i, j| w.cell(i, j).height as f32;
    [
        (h(x + 1, y) - h(x - 1, y)) * 0.125,
        (h(x, y + 1) - h(x, y - 1)) * 0.125,
    ]
}

#[derive(Clone, Copy)]
struct Paint {
    skin: Surface,
    tint: [f32; 3],
    repeats: f32,
}
impl Paint {
    fn new(skin: Surface, rgb: [u8; 3], light: f32) -> Self {
        let c = skin.light(rgb, light);
        Self {
            skin,
            tint: [c.r(), c.g(), c.b()].map(|v| f32::from(v) / 255.),
            repeats: 1. / skin.period(),
        }
    }
    fn sample(
        self,
        atlas: &walk::Atlas,
        u: f32,
        v: f32,
        footprint: f32,
        fog: f32,
        shade: f32,
    ) -> Color32 {
        let texel = atlas.sample(
            self.skin,
            u * self.repeats,
            v * self.repeats,
            footprint * self.repeats,
        );
        let surface = std::array::from_fn(|i| self.tint[i] * texel[i] * shade);
        ink(mix(surface, SKY_LOW, fog))
    }
}

/// Which vertical voxel face did the ray enter? Use its intersection to anchor
/// the wall grain instead of snapping it to the centre of every marcher step.
struct Wall {
    u: f32,
    retreat: f32,
    light: f32,
    normal: [f32; 2],
}

fn wall(prev: Pos2, q: Pos2, dir: [f32; 2], step: f32) -> Wall {
    let back = |p: f32, d: f32| {
        let local = p.rem_euclid(step);
        if d > 0. {
            local / d
        } else if d < 0. {
            (step - local) / -d
        } else {
            f32::INFINITY
        }
    };
    let dx = back(q.x, dir[0]);
    let dy = back(q.y, dir[1]);
    let moved_x = (prev.x / step).floor() != (q.x / step).floor();
    let moved_y = (prev.y / step).floor() != (q.y / step).floor();
    let axis_x = match (moved_x, moved_y) {
        (true, false) => true,
        (false, true) => false,
        (true, true) => dx < dy,
        _ => dir[0].abs() > dir[1].abs(),
    };
    if axis_x {
        let retreat = if moved_x { dx } else { 0. };
        Wall {
            u: q.y - dir[1] * retreat,
            retreat,
            light: if dir[0] > 0. { 1.08 } else { 0.72 },
            normal: [-dir[0].signum(), 0.],
        }
    } else {
        let retreat = if moved_y { dy } else { 0. };
        Wall {
            u: q.x - dir[0] * retreat,
            retreat,
            light: if dir[1] > 0. { 0.78 } else { 1.00 },
            normal: [0., -dir[1].signum()],
        }
    }
}

// The tops of the little grass terraces are samples of a continuous slope.
// Follow that slope for the colour coordinates so a blade crosses a short
// riser without being reflected or stretched across a whole strip of pixels.
fn turf_slope(w: &World, q: Pos2, step: f32, ground: f32, dir: [f32; 2]) -> Option<(f32, f32)> {
    let cx = ((q.x / step).floor() + 0.5) * step;
    let cy = ((q.y / step).floor() + 0.5) * step;
    let (u, v) = (cx - 0.5, cy - 0.5);
    let (x, y) = (u.floor() as i32, v.floor() as i32);
    let cells = [
        w.cell(x, y),
        w.cell(x + 1, y),
        w.cell(x, y + 1),
        w.cell(x + 1, y + 1),
    ];
    if cells.iter().any(|c| !c.land() || c.lake) {
        return None;
    };
    let [a, b, c, d] = cells.map(|c| f32::from(c.height));
    let (u, v) = (u - u.floor(), v - v.floor());
    let cross = a + d - b - c;
    let sx = b - a + cross * v;
    let sy = c - a + cross * u;
    let z = a + u * (b - a) + v * (c - a) + u * v * cross;
    if (z - ground).abs() > 0.02 || (sx == 0. && sy == 0.) {
        return None;
    }
    Some((
        (z + sx * (q.x - cx) + sy * (q.y - cy)) * ZS,
        (sx * dir[0] + sy * dir[1]) * ZS,
    ))
}

/// Renders what the walker sees into a `width` × `height` image.
pub fn render(w: &World, me: &Walker, width: usize, height: usize) -> ColorImage {
    let (width, height) = (width.max(2), height.max(2));
    let mut pixels = vec![Color32::BLACK; width * height];
    let f = width as f32 * 0.5 / (FOV * 0.5).tan();
    let horizon = height as f32 * 0.5 + me.pitch.tan() * f;
    for row in 0..height {
        let up = ((horizon - row as f32) / height as f32).clamp(0., 1.);
        let c = ink(mix(SKY_LOW, SKY_TOP, up.powf(0.6)));
        pixels[row * width..(row + 1) * width].fill(c);
    }
    let standing = me.ground(w);
    let eye = (standing + EYE) * ZS;
    let ceiling = (MAX_HEIGHT as f32 + 17.) * ZS;
    let [fx, fy] = me.forward();
    let atlas = walk::shared();
    let mut filled = vec![false; height];
    for col in 0..width {
        let off = (col as f32 + 0.5 - width as f32 * 0.5) / f;
        // Forward component is 1, so `t` is the depth along the view axis.
        let dir = [fx - fy * off, fy + fx * off];
        filled.fill(false);
        // Everything from `bottom` down is covered by ground or something standing on it.
        let mut bottom = height;
        let mut prev = standing * ZS;
        let mut prev_object_top = prev;
        let mut prev_q = me.at();
        let mut t = NEAR;
        let row_of = |h: f32, scale: f32| horizon - (h - eye) * scale;
        let first = |y: f32| (y - 0.5).ceil().max(0.) as usize;
        while t < FAR {
            let dt = (t * 0.007).max(1. / 64.);
            let level = ((dt * 16.).log2().ceil().max(0.) as usize).min(10);
            let q = pos2(me.pos[0] + dir[0] * t, me.pos[1] + dir[1] * t);
            let p = terrain::probe(w, level, q);
            let scale = f / t;
            let raised = p.under > p.ground + 0.05;
            let solid_top = if raised { p.ground } else { p.top } * ZS;
            let y_top = row_of(p.top * ZS, scale);
            if first(y_top) < bottom {
                let gradient = if p.water() { [0., 0.] } else { gradient(w, q) };
                let [gx, gy] = gradient;
                let lit = (0.75
                    + 0.39 * (0.75 + 0.60 * gx - 0.33 * gy) / (1. + gx * gx + gy * gy).sqrt())
                .clamp(0.65, 1.15);
                let step = (1 << level) as f32 / 16.;
                let wall = wall(prev_q, q, dir, step);
                let wall_depth = (t - wall.retreat).max(NEAR);
                let side_light = wall.light;
                let fog = (t / FAR).powf(0.95).min(1.);
                let mut draw = |from: usize,
                                to: usize,
                                top: Paint,
                                upper: Paint,
                                side: Paint,
                                z: f32,
                                y_eave: f32,
                                y_face: f32,
                                roof: bool| {
                    let turf =
                        !roof && matches!(top.skin, Surface::Meadow | Surface::WoodlandFloor);
                    // Across a terraced slope one screen pixel can see past
                    // several narrow lips. Filter the grass across that band
                    // at middle distance, leaving the nearby blades sharp.
                    let turf_footprint = if turf {
                        (t - 0.70).max(0.) * 8. / f
                    } else {
                        0.
                    };
                    // Above a grassy step the rear samples cover the top. Its
                    // vertical face starts at the projection of the near lip.
                    let turf_lip = if turf && z * ZS > prev {
                        row_of(z * ZS, f / wall_depth)
                    } else {
                        f32::INFINITY
                    };
                    let soil = (turf && z - prev / ZS > terrain::TURF_DEPTH).then(|| {
                        Paint::new(Surface::Soil, terrain::TURF_SOIL_RGB, side_light * 0.85)
                    });
                    let slope = if turf && soil.is_none() && step <= 0.125 {
                        turf_slope(w, q, step, z, dir)
                    } else {
                        None
                    };
                    for row in from..to.min(bottom) {
                        if filled[row] {
                            continue;
                        }
                        let y = row as f32 + 0.5;
                        let on_top = if turf { y <= turf_lip } else { y >= y_face };
                        pixels[row * width + col] = if let Some((at_ray, slope)) = slope {
                            let angle = (y - horizon) / f + slope;
                            let depth = if angle.abs() > 0.001 {
                                ((eye - at_ray + slope * t) / angle)
                                    .clamp((t - 1.5 * step).max(NEAR), t + 1.5 * step)
                            } else {
                                t
                            };
                            let paint = if on_top { top } else { side };
                            let footprint = (depth / f / angle.abs().max(0.001))
                                .max(depth / f)
                                .max(turf_footprint);
                            paint.sample(
                                atlas,
                                me.pos[0] + dir[0] * depth,
                                me.pos[1] + dir[1] * depth,
                                footprint,
                                fog,
                                1.,
                            )
                        } else if on_top {
                            // Intersect this pixel's ray with the top plane. This keeps
                            // the ground texels continuous between height-field steps.
                            let offset = y - horizon;
                            let depth = if offset.abs() < 0.0001 {
                                t
                            } else {
                                ((eye - z * ZS) * f / offset).clamp((t - dt).max(NEAR), t)
                            };
                            let (mut u, mut v) =
                                (me.pos[0] + dir[0] * depth, me.pos[1] + dir[1] * depth);
                            if roof && p.roof_swap {
                                std::mem::swap(&mut u, &mut v);
                            }
                            if roof && p.roof_flip {
                                v = -v;
                            }
                            let footprint = (depth / f)
                                .max(depth / offset.abs().max(1.))
                                .max(turf_footprint);
                            top.sample(atlas, u, v, footprint, fog, 1.)
                        } else {
                            let world_z = (eye + (horizon - y) * wall_depth / f) / ZS;
                            let depth = (z - world_z).max(0.);
                            let (paint, shade) =
                                if let Some(soil) = soil.filter(|_| depth > terrain::TURF_DEPTH) {
                                    (soil, 1.)
                                } else if y < y_eave {
                                    (upper, 1.)
                                } else {
                                    (side, if (y - y_eave).abs() < 2.2 { 0.88 } else { 1. })
                                };
                            let (u, v) = if turf && paint.skin != Surface::Soil {
                                let edge =
                                    (q.x - dir[0] * wall.retreat, q.y - dir[1] * wall.retreat);
                                (
                                    edge.0 + wall.normal[0] * depth * 0.25,
                                    edge.1 + wall.normal[1] * depth * 0.25,
                                )
                            } else {
                                (wall.u, -world_z * 0.25)
                            };
                            let footprint = if turf {
                                // At a grazing angle neighbouring rays hit far
                                // apart along the same wall.
                                let across =
                                    (dir[0] * wall.normal[0] + dir[1] * wall.normal[1]).abs();
                                (wall_depth / f * (1. / across.max(0.04)).max(0.25 / ZS))
                                    .max(turf_footprint)
                            } else {
                                wall_depth / f * (0.25 / ZS)
                            };
                            paint.sample(atlas, u, v, footprint, fog, shade)
                        };
                        filled[row] = true;
                    }
                };
                if let Some(column) = p.column {
                    let cap_skin = Surface::for_material(column.cap);
                    let wood = column.side == Material::Timber
                        && matches!(
                            column.cap,
                            Material::Leaf
                                | Material::Birch
                                | Material::Pine
                                | Material::Palm
                                | Material::Broadleaf
                                | Material::Juniper
                        );
                    let side_skin = if wood {
                        Surface::Bark
                    } else {
                        Surface::for_material(column.side)
                    };
                    let end = if raised {
                        first(row_of(p.under * ZS, scale))
                    } else {
                        bottom
                    };
                    let prior = if raised { prev_object_top } else { prev };
                    draw(
                        first(y_top),
                        end,
                        Paint::new(cap_skin, column.cap.rgb(), lit),
                        Paint::new(cap_skin, column.cap.rgb(), side_light * 0.95),
                        Paint::new(side_skin, column.side.rgb(), side_light),
                        p.top,
                        row_of(p.eave * ZS, scale),
                        row_of(prior, scale),
                        true,
                    );
                }
                let ground_row = first(row_of(solid_top, scale));
                if (raised || p.column.is_none()) && ground_row < bottom {
                    let (skin, base) = p.ground_material(q, gradient, step);
                    let top = Paint::new(skin, base, if p.water() { 1. } else { lit });
                    let side = side_light * 0.85;
                    let side = if matches!(skin, Surface::Meadow | Surface::WoodlandFloor) {
                        let ledge = ((p.ground * ZS - prev) * f / wall_depth / 5.).clamp(0., 1.);
                        let height = (p.ground - prev / ZS).max(0.);
                        // Short steps share the light of the continuous sward.
                        // A taller soil cut can still shade like a vertical face.
                        let exposure = (height / (terrain::TURF_DEPTH * 3.)).clamp(0.12, 1.);
                        lit + (side - lit) * ledge * exposure
                    } else {
                        side
                    };
                    let riser = Paint::new(skin, base, side);
                    draw(
                        ground_row,
                        bottom,
                        top,
                        riser,
                        riser,
                        p.ground,
                        f32::MIN,
                        row_of(prev, scale),
                        false,
                    );
                }
            }
            let top_row = first(row_of(solid_top, scale));
            if top_row < bottom {
                bottom = top_row;
                if bottom == 0 {
                    break;
                }
            }
            prev_object_top = p.top * ZS;
            prev = solid_top;
            prev_q = q;
            // Nothing further away can rise above what is already drawn.
            if row_of(ceiling, f / t) >= bottom as f32 {
                break;
            }
            t += dt;
        }
    }
    ColorImage {
        size: [width, height],
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lindeby() -> World {
        crate::example::village().0
    }

    #[test]
    fn grass_coordinates_continue_across_short_steps_and_stop_at_a_bank() {
        let mut world = lindeby();
        let width = world.base.level.w;
        // A bank rises one height unit per terrain cell towards +x.
        for y in 381..=384 {
            for x in 520..=524 {
                let i = y * width + x;
                let mut edit = crate::world::Edit::from(world.levels[0].cells[i]);
                edit.height = (12 + x - 520) as u8;
                world.set(i, Some(edit));
            }
        }
        let step = 1. / 16.;
        let dir = [1., 0.];
        let q = pos2(521.98, 382.5);
        let lip = |q: Pos2| {
            let x = ((q.x / step).floor() + 0.5) * step;
            world.surface_sample(x, q.y).2
        };
        let next = pos2(q.x + step, q.y);
        let (h0, rise0) = turf_slope(&world, q, step, lip(q), dir).unwrap();
        let (h1, rise1) = turf_slope(&world, next, step, lip(next), dir).unwrap();
        assert!(lip(next) > lip(q));
        assert_eq!(rise0, rise1);
        assert!((h0 + step * rise0 - h1).abs() < 0.00001);
        assert!(turf_slope(&world, q, step, lip(q) + 1., dir).is_none());
        let i = 382 * width + 522;
        let mut bank = crate::world::Edit::from(world.levels[0].cells[i]);
        bank.lake = true;
        world.set(i, Some(bank));
        assert!(turf_slope(&world, q, step, h0 / ZS, dir).is_none());
    }

    #[test]
    fn borgfors_clearing_reaches_the_walker_and_the_map_in_one_stroke() {
        use crate::{
            import::{Terrain, WoodlandProfile},
            sculpt::{Brush, Operation},
            world::Stroke,
        };
        let (mut w, _) = crate::example::Scene::Borgfors.build();
        let walker = Walker::new(pos2(520.5, 383.3), -1.65);
        let map_patch = |w: &World| {
            (378..384)
                .flat_map(|y| {
                    (517..524).map(move |x| {
                        crate::cartography::map_texel(w, w.cell(x, y), x as usize, y as usize)
                    })
                })
                .collect::<Vec<_>>()
        };
        let original = render(&w, &walker, 480, 270);
        let map = map_patch(&w);
        if let Some(path) = std::env::var_os("VOXMAP_FOREST_PREVIEW") {
            let bytes = original
                .pixels
                .iter()
                .flat_map(|c| [c.r(), c.g(), c.b()])
                .collect();
            image::RgbImage::from_raw(480, 270, bytes)
                .unwrap()
                .save(path)
                .unwrap();
        }
        let mut stroke = Stroke::default();
        w.dab(
            &mut stroke,
            [520., 380.5],
            Brush {
                radius: 3.2,
                hardness: 1.,
                ..Default::default()
            },
            Operation::Woodland(
                Terrain::Forest,
                WoodlandProfile {
                    density: 0,
                    ..Default::default()
                },
            ),
        );
        let command = w.finish(stroke).unwrap();
        w.flush();
        assert_ne!(map_patch(&w), map);
        let cleared = render(&w, &walker, 480, 270);
        let changed = original
            .pixels
            .iter()
            .zip(&cleared.pixels)
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed > original.pixels.len() / 100);
        w.replay(&command, false);
        w.flush();
        assert_eq!(map_patch(&w), map);
        assert_eq!(render(&w, &walker, 480, 270).pixels, original.pixels);
    }

    #[test]
    fn borgfors_river_and_open_water_reach_the_walker_as_distinct_materials() {
        let (world, _) = crate::example::Scene::Borgfors.build();
        let river = pos2(512., 385.5);
        let outside = pos2(-2., -2.);
        let material = |p| {
            let hit = terrain::probe(&world, 0, p);
            assert!(hit.water());
            hit.ground_material(p, [0.; 2], 1. / 16.)
        };
        let (river_skin, river_rgb) = material(river);
        let (sea_skin, sea_rgb) = material(outside);
        assert!(river_skin == Surface::ShallowWater && sea_skin == Surface::OpenWater);
        assert_ne!(river_rgb, sea_rgb);
    }

    #[test]
    fn view_shows_ground_below_and_sky_above_the_horizon() {
        let w = lindeby();
        let me = Walker::new(pos2(512.0, 384.0), 0.);
        let img = render(&w, &me, 480, 270);
        if let Some(path) = std::env::var_os("VOXMAP_PREVIEW") {
            let mut timings = Vec::new();
            for _ in 0..5 {
                let started = std::time::Instant::now();
                std::hint::black_box(render(&w, &me, 480, 270));
                timings.push(started.elapsed());
            }
            timings.sort_unstable();
            eprintln!("Lindeby 480×270, fem varma bildrutor: {timings:?}");
            let raw: Vec<u8> = img
                .pixels
                .iter()
                .flat_map(|c| [c.r(), c.g(), c.b()])
                .collect();
            image::RgbImage::from_raw(480, 270, raw)
                .unwrap()
                .save(path)
                .unwrap();
        }
        let [r, _, b, _] = img.pixels[img.size[0] / 2].to_array();
        assert!(b > r + 30, "översta raden är himmel");
        let low = img.pixels[(img.size[1] - 1) * img.size[0] + img.size[0] / 2];
        let [r, _, b, _] = low.to_array();
        assert!(b < r + 30, "nedersta raden är mark, inte himmel: {low:?}");
    }

    #[test]
    fn houses_block_the_way_and_roads_do_not() {
        let w = lindeby();
        // Village street runs east–west through the centre; the middle house stands north of it.
        let mut along = Walker::new(pos2(511.0, 384.0), 0.);
        along.walk(&w, 1.5, 0.);
        assert!(along.pos[0] > 512.4, "gatan går att följa: {:?}", along.pos);
        let mut north = Walker::new(pos2(512.0, 384.0), -std::f32::consts::FRAC_PI_2);
        north.walk(&w, 2.0, 0.);
        assert!(
            north.pos[1] > 383.0,
            "husväggen stoppar gubben: {:?}",
            north.pos
        );
        assert!(north.ground(&w) < 60.);
    }

    #[test]
    fn compass_follows_map_north() {
        let at = |yaw| Walker::new(Pos2::ZERO, yaw).compass();
        assert_eq!(at(-std::f32::consts::FRAC_PI_2), "N");
        assert_eq!(at(0.), "O");
        assert_eq!(at(std::f32::consts::FRAC_PI_2), "S");
        assert_eq!(at(std::f32::consts::PI), "V");
    }
}
