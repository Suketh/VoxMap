//! Assisted placement uses the same construction plan for the ghost and the actual edit.
use crate::{
    atlas::{Point, Region, RegionKind},
    building::{self, Brush, Plan, Settings, Spot, SUB},
    presets::Preset,
    world::{Command, World},
};
use serde::Deserialize;

pub mod ollama;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Boathouse,
    ReedBed,
    ShoreStone,
    Unsupported,
}

impl Intent {
    pub fn preset(self) -> Result<Preset, &'static str> {
        match self {
            Self::Boathouse => Ok(Preset::Boathouse),
            Self::ReedBed => Ok(Preset::ReedBed),
            Self::ShoreStone => Ok(Preset::ShoreStone),
            Self::Unsupported => {
                Err("Beskriv en sjöbod, vassrugge eller strandsten som ska placeras vid vatten.")
            }
        }
    }
}

pub struct ShoreArea {
    pub region: Region,
    min: Point,
    max: Point,
}

impl ShoreArea {
    pub fn rectangle(a: Point, b: Point, world: &World) -> Result<Self, &'static str> {
        let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
        let (end_x, end_y) = (a[0].max(b[0]) + 1, a[1].max(b[1]) + 1);
        Self::new(
            Region {
                name: "Egen markering".into(),
                kind: RegionKind::District,
                border: vec![[x, y], [end_x, y], [end_x, end_y], [x, end_y]],
            },
            world,
        )
    }

    pub fn new(region: Region, world: &World) -> Result<Self, &'static str> {
        region.validate(world)?;
        let mut min = [u32::MAX; 2];
        let mut max = [0; 2];
        for p in &region.border {
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        if max[0] - min[0] > 64 || max[1] - min[1] > 64 {
            return Err("Markera en strandremsa på högst 64 × 64 terrängrutor.");
        }
        Ok(Self { region, min, max })
    }

    pub fn size(&self) -> Point {
        [self.max[0] - self.min[0], self.max[1] - self.min[1]]
    }
}

fn near_water(world: &World, x: i32, y: i32) -> bool {
    let map = &world.base.level;
    (y - 2..=y + 2).any(|py| {
        (x - 2..=x + 2).any(|px| {
            if (px - x).abs() + (py - y).abs() > 2
                || px < 0
                || py < 0
                || px >= map.w as i32
                || py >= map.h as i32
            {
                return false;
            }
            let cell = world.cell(px, py);
            cell.lake || !cell.land()
        })
    })
}

pub struct Proposal {
    pub preset: Preset,
    pub anchor: Spot,
    turn: i32,
    pub plan: Plan,
}

fn settings(preset: Preset, turn: i32) -> Settings {
    Settings {
        brush: Brush::Library,
        preset,
        turn,
        ..Default::default()
    }
}

impl Proposal {
    fn design(
        world: &World,
        area: &ShoreArea,
        anchor: Spot,
        preset: Preset,
        turn: i32,
    ) -> Option<Plan> {
        let s = settings(preset, turn);
        let plan = building::design(world, &s, anchor, None).ok()?;
        let mut min = [i32::MAX; 2];
        let mut max = [i32::MIN; 2];
        for &(x, y) in plan.keys() {
            if world.build.get(0, (x, y)).is_some() {
                return None;
            }
            min = [min[0].min(x), min[1].min(y)];
            max = [max[0].max(x + 1), max[1].max(y + 1)];
        }
        area.region.encloses_build_box(min, max).then_some(plan)
    }

    pub fn apply(self, world: &mut World, area: &ShoreArea) -> Result<Command, &'static str> {
        let (x, y) = self.anchor;
        if !near_water(world, x.div_euclid(SUB), y.div_euclid(SUB))
            || Self::design(world, area, self.anchor, self.preset, self.turn).as_ref()
                != Some(&self.plan)
        {
            return Err("Tomten har ändrats. Skapa ett nytt förslag.");
        }
        Ok(world.place_stamp(
            &settings(self.preset, self.turn),
            self.anchor,
            self.plan,
            None,
        ))
    }
}

pub struct SiteSearch {
    sites: std::vec::IntoIter<Point>,
    pub preset: Preset,
    pub checked: usize,
}

impl SiteSearch {
    pub fn new(area: &ShoreArea, preset: Preset) -> Self {
        let mut sites: Vec<_> = (area.min[1]..area.max[1])
            .flat_map(|y| (area.min[0]..area.max[0]).map(move |x| [x, y]))
            .collect();
        sites.sort_by_key(|&[x, y]| {
            let dx = (2 * x + 1).abs_diff(area.min[0] + area.max[0]);
            let dy = (2 * y + 1).abs_diff(area.min[1] + area.max[1]);
            (dx * dx + dy * dy, y, x)
        });
        Self {
            sites: sites.into_iter(),
            preset,
            checked: 0,
        }
    }

    pub fn step(
        &mut self,
        world: &World,
        area: &ShoreArea,
    ) -> Result<Option<Proposal>, &'static str> {
        // Skip inland tiles cheaply but yield between expensive placement checks.
        let start = std::time::Instant::now();
        for i in 0..128 {
            if i > 0 && start.elapsed() >= std::time::Duration::from_millis(3) {
                break;
            }
            let [x, y] = self
                .sites
                .next()
                .ok_or("Ingen ledig strandtomt rymmer förlagan. Markera ett annat område.")?;
            self.checked += 1;
            let anchor = (x as i32 * SUB + SUB / 2, y as i32 * SUB + SUB / 2);
            if !area.region.contains(x as f32 + 0.5, y as f32 + 0.5)
                || !near_water(world, x as i32, y as i32)
                || !building::dry(world, anchor)
            {
                continue;
            }
            for turn in 0..4 {
                if let Some(plan) = Proposal::design(world, area, anchor, self.preset, turn) {
                    return Ok(Some(Proposal {
                        preset: self.preset,
                        anchor,
                        turn,
                        plan,
                    }));
                }
            }
        }
        Ok(None)
    }
}
