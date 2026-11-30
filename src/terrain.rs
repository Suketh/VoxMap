use crate::{
    building::{self, Column, Material},
    materials::Surface,
    view::Camera,
    world::{World, MAX_HEIGHT},
};
use eframe::egui::{
    epaint::{Mesh, Vertex, WHITE_UV},
    pos2, vec2, Color32, Pos2, Rect,
};

const CEILING: f32 = MAX_HEIGHT as f32 + 17.;
pub fn lod(cam: Camera) -> usize {
    (4. + (5.2 / cam.scale).log2().ceil()).max(0.) as usize
}
pub fn world_lod(cam: Camera, w: &World) -> usize {
    let level = lod(cam);
    if cam.voxel && w.base.imported.is_some() && level > 5 {
        (level - 2).max(5)
    } else {
        level
    }
}
fn pitch(level: usize) -> f32 {
    (1 << level) as f32 / 16.
}
/// The camera seen from a grid turned in quarter steps so that the viewer always stands
/// on its +x/+y side. Drawing order, visible faces and shadows then never change.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    q: i32,
    pub c: f32,
    pub s: f32,
    pub tilt: f32,
    pub rise: f32,
    scale: f32,
    center: Pos2,
    origin: Pos2,
}
impl Frame {
    pub fn new(cam: Camera, r: Rect) -> Self {
        let h = cam.heading().rem_euclid(360.);
        let mut q = (h / 90.).floor() as i32;
        let mut f = h - q as f32 * 90.;
        if q >= 4 {
            (q, f) = (0, 0.);
        }
        let (s, c) = f.to_radians().sin_cos();
        let center = Self::turn(q, pos2(cam.center[0], cam.center[1]));
        Self {
            q,
            c,
            s,
            tilt: cam.tilt(),
            rise: cam.relief(),
            scale: cam.scale,
            center,
            origin: r.center(),
        }
    }
    fn turn(q: i32, p: Pos2) -> Pos2 {
        match q & 3 {
            0 => p,
            1 => pos2(-p.y, p.x),
            2 => pos2(-p.x, -p.y),
            _ => pos2(p.y, -p.x),
        }
    }
    pub fn to_frame(self, p: Pos2) -> Pos2 {
        Self::turn(self.q, p)
    }
    pub fn to_world(self, p: Pos2) -> Pos2 {
        Self::turn(4 - self.q, p)
    }
    /// World cell index of frame cell (u, v).
    pub fn cell(self, u: i32, v: i32) -> (i32, i32) {
        match self.q & 3 {
            0 => (u, v),
            1 => (v, -u - 1),
            2 => (-u - 1, -v - 1),
            _ => (-v - 1, u),
        }
    }
    /// Frame rectangle covering a world rectangle.
    pub fn rect(self, r: Rect) -> Rect {
        let mut b = Rect::NOTHING;
        for p in [
            r.left_top(),
            r.right_top(),
            r.left_bottom(),
            r.right_bottom(),
        ] {
            b.extend_with(self.to_frame(p));
        }
        b
    }
    pub fn project(self, u: f32, v: f32, z: f32) -> Pos2 {
        let (dx, dy) = (u - self.center.x, v - self.center.y);
        self.origin
            + vec2(
                self.c * dx - self.s * dy,
                (self.s * dx + self.c * dy) * self.tilt - z * self.rise,
            ) * self.scale
    }
    pub fn plane(self, p: Pos2, z: f32) -> Pos2 {
        let v = (p - self.origin) / self.scale;
        let depth = (v.y + z * self.rise) / self.tilt;
        self.center
            + vec2(
                self.c * v.x + self.s * depth,
                -self.s * v.x + self.c * depth,
            )
    }
}
#[derive(Clone, Copy, Default)]
struct Sample {
    kind: Option<crate::import::Terrain>,
    land: bool,
    lake: bool,
    z: f32,
    rgb: [u8; 3],
    object: Option<Column>,
}
fn sample(w: &World, level: usize, x: i32, y: i32) -> Sample {
    let step = pitch(level);
    let (px, py) = ((x as f32 + 0.5) * step, (y as f32 + 0.5) * step);
    let c = if level < 4 {
        w.cell(px.floor() as i32, py.floor() as i32)
    } else {
        w.levels[(level - 4).min(w.levels.len() - 1)].get(x, y)
    };
    let bank = w
        .bank(px, py)
        .filter(|b| level <= 4 || b.distance < 0. && (!c.land() || c.lake));
    let (is_land, is_lake, z, rgb) = if let Some(b) = &bank {
        (true, b.distance <= 0., b.height, b.rgb)
    } else if level < 4 {
        let (land, lake, e, rgb) = w.surface_sample(px, py);
        if land && !lake {
            let grain = (building::noise(x, y) % 5) as i16 - 2;
            (
                true,
                false,
                (e * 64.).round() / 64.,
                rgb.map(|v| (v as i16 + grain).clamp(0, 255) as u8),
            )
        } else {
            (land, lake, e, rgb)
        }
    } else {
        (c.land(), c.lake, if c.land() { c.height as f32 } else { 0. }, c.rgb)
    };
    let mut kind = bank.as_ref().map(|b| b.terrain).or_else(|| {
        w.base
            .imported
            .as_ref()
            .and_then(|m| m.at(px.floor() as i32, py.floor() as i32))
    });
    if is_lake && !kind.is_some_and(|k| matches!(k, crate::import::Terrain::Sea | crate::import::Terrain::Lake | crate::import::Terrain::River | crate::import::Terrain::Water)) {
        if let Some(m) = w.base.imported.as_ref() {
            let (cx, cy) = (px.floor() as i32, py.floor() as i32);
            'find_wet: for dist in [1, 3, 6, 12, 24] {
                for (dx, dy) in [(dist, 0), (-dist, 0), (0, dist), (0, -dist)] {
                    if let Some(t) = m.at(cx + dx, cy + dy) {
                        if matches!(
                            t,
                            crate::import::Terrain::Sea
                                | crate::import::Terrain::Lake
                                | crate::import::Terrain::River
                        ) {
                            kind = Some(t);
                            break 'find_wet;
                        }
                    }
                }
            }
        }
    }
    let sea = bank.is_none()
        && !is_land
        && kind == Some(crate::import::Terrain::Sea)
        && w.base
            .imported
            .as_ref()
            .is_some_and(|m| m.source.image.get_pixel(px as u32, py as u32).0[3] >= 80);
    let object = w.build.get(level, (x, y)).or_else(|| {
        if let Some(b) = &bank {
            if level <= 4 && (-0.28..1.25).contains(&b.distance) {
                if let Some(rock) = crate::landscape::pebble(px, py, step) {
                    return Some(rock);
                }
            }
            if b.distance < 0.8 {
                return None;
            }
        }
        if !is_land || is_lake {
            return None;
        }
        if w.villages
            .iter()
            .any(|v| (px - (v.x as f32 + 0.5)).powi(2) + (py - (v.y as f32 + 0.5)).powi(2) <= 25.)
        {
            return None;
        }
        if matches!(
            kind,
            Some(
                crate::import::Terrain::Forest
                    | crate::import::Terrain::Tree
                    | crate::import::Terrain::Taiga
                    | crate::import::Terrain::Jungle
            )
        ) && w
            .build
            .get(4, (px.floor() as i32, py.floor() as i32))
            .is_some()
        {
            return None;
        }
        crate::import::vegetation(kind?, px, py, step)
    });
    Sample {
        kind,
        land: is_land || sea,
        lake: is_lake || sea,
        z,
        rgb: if sea {
            crate::import::Terrain::Sea.color()
        } else {
            rgb
        },
        object,
    }
}
impl Sample {
    fn ground_skin(self, detailed: bool) -> Surface {
        let [r, g, b] = self.rgb.map(i16::from);
        use crate::import::Terrain;
        if !detailed {
            return Surface::Plain;
        }
        if self.lake {
            return match self.kind {
                Some(Terrain::Sea) => Surface::OpenWater,
                Some(Terrain::River | Terrain::Lake) => Surface::ShallowWater,
                _ => Surface::Water,
            };
        }
        if let Some(kind) = self.kind {
            if kind == Terrain::Mountain && b >= r && r > 178 {
                return Surface::Snow;
            }
            if !matches!(
                kind,
                Terrain::Sea | Terrain::River | Terrain::Lake | Terrain::Water
            ) {
                return Surface::for_terrain(kind);
            }
        }
        if g > b + 12 && g + 12 > r {
            Surface::Meadow
        } else if r > b + 30 {
            Surface::Gravel
        } else {
            Surface::Lime
        }
    }
    fn solid(self) -> Option<(f32, f32)> {
        let col = self.object?;
        let [bottom, _, top] = col.heights(self.z);
        (top > self.z).then_some((
            if col.bottom == 0 {
                self.z
            } else {
                bottom.max(self.z)
            },
            top,
        ))
    }
}
fn pitched(c: Column, l: usize) -> bool {
    l <= 2 && c.floor != building::FOLLOW && matches!(c.cap, Material::Tile | Material::Slate)
}
fn roof_profile(
    c: Column,
    x: i32,
    y: i32,
    column: impl Fn(i32, i32) -> Option<Column>,
) -> [f32; 4] {
    let floor = c.floor as f32 / 16.;
    let mut around = [[None; 3]; 3];
    for dy in -1..=1 {
        for dx in -1..=1 {
            if let Some(n) = column(x + dx, y + dy)
                .filter(|n| n.owner == c.owner && n.floor == c.floor && n.cap == c.cap)
            {
                around[(dy + 1) as usize][(dx + 1) as usize] = Some(n.top as f32 / 16.);
            }
        }
    }
    [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| {
        let mut sum = 0.;
        let mut count = 0.;
        for row in &around[j..j + 2] {
            for z in row[i..i + 2].iter().flatten() {
                sum += z;
                count += 1.;
            }
        }
        floor + (sum / count).max(c.eave as f32 / 16.)
    })
}
fn interpolate(z: [f32; 4], u: f32, v: f32) -> f32 {
    if u > v {
        z[0] * (1. - u) + z[1] * (u - v) + z[2] * v
    } else {
        z[0] * (1. - v) + z[3] * (v - u) + z[2] * u
    }
}
pub fn height(cam: Camera, p: Pos2, w: &World) -> f32 {
    let l = world_lod(cam, w);
    let d = pitch(l);
    // Roof cells split along the same diagonal as the drawn view, so use its frame.
    let frame = Frame::new(cam, Rect::ZERO);
    let p = frame.to_frame(p);
    let (x, y) = ((p.x / d).floor() as i32, (p.y / d).floor() as i32);
    let (wx, wy) = frame.cell(x, y);
    let s = sample(w, l, wx, wy);
    if let Some(c) = s.object.filter(|&c| pitched(c, l)) {
        return s.z.max(interpolate(
            roof_profile(c, x, y, |i, j| w.build.get(l, frame.cell(i, j))),
            p.x / d - x as f32,
            p.y / d - y as f32,
        ));
    }
    s.solid().map_or(s.z, |(_, top)| top)
}
/// What a first-person ray sees at one point: the highest surface and its colours.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Probe {
    pub top: f32,
    pub eave: f32,
    /// Underside of a raised part (tree crown, eaves, bridge); equals `ground` otherwise.
    pub under: f32,
    pub surface: [u8; 3],
    pub side: Option<[u8; 3]>,
    pub water: bool,
    pub ground: f32,
    pub ground_rgb: [u8; 3],
}
/// Samples the same height field as the voxel view at `level` (0 = build cells).
pub(crate) fn probe(w: &World, level: usize, p: Pos2) -> Probe {
    let d = pitch(level);
    let (x, y) = ((p.x / d).floor() as i32, (p.y / d).floor() as i32);
    let s = sample(w, level, x, y);
    let water = !s.land || s.lake;
    let ground_rgb = if s.land { s.rgb } else { crate::world::OCEAN };
    let ground = Probe {
        top: s.z,
        eave: s.z,
        under: s.z,
        surface: ground_rgb,
        side: None,
        water,
        ground: s.z,
        ground_rgb,
    };
    let Some(c) = s.object else {
        return ground;
    };
    let Some((under, top)) = s.solid() else {
        return ground;
    };
    let eave = c.heights(s.z)[1].max(s.z);
    let top = if pitched(c, level) {
        s.z.max(interpolate(
            roof_profile(c, x, y, |i, j| w.build.get(level, (i, j))),
            p.x / d - x as f32,
            p.y / d - y as f32,
        ))
    } else {
        top
    };
    Probe {
        top,
        eave: eave.min(top),
        under: under.min(top),
        surface: c.cap.rgb(),
        side: Some(c.side.rgb()),
        water,
        ground: s.z,
        ground_rgb,
    }
}
pub fn pick(cam: Camera, r: Rect, screen: Pos2, w: &World) -> (Pos2, f32) {
    trace(cam, r, screen, w, true)
}
pub fn pick_ground(cam: Camera, r: Rect, screen: Pos2, w: &World) -> Pos2 {
    trace(cam, r, screen, w, false).0
}
fn trace(cam: Camera, r: Rect, screen: Pos2, w: &World, objects: bool) -> (Pos2, f32) {
    if !cam.voxel || cam.relief() < 1e-4 {
        return (cam.plane(r, screen, 0.), 0.);
    }
    let frame = Frame::new(cam, r);
    let ground = frame.plane(screen, 0.);
    let l = world_lod(cam, w);
    let size = pitch(l);
    let at = |x, y| {
        let (x, y) = frame.cell(x, y);
        sample(w, l, x, y)
    };
    let built = |i, j| w.build.get(l, frame.cell(i, j));
    let dir = vec2(frame.s, frame.c) * frame.rise / frame.tilt;
    let mut z = CEILING;
    let start = ground + dir * z;
    let (mut x, mut y) = (
        (start.x / size).floor() as i32,
        (start.y / size).floor() as i32,
    );
    while z > 0. {
        let zx = if dir.x > 1e-6 {
            (x as f32 * size - ground.x) / dir.x
        } else {
            f32::NEG_INFINITY
        };
        let zy = (y as f32 * size - ground.y) / dir.y;
        let next = zx.max(zy).max(0.);
        let mut s = at(x, y);
        if !objects {
            s.object = None;
        }
        let hit = s
            .solid()
            .and_then(|(bottom, top)| {
                if let Some(c) = s.object.filter(|&c| pitched(c, l)) {
                    let cap = roof_profile(c, x, y, built);
                    let lo = next.max(bottom);
                    if z < lo {
                        return None;
                    }
                    let local = |h: f32| {
                        (
                            (ground.x + dir.x * h) / size - x as f32,
                            (ground.y + dir.y * h) / size - y as f32,
                        )
                    };
                    let gap = |h| {
                        let (u, v) = local(h);
                        h - interpolate(cap, u.clamp(0., 1.), v.clamp(0., 1.))
                    };
                    let slant = dir.x - dir.y;
                    let diagonal = if slant.abs() > 1e-6 {
                        ((x - y) as f32 * size - (ground.x - ground.y)) / slant
                    } else {
                        lo
                    };
                    let mut upper = z;
                    for lower in [diagonal.clamp(lo, z), lo] {
                        let gu = gap(upper);
                        if gu <= 0. {
                            return Some(upper);
                        }
                        let gl = gap(lower);
                        if gl <= 0. {
                            return Some(lower + (upper - lower) * (-gl) / (gu - gl));
                        }
                        upper = lower;
                    }
                    return None;
                }
                let h = z.min(top);
                (h >= next && h >= bottom).then_some(h)
            })
            .or_else(|| (s.land && s.z >= next).then_some(z.min(s.z)));
        if let Some(h) = hit {
            let p = ground + dir * h;
            let eps = 0.0005;
            let p = pos2(
                p.x.clamp(x as f32 * size + eps, (x + 1) as f32 * size - eps),
                p.y.clamp(y as f32 * size + eps, (y + 1) as f32 * size - eps),
            );
            return (frame.to_world(p), h);
        }
        if zx >= zy {
            x -= 1;
        }
        if zy >= zx {
            y -= 1;
        }
        z = next;
    }
    (frame.to_world(ground), 0.)
}
pub fn map_mesh(r: Rect, cam: Camera, w: &World) -> Mesh {
    let l = lod(cam);
    let ground = !w.base.is_bellaria() && l <= 3;
    if l > 6 || (!ground && w.build.cells().is_empty()) {
        return Mesh::default();
    }
    let d = pitch(l);
    let lo = cam.plane(r, r.left_top(), 0.);
    let hi = cam.plane(r, r.right_bottom(), 0.);
    let mut mesh = Mesh::default();
    for y in
        (lo.y / d).floor().max(0.) as i32..(hi.y / d).ceil().min(w.base.level.h as f32 / d) as i32
    {
        for x in (lo.x / d).floor().max(0.) as i32
            ..(hi.x / d).ceil().min(w.base.level.w as f32 / d) as i32
        {
            let surface = ground.then(|| sample(w, l, x, y));
            let object = surface.map_or_else(|| w.build.get(l, (x, y)), |s| s.object);
            if object.is_none() && !ground {
                continue;
            }
            let world = pos2(x as f32 * d, y as f32 * d);
            let o = cam.project(r, world.x, world.y, 0.);
            let a = cam.scale * d;
            let mut prism = Prism {
                mesh: &mut mesh,
                base: [o, o + vec2(a, 0.), o + vec2(a, a), o + vec2(0., a)],
                rise: 0.,
                world,
                step: d,
                detailed: l <= 3,
            };
            let shadow = |height: f32| {
                if !ground || w.build.cells().is_empty() {
                    return 1.;
                }
                let mut coverage = 0.;
                for angle in [0.32, 0.55, 0.78] {
                    let mut mask = 0.0_f32;
                    for off in [1, 3, 6, 10, 15, 21] {
                        if let Some(caster) = w
                            .build
                            .get(l, (x - off, y + (off as f32 * angle).round() as i32))
                        {
                            let ray = height + off as f32 * d * 3.4;
                            let blur = 0.4 + off as f32 * d * 0.6;
                            let upper = (caster.top as f32 / 16. - ray) / blur;
                            let lower = (ray - caster.bottom as f32 / 16.) / blur;
                            mask =
                                mask.max((upper + 0.5).clamp(0., 1.) * (lower + 0.5).clamp(0., 1.));
                            if mask >= 1. {
                                break;
                            }
                        }
                    }
                    coverage += mask;
                }
                1. - coverage * 0.085
            };
            let (skin, rgb, light, swap) = if let Some(c) = object {
                let gain = 0.98 + (building::noise(x, y) % 8) as f32 * 0.006;
                let z = |dx, dy| {
                    w.build
                        .get(l, (x + dx, y + dy))
                        .filter(|n| n.owner == c.owner && n.cap == c.cap)
                        .map_or(c.eave, |n| n.top) as f32
                };
                let dx = (z(1, 0) - z(-1, 0)) / (64. * d);
                let dy = (z(0, 1) - z(0, -1)) / (64. * d);
                let sun = (0.78 + 0.48 * dx + 0.36 * dy) / (1. + dx * dx + dy * dy).sqrt();
                let light = (0.81 + sun * 0.35) * gain * shadow(c.top as f32 / 16.);
                let swap = w.houses.get(&c.owner).is_some_and(|h| h.turn % 2 != 0);
                (
                    if l <= 3 {
                        Surface::for_material(c.cap)
                    } else {
                        Surface::Plain
                    },
                    c.cap.rgb(),
                    light,
                    swap,
                )
            } else {
                let s = surface.expect("Markyta i närbild");
                if !s.land {
                    continue;
                }
                let shade = 1.07 * shadow(0.);
                (s.ground_skin(true), s.rgb, shade, false)
            };
            prism.top([0.; 4], Finish::new(skin, rgb, light), swap);
        }
    }
    mesh
}

