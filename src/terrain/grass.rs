use super::{textured, Finish, Prism};
use crate::{
    building,
    import::Terrain,
    materials::Surface,
    world::{Cell, World},
};
use eframe::egui::{epaint::Vertex, vec2, Pos2};

// Thickness of the turf over exposed soil, in terrain height units.
pub(crate) const TURF_DEPTH: f32 = 0.32;
pub(crate) const TURF_SOIL_RGB: [u8; 3] = [130, 102, 70];

fn open_cell(c: Cell, x: i32, y: i32) -> bool {
    let density = c.woodland.unwrap_or_default().density;
    density <= 35 || density < 85 && crate::import::stand(x, y).1 < f32::from(85 - density) * 0.045
}

// Keep the brush's chosen material at cell centres. Small irregular patches of
// grass encroach from adjacent openings, softening the square outline of a dab.
pub(super) fn woodland_opening(w: &World, cell: Cell, pos: Pos2, step: f32) -> bool {
    let (x, y) = (pos.x.floor() as i32, pos.y.floor() as i32);
    let open = open_cell(cell, x, y);
    if step >= 1. {
        return open;
    }
    let (u, v) = (pos.x.fract() - 0.5, pos.y.fract() - 0.5);
    let edge = |d: f32| ((d.abs() - 0.22) / 0.56).clamp(0., 0.5);
    let (a, b) = (edge(u), edge(v));
    if a == 0. && b == 0. {
        return open;
    }
    let neighbor = |x, y| {
        let c = w.cell(x, y);
        let kind = c.biome.or_else(|| w.base.imported.as_ref()?.at(x, y));
        !matches!(kind, Some(Terrain::Forest | Terrain::Taiga)) || open_cell(c, x, y)
    };
    let (nx, ny) = (x + u.signum() as i32, y + v.signum() as i32);
    let along = if a > 0. { neighbor(nx, y) } else { open };
    let across = if b > 0. { neighbor(x, ny) } else { open };
    let diagonal = if a > 0. && b > 0. {
        neighbor(nx, ny)
    } else {
        open
    };
    if along == open && across == open && diagonal == open {
        return open;
    }
    let value = |yes| if yes { 1. } else { 0. };
    let mixed = ((1. - a) * value(open) + a * value(along)) * (1. - b)
        + ((1. - a) * value(across) + a * value(diagonal)) * b;
    // Sample the same fringe from either side. Each cluster spans several
    // build cells; neither projection nor camera scale changes its location.
    let (sx, sy) = (pos.x * 6., pos.y * 6.);
    let (i, j) = (sx.floor() as i32, sy.floor() as i32);
    let grain = |x, y| (building::noise(x, y) >> 24) as f32 / 255.;
    let row = |j| {
        let left = grain(i, j);
        left + (grain(i + 1, j) - left) * sx.fract()
    };
    let low = row(j);
    let fringe = low + (row(j + 1) - low) * sy.fract();
    mixed > 0.15 + 0.70 * fringe
}

// A clump has one world-space anchor across the two nearest mesh resolutions.
// Its blades occupy no construction cells and never intercept a brush or a ray.
pub(super) fn tuft_anchor(x: i32, y: i32, level: usize, woodland: bool) -> Option<(u32, [f32; 2])> {
    let span = 4 >> level;
    let seed = building::noise(x.div_euclid(span), y.div_euclid(span));
    if seed % 100 >= if woodland { 28 } else { 51 } {
        return None;
    }
    let point =
        |shift| (0.25 + 3.5 * ((seed >> shift) & 255_u32) as f32 / 255.) / (1 << level) as f32;
    let (u, v) = (point(8), point(16));
    (x.rem_euclid(span) == u as i32 && y.rem_euclid(span) == v as i32)
        .then_some((seed, [u.fract(), v.fract()]))
}

