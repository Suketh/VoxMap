use crate::world::{Command, World};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod protection_tests;

pub type Point = [u32; 2];
pub const MAX_CORNERS: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegionKind {
    #[default]
    Landscape,
    Country,
    District,
    Reserve,
}
impl RegionKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Landscape => "Landskap",
            Self::Country => "Land",
            Self::District => "Område",
            Self::Reserve => "Skyddsområde",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub name: String,
    pub kind: RegionKind,
    pub border: Vec<Point>,
}

pub fn name(text: &str) -> Result<&str, &'static str> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 64 || text.chars().any(char::is_control) {
        return Err("Ange ett namn med 1–64 tecken på en rad.");
    }
    Ok(text)
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

fn cross(a: Point, b: Point, p: Point) -> i64 {
    let delta = |v: u32, w: u32| i64::from(v) - i64::from(w);
    delta(b[0], a[0]) * delta(p[1], a[1]) - delta(b[1], a[1]) * delta(p[0], a[0])
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    (0..2).all(|i| (a[i].min(b[i])..=a[i].max(b[i])).contains(&p[i]))
}

fn intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    let (abc, abd, cda, cdb) = (
        cross(a, b, c),
        cross(a, b, d),
        cross(c, d, a),
        cross(c, d, b),
    );
    (abc.signum() * abd.signum() < 0 && cda.signum() * cdb.signum() < 0)
        || (abc == 0 && on_segment(a, b, c))
        || (abd == 0 && on_segment(a, b, d))
        || (cda == 0 && on_segment(c, d, a))
        || (cdb == 0 && on_segment(c, d, b))
}

impl Region {
    // Polygon vertices inside the box include the case of an entire island
    // inside a footprint. Edge intersections catch narrow, crossing strips.
    fn border_hits_build_box(&self, [x, y]: Point, [r, b]: Point) -> bool {
        let sub = crate::building::SUB as u32;
        let corners = [[x, y], [r, y], [r, b], [x, b]];
        edges(&self.border).any(|(a, z)| {
            let a = a.map(|n| n * sub);
            let z = z.map(|n| n * sub);
            if a[0].max(z[0]) < x || a[0].min(z[0]) > r || a[1].max(z[1]) < y || a[1].min(z[1]) > b
            {
                return false;
            }
            ((x..=r).contains(&a[0]) && (y..=b).contains(&a[1]))
                || edges(&corners).any(|(c, d)| intersect(a, z, c, d))
        })
    }

    /// Construction occupies cells in [min, max). Touching the perimeter of
    /// those cells counts as contact with a protected border.
    pub(crate) fn intersects_build_box(&self, min: [i32; 2], max: [i32; 2]) -> bool {
        if (0..2).any(|i| min[i] >= max[i] || max[i] < 0) {
            return false;
        }
        // Atlas coordinates are nonnegative. Clipping retains contact along
        // the map boundary, including boxes touching it from outside.
        let [x, y] = min.map(|n| n.max(0) as u32);
        let end = max.map(|n| n as u32);
        let sub = crate::building::SUB as f32;
        self.contains(x as f32 / sub, y as f32 / sub) || self.border_hits_build_box([x, y], end)
    }

    /// A building must fit strictly inside the polygon, including at concave boundaries.
    pub(crate) fn encloses_build_box(&self, min: [i32; 2], max: [i32; 2]) -> bool {
        let sub = crate::building::SUB as f32;
        if min.iter().any(|&n| n < 0) || min[0] >= max[0] || min[1] >= max[1] {
            return false;
        }
        let [x, y] = min.map(|n| n as u32);
        self.contains(x as f32 / sub, y as f32 / sub)
            && !self.border_hits_build_box([x, y], max.map(|n| n as u32))
    }