pub fn ghost(p: &eframe::egui::Painter, r: Rect, cam: Camera, w: &World, plan: &building::Plan) {
    let mut mesh = Mesh::default();
    let original = |x, y| w.build.get(0, (x, y));
    let planned = |x, y| plan.get(&(x, y)).copied().unwrap_or_else(|| original(x, y));
    for (&(x, y), c) in plan {
        let (cx, cy) = building::center((x, y));
        let ground = w.surface(cx, cy).0;
        let visible = c.or_else(|| original(x, y));
        let pitched = visible.filter(|&v| cam.voxel && pitched(v, lod(cam)));
        let z = match pitched {
            Some(v) if c.is_some() => roof_profile(v, x, y, planned),
            Some(v) => roof_profile(v, x, y, original),
            None => [visible.map_or(ground, |v| v.heights(ground)[2]); 4],
        };
        let ink = if c.is_some() {
            Color32::from_rgba_unmultiplied(176, 244, 209, 105)
        } else {
            Color32::from_rgba_unmultiplied(255, 124, 101, 112)
        };
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)];
        let pts = std::array::from_fn(|i| {
            let (dx, dy) = corners[i];
            cam.project(r, (x + dx) as f32 / 16., (y + dy) as f32 / 16., z[i])
        });
        quad(&mut mesh, pts, ink);
        if let Some(c) = c.filter(|_| cam.voxel) {
            let (cs, sn) = cam.axes();
            let x_face = if sn >= 0. {
                ((x + 1, y), 1, 2)
            } else {
                ((x - 1, y), 3, 0)
            };
            let y_face = if cs >= 0. {
                ((x, y + 1), 2, 3)
            } else {
                ((x, y - 1), 0, 1)
            };
            for (q, a, b) in [x_face, y_face] {
                let neighbor = planned(q.0, q.1);
                if pitched.is_some()
                    && neighbor
                        .is_some_and(|n| n.owner == c.owner && n.floor == c.floor && n.cap == c.cap)
                {
                    continue;
                }
                let next = neighbor.map_or(ground, |v| v.heights(ground)[2]);
                let bottom = c.heights(ground)[0].max(next);
                let drop = |i: usize| vec2(0., (z[i] - bottom).max(0.) * cam.scale * cam.relief());
                let (da, db) = (drop(a), drop(b));
                if da.y.max(db.y) > 0.05 {
                    quad(
                        &mut mesh,
                        [pts[a], pts[b], pts[b] + db, pts[a] + da],
                        Color32::from_rgba_unmultiplied(102, 205, 166, 92),
                    );
                }
            }
        }
    }
    if !mesh.is_empty() {
        p.add(eframe::egui::Shape::mesh(mesh));
    }
}

