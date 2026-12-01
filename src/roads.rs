//! Vägar som linjer.
//!
//! En väg sparas som en polylinje i byggceller (16 per ruta). Utzoomat ritas
//! den som ett mjukt band med kontur, som på en vägkarta. Inzoomat finns samma
//! väg som grusceller i byggrutnätet, rastrerade från linjen.
use crate::{
    building::{self, Plan, SUB},
    view::Camera,
    world::World,
};
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoadClass {
    Path,
    #[default]
    Lane,
    Highway,
}
impl RoadClass {
    pub fn for_width(width: i32) -> Self {
        match width {
            ..=3 => Self::Path,
            4..=6 => Self::Lane,
            _ => Self::Highway,
        }
    }
    /// Smallest drawn width in pixels, so a road stays readable far out.
    fn min_px(self) -> f32 {
        match self {
            Self::Path => 1.3,
            Self::Lane => 2.2,
            Self::Highway => 3.4,
        }
    }
    /// Camera scale (pixels per map square) from which this class is drawn.
    fn shown_from(self) -> f32 {
        match self {
            Self::Highway => 0.,
            Self::Lane => 1.5,
            Self::Path => 3.,
        }
    }
    fn fill(self) -> [u8; 3] {
        match self {
            Self::Highway => [247, 214, 139],
            Self::Lane => [253, 245, 226],
            Self::Path => [238, 224, 194],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Road {
    pub class: RoadClass,
    /// Road width in build cells.
    pub width: f32,
    /// Control points in build cells.
    pub points: Vec<[f32; 2]>,
    /// Rounded through its control points (generated routes), or drawn as placed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub smooth: bool,
}
impl Road {
    pub const MAX_POINTS: usize = 4096;

    pub fn valid(&self, w: usize, h: usize) -> bool {
        let (w, h) = ((w as i32 * SUB) as f32, (h as i32 * SUB) as f32);
        (2..=Self::MAX_POINTS).contains(&self.points.len())
            && (1.0..=32.0).contains(&self.width)
            && self.points.iter().all(|p| {
                p[0].is_finite()
                    && p[1].is_finite()
                    && (0.0..=w).contains(&p[0])
                    && (0.0..=h).contains(&p[1])
            })
    }
    /// The drawn centre line.
    pub fn line(&self) -> Vec<[f32; 2]> {
        if self.smooth {
            chaikin(&self.points, 3)
        } else {
            self.points.clone()
        }
    }
}

/// Ramer–Douglas–Peucker: drop points that lie within `eps` of the line.
pub fn simplify(points: &[[f32; 2]], eps: f32) -> Vec<[f32; 2]> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0, points.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (pa, pb) = (points[a], points[b]);
        let (dx, dy) = (pb[0] - pa[0], pb[1] - pa[1]);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let mut best = (0., a);
        for (i, p) in points.iter().enumerate().take(b).skip(a + 1) {
            let d = ((p[0] - pa[0]) * dy - (p[1] - pa[1]) * dx).abs() / len;
            if d > best.0 {
                best = (d, i);
            }
        }
        if best.0 > eps {
            keep[best.1] = true;
            stack.push((a, best.1));
            stack.push((best.1, b));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

/// Chaikin corner cutting. The ends stay where they are.
pub fn chaikin(points: &[[f32; 2]], iterations: usize) -> Vec<[f32; 2]> {
    let mut line = points.to_vec();
    for _ in 0..iterations {
        if line.len() < 3 {
            break;
        }
        let mut next = Vec::with_capacity(line.len() * 2);
        next.push(line[0]);
        for w in line.windows(2) {
            let (a, b) = (w[0], w[1]);
            next.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
            next.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
        }
        next.push(*line.last().unwrap());
        line = next;
    }
    line
}

/// Gravel squares under a centre line, `width` cells across. A point names the
/// centre of a build cell, as a placed `Spot` does.
pub fn rasterize(plan: &mut Plan, line: &[[f32; 2]], width: f32) {
    let r = width * 0.5;
    let n = r.ceil() as i32 + 1;
    let mut stamp = |c: [f32; 2]| {
        let (cx, cy) = (c[0].round() as i32, c[1].round() as i32);
        for y in cy - n..=cy + n {
            for x in cx - n..=cx + n {
                let (dx, dy) = (x as f32 - c[0], y as f32 - c[1]);
                if dx * dx + dy * dy <= r * r {
                    plan.insert((x, y), Some(building::path_column(building::noise(x, y))));
                }
            }
        }
    };
    if let [only] = line {
        stamp(*only);
    }
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) * 2.).ceil().max(1.) as usize;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            stamp([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
}

/// How strongly the road map shows at this camera. Below scale ~21 the build
/// cells are merged 8 × 8 (`terrain::lod` ≥ 3) and a gravel road disappears, so
/// the band carries it. It fades out as the gravel itself becomes readable.
pub fn visibility(cam: Camera) -> f32 {
    ((40. - cam.scale) / 16.).clamp(0., 1.)
}

/// Smooth road bands with an outline, casings first so crossings merge.
pub fn paint(p: &Painter, r: Rect, cam: Camera, world: &World) {
    let alpha = visibility(cam);
    if alpha <= 0.02 || world.roads.is_empty() {
        return;
    }
    let sub = SUB as f32;
    let to_screen = |q: [f32; 2]| {
        let (x, y) = ((q[0] + 0.5) / sub, (q[1] + 0.5) / sub);
        let z = if cam.voxel { world.surface(x, y).0 } else { 0. };
        cam.project(r, x, y, z)
    };
    let mut bands = Vec::new();
    for road in &world.roads {
        if cam.scale < road.class.shown_from() {
            continue;
        }
        let fill = (road.width / sub * cam.scale).max(road.class.min_px());
        let line = road.line();
        let ends = line
            .iter()
            .fold(Rect::NOTHING, |b, q| b.union(Rect::from_pos(to_screen(*q))));
        if !ends.expand(fill + 50.).intersects(r) {
            continue;
        }
        for piece in on_gravel(world, cam, &line) {
            bands.push((
                road.class,
                fill,
                piece.into_iter().map(to_screen).collect::<Vec<Pos2>>(),
            ));
        }
    }
    // Lesser roads first, so a highway runs on top of the lanes it crosses.
    bands.sort_by_key(|b| b.0 as u8);
    // On the flat map a road reads like a road atlas. Tipped into the voxel
    // world it takes the colour of packed earth instead.
    let earth = if cam.voxel { cam.blend } else { 0. };
    let mix = |a: [u8; 3], b: [u8; 3], alpha: f32| {
        let [r, g, bl] =
            [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * earth) as u8);
        Color32::from_rgba_unmultiplied(r, g, bl, (alpha * 255.) as u8)
    };
    let casing = mix([112, 86, 60], [92, 74, 52], alpha * 0.8);
    for (_, fill, line) in &bands {
        band(p, line, fill + 1.8, casing);
    }
    for (class, fill, line) in &bands {
        band(p, line, *fill, mix(class.fill(), [196, 172, 128], alpha));
    }
}

/// The parts of a centre line that still run over visible gravel. A house built
/// on the road or an erased stretch cuts the band there, and so does anything
/// standing between the road and a tipped camera (see `hidden`).
fn on_gravel(world: &World, cam: Camera, line: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let gravel = |q: [f32; 2]| {
        world
            .build
            .get(0, (q[0].round() as i32, q[1].round() as i32))
            .is_some_and(|c| c.is_path())
            && !hidden(world, cam, q)
    };
    let mut pieces = Vec::new();
    let mut piece: Vec<[f32; 2]> = Vec::new();
    let mut visit = |q: [f32; 2], piece: &mut Vec<[f32; 2]>| {
        if gravel(q) {
            piece.push(q);
        } else if !piece.is_empty() {
            pieces.push(std::mem::take(piece));
        }
    };
    if let Some(&first) = line.first() {
        visit(first, &mut piece);
    }
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) / 2.).ceil().max(1.) as usize;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            visit(
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
                &mut piece,
            );
        }
    }
    if piece.len() > 1 {
        pieces.push(piece);
    }
    pieces.retain(|p| p.len() > 1);
    pieces
}