    pub fn validate(&self, world: &World) -> Result<(), &'static str> {
        name(&self.name)?;
        let n = self.border.len();
        if !(3..=MAX_CORNERS).contains(&n) {
            return Err("En gräns behöver 3–128 hörn.");
        }
        let map = &world.base.level;
        if self
            .border
            .iter()
            .any(|&[x, y]| x as usize > map.w || y as usize > map.h)
        {
            return Err("Hela gränsen behöver ligga inom kartan.");
        }
        for (i, (a, b)) in edges(&self.border).enumerate() {
            let previous = self.border[(i + n - 1) % n];
            if a == b || (cross(previous, a, b) == 0 && !on_segment(previous, b, a)) {
                return Err("Två gränssträckor överlappar. Justera hörnen.");
            }
            for (j, (c, d)) in edges(&self.border).enumerate().skip(i + 2) {
                if !(i == 0 && j == n - 1) && intersect(a, b, c, d) {
                    return Err("Gränsen korsar sig själv. Justera hörnen.");
                }
            }
        }
        if self.double_area() == 0 {
            return Err("Gränsen behöver omsluta en yta.");
        }
        Ok(())
    }
    pub fn double_area(&self) -> u64 {
        edges(&self.border)
            .map(|(a, b)| cross([0, 0], a, b))
            .sum::<i64>()
            .unsigned_abs()
    }
    // Horizontal intersections use a half-open interval so a vertex is counted only once.
    fn crossings(&self, y: f32) -> impl Iterator<Item = f32> + '_ {
        edges(&self.border).filter_map(move |(a, b)| {
            let [ax, ay] = a.map(|v| v as f32);
            let [bx, by] = b.map(|v| v as f32);
            ((ay > y) != (by > y)).then(|| ax + (y - ay) * (bx - ax) / (by - ay))
        })
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.crossings(y).filter(|&v| v > x).count() % 2 == 1
    }
    pub fn label_point(&self) -> [f32; 2] {
        // Pick the widest interior span on a mid-height scan line, including for concave countries.
        let min = self.border.iter().map(|p| p[1]).min().unwrap_or(0);
        let max = self.border.iter().map(|p| p[1]).max().unwrap_or(0);
        let y = ((min + max) / 2) as f32 + 0.5;
        let mut xs: Vec<_> = self.crossings(y).collect();
        xs.sort_by(f32::total_cmp);
        xs.as_chunks::<2>()
            .0
            .iter()
            .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
            .map_or([0., y], |pair| [(pair[0] + pair[1]) * 0.5, y])
    }
}

impl World {
    pub fn rename(&mut self, text: &str) -> Result<Option<Command>, &'static str> {
        let new = name(text)?;
        if self.name.as_deref() == Some(new) {
            return Ok(None);
        }
        let before = self.name.replace(new.to_owned());
        Ok(Some(Command::WorldName(before, new.to_owned())))
    }
    pub fn edit_settlement(
        &mut self,
        index: usize,
        text: &str,
        city: bool,
    ) -> Result<Option<Command>, &'static str> {
        let new = name(text)?;
        let place = self
            .villages
            .get_mut(index)
            .ok_or("Orten finns inte längre.")?;
        if place.name == new && place.city == city {
            return Ok(None);
        }
        let before = place.clone();
        place.name = new.to_owned();
        place.city = city;
        Ok(Some(Command::Settlement(index, before, place.clone())))
    }
    pub fn edit_region(
        &mut self,
        index: Option<usize>,
        mut region: Region,
    ) -> Result<Option<Command>, &'static str> {
        region.name = name(&region.name)?.to_owned();
        region.validate(self)?;
        let idx = index.unwrap_or(self.regions.len());
        if index.is_some() && idx >= self.regions.len() {
            return Err("Området finns inte längre.");
        }
        let before = self.regions.get(idx).cloned();
        if before.as_ref() == Some(&region) {
            return Ok(None);
        }
        let cmd = Command::Region(idx, before, Some(region));
        self.replay(&cmd, true);
        Ok(Some(cmd))
    }
}