fn quad(mesh: &mut Mesh, points: [Pos2; 4], ink: Color32) {
    let i = mesh.vertices.len() as u32;
    mesh.vertices.extend(points.map(|pos| Vertex {
        pos,
        uv: WHITE_UV,
        color: ink,
    }));
    mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
struct Prism<'a> {
    mesh: &'a mut Mesh,
    base: [Pos2; 4],
    rise: f32,
    world: Pos2,
    step: f32,
    detailed: bool,
}
#[derive(Clone, Copy)]
struct Finish {
    skin: Surface,
    ink: Color32,
}
impl Finish {
    fn new(skin: Surface, rgb: [u8; 3], light: f32) -> Self {
        Self {
            skin,
            ink: skin.light(rgb, light),
        }
    }
}
fn textured(mesh: &mut Mesh, points: [Pos2; 4], uv: [Pos2; 4], color: Color32) {
    let i = mesh.vertices.len() as u32;
    mesh.vertices.extend(
        points
            .into_iter()
            .zip(uv)
            .map(|(pos, uv)| Vertex { pos, uv, color }),
    );
    mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
impl Prism<'_> {
    fn tuft(&mut self, z: f32, rgb: [u8; 3], shade: f32, seed: u32) {
        let middle = self.base[0].lerp(self.base[2], 0.45) - vec2(0., z * self.rise);
        let h = self.rise * (0.12 + ((seed >> 5) % 10) as f32 * 0.007);
        let uv = Surface::Plain.uv(0., 0.);
        for side in [-1., 0., 1.] {
            let x = side * h * 0.2;
            let stem = middle + vec2(x, 0.);
            let tip = middle + vec2(x + side * h * 0.58, -h * (1. - 0.27 * side.abs()));
            let ink = Surface::Plain.light(rgb, shade * (0.70 + side * 0.12));
            let start = self.mesh.vertices.len() as u32;
            for pos in [stem - vec2(h * 0.13, 0.), tip, stem + vec2(h * 0.16, 0.)] {
                self.mesh.vertices.push(Vertex {
                    pos,
                    uv,
                    color: ink,
                });
            }
            self.mesh.indices.extend([start, start + 1, start + 2]);
            if (seed >> 12).is_multiple_of(9) && side != 0. {
                let a = vec2(h * 0.23, 0.);
                let b = vec2(0., h * 0.18);
                textured(
                    self.mesh,
                    [tip - a, tip - b, tip + a, tip + b],
                    [uv; 4],
                    Surface::Plain.light([217, 199, 137], shade),
                );
            }
        }
    }
    fn top(&mut self, z: [f32; 4], finish: Finish, swap: bool) {
        let skin = finish.skin;
        let uv = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].map(|(x, y)| {
            let u = (self.world.x + x * self.step) / skin.period();
            let v = (self.world.y + y * self.step) / skin.period();
            if swap {
                skin.uv(v, u)
            } else {
                skin.uv(u, v)
            }
        });
        textured(
            self.mesh,
            std::array::from_fn(|i| self.base[i] - vec2(0., z[i] * self.rise)),
            uv,
            finish.ink,
        );
    }
    fn face(&mut self, edge: usize, low: f32, high: f32, finish: Finish) {
        if high <= low + 0.001 {
            return;
        }
        let skin = finish.skin;
        let (a, b, u, v) = if edge == 0 {
            (
                self.base[1],
                self.base[2],
                self.world.y,
                self.world.y + self.step,
            )
        } else {
            (
                self.base[2],
                self.base[3],
                self.world.x + self.step,
                self.world.x,
            )
        };
        let (u, v) = (u / skin.period(), v / skin.period());
        let period = skin.period() * 4.;
        let mut z = low;
        while z < high - 0.0001 {
            let next = if skin == Surface::Plain {
                high
            } else {
                high.min(((z / period).floor() + 1.) * period)
            };
            let hi = vec2(0., next * self.rise);
            let lo = vec2(0., z * self.rise);
            let uv = [
                skin.uv(u, -next / period),
                skin.uv(v, -next / period),
                skin.uv(v, -z / period),
                skin.uv(u, -z / period),
            ];
            textured(self.mesh, [a - hi, b - hi, b - lo, a - lo], uv, finish.ink);
            z = next;
        }
    }
    fn exposed(&mut self, edge: usize, n: Sample, lo: f32, hi: f32, finish: Finish) {
        let lo = lo.max(n.z);
        if let Some((start, end)) = n.solid() {
            self.face(edge, lo, hi.min(start), finish);
            self.face(edge, lo.max(end), hi, finish);
        } else {
            self.face(edge, lo, hi, finish);
        }
    }
    fn object(
        &mut self,
        s: Sample,
        near: [Sample; 4],
        c: Column,
        // Frame cell and a noise seed from the world cell, so grain does not turn with the view.
        at: (i32, i32, u32),
        shadow: f32,
        profile: Option<[f32; 4]>,
    ) {
        let [bottom, eave, top] = c.heights(s.z);
        if top <= s.z {
            return;
        }
        let base = if c.bottom == 0 { s.z } else { bottom };
        let leafy = matches!(
            c.cap,
            Material::Leaf
                | Material::Birch
                | Material::Pine
                | Material::Palm
                | Material::Broadleaf
        );
        let roof = matches!(c.cap, Material::Tile | Material::Slate);
        let grain = 0.96 + (at.2 % 9) as f32 * 0.009;
        let height = |n: Sample| {
            n.object
                .filter(|o| o.owner == c.owner && o.cap == c.cap)
                .map_or(if leafy { top - self.step * 3. } else { top }, |o| {
                    o.heights(n.z)[2]
                })
        };
        let heights = near.map(height);
        let dx = (heights[0] - heights[2]) * 0.125 / self.step;
        let dy = (heights[1] - heights[3]) * 0.125 / self.step;
        let light = if leafy || roof {
            0.68 + 0.56
                * ((0.72 + 0.61 * dx - 0.35 * dy) / (1. + dx * dx + dy * dy).sqrt())
                    .clamp(-0.24, 1.)
        } else {
            1.14
        };
        let detailed = self.detailed;
        let skin = |m| {
            if detailed {
                Surface::for_material(m)
            } else {
                Surface::Plain
            }
        };
        for (edge, n) in near[..2].iter().copied().enumerate() {
            let gain = if edge == 0 { 0.74 } else { 1.04 } * grain * shadow;
            let mut band = |a, b, mat: Material, exposure: f32| {
                self.exposed(
                    edge,
                    n,
                    a,
                    b,
                    Finish::new(skin(mat), mat.rgb(), gain * exposure),
                )
            };
            if c.bottom == 0 && bottom > base {
                band(base, bottom, Material::Stone, 0.82);
            }
            let foot = bottom.max(base);
            let wh = eave - foot;
            if detailed
                && matches!(c.side, Material::Plaster | Material::Door | Material::Glass)
                && wh > 1.
            {
                let at_h = |t: f32| foot + wh * t;
                band(foot, at_h(0.15), Material::Stone, 0.83);
                band(at_h(0.15), at_h(0.20), Material::Timber, 0.9);
                match c.side {
                    Material::Glass => {
                        band(at_h(0.20), at_h(0.36), Material::Plaster, 0.96);
                        band(at_h(0.36), at_h(0.40), Material::Timber, 1.13);
                        band(at_h(0.40), at_h(0.60), Material::Glass, 1.05);
                        band(at_h(0.60), at_h(0.63), Material::Timber, 1.06);
                        band(at_h(0.63), at_h(0.79), Material::Glass, 1.36);
                        band(at_h(0.79), at_h(0.83), Material::Timber, 0.80);
                        band(at_h(0.83), at_h(0.93), Material::Plaster, 0.84);
                    }
                    Material::Door => {
                        band(at_h(0.2), at_h(0.74), Material::Door, 0.86);
                        band(at_h(0.74), at_h(0.80), Material::Timber, 0.70);
                        band(at_h(0.80), at_h(0.93), Material::Plaster, 0.84);
                    }
                    _ => band(at_h(0.2), at_h(0.93), c.side, 1.),
                }
                band(at_h(0.93), eave, Material::Timber, 0.7);
            } else {
                band(foot, eave, c.side, if leafy { 0.80 } else { 0.98 });
            }
            if leafy {
                let lo = eave.max(base);
                let split = lo + (top - lo) * 0.34;
                band(lo, split, c.cap, 0.70);
                band(split, top, c.cap, 0.96);
            } else if let Some(z) = profile {
                // Contiguous roofs share exact edge elevations. Only their exposed fascia is visible.
                if !n
                    .object
                    .is_some_and(|o| o.owner == c.owner && o.cap == c.cap && o.floor == c.floor)
                {
                    let (a, b) = if edge == 0 { (1, 2) } else { (2, 3) };
                    let lo = eave.max(base).max(n.solid().map_or(n.z, |v| v.1));
                    if z[a].max(z[b]) > lo {
                        let za = z[a].max(lo);
                        let zb = z[b].max(lo);
                        let timber = Surface::Plain.light(Material::Timber.rgb(), gain * 0.82);
                        let beam = |h: f32| (h - 0.15).max(lo);
                        let point = |i: usize, h: f32| self.base[i] - vec2(0., h * self.rise);
                        let uv = [Surface::Plain.uv(0., 0.); 4];
                        let along = if edge == 0 { at.1 } else { at.0 };
                        let wall = if along.rem_euclid(5) == 0 {
                            timber
                        } else {
                            Surface::Plain.light(Material::Plaster.rgb(), gain * 0.89)
                        };
                        textured(
                            self.mesh,
                            [
                                point(a, beam(za)),
                                point(b, beam(zb)),
                                point(b, lo),
                                point(a, lo),
                            ],
                            uv,
                            wall,
                        );
                        textured(
                            self.mesh,
                            [
                                point(a, za),
                                point(b, zb),
                                point(b, beam(zb)),
                                point(a, beam(za)),
                            ],
                            uv,
                            timber,
                        );
                    }
                }
            } else {
                band(eave.max(base), top, c.cap, if roof { 0.90 } else { 1. });
            }
        }
        let swap = roof
            && (heights[0] - top).abs().max((heights[2] - top).abs())
                > (heights[1] - top).abs().max((heights[3] - top).abs());
        self.top(
            profile.unwrap_or([top; 4]),
            Finish::new(skin(c.cap), c.cap.rgb(), light * grain * shadow),
            swap,
        );
    }
}

