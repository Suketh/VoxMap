// First-person view from a figure standing in the world. The height field the voxel
// view draws is ray-marched per screen column (voxel-space style) into an image.
use crate::{
    terrain,
    world::{World, MAX_HEIGHT, OCEAN},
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
fn rgb(c: [u8; 3]) -> [f32; 3] {
    c.map(f32::from)
}
fn ink(c: [f32; 3]) -> Color32 {
    let [r, g, b] = c.map(|v| v.clamp(0., 255.) as u8);
    Color32::from_rgb(r, g, b)
}
/// Sun from the north-west, like the relief in the map and voxel views.
fn slope_light(w: &World, p: Pos2) -> f32 {
    let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
    let h = |i, j| w.cell(i, j).height as f32;
    let (gx, gy) = (h(x + 1, y) - h(x - 1, y), h(x, y + 1) - h(x, y - 1));
    (1. + (gx + gy) * 0.035).clamp(0.6, 1.3)
}
/// The wall a ray meets is lit by the actual voxel face normal it crossed.
fn face_light(prev: Pos2, q: Pos2, dir: [f32; 2]) -> f32 {
    let px = (prev.x * 16.).floor() as i32;
    let py = (prev.y * 16.).floor() as i32;
    let qx = (q.x * 16.).floor() as i32;
    let qy = (q.y * 16.).floor() as i32;
    if qx != px && qy == py {
        if dir[0] > 0. {
            0.96
        } else {
            0.70
        }
    } else if qy != py && qx == px {
        if dir[1] > 0. {
            0.84
        } else {
            0.60
        }
    } else if dir[0].abs() > dir[1].abs() {
        if dir[0] > 0. { 0.94 } else { 0.70 }
    } else if dir[1] > 0. {
        0.84
    } else {
        0.62
    }
}

fn tex_grain(ix: i32, iy: i32, iz: i32) -> f32 {
    let n = crate::building::noise(ix ^ iz.wrapping_mul(131), iy ^ iz.wrapping_mul(17));
    0.94 + (n % 13) as f32 * 0.01
}

/// Colours for one sampled span, already lit and fogged.
struct Paint {
    top: [f32; 3],
    upper: [f32; 3],
    lower: [f32; 3],
    fog: f32,
}
impl Paint {
    fn new(face: [f32; 3], side: [f32; 3], lit: f32, wall: f32, fog: f32) -> Self {
        Self {
            top: face.map(|v| v * lit),
            upper: face.map(|v| v * lit * 0.92 * (0.55 + 0.45 * wall)),
            lower: side.map(|v| v * wall),
            fog,
        }
    }
    fn sample(&self, base: [f32; 3], shade: f32) -> Color32 {
        ink(mix(base.map(|v| v * shade), SKY_LOW, self.fog))
    }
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
    let water = mix(rgb(OCEAN), SKY_LOW, 0.3);
    let mut filled = vec![false; height];
    for col in 0..width {
        let off = (col as f32 + 0.5 - width as f32 * 0.5) / f;
        // Forward component is 1, so `t` is the depth along the view axis.
        let dir = [fx - fy * off, fy + fx * off];
        filled.fill(false);
        // Everything from `bottom` down is covered by ground or something standing on it.
        let mut bottom = height;
        let mut prev = standing * ZS;
        let mut prev_q = me.at();
        let mut t = NEAR;
        let row_of = |h: f32, scale: f32| horizon - (h - eye) * scale;
        let first = |y: f32| (y - 0.5).ceil().max(0.) as usize;
        while t < FAR {
            let dt = (t * 0.007).max(1. / 64.);
            let level = ((dt * 16.).log2().ceil().max(0.) as usize).min(10);
            let q = pos2(me.pos[0] + dir[0] * t, me.pos[1] + dir[1] * t);
            let p = terrain::probe(w, level, q);
            let wall = face_light(prev_q, q, dir);
            let scale = f / t;
            let fog = (t / FAR).powf(0.95).min(1.);
            let lit = slope_light(w, q);
            let raised = p.under > p.ground + 0.05;
            let solid_top = if raised { p.ground } else { p.top } * ZS;
            let y_face = row_of(prev, scale);
            let ix = (q.x * 16.).floor() as i32;
            let iy = (q.y * 16.).floor() as i32;
            let mut draw = |from: usize, to: usize, paint: &Paint, y_eave: f32, face: f32| {
                for row in from..to.min(bottom) {
                    if filled[row] {
                        continue;
                    }
                    let y = row as f32 + 0.5;
                    let world_z = (eye + (horizon - y) / scale) / ZS;
                    let iz = (world_z * 16.).floor() as i32;
                    let grain = tex_grain(ix, iy, iz);
                    pixels[row * width + col] = if y >= face {
                        paint.sample(paint.top, tex_grain(ix, iy, 0))
                    } else if y < y_eave {
                        let course = if iz.rem_euclid(3) == 0 { 0.93 } else { 1.0 };
                        paint.sample(paint.upper, grain * course)
                    } else {
                        let mortar = if iz.rem_euclid(4) == 0 { 0.91 } else { 1.0 };
                        let eave_ao = if (y_eave - y).abs() < 2.2 { 0.88 } else { 1.0 };
                        paint.sample(paint.lower, grain * mortar * eave_ao)
                    };
                    filled[row] = true;
                }
            };
            if raised || p.side.is_some() {
                // A crown, eave or wall: cap colour above the eave, side colour below.
                let face = rgb(p.surface);
                let side = p.side.map_or(face, rgb);
                let paint = Paint::new(face, side, lit, wall, fog);
                let y_top = row_of(p.top * ZS, scale);
                let y_end = if raised {
                    row_of(p.under * ZS, scale)
                } else {
                    bottom as f32
                };
                let face_row = if raised { f32::MAX } else { y_face };
                draw(
                    first(y_top),
                    first(y_end),
                    &paint,
                    row_of(p.eave * ZS, scale),
                    face_row,
                );
            }
            if raised || p.side.is_none() {
                let face = if p.water { water } else { rgb(p.ground_rgb) };
                let lit = if p.water { 1. } else { lit };
                let paint = Paint::new(face, face.map(|v| v * 0.72), lit, wall, fog);
                let y_top = row_of(solid_top, scale);
                draw(first(y_top), bottom, &paint, f32::MIN, y_face);
            }
            let top_row = first(row_of(solid_top, scale));
            if top_row < bottom {
                bottom = top_row;
                if bottom == 0 {
                    break;
                }
            }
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
    fn view_shows_ground_below_and_sky_above_the_horizon() {
        let w = lindeby();
        let me = Walker::new(pos2(512.0, 384.0), 0.);
        let started = std::time::Instant::now();
        let img = render(&w, &me, 480, 270);
        eprintln!("480×270 på {:?}", started.elapsed());
        if let Some(path) = std::env::var_os("VOXMAP_PREVIEW") {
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