fn band(p: &Painter, line: &[Pos2], width: f32, color: Color32) {
    if line.len() >= 2 {
        p.add(Shape::line(line.to_vec(), Stroke::new(width, color)));
    }
    // Round caps and joins.
    if width > 2.5 {
        for &q in line {
            p.circle_filled(q, width * 0.5, color);
        }
    }
}

/// Whether a house or tree nearer the camera rises over this ground point on
/// screen. A column of height `h` that stands `d` squares closer covers ground
/// whose screen offset `d · tilt` is smaller than its own `h · relief`.
fn hidden(world: &World, cam: Camera, q: [f32; 2]) -> bool {
    if !cam.voxel || cam.blend < 0.05 {
        return false;
    }
    let (relief, tilt) = (cam.relief(), cam.tilt());
    let (c, s) = cam.axes();
    // Screen-down on the ground, in build cells per square.
    let (tx, ty) = (s, c);
    // The tallest objects are roofs and spires, about four height units.
    let reach = 4.5 * relief / tilt * SUB as f32;
    let mut d = 2.;
    while d <= reach {
        let at = (
            (q[0] + tx * d).round() as i32,
            (q[1] + ty * d).round() as i32,
        );
        if let Some(col) = world.build.get(0, at) {
            if !col.is_path() && col.top as f32 / 16. * relief >= d / SUB as f32 * tilt {
                return true;
            }
        }
        d += 2.;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staircase_route_becomes_a_smooth_curve() {
        let stairs: Vec<[f32; 2]> = (0..20)
            .map(|i| [(i / 2) as f32 * 16., ((i + 1) / 2) as f32 * 16.])
            .collect();
        let simple = simplify(&stairs, 12.);
        assert_eq!(simple.len(), 2, "a staircase along a diagonal is one line");
        let curve = chaikin(&[[0., 0.], [100., 0.], [100., 100.]], 3);
        assert_eq!(curve.first(), Some(&[0., 0.]));
        assert_eq!(curve.last(), Some(&[100., 100.]));
        assert!(curve.iter().all(|p| p[0] > 50. || p[1] < 30.), "corner cut");
    }

    #[test]
    fn rasterizing_is_deterministic_and_as_wide_as_asked() {
        let line = chaikin(&[[10., 10.], [80., 10.], [80., 60.]], 3);
        let (mut a, mut b) = (Plan::new(), Plan::new());
        rasterize(&mut a, &line, 5.);
        rasterize(&mut b, &line, 5.);
        assert_eq!(a, b);
        let across = (0..30).filter(|&y| a.contains_key(&(30, y))).count();
        assert_eq!(across, 5);
    }
}