fn bounds(cam: Camera, r: Rect, z0: f32, z1: f32) -> Rect {
    let mut b = Rect::NOTHING;
    for p in [
        r.left_top(),
        r.right_top(),
        r.left_bottom(),
        r.right_bottom(),
    ] {
        b.extend_with(cam.plane(r, p, z0));
        b.extend_with(cam.plane(r, p, z1));
    }
    b
}
pub fn mesh(rect: Rect, cam: Camera, w: &World, paint: &crate::drape::Mapping) -> Mesh {
    let level = world_lod(cam, w);
    let step = pitch(level);
    let frame = Frame::new(cam, rect);
    let b = bounds(cam, rect, 0., CEILING);
    let (width, height) = (w.base.level.w as i32, w.base.level.h as i32);
    // First reject whole terrain cells vertically, before expanding them into microvoxels.
    let b = if level < 4 {
        let mut visible = Rect::NOTHING;
        let have_build = !w.build.cells().is_empty();
        for y in (b.top().floor() as i32 - 1).max(0)..(b.bottom().ceil() as i32 + 1).min(height) {
            for x in (b.left().floor() as i32 - 1).max(0)..(b.right().ceil() as i32 + 1).min(width)
            {
                let c = w.cell(x, y);
                let (mut lo, mut hi) = (c.height, c.height);
                let mut any_land = c.land();
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let n = w.cell(x + dx, y + dy);
                        any_land |= n.land();
                        lo = lo.min(n.height);
                        hi = hi.max(n.height);
                    }
                }
                if !any_land && w.base.imported.is_none() {
                    continue;
                }
                let built = have_build && w.build.get(4, (x, y)).is_some();
                let corners = [(0, 0), (1, 0), (0, 1), (1, 1)];
                let screen_y = |z: f32| {
                    corners.map(|(dx, dy)| cam.project(rect, (x + dx) as f32, (y + dy) as f32, z).y)
                };
                let top = if built {
                    CEILING
                } else if w.base.imported.is_some() {
                    hi as f32 + 5.
                } else {
                    hi as f32
                };
                let min_y = screen_y(top).into_iter().fold(f32::MAX, f32::min);
                let max_y = screen_y(lo as f32).into_iter().fold(f32::MIN, f32::max);
                if min_y <= rect.bottom() && max_y >= rect.top() {
                    visible.extend_with(pos2(x as f32, y as f32));
                    visible.extend_with(pos2((x + 1) as f32, (y + 1) as f32));
                }
            }
        }
        visible
    } else {
        b
    };
    if !b.is_positive() {
        return Mesh::default();
    }
    let world = Rect::from_min_size(Pos2::ZERO, vec2(width as f32, height as f32));
    let detailed = level <= 3;
    // Query the sparse 4-terrain-cell overview before allocating a shadow halo.
    let cast = detailed && !w.build.cells().is_empty() && {
        let block = 1i32 << (6 - level);
        let near = b.expand(33. * step).intersect(world);
        let (bx0, by0) = (
            (near.left() / step).floor() as i32,
            (near.top() / step).floor() as i32,
        );
        let (bx1, by1) = (
            (near.right() / step).ceil() as i32,
            (near.bottom() / step).ceil() as i32,
        );
        (by0.div_euclid(block)..=by1.div_euclid(block)).any(|y| {
            (bx0.div_euclid(block)..=bx1.div_euclid(block))
                .any(|x| w.build.get(6, (x, y)).is_some())
        })
    };
    // From here on everything is in the turned frame (see `Frame`).
    let b = frame.rect(b).intersect(frame.rect(world));
    if !b.is_positive() {
        return Mesh::default();
    }
    let x0 = (b.left() / step).floor() as i32;
    let y0 = (b.top() / step).floor() as i32;
    let x1 = (b.right() / step).ceil() as i32;
    let y1 = (b.bottom() / step).ceil() as i32;
    if x0 >= x1 || y0 >= y1 {
        return Mesh::default();
    }
    let canopy = detailed
        && w.base.imported.as_ref().is_some_and(|m| {
            m.banks.is_some()
                && m.present.iter().any(|t| {
                    matches!(
                        t,
                        crate::import::Terrain::Forest
                            | crate::import::Terrain::Jungle
                            | crate::import::Terrain::Taiga
                            | crate::import::Terrain::Tree
                    )
                })
        });
    let canopy_reach = (1.5 / step).ceil() as i32;
    let halo = if cast {
        33
    } else if canopy {
        canopy_reach
    } else {
        1
    };
    let stride = (x1 - x0 + 2 * halo + 1) as usize;
    let mut samples = Vec::with_capacity(stride * (y1 - y0 + 2 * halo + 1) as usize);
    for y in y0 - halo..=y1 + halo {
        for x in x0 - halo..=x1 + halo {
            let (wx, wy) = frame.cell(x, y);
            samples.push(sample(w, level, wx, wy));
        }
    }
    let origin = frame.project(x0 as f32 * step, y0 as f32 * step, 0.);
    let ex = vec2(frame.c, frame.s * frame.tilt) * cam.scale * step;
    let ey = vec2(-frame.s, frame.c * frame.tilt) * cam.scale * step;
    let rise = frame.rise * cam.scale;
    let mut mesh = Mesh::default();
    // Vertices that already address the map window; the rest use the material atlas.
    let mut draped = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = (y - y0 + halo) as usize * stride + (x - x0 + halo) as usize;
            let s = samples[idx];
            if !s.land {
                continue;
            }
            let o = origin + ex * (x - x0) as f32 + ey * (y - y0) as f32;
            if o.x + ex.x < rect.left()
                || o.x + ey.x > rect.right()
                || o.y + ex.y + ey.y < rect.top()
            {
                continue;
            }
            let neighbors = [
                samples[idx + 1],
                samples[idx + stride],
                samples[idx - 1],
                samples[idx - stride],
            ];
            let mut prism = Prism {
                mesh: &mut mesh,
                base: [o, o + ex, o + ex + ey, o + ey],
                rise,
                world: pos2(x as f32 * step, y as f32 * step),
                step,
                detailed,
            };
            let shadow = |height: f32| {
                if !cast {
                    if canopy {
                        let mut shade = 0.0_f32;
                        for k in [0.14, 0.32, 0.56, 0.81, 1.] {
                            let off = (canopy_reach as f32 * k).round().max(1.) as usize;
                            let diag = (off as f32 * 0.53).round() as usize;
                            if let Some((lower, upper)) = samples[idx + diag * stride - off].solid()
                            {
                                let ray = height + 0.09 + off as f32 * step * 2.6;
                                shade = shade.max(
                                    ((upper - ray + 0.4) * 1.4).clamp(0., 1.)
                                        * ((ray - lower + 0.4) * 1.4).clamp(0., 1.),
                                );
                            }
                        }
                        return 1. - shade * 0.24;
                    }
                    return 1.;
                }
                let mut occlusion = 0.;
                for spread in [-0.13, 0., 0.13] {
                    let mut ray = 0.0_f32;
                    for offset in [1, 2, 3, 5, 7, 10, 14, 19, 25, 32] {
                        let dy = (offset as f32 * (0.55 + spread)).round() as usize;
                        let n = samples[idx + dy * stride - offset as usize];
                        let ray_z = height + 0.12 + offset as f32 * step * 3.3;
                        if let Some((lower, upper)) = n.solid() {
                            let penumbra = 0.20 + offset as f32 * step * 0.48;
                            let block = ((upper - ray_z) / penumbra + 0.5).clamp(0., 1.)
                                * ((ray_z - lower) / penumbra + 0.5).clamp(0., 1.);
                            ray = ray.max(block);
                            if ray > 0.99 {
                                break;
                            }
                        }
                    }
                    occlusion += ray;
                }
                1. - occlusion * 0.105
            };
            let dx = (neighbors[0].z - neighbors[2].z) * 0.125 / step;
            let dy = (neighbors[1].z - neighbors[3].z) * 0.125 / step;
            let sun =
                ((0.75 + 0.6 * dx - 0.33 * dy) / (1. + dx * dx + dy * dy).sqrt()).clamp(-0.28, 1.);
            let shade = (0.75 + sun * 0.39) * shadow(s.z);
            let rgb = s.rgb;
            let ground_skin = s.ground_skin(detailed);
            let corners = [(0, 0), (1, 0), (1, 1), (0, 1)]
                .map(|(i, j)| frame.to_world(pos2((x + i) as f32 * step, (y + j) as f32 * step)));
            if let Some(uv) = paint.drape(corners) {
                // The painted map carries its own colours; light it, fading in as it tips.
                let light = 1. + (shade / 1.04 - 1.) * cam.blend;
                let grey = (light.clamp(0., 1.) * 255.) as u8;
                draped.push(prism.mesh.vertices.len());
                let z = vec2(0., s.z * rise);
                textured(
                    prism.mesh,
                    prism.base.map(|b| b - z),
                    uv,
                    Color32::from_gray(grey),
                );
            } else {
                prism.top([s.z; 4], Finish::new(ground_skin, rgb, shade), false);
            }
            for (edge, n) in neighbors[..2].iter().enumerate() {
                let ledge = ((s.z - n.z) * rise / 5.).clamp(0., 1.);
                let side = if edge == 0 { 0.68 } else { 0.95 };
                prism.face(
                    edge,
                    n.z,
                    s.z,
                    Finish::new(ground_skin, rgb, shade + (side - shade) * ledge),
                );
            }
            let (wx, wy) = frame.cell(x, y);
            if let Some(c) = s.object {
                let profile = pitched(c, level)
                    .then(|| roof_profile(c, x, y, |i, j| w.build.get(level, frame.cell(i, j))));
                let seed = building::noise(wx, wy);
                prism.object(
                    s,
                    neighbors,
                    c,
                    (x, y, seed),
                    shadow(c.heights(s.z)[2]),
                    profile,
                );
            } else if ground_skin == Surface::Meadow && level == 0 {
                let seed = building::noise(wx, wy);
                if seed.is_multiple_of(37) && !paint.drapes() {
                    prism.tuft(s.z, rgb, shade, seed);
                }
            }
        }
    }
    if paint.material != vec2(1., 1.) {
        let mut next = draped.into_iter().peekable();
        let mut i = 0;
        while i < mesh.vertices.len() {
            if next.peek() == Some(&i) {
                next.next();
                i += 4;
                continue;
            }
            let uv = &mut mesh.vertices[i].uv;
            *uv = pos2(uv.x * paint.material.x, uv.y * paint.material.y);
            i += 1;
        }
    }
    mesh
}