impl Prism<'_> {
    pub(super) fn tuft(
        &mut self,
        z: f32,
        rgb: [u8; 3],
        shade: f32,
        seed: u32,
        offset: [f32; 2],
        woodland: bool,
    ) {
        let [u, v] = offset;
        let (u, v) = match self.quadrant {
            0 => (u, v),
            1 => (1. - v, u),
            2 => (1. - u, 1. - v),
            _ => (v, 1. - u),
        };
        let middle =
            self.base[0] + (self.base[1] - self.base[0]) * u + (self.base[3] - self.base[0]) * v
                - vec2(0., z * self.rise);
        let height = 0.18 + ((seed >> 18) & 15) as f32 * 0.008;
        let growth = ((self.rise - 9.) * 0.15).clamp(0., 1.);
        let h = self.rise * height * growth * if woodland { 0.72 } else { 1. };
        let uv = Surface::Plain.uv(0., 0.);
        let [r, g, b] = rgb.map(f32::from);
        let root = Surface::Plain.light(
            [(r * 0.69) as u8, (g * 0.78) as u8, (b * 0.61) as u8],
            shade,
        );
        let tip = [
            (r * 0.82 + if woodland { 17. } else { 41. }) as u8,
            (g * 0.96 + 27.) as u8,
            (b * 0.67 + 5.) as u8,
        ];
        let lean = ((seed >> 23) as f32 / 511. - 0.5) * 0.64;
        for side in [-1., 0., 1.] {
            let x = side * h * 0.15;
            let stem = middle + vec2(x, 0.);
            let blade_tip = middle + vec2((lean + side * 0.63) * h, -h * (1. - 0.33 * side.abs()));
            let highlight = Surface::Plain.light(tip, shade * (1.01 + side * 0.06));
            let start = self.mesh.vertices.len() as u32;
            for (pos, color) in [
                (stem - vec2(h * 0.12, 0.), root),
                (blade_tip, highlight),
                (stem + vec2(h * 0.12, 0.), root),
            ] {
                self.mesh.vertices.push(Vertex { pos, uv, color });
            }
            self.mesh.indices.extend([start, start + 1, start + 2]);
            if !woodland && (seed >> 12).is_multiple_of(11) && side == 0. {
                let a = vec2(h * 0.10, 0.);
                let b = vec2(h * lean * 0.10, h * 0.19);
                textured(
                    self.mesh,
                    [blade_tip - a, blade_tip - b, blade_tip + a, blade_tip + b],
                    [uv; 4],
                    Surface::Plain.light([217, 199, 137], shade),
                );
            }
        }
    }

    // Let the turf turn over the lip of the terrace. Its first texels come
    // from the same world XY edge as the top, even after rotating the camera.
    pub(super) fn turf_face(
        &mut self,
        edge: usize,
        low: f32,
        high: f32,
        finish: Finish,
        light: f32,
    ) {
        let bottom = low.max(high - TURF_DEPTH);
        if bottom > low {
            let mut soil = Finish::new(Surface::Soil, TURF_SOIL_RGB, light * 0.90);
            if finish.ink.a() < 255 {
                soil.ink = soil.ink.gamma_multiply(f32::from(finish.ink.a()) / 255.);
            }
            self.face(edge, low, bottom, soil, None);
        }
        let skin = finish.skin;
        let p = skin.period();
        let (x, y) = (self.world.x, self.world.y);
        let step = self.step;
        let depth = (high - bottom) * 0.25;
        let direction = (edge + 4 - self.quadrant) % 4;
        let (u, v) = match direction {
            0 => ([x + step, x + step + depth], [y, y + step]),
            1 => ([x + step, x], [y + step, y + step + depth]),
            2 => ([x, x - depth], [y + step, y]),
            _ => ([x, x + step], [y, y - depth]),
        };
        let mut uv = skin.quad_uv(u.map(|t| t / p), v.map(|t| t / p));
        if direction % 2 == 0 {
            uv.swap(1, 3);
        }
        let (a, b) = if edge == 0 {
            (self.base[1], self.base[2])
        } else {
            (self.base[2], self.base[3])
        };
        let lo = vec2(0., bottom * self.rise);
        let hi = vec2(0., high * self.rise);
        textured(self.mesh, [a - hi, b - hi, b - lo, a - lo], uv, finish.ink);
    }
}
