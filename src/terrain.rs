mod alpine;
pub(crate) use alpine::map_rock;
mod woodland;
pub(crate) use woodland::{woodland_at, woodland_context, woodland_shore};
#[cfg(test)]
mod gable_tests;
pub mod pan;
pub mod preview;
mod proposal_preview;
pub use proposal_preview::proposal_mesh;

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
/// The camera seen from a grid turned in quarter steps so the viewer always stands
/// on its +x/+y side. Lighting directions are rotated into this frame with the grid.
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
    ice: bool,
    natural_upland: bool,
    natural_outcrop: bool,
    kind: Option<crate::import::Terrain>,
    sediment: Option<Surface>,
    land: bool,
    lake: bool,
    z: f32,
    rgb: [u8; 3],
    object: Option<Column>,
}
fn canopy_detail(cam: Camera) -> u8 {
    let t = ((cam.scale - 10.4) / 7.).clamp(0., 1.);
    (255. * t * t * (3. - 2. * t)).round() as u8
}
fn sample(w: &World, level: usize, x: i32, y: i32, canopy: u8) -> Sample {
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
        (
            c.land(),
            c.lake,
            if c.land() { c.height as f32 } else { 0. },
            c.rgb,
        )
    };
    let paint = c
        .biome
        .filter(|_| !c.lake && bank.as_ref().is_none_or(|b| b.distance > 0.));
    let mut kind = paint
        .or_else(|| bank.as_ref().map(|b| b.terrain))
        .or_else(|| {
            (c.lake
                && w.painted_water > 0
                && !w.base.level.get(px.floor() as i32, py.floor() as i32).lake)
                .then_some(crate::import::Terrain::Lake)
        })
        .or_else(|| {
            // A mixed overview cell carries its blended albedo. Sampling a
            // single imported pixel here would enlarge it across the region.
            if level <= 4 || !c.land() {
                w.base
                    .imported
                    .as_ref()
                    .and_then(|m| m.at(px.floor() as i32, py.floor() as i32))
            } else {
                None
            }
        });
    if is_lake
        && !kind.is_some_and(|k| {
            matches!(
                k,
                crate::import::Terrain::Sea
                    | crate::import::Terrain::Lake
                    | crate::import::Terrain::River
                    | crate::import::Terrain::Water
            )
        })
    {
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
    let polar_sea = w.base.polar
        && !c.land()
        && px >= 0.
        && py >= 0.
        && px < w.base.level.w as f32
        && py < w.base.level.h as f32;
    let sea = bank.is_none()
        && !is_land
        && kind == Some(crate::import::Terrain::Sea)
        && w.base
            .imported
            .as_ref()
            .is_some_and(|m| m.source.image.get_pixel(px as u32, py as u32).0[3] >= 80);
    let built = w.build.get(level, (x, y));
    let object = built.or_else(|| {
        let is_woodland = kind.is_some_and(crate::import::Terrain::woodland);
        if let Some(b) = &bank {
            if let Some(detail) = crate::landscape::bank_detail(b, c.biome, px, py, step) {
                return Some(detail);
            }
            let margin = if is_woodland { 0.36 } else { 0.8 };
            if b.distance < margin {
                return None;
            }
        }
        if !is_land || is_lake {
            return None;
        }
        if paint == Some(crate::import::Terrain::Jungle) {
            let (gx, gy) = (px.floor() as i32, py.floor() as i32);
            let clearing = 10 + building::noise(gx.div_euclid(4), gy.div_euclid(4)) % 33;
            if building::noise(gx, gy) % 100 < clearing {
                return None;
            }
        }
        let kind = kind?;
        let mut object = if is_woodland {
            if step > 1. || canopy == 0 {
                return None;
            }
            let shore = woodland_shore(w, px.floor() as i32, py.floor() as i32);
            crate::import::woodland_column(
                kind,
                px,
                py,
                step,
                c.woodland.unwrap_or_default(),
                shore,
            )?
        } else {
            crate::import::vegetation(kind, px, py, step)?
        };
        let planted = is_woodland && c.woodland.is_some();
        if !planted
            && w.villages.iter().any(|v| {
                (px - (v.x as f32 + 0.5)).powi(2) + (py - (v.y as f32 + 0.5)).powi(2) <= 25.
            })
        {
            return None;
        }
        // A full terrain cell is wider than a crown. The regional tone carries
        // forest coverage until individual trees can occupy their subcells.
        if canopy < 255 && (is_woodland || kind == crate::import::Terrain::Jungle) {
            let rank = (building::noise(px.floor() as i32, py.floor() as i32) >> 25) as u8;
            if canopy <= rank {
                return None;
            }
            let growth = ((canopy - rank) as f32 / 100.).min(1.);
            object.top = (f32::from(object.top) * growth).round() as u8;
            object.bottom = (f32::from(object.bottom) * growth).round() as u8;
            object.eave = (f32::from(object.eave) * growth).round() as u8;
            if object.top <= object.bottom {
                return None;
            }
        }
        // A stamp over a trunk also removes its hanging branches. Leave nearby
        // trees intact when only a path or a prop at the cell edge was placed.
        if matches!(object.side, Material::Timber | Material::BirchBark)
            && !w.build.cells().is_empty()
        {
            let (gx, gy) = (px.floor() as i32, py.floor() as i32);
            if w.build.get(4, (gx, gy)).is_some()
                && w.build.get(0, crate::import::trunk_cell(gx, gy)).is_some()
            {
                return None;
            }
        }
        Some(object)
    });
    let over_water = !is_land && object.is_some();
    Sample {
        natural_upland: w.base.seed.is_some() && kind.is_none() && c.land() && !c.lake,
        natural_outcrop: built.is_none()
            && object.is_some_and(|c| {
                matches!(
                    c.cap,
                    Material::Granite | Material::Basalt | Material::Sandstone
                )
            }),
        sediment: bank.as_ref().and_then(|b| b.sediment),
        ice: w.base.polar
            && paint.is_none()
            && c.land()
            && (py < 80. || py > w.base.level.h as f32 - 80.),
        kind: if paint.is_some() || bank.is_some() {
            kind
        } else if polar_sea {
            Some(crate::import::Terrain::Sea)
        } else if kind.is_none() && c.land() && !c.lake && w.base.seed.is_some() {
            Some(crate::cartography::generated_kind(c.rgb, c.height))
        } else {
            kind
        },
        land: is_land || sea || polar_sea || over_water,
        lake: bank
            .as_ref()
            .map_or(is_lake || sea || polar_sea || over_water, |b| {
                b.distance <= 0.
            }),
        z,
        rgb: if sea {
            crate::import::Terrain::Sea.color()
        } else if over_water && !polar_sea && bank.is_none() {
            crate::world::OCEAN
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
        if self.ice {
            return Surface::SeaIce;
        }
        if let Some(skin) = self.sediment {
            return skin;
        }
        if let Some(kind) = self.kind {
            if self.natural_upland && kind == Terrain::Mountain {
                return Surface::Meadow;
            }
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

// At each corner the four columns meeting there share the same amount of blocked skylight.
// Compare their actual vertical spans with the receiver, so a bridge deck or high canopy
// does not leave a footprint like a stone foundation.
fn contact_corners(
    center: Sample,
    near: [Sample; 4],
    diagonals: [Sample; 4],
    step: f32,
) -> [f32; 4] {
    let receiver = center
        .object
        .filter(|c| c.is_path())
        .map_or(center.z, |c| c.heights(center.z)[2]);
    let weight = |s: Sample| {
        let Some((lower, upper)) = s.solid() else {
            return 0.;
        };
        if s.object.is_some_and(|c| c.cap == Material::Crop) {
            return 0.;
        }
        let height = ((upper - receiver - 0.13) * 2.4).clamp(0., 1.);
        let clearance = (lower - receiver).max(0.);
        height * (1. - clearance / 0.85).clamp(0., 1.)
    };
    let here = weight(center);
    let [east, south, west, north] = near.map(weight);
    let diag = diagonals.map(weight);
    // An aggregated column at the edge of town covers more ground at lower LOD.
    let gain = 0.109 * (0.21 / step).min(1.);
    [
        here + north + west + diag[0],
        here + north + east + diag[1],
        here + south + east + diag[2],
        here + south + west + diag[3],
    ]
    .map(|blocked| blocked * gain)
}

fn attenuate(ink: Color32, occlusion: f32) -> Color32 {
    if occlusion <= 0. {
        return ink;
    }
    // At a footprint or beneath an eave, the last fill comes from the sky.
    Color32::from_rgba_premultiplied(
        (ink.r() as f32 * (1. - 1.16 * occlusion)).round() as u8,
        (ink.g() as f32 * (1. - occlusion)).round() as u8,
        (ink.b() as f32 * (1. - 0.75 * occlusion)).round() as u8,
        ink.a(),
    )
}
fn pitched(c: Column, l: usize) -> bool {
    l <= 2
        && c.floor != building::FOLLOW
        && (matches!(c.cap, Material::Tile | Material::Slate | Material::Thatch)
            || c.cap.is_linen())
}
fn same_finish(c: Column, n: Column) -> bool {
    c.owner == n.owner && (c.cap == n.cap || (c.cap.is_linen() && n.cap.is_linen()))
}
fn same_roof(c: Column, n: Column) -> bool {
    c.floor == n.floor && same_finish(c, n)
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
            if let Some(n) = column(x + dx, y + dy).filter(|&n| same_roof(c, n)) {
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
    let s = sample(w, l, wx, wy, canopy_detail(cam));
    if let Some(c) = s.object.filter(|&c| pitched(c, l)) {
        return s.z.max(interpolate(
            roof_profile(c, x, y, |i, j| w.build.get(l, frame.cell(i, j))),
            p.x / d - x as f32,
            p.y / d - y as f32,
        ));
    }
    s.solid().map_or(s.z, |(_, top)| top)
}
/// Heights and material sources at one ray step. Resolve the ground colours
/// only for a span that is actually visible in the first-person image.
#[derive(Clone, Copy)]
pub(crate) struct Probe {
    pub top: f32,
    pub eave: f32,
    /// Underside of a raised part (tree crown, eaves, bridge); equals `ground` otherwise.
    pub under: f32,
    pub column: Option<Column>,
    pub ground: f32,
    pub roof_swap: bool,
    pub roof_flip: bool,
    sample: Sample,
}
impl Probe {
    pub(crate) fn water(&self) -> bool {
        !self.sample.land || self.sample.lake
    }

    pub(crate) fn ground_material(
        &self,
        pos: Pos2,
        gradient: [f32; 2],
        footprint: f32,
    ) -> (Surface, [u8; 3]) {
        let s = self.sample;
        if !s.land {
            return (Surface::OpenWater, crate::world::OCEAN);
        }
        let skin = s.ground_skin(true);
        let (skin, albedo) = alpine::exposed(s, skin, pos, gradient[0], gradient[1], footprint)
            .map_or((skin, s.rgb), |rock| (rock.top, rock.top_rgb));
        (
            skin,
            crate::cartography::regional_rgb(s.kind, s.ice, albedo, pos.x, pos.y, footprint),
        )
    }
}
/// Samples the same height field as the voxel view at `level` (0 = build cells).
pub(crate) fn probe(w: &World, level: usize, p: Pos2) -> Probe {
    let d = pitch(level);
    let (x, y) = ((p.x / d).floor() as i32, (p.y / d).floor() as i32);
    let s = sample(w, level, x, y, 255);
    let ground = Probe {
        top: s.z,
        eave: s.z,
        under: s.z,
        column: None,
        ground: s.z,
        roof_swap: false,
        roof_flip: false,
        sample: s,
    };
    let Some(c) = s.object else {
        return ground;
    };
    let Some((under, top)) = s.solid() else {
        return ground;
    };
    let eave = c.heights(s.z)[1].max(s.z);
    let (top, roof_swap, roof_flip) = if pitched(c, level) {
        let z = roof_profile(c, x, y, |i, j| w.build.get(level, (i, j)));
        let [a, b, cc, dd] = z;
        let across = (b - a) + (cc - dd);
        let along = (dd - a) + (cc - b);
        let swap = if (across.abs() - along.abs()).abs() > 0.001 {
            across.abs() > along.abs()
        } else {
            w.houses.get(&c.owner).is_some_and(|h| h.turn % 2 != 0)
        };
        (
            s.z.max(interpolate(z, p.x / d - x as f32, p.y / d - y as f32)),
            swap,
            if swap { across } else { along } > 0.,
        )
    } else {
        (top, false, false)
    };
    Probe {
        top,
        eave: eave.min(top),
        under: under.min(top),
        column: Some(c),
        roof_swap,
        roof_flip,
        ..ground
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
    let canopy = canopy_detail(cam);
    let at = |x, y| {
        let (x, y) = frame.cell(x, y);
        sample(w, l, x, y, canopy)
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
        let zy = if dir.y > 1e-6 {
            (y as f32 * size - ground.y) / dir.y
        } else {
            f32::NEG_INFINITY
        };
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
    let canopy = canopy_detail(cam);
    let l = lod(cam);
    let base_ground = !w.base.is_bellaria() && l <= 3;
    let painted_ground = l <= 3 && w.painted_cells > 0;
    if l > 6 || (!base_ground && !painted_ground && w.build.cells().is_empty()) {
        return Mesh::default();
    }
    let d = pitch(l);
    // The regional map stays underneath. Let the first resolved canopy and
    // soil texels appear continuously as each terrain cell grows on screen.
    let t = ((cam.scale - 10.4) / 9.).clamp(0., 1.);
    let detail_alpha = t * t * (3. - 2. * t);
    let lo = cam.plane(r, r.left_top(), 0.);
    let hi = cam.plane(r, r.right_bottom(), 0.);
    let mut mesh = Mesh::default();
    for y in
        (lo.y / d).floor().max(0.) as i32..(hi.y / d).ceil().min(w.base.level.h as f32 / d) as i32
    {
        for x in (lo.x / d).floor().max(0.) as i32
            ..(hi.x / d).ceil().min(w.base.level.w as f32 / d) as i32
        {
            let ground = base_ground
                || (painted_ground && w.cell(x >> (4 - l), y >> (4 - l)).biome.is_some());
            let surface = ground.then(|| sample(w, l, x, y, canopy));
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
                quadrant: 0,
                step: d,
                detailed: l <= 3,
                ground_contact: [0.; 4],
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
                        .filter(|&n| same_finish(c, n))
                        .map_or(c.eave, |n| n.top) as f32
                };
                let dx = (z(1, 0) - z(-1, 0)) / (64. * d);
                let dy = (z(0, 1) - z(0, -1)) / (64. * d);
                let sun = (0.78 + 0.48 * dx - 0.28 * dy) / (1. + dx * dx + dy * dy).sqrt();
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
                let kind = s.kind;
                let center = world + vec2(d * 0.5, d * 0.5);
                let (skin, base) = if s.lake || s.ice || s.sediment.is_some() {
                    (s.ground_skin(true), s.rgb)
                } else {
                    map_rock(w, kind, s.rgb, center, s.z).unwrap_or((s.ground_skin(true), s.rgb))
                };
                let rgb =
                    crate::cartography::regional_rgb(kind, s.ice, base, center.x, center.y, d);
                (skin, rgb, shade, false)
            };
            let mut finish = Finish::new(skin, rgb, light);
            if ground
                && (detail_alpha < 1. || w.base.imported.is_some())
                && (object.is_none() || w.build.get(l, (x, y)).is_none())
            {
                let coverage = w.base.imported.as_ref().map_or(1., |m| {
                    f32::from(m.source.image.get_pixel(world.x as u32, world.y as u32).0[3]) / 255.
                });
                finish.ink = finish.ink.gamma_multiply(detail_alpha * coverage);
            }
            prism.top([0.; 4], finish, swap);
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
                if pitched.is_some() && neighbor.is_some_and(|n| same_roof(c, n)) {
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
    quadrant: usize,
    step: f32,
    detailed: bool,
    ground_contact: [f32; 4],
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

    // At regional scale each footprint gets its area colour. Introduce
    // filtered local detail over that colour as a continuous zoom gesture.
    fn terrain(skin: Surface, rgb: [u8; 3], light: f32, detail: f32, mut draw: impl FnMut(Self)) {
        if detail < 1. {
            draw(Self::new(Surface::Plain, rgb, light));
        }
        if detail > 0. {
            let mut finish = Self::new(skin, rgb, light);
            if detail < 1. {
                finish.ink = finish.ink.gamma_multiply(detail);
            }
            draw(finish);
        }
    }
}
fn textured(mesh: &mut Mesh, points: [Pos2; 4], uv: [Pos2; 4], color: Color32) {
    textured_corners(mesh, points, uv, [color; 4]);
}
fn textured_corners(mesh: &mut Mesh, points: [Pos2; 4], uv: [Pos2; 4], colors: [Color32; 4]) {
    let i = mesh.vertices.len() as u32;
    mesh.vertices.extend(
        points
            .into_iter()
            .zip(uv)
            .zip(colors)
            .map(|((pos, uv), color)| Vertex { pos, uv, color }),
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
    /// A ground top with explicit texture coordinates (the draped fine map).
    fn uv_top(&mut self, z: [f32; 4], uv: [Pos2; 4], colors: [Color32; 4]) {
        textured_corners(
            self.mesh,
            std::array::from_fn(|i| self.base[i] - vec2(0., z[i] * self.rise)),
            uv,
            colors,
        );
    }
    fn top(&mut self, z: [f32; 4], finish: Finish, swap: bool) {
        self.lit_top(z, finish, swap, [0.; 4]);
    }
    fn lit_top(&mut self, z: [f32; 4], finish: Finish, swap: bool, contact: [f32; 4]) {
        self.colored_top(
            z,
            finish.skin,
            swap,
            contact.map(|amount| attenuate(finish.ink, amount)),
        );
    }
    fn colored_top(&mut self, z: [f32; 4], skin: Surface, swap: bool, colors: [Color32; 4]) {
        let span = |start| [start / skin.period(), (start + self.step) / skin.period()];
        let x = span(self.world.x);
        let y = span(self.world.y);
        // Use the actual roof plane, including the slope where two gables
        // meet. Across a flat patch keep the object's fallback orientation.
        let mut world_z = z;
        world_z.rotate_left(self.quadrant);
        let [a, b, c, d] = world_z;
        let across = (b - a) + (c - d);
        let along = (d - a) + (c - b);
        let swap = if skin.runs_down_roof() && (across.abs() - along.abs()).abs() > 0.001 {
            across.abs() > along.abs()
        } else {
            swap
        };
        let (u, mut v) = if swap { (y, x) } else { (x, y) };
        if skin.runs_down_roof() {
            let rise = if swap { across } else { along };
            if rise > 0. {
                v = v.map(|t| -t);
            }
        }
        let mut uv = skin.quad_uv(u, v);
        if swap {
            uv.swap(1, 3);
        }
        uv.rotate_right(self.quadrant);
        textured_corners(
            self.mesh,
            std::array::from_fn(|i| self.base[i] - vec2(0., z[i] * self.rise)),
            uv,
            colors,
        );
    }
    fn wall_light(&self, edge: usize) -> f32 {
        [0.71, 1.04, 1.14, 0.79][(edge + 4 - self.quadrant) % 4]
    }

    // Endpoints along this wall in world space. The frame only decides which wall is visible.
    fn wall_span(&self, edge: usize) -> [f32; 2] {
        match (edge + 4 - self.quadrant) % 4 {
            0 => [self.world.y, self.world.y + self.step],
            1 => [self.world.x + self.step, self.world.x],
            2 => [self.world.y + self.step, self.world.y],
            _ => [self.world.x, self.world.x + self.step],
        }
    }
    fn face(
        &mut self,
        edge: usize,
        low: f32,
        high: f32,
        finish: Finish,
        contact: Option<(f32, f32)>,
    ) {
        if high <= low + 0.001 {
            return;
        }
        let skin = finish.skin;
        let (a, b) = if edge == 0 {
            (self.base[1], self.base[2])
        } else {
            (self.base[2], self.base[3])
        };
        let [u, v] = self.wall_span(edge);
        let (u, v) = (u / skin.period(), v / skin.period());
        let period = skin.period() * 4.;
        let mut z = low;
        while z < high - 0.0001 {
            let mut next = if skin == Surface::Plain {
                high
            } else {
                high.min(((z / period).floor() + 1.) * period)
            };
            // End the gradient before the middle of a tall facade. The bounds can
            // be the top of a doorstep and the underside of an adjoining eave.
            const REACH: f32 = 0.32;
            if let Some((floor, ceiling)) = contact {
                for cutoff in [floor + REACH, ceiling - REACH] {
                    if cutoff > z + 0.001 {
                        next = next.min(cutoff);
                    }
                }
            }
            let hi = vec2(0., next * self.rise);
            let lo = vec2(0., z * self.rise);
            let uv = skin.quad_uv([u, v], [-next / period, -z / period]);
            let points = [a - hi, b - hi, b - lo, a - lo];
            if let Some((floor, ceiling)) = contact {
                let at = |h: f32| {
                    let gap = (h - floor).min(ceiling - h);
                    attenuate(finish.ink, 0.23 * (1. - gap / REACH).clamp(0., 1.))
                };
                let (top, bottom) = (at(next), at(z));
                textured_corners(self.mesh, points, uv, [top, top, bottom, bottom]);
            } else {
                textured(self.mesh, points, uv, finish.ink);
            }
            z = next;
        }
    }
    /// Part of a wall face: from `t0` to `t1` across its width (0 at the
    /// face's first corner) and from `low` to `high`. Facade details at a finer
    /// grain than the build cell are laid over the full-width bands with this.
    fn face_part(&mut self, edge: usize, low: f32, high: f32, t: [f32; 2], finish: Finish) {
        if high <= low + 0.001 || t[1] <= t[0] {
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
        let (pa, pb) = (a.lerp(b, t[0]), a.lerp(b, t[1]));
        let span = |t: f32| (u + (v - u) * t) / skin.period();
        let period = skin.period() * 4.;
        let uv = skin.quad_uv([span(t[0]), span(t[1])], [-high / period, -low / period]);
        let (hi, lo) = (vec2(0., high * self.rise), vec2(0., low * self.rise));
        textured(
            self.mesh,
            [pa - hi, pb - hi, pb - lo, pa - lo],
            uv,
            finish.ink,
        );
    }
    fn exposed(&mut self, edge: usize, n: Sample, lo: f32, hi: f32, finish: Finish) {
        let lo = lo.max(n.z);
        // Keep the small steps within a leafy crown or a row of crops from outlining
        // each voxel. The trunk, masonry and timber still meet the ground normally.
        let leafy = matches!(
            finish.skin,
            Surface::Leaves
                | Surface::Needles
                | Surface::Tropical
                | Surface::PalmFronds
                | Surface::Juniper
                | Surface::Meadow
        );
        let contact = |floor, ceiling| {
            (self.detailed && n.land && !n.lake && !leafy).then_some((floor, ceiling))
        };
        if let Some((start, end)) = n.solid() {
            let (under, above) = (contact(n.z, start), contact(end, f32::INFINITY));
            self.face(edge, lo, hi.min(start), finish, under);
            self.face(edge, lo.max(end), hi, finish, above);
        } else {
            self.face(edge, lo, hi, finish, contact(n.z, f32::INFINITY));
        }
    }
    fn object(
        &mut self,
        s: Sample,
        near: [Sample; 4],
        c: Column,
        at: (i32, i32),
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
                | Material::Juniper
        );
        let cloth = c.cap.is_linen();
        let roof = cloth || matches!(c.cap, Material::Tile | Material::Slate | Material::Thatch);
        let grain = 0.96 + (building::noise(at.0, at.1) % 9) as f32 * 0.009;
        let height = |n: Sample| {
            n.object
                .filter(|&o| same_finish(c, o))
                .map_or(if leafy { top - self.step * 3. } else { top }, |o| {
                    o.heights(n.z)[2]
                })
        };
        let heights = near.map(height);
        let dx = (heights[0] - heights[2]) * 0.125 / self.step;
        let dy = (heights[1] - heights[3]) * 0.125 / self.step;
        let key = Frame::turn(self.quadrant as i32, pos2(0.61, -0.35));
        let diffuse = |dx: f32, dy: f32| {
            0.68 + 0.56
                * ((0.72 + key.x * dx + key.y * dy) / (1. + dx * dx + dy * dy).sqrt())
                    .clamp(-0.24, 1.)
        };
        let detailed = self.detailed;
        let skin = |m| {
            if detailed && leafy && m == Material::Timber {
                Surface::Bark
            } else if detailed {
                Surface::for_material(m)
            } else {
                Surface::Plain
            }
        };
        for (edge, n) in near[..2].iter().copied().enumerate() {
            let gain = self.wall_light(edge) * grain * shadow;
            let mut details: Vec<(f32, f32, [f32; 2], Finish)> = Vec::new();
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
                let support = if c.side == Material::Timber && c.cap == Material::Timber {
                    Material::Timber
                } else {
                    Material::Stone
                };
                band(base, bottom, support, 0.82);
            }
            let foot = bottom.max(base);
            let wh = eave - foot;
            if c.cap == Material::Verdigris && c.side == Material::AmberGlass && wh > 4. {
                let gallery = foot + wh * 0.73;
                let sill = foot + wh * 0.78;
                band(foot, gallery, Material::Limestone, 1.);
                band(gallery, sill, Material::Slate, 0.84);
                let window = foot + wh * 0.96;
                if (at.0 + at.1).rem_euclid(4) == 0 {
                    band(sill, window, Material::Timber, 0.9);
                } else {
                    band(sill, window, Material::AmberGlass, 1.1);
                }
                band(window, eave, Material::Timber, 1.);
            } else if detailed
                && c.side == Material::Mortar
                && c.cap == Material::Slate
                && c.owner != 0
            {
                let at_h = |t: f32| foot + wh * t;
                band(foot, at_h(0.38), Material::Limestone, 1.);
                band(at_h(0.38), at_h(0.55), Material::Slate, 0.53);
                band(at_h(0.55), at_h(0.76), Material::Limestone, 1.);
                band(at_h(0.76), at_h(0.89), Material::Slate, 0.56);
                band(at_h(0.89), eave, Material::Limestone, 1.);
            } else if detailed && c.side == Material::BarrelStave && c.owner != 0 {
                let at_h = |t: f32| foot + wh * t;
                band(foot, at_h(0.15), c.side, 0.90);
                band(at_h(0.15), at_h(0.25), Material::IronOre, 0.7);
                band(at_h(0.25), at_h(0.73), c.side, 1.);
                band(at_h(0.73), at_h(0.84), Material::IronOre, 0.7);
                band(at_h(0.84), eave, c.side, 0.95);
            } else if detailed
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
                // Finer than a build cell: frames, glazing bars, sills, shutters
                // and door planks, laid over the bands across the face's width.
                // Skip faces where something solid stands in front of the
                // openings; an eave overhanging above them does not count.
                if n.solid()
                    .is_none_or(|(start, end)| start >= at_h(0.83) || end <= at_h(0.2))
                {
                    // Neighbours along this wall, at the face's first and last corner.
                    let (first, last) = if edge == 0 {
                        (near[3], near[1])
                    } else {
                        (near[0], near[2])
                    };
                    let side_of =
                        |s: Sample| s.object.filter(|o| o.owner == c.owner).map(|o| o.side);
                    let (before, after) = (side_of(first), side_of(last));
                    let wood = |rgb: [u8; 3], light: f32| {
                        Finish::new(skin(Material::Timber), rgb, gain * light)
                    };
                    let frame = Material::Timber.rgb();
                    match c.side {
                        Material::Glass => {
                            let (lo, hi) = (at_h(0.36), at_h(0.83));
                            for (open, t) in [(before, [0., 0.18]), (after, [0.82, 1.])] {
                                if open != Some(Material::Glass) {
                                    details.push((lo, hi, t, wood(frame, 1.02)));
                                }
                            }
                            // A glazing bar down the middle of each pane.
                            details.push((at_h(0.40), at_h(0.79), [0.44, 0.56], wood(frame, 1.08)));
                            // A pale sill that catches the light.
                            details.push((
                                at_h(0.33),
                                at_h(0.37),
                                [0., 1.],
                                wood([196, 178, 150], 1.12),
                            ));
                        }
                        Material::Door => {
                            let (lo, hi) = (at_h(0.2), at_h(0.74));
                            for t in [0.31, 0.64] {
                                details.push((lo, hi, [t, t + 0.06], wood(frame, 0.62)));
                            }
                            for (open, t) in [(before, [0., 0.15]), (after, [0.85, 1.])] {
                                if open != Some(Material::Door) {
                                    details.push((lo, hi + 0.02, t, wood(frame, 0.95)));
                                }
                            }
                        }
                        Material::Plaster => {
                            // A painted shutter beside a window, folded back against the wall.
                            let palette: [[u8; 3]; 4] =
                                [[66, 96, 66], [122, 50, 42], [58, 84, 118], [104, 84, 52]];
                            let paint = palette[(building::noise(c.owner as i32, 31) % 4) as usize];
                            let (lo, hi) = (at_h(0.38), at_h(0.81));
                            if before == Some(Material::Glass) {
                                details.push((lo, hi, [0., 0.42], wood(paint, 1.0)));
                                details.push((lo, hi, [0.19, 0.23], wood(paint, 0.8)));
                            }
                            if after == Some(Material::Glass) {
                                details.push((lo, hi, [0.58, 1.], wood(paint, 1.0)));
                                details.push((lo, hi, [0.77, 0.81], wood(paint, 0.8)));
                            }
                        }
                        _ => {}
                    }
                }
            } else {
                band(foot, eave, c.side, if leafy { 0.80 } else { 0.98 });
            }
            if leafy {
                let lo = eave.max(base);
                let split = lo + (top - lo) * 0.34;
                band(lo, split, c.cap, 0.70);
                band(split, top, c.cap, 0.96);
            } else if let Some(z) = profile {
                // Joined roofs meet at the top. A thin projecting eave still exposes
                // the gable between the wall plate and the underside of that eave.
                let (a, b) = if edge == 0 { (1, 2) } else { (2, 3) };
                let foot = eave.max(base).max(n.z);
                let solid = n.solid();
                let below = solid.map(|(start, _)| (foot, start));
                let joined = n.object.is_some_and(|o| same_roof(c, o));
                let above = (!joined)
                    .then(|| (solid.map_or(foot, |(_, end)| foot.max(end)), f32::INFINITY));
                for (lo, ceiling) in below.into_iter().chain(above) {
                    if z[a].max(z[b]).min(ceiling) > lo {
                        let za = z[a].clamp(lo, ceiling);
                        let zb = z[b].clamp(lo, ceiling);
                        let point = |i: usize, h: f32| self.base[i] - vec2(0., h * self.rise);
                        // These spans have unequal corner heights. Map the
                        // wall grain up from the eave even in triangular ends.
                        let ends = self.wall_span(edge);
                        let panel_uv = |mat, za, zb, low_b, low_a| {
                            let panel = skin(mat);
                            let period = panel.period();
                            let uv = |i: usize, z| {
                                panel.uv(ends[i] / period, (eave - z) / (4. * period))
                            };
                            [uv(0, za), uv(1, zb), uv(1, low_b), uv(0, low_a)]
                        };
                        if cloth {
                            textured(
                                self.mesh,
                                [point(a, za), point(b, zb), point(b, lo), point(a, lo)],
                                panel_uv(c.cap, za, zb, lo, lo),
                                skin(c.cap).light(c.cap.rgb(), gain),
                            );
                            continue;
                        }
                        let timber =
                            skin(Material::Timber).light(Material::Timber.rgb(), gain * 0.82);
                        let ba = (z[a] - 0.15).clamp(lo, za);
                        let bb = (z[b] - 0.15).clamp(lo, zb);
                        let along = if edge % 2 == self.quadrant % 2 {
                            at.1
                        } else {
                            at.0
                        };
                        let (mat, wall) = if along.rem_euclid(5) == 0 {
                            (Material::Timber, timber)
                        } else {
                            (
                                Material::Plaster,
                                skin(Material::Plaster).light(Material::Plaster.rgb(), gain * 0.89),
                            )
                        };
                        if ba.max(bb) > lo {
                            textured(
                                self.mesh,
                                [point(a, ba), point(b, bb), point(b, lo), point(a, lo)],
                                panel_uv(mat, ba, bb, lo, lo),
                                wall,
                            );
                        }
                        if za > ba || zb > bb {
                            textured(
                                self.mesh,
                                [point(a, za), point(b, zb), point(b, bb), point(a, ba)],
                                panel_uv(Material::Timber, za, zb, bb, ba),
                                timber,
                            );
                        }
                    }
                }
            } else {
                band(eave.max(base), top, c.cap, if roof { 0.90 } else { 1. });
            }
            for (lo, hi, t, finish) in details {
                self.face_part(edge, lo, hi, t, finish);
            }
        }
        let mut world_heights = heights;
        world_heights.rotate_left(self.quadrant);
        let swap = roof
            && (world_heights[0] - top)
                .abs()
                .max((world_heights[2] - top).abs())
                > (world_heights[1] - top)
                    .abs()
                    .max((world_heights[3] - top).abs());
        let cap = skin(c.cap);
        if let Some(z) = profile.filter(|_| cap.runs_down_roof()) {
            // A roof corner averages the four meeting column tops. Combining
            // that mean with each adjacent pair gives a shared corner slope,
            // including across the valley between two intersecting gables.
            let [east, south, west, north] = heights;
            let scale = 0.25 / self.step;
            let slopes = [
                (top + north - 2. * z[0], top + west - 2. * z[0]),
                (2. * z[1] - top - north, top + east - 2. * z[1]),
                (2. * z[2] - top - south, 2. * z[2] - top - east),
                (top + south - 2. * z[3], 2. * z[3] - top - west),
            ];
            let colors =
                slopes.map(|(x, y)| cap.light(c.cap.rgb(), diffuse(x * scale, y * scale) * shadow));
            self.colored_top(z, cap, swap, colors);
            return;
        }
        let light = if leafy || roof { diffuse(dx, dy) } else { 1.14 };
        self.lit_top(
            profile.unwrap_or([top; 4]),
            Finish::new(skin(c.cap), c.cap.rgb(), light * grain * shadow),
            swap,
            if c.is_path() {
                self.ground_contact
            } else {
                [0.; 4]
            },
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
pub fn mesh(rect: Rect, cam: Camera, w: &World) -> Mesh {
    mesh_scene(rect, cam, w, None, None)
}

/// Vertices use material-atlas coordinates. Rescale once for the shared
/// texture after terrain and proposal geometry have been combined.
pub fn mesh_scene(
    rect: Rect,
    cam: Camera,
    w: &World,
    plan: Option<&building::Plan>,
    drape: Option<(crate::drape::Mapping, f32)>,
) -> Mesh {
    let proposal = plan.map(|plan| proposal_preview::layer(rect, cam, w, plan, world_lod(cam, w)));
    render(
        rect,
        cam,
        w,
        &mut pan::Samples::default(),
        None,
        None,
        proposal,
        drape,
    )
}

#[cfg(test)]
pub fn mesh_with_proposal(rect: Rect, cam: Camera, w: &World, plan: &building::Plan) -> Mesh {
    mesh_scene(rect, cam, w, Some(plan), None)
}

#[cfg(test)]
pub fn mesh_draped(
    rect: Rect,
    cam: Camera,
    w: &World,
    drape: Option<(crate::drape::Mapping, f32)>,
) -> Mesh {
    mesh_scene(rect, cam, w, None, drape)
}

fn render(
    rect: Rect,
    cam: Camera,
    w: &World,
    grid: &mut pan::Samples,
    mut columns: Option<&mut pan::Columns>,
    lighting: Option<&mut pan::Lighting>,
    mut proposal: Option<proposal_preview::Layer>,
    drape: Option<(crate::drape::Mapping, f32)>,
) -> Mesh {
    let level = world_lod(cam, w);
    let step = pitch(level);
    let frame = Frame::new(cam, rect);
    let b = bounds(cam, rect, 0., CEILING);
    let (width, height) = (w.base.level.w as i32, w.base.level.h as i32);
    let mut painted_canopy = false;
    // First reject whole terrain cells vertically, before expanding them into microvoxels.
    let b = if level < 4 {
        let mut visible = Rect::NOTHING;
        let have_build = !w.build.cells().is_empty();
        let (cos, sin) = cam.axes();
        let (dx, dy) = (sin * cam.tilt() * cam.scale, cos * cam.tilt() * cam.scale);
        let rise = cam.relief() * cam.scale;
        let (near, far) = (dx.min(0.) + dy.min(0.), dx.max(0.) + dy.max(0.));
        for y in (b.top().floor() as i32 - 1).max(0)..(b.bottom().ceil() as i32 + 1).min(height) {
            for x in (b.left().floor() as i32 - 1).max(0)..(b.right().ceil() as i32 + 1).min(width)
            {
                let c = w.cell(x, y);
                let grove = matches!(
                    c.biome,
                    Some(
                        crate::import::Terrain::Forest
                            | crate::import::Terrain::Taiga
                            | crate::import::Terrain::Jungle
                    )
                );
                painted_canopy |= grove;
                let built = have_build && w.build.get(4, (x, y)).is_some();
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
                if !any_land && !built && !w.base.polar && w.base.imported.is_none() {
                    continue;
                }
                let top = if built {
                    CEILING
                } else if w.base.imported.is_some() || grove {
                    hi as f32 + 5.
                } else {
                    hi as f32
                };
                let origin_y = rect.center().y
                    + (x as f32 - cam.center[0]) * dx
                    + (y as f32 - cam.center[1]) * dy;
                let min_y = origin_y + near - top * rise;
                let max_y = origin_y + far - lo as f32 * rise;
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
        return proposal.map_or_else(Mesh::default, |layer| layer.mesh);
    }
    let world = Rect::from_min_size(Pos2::ZERO, vec2(width as f32, height as f32));
    let detailed = level <= 3;
    let blend = ((cam.scale - 10.4) / 8.).clamp(0., 1.);
    let material_detail = blend * blend * (3. - 2. * blend);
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
        return proposal.map_or_else(Mesh::default, |layer| layer.mesh);
    }
    let x0 = (b.left() / step).floor() as i32;
    let y0 = (b.top() / step).floor() as i32;
    let x1 = (b.right() / step).ceil() as i32;
    let y1 = (b.bottom() / step).ceil() as i32;
    if x0 >= x1 || y0 >= y1 {
        return proposal.map_or_else(Mesh::default, |layer| layer.mesh);
    }
    let canopy = painted_canopy
        || detailed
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
    const CAST_OFFSETS: [i32; 10] = [1, 2, 3, 5, 7, 10, 14, 19, 25, 32];
    const CAST_SLOPES: [f32; 3] = [0.39, 0.55, 0.71];
    const CANOPY_SLOPE: f32 = 0.53;
    // Rays travel toward a fixed sun in world space. Only that side of
    // the rotated frame needs the extended halo; other neighbours need one cell.
    let reach_x = if cast {
        CAST_OFFSETS[CAST_OFFSETS.len() - 1]
    } else if canopy {
        canopy_reach
    } else {
        1
    };
    let reach_y = if cast {
        (reach_x as f32 * CAST_SLOPES[CAST_SLOPES.len() - 1]).round() as i32
    } else if canopy {
        (canopy_reach as f32 * CANOPY_SLOPE).round().max(1.) as i32
    } else {
        1
    };
    let reach = frame.to_frame(pos2(-reach_x as f32, reach_y as f32));
    let grid_x = x0 + (reach.x as i32).min(-1)..x1 + (reach.x as i32).max(1);
    let grid_y = y0 + (reach.y as i32).min(-1)..y1 + (reach.y as i32).max(1);
    let stride = grid_x.len();
    let grid_origin = (grid_x.start, grid_y.start);
    let samples = grid.fetch(
        w,
        level,
        canopy_detail(cam),
        frame,
        grid_x,
        grid_y,
    );
    if let Some(columns) = columns.as_deref_mut() {
        columns.begin(x0..x1, y0..y1, cast, canopy);
    }
    let mut lighting = lighting
        .filter(|_| level == 0 && (cast || canopy))
        .and_then(|cache| {
            cache
                .begin(x0..x1, y0..y1, (frame.q, cast, canopy))
                .then_some(cache)
        });
    // The stride, ray rise and penumbra stay constant for the whole mesh.
    let sample_offset = |x, y| {
        let p = frame.to_frame(pos2(x, y));
        p.y as isize * stride as isize + p.x as isize
    };
    let cast_taps = CAST_SLOPES.map(|slope| {
        CAST_OFFSETS.map(|offset| {
            let distance = offset as f32 * step;
            (
                sample_offset(-(offset as f32), (offset as f32 * slope).round()),
                distance * 2.45,
                0.18 + distance * 0.65,
            )
        })
    });
    let canopy_taps = [0.14, 0.32, 0.56, 0.81, 1.].map(|k| {
        let off = (canopy_reach as f32 * k).round().max(1.);
        (
            sample_offset(-off, (off * CANOPY_SLOPE).round()),
            off * step * 2.45,
        )
    });
    let ground_key = frame.to_frame(pos2(0.6, -0.33));
    let origin = frame.project(x0 as f32 * step, y0 as f32 * step, 0.);
    let ex = vec2(frame.c, frame.s * frame.tilt) * cam.scale * step;
    let ey = vec2(-frame.s, frame.c * frame.tilt) * cam.scale * step;
    // Build each column in local coordinates. Cached and freshly drawn faces
    // then round identically when placed at their current screen position.
    let local_base = [Pos2::ZERO, ex.to_pos2(), (ex + ey).to_pos2(), ey.to_pos2()];
    let rise = cam.relief() * cam.scale;
    let mut mesh = Mesh::default();
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = (y - grid_origin.1) as usize * stride + (x - grid_origin.0) as usize;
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
            // A smoothed roof corner can borrow height from an adjacent column on the same floor.
            // Ground tufts also extend a little above a bare cell.
            let ceiling = s.object.map_or(s.z + 0.25, |c| {
                let top = if pitched(c, level) {
                    f32::from(c.floor + 255) / 16.
                } else {
                    c.heights(s.z)[2]
                };
                s.z.max(top)
            });
            if o.y - ceiling * rise > rect.bottom() {
                continue;
            }
            if let Some(layer) = &mut proposal {
                layer.append_before((y, x), &mut mesh);
            }
            let cached = columns.as_deref_mut().map(|c| c.block(x, y));
            if cached.as_ref().is_some_and(|b| b.reuse(x, y, o, &mut mesh)) {
                continue;
            }
            let first_vertex = mesh.vertices.len();
            let first_index = mesh.indices.len();
            let neighbors = [
                samples[idx + 1],
                samples[idx + stride],
                samples[idx - 1],
                samples[idx - stride],
            ];
            let ground_contact =
                if detailed && !s.lake && s.object.is_none_or(|c| c.bottom > 0 || c.is_path()) {
                    contact_corners(
                        s,
                        neighbors,
                        [
                            samples[idx - stride - 1],
                            samples[idx - stride + 1],
                            samples[idx + stride + 1],
                            samples[idx + stride - 1],
                        ],
                        step,
                    )
                } else {
                    [0.; 4]
                };
            let (wx, wy) = frame.cell(x, y);
            let mut prism = Prism {
                mesh: &mut mesh,
                base: local_base,
                rise,
                world: pos2(wx as f32 * step, wy as f32 * step),
                quadrant: frame.q as usize,
                step,
                detailed,
                ground_contact,
            };
            let trace = |height: f32| {
                if !cast {
                    if canopy {
                        let mut shade = 0.0_f32;
                        for &(delta, rise) in &canopy_taps {
                            if let Some((lower, upper)) =
                                samples[idx.wrapping_add_signed(delta)].solid()
                            {
                                let ray = height + 0.09 + rise;
                                shade = shade.max(
                                    ((upper - ray + 0.4) * 1.4).clamp(0., 1.)
                                        * ((ray - lower + 0.4) * 1.4).clamp(0., 1.),
                                );
                            }
                        }
                        return 1. - shade * 0.31;
                    }
                    return 1.;
                }
                let mut occlusion = 0.;
                for taps in &cast_taps {
                    let mut ray = 0.0_f32;
                    for &(delta, rise, penumbra) in taps {
                        let n = samples[idx.wrapping_add_signed(delta)];
                        let ray_z = height + 0.12 + rise;
                        if let Some((lower, upper)) = n.solid() {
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
                1. - occlusion * 0.143
            };
            let mut receiver = lighting.as_deref_mut().map(|cache| cache.at(x, y));
            let mut shadow = |height: f32, surface: usize| {
                let Some(slot) = receiver.as_deref_mut() else {
                    return trace(height);
                };
                if slot[surface] < 0. {
                    slot[surface] = trace(height);
                }
                slot[surface]
            };
            // A closed column covers its entire ground quad. A raised deck
            // or an eave above a cut in the terrain can still reveal the floor.
            let ground_visible = level != 0
                || s.object.is_none_or(|c| {
                    let [bottom, eave, top] = c.heights(s.z);
                    let cover = if pitched(c, level) { eave } else { top };
                    (c.bottom != 0 && bottom > s.z) || cover <= s.z
                });
            let skin = s.ground_skin(true);
            let (shade, rock, rgb) = if ground_visible
                || s.natural_outcrop
                || s.z > neighbors[0].z.min(neighbors[1].z)
            {
                let dx = (neighbors[0].z - neighbors[2].z) * 0.125 / step;
                let dy = (neighbors[1].z - neighbors[3].z) * 0.125 / step;
                let sun = ((0.75 + ground_key.x * dx + ground_key.y * dy)
                    / (1. + dx * dx + dy * dy).sqrt())
                .clamp(-0.28, 1.);
                let center = pos2((wx as f32 + 0.5) * step, (wy as f32 + 0.5) * step);
                let gradient = frame.to_world(pos2(dx, dy));
                let rock = alpine::exposed(s, skin, center, gradient.x, gradient.y, step);
                let base = rock.as_ref().map_or(s.rgb, |r| r.top_rgb);
                let rgb =
                    crate::cartography::regional_rgb(s.kind, s.ice, base, center.x, center.y, step);
                ((0.75 + sun * 0.39) * shadow(s.z, 0), rock, rgb)
            } else {
                (1., None, s.rgb)
            };
            let (ground_skin, albedo, side_skin, side_albedo, face_contrast) = rock
                .as_ref()
                .map_or((skin, s.rgb, skin, s.rgb, 1.), |rock| {
                    (
                        rock.top,
                        rock.top_rgb,
                        rock.face,
                        rock.face_rgb,
                        1. - 0.78 * rock.exposure,
                    )
                });
            // Apply the same regional variation to risers without looking up
            // the terrain pattern a second time. Snow on a shelf keeps its own albedo.
            let side_rgb = std::array::from_fn(|i| {
                (i16::from(side_albedo[i]) + i16::from(rgb[i]) - i16::from(albedo[i])).clamp(0, 255)
                    as u8
            });
            // Sample the fine map in world coordinates irrespective of the view
            // quadrant. Sculpted banks, glacial ice and exposed rock carry
            // location-specific material colours that should survive the transition.
            let draped = drape
                .filter(|_| {
                    ground_visible && !s.lake && s.sediment.is_none() && !s.ice && rock.is_none()
                })
                .and_then(|(mapping, alpha)| {
                    let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| {
                        frame.to_world(pos2((x + i) as f32 * step, (y + j) as f32 * step))
                    });
                    let uv = mapping.drape(corners)?;
                    Some((
                        uv.map(|p| pos2(p.x / mapping.material.x, p.y / mapping.material.y)),
                        alpha,
                    ))
                });
            if let Some((uv, alpha)) = draped {
                let ink = Finish::new(Surface::Plain, [255; 3], shade).ink;
                prism.uv_top([s.z; 4], uv, ground_contact.map(|c| attenuate(ink, c)));
                let detail = material_detail * (1. - alpha);
                if detail > 0.01 {
                    let mut finish = Finish::new(ground_skin, rgb, shade);
                    finish.ink = finish.ink.gamma_multiply(detail);
                    prism.lit_top([s.z; 4], finish, false, ground_contact);
                }
            } else if ground_visible {
                Finish::terrain(ground_skin, rgb, shade, material_detail, |finish| {
                    prism.lit_top([s.z; 4], finish, false, ground_contact);
                });
            }
            // Riverbed silt follows the bank's slope. Keep individual voxel
            // risers softer here while retaining pronounced faces on bare rock.
            let ledge_contrast = if s.sediment.is_some() {
                0.38
            } else {
                face_contrast
            };
            for (edge, n) in neighbors[..2].iter().enumerate() {
                if s.z <= n.z + 0.001 {
                    continue;
                }
                let ledge = ((s.z - n.z) * rise / 5.).clamp(0., 1.)
                    * ledge_contrast
                    * (0.42 + 0.58 * material_detail);
                let side = 0.09 + 0.83 * prism.wall_light(edge);
                Finish::terrain(
                    side_skin,
                    side_rgb,
                    shade + (side - shade) * ledge,
                    material_detail,
                    |finish| prism.face(edge, n.z, s.z, finish, None),
                );
            }
            if let Some((c, outcrop)) = s.object.zip(rock.filter(|_| s.natural_outcrop)) {
                // Loose stones weather with their parent cliff. Authored blocks keep the
                // material selected by the builder, even on the same summit.
                let top = c.heights(s.z)[2];
                let light = shadow(top, 1);
                for (edge, &n) in neighbors[..2].iter().enumerate() {
                    let gain = 0.39 + 0.55 * prism.wall_light(edge);
                    prism.exposed(
                        edge,
                        n,
                        s.z,
                        top,
                        Finish::new(outcrop.face, outcrop.face_rgb, gain * light),
                    );
                }
                prism.top(
                    [top; 4],
                    Finish::new(outcrop.top, outcrop.top_rgb, shade),
                    false,
                );
            } else if let Some(c) = s.object {
                let profile = pitched(c, level).then(|| {
                    roof_profile(c, x, y, |i, j| {
                        let index =
                            idx as isize + (j - y) as isize * stride as isize + (i - x) as isize;
                        samples[index as usize].object
                    })
                });
                prism.object(
                    s,
                    neighbors,
                    c,
                    (wx, wy),
                    shadow(c.heights(s.z)[2], 1),
                    profile,
                );
            } else if ground_skin == Surface::Meadow && level == 0 {
                let seed = building::noise(wx, wy);
                if seed.is_multiple_of(37) {
                    prism.tuft(s.z, rgb, shade, seed);
                }
            }
            if let Some(block) = cached {
                block.store(x, y, &mesh, first_vertex, first_index);
            }
            for vertex in &mut mesh.vertices[first_vertex..] {
                vertex.pos += o.to_vec2();
            }
        }
    }
    if let Some(layer) = &mut proposal {
        layer.append_before((i32::MAX, i32::MAX), &mut mesh);
    }
    mesh
}

#[cfg(test)]
mod contact_tests {
    use super::*;

    #[test]
    fn a_wall_casts_onto_the_same_ground_when_the_camera_orbits() {
        let source = crate::import::Source {
            name: "Äng".into(),
            original_size: [12, 12],
            image: image::RgbaImage::from_pixel(12, 12, image::Rgba([148, 157, 94, 255])),
        };
        let mut world = World::new(crate::import::interpret_with(
            std::sync::Arc::new(source),
            vec![],
            crate::import::ImportRules::CleanBiomes,
        ));
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(220., 180.));
        let x = 86;
        let y = 80;
        let z = sample(&world, 0, x, y, 255).z;
        let step = pitch(0);
        let center = pos2(x as f32 + 0.5, y as f32 + 0.5) * step;
        let ground_ink = |world: &World, turn: f32| {
            let mut cam = Camera {
                voxel: true,
                turn,
                scale: 160.,
                ..Camera::default()
            };
            cam.pin(rect, rect.center(), center, z);
            let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| {
                cam.project(rect, (x + i) as f32 * step, (y + j) as f32 * step, z)
            });
            let mesh = mesh(rect, cam, world);
            let top = mesh
                .vertices
                .windows(4)
                .find(|quad| {
                    corners.iter().all(|p| quad.iter().any(|v| v.pos.distance(*p) < 0.02))
                })
                .expect("markytan under provpunkten");
            top[0].color
        };
        let sunlit = ground_ink(&world, 25.);
        let wall = Column {
            owner: 0,
            floor: building::FOLLOW,
            bottom: 0,
            eave: 48,
            top: 48,
            side: Material::Stone,
            cap: Material::Stone,
        };
        world.build.apply(
            (77..82)
                .flat_map(|x| (81..88).map(move |y| ((x, y), Some(wall))))
                .collect(),
        );
        let shadow = ground_ink(&world, 25.);
        assert!(shadow.g() + 15 < sunlit.g());
        for heading in [115., 205., 295.] {
            assert_eq!(ground_ink(&world, heading), shadow);
        }
    }

    #[test]
    fn foundation_shades_shared_corners_and_leaves_clearance_below_a_high_deck() {
        let ground = Sample {
            land: true,
            z: 12.,
            ..Default::default()
        };
        let wall = Column {
            owner: 1,
            floor: 192,
            bottom: 0,
            eave: 28,
            top: 32,
            side: Material::Stone,
            cap: Material::Slate,
        };
        let occupied = |object| Sample {
            object: Some(object),
            ..ground
        };
        let empty = [ground; 4];
        let east_wall =
            |sample| contact_corners(ground, [sample, ground, ground, ground], empty, 0.125);
        let edge = east_wall(occupied(wall));
        assert!(edge[1] > 0.1 && edge[1] == edge[2]);
        assert_eq!([edge[0], edge[3]], [0.; 2]);
        let across = contact_corners(
            ground,
            empty,
            [ground, ground, occupied(wall), ground],
            0.125,
        );
        assert_eq!(edge[1], across[2]);
        assert_eq!(east_wall(occupied(Column { bottom: 18, ..wall })), [0.; 4]);
        assert_eq!(
            east_wall(Sample {
                object: Some(Column { floor: 0, ..wall }),
                ..ground
            }),
            [0.; 4]
        );
    }
}
