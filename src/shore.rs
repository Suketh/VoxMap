//! Assisted placement uses the same construction plan for the ghost and the actual edit.
use crate::{
    atlas::{Point, Region, RegionKind},
    building::{self, Brush, Plan, Settings, Spot, SUB},
    presets::Preset,
    world::World,
};
use serde::Deserialize;

pub mod batch;
mod cooperation;
pub mod fishing;
mod naturalist;
pub mod ollama;
#[cfg(test)]
mod reserve_tests;
pub mod survey;
#[cfg(test)]
mod tests;
mod village;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Boathouse,
    ReedBed,
    ShoreStone,
    FishingLanding,
    FishingVillage,
    ShoreGrove,
    HarborGrove,
    Unsupported,
}

impl Intent {
    pub fn search(self, area: &ShoreArea) -> Result<Search, &'static str> {
        let preset = match self {
            Self::Boathouse => Preset::Boathouse,
            Self::ReedBed => Preset::ReedBed,
            Self::ShoreStone => Preset::ShoreStone,
            Self::FishingLanding => return Ok(FishingRecipe::Landing.search(area)),
            Self::FishingVillage => return Ok(FishingRecipe::Village.search(area)),
            Self::ShoreGrove => return Ok(Search::Grove(naturalist::GroveSearch::new(area))),
            Self::HarborGrove => {
                return Ok(Search::HarborGrove(cooperation::HarborGroveSearch::new(
                    area,
                )));
            }
            Self::Unsupported => {
                return Err(concat!(
                    "Be om ett strandbryn, ett fiskeläge med strandbryn, en fiskeby, ",
                    "ett fiskeläge, en sjöbod, en vassrugge eller en strandsten."
                ))
            }
        };
        Ok(Search::Single(SiteSearch::new(area, preset)))
    }
}

pub struct ShoreArea {
    pub region: Region,
    pub survey: survey::Survey,
    min: Point,
    max: Point,
}

impl ShoreArea {
    pub const MAX_SIDE: u32 = 64;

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
        if region.kind == RegionKind::Reserve {
            return Err("Området är skyddat i atlasen. Markera en annan strandremsa.");
        }
        region.validate(world)?;
        let mut min = [u32::MAX; 2];
        let mut max = [0; 2];
        for p in &region.border {
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        if max[0] - min[0] > Self::MAX_SIDE || max[1] - min[1] > Self::MAX_SIDE {
            return Err("Markera en strandremsa på högst 64 × 64 terrängrutor.");
        }
        let mut area = Self {
            region,
            min,
            max,
            survey: Default::default(),
        };
        area.survey = survey::Survey::read(world, &area);
        Ok(area)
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
    /// The entire walk to the waterfront for this residence, including any shared stretch.
    pub access: Plan,
    habitat: Option<naturalist::Habitat>,
}

fn settings(preset: Preset, turn: i32) -> Settings {
    Settings {
        brush: Brush::Library,
        preset,
        turn,
        ..Default::default()
    }
}

pub(crate) fn reserved(world: &World, min: [i32; 2], max: [i32; 2]) -> bool {
    world
        .regions
        .iter()
        .any(|r| r.kind == RegionKind::Reserve && r.intersects_build_box(min, max))
}

impl Proposal {
    /// Shortest distance from a planting's anchor to water, in four-connected build cells.
    pub fn water_steps(&self, world: &World) -> Option<i32> {
        self.habitat?.water_steps(world, self.anchor)
    }

    fn design(
        world: &World,
        area: &ShoreArea,
        anchor: Spot,
        preset: Preset,
        turn: i32,
    ) -> Option<Plan> {
        let [x, y, right, bottom] = batch::footprint_at(preset, anchor, turn);
        if !area.region.encloses_build_box([x, y], [right, bottom])
            || reserved(world, [x, y], [right, bottom])
            || (y..bottom).any(|row| (x..right).any(|col| world.build.get(0, (col, row)).is_some()))
        {
            return None;
        }
        building::design(world, &settings(preset, turn), anchor, None).ok()
    }

    fn valid_for(&self, world: &World, area: &ShoreArea) -> bool {
        let (x, y) = self.anchor;
        let suitable = match self.habitat {
            Some(habitat) => habitat.suits(world, area, self),
            None => {
                matches!(self.preset, Preset::TimberHall | Preset::FisherCottage)
                    || near_water(world, x.div_euclid(SUB), y.div_euclid(SUB))
            }
        };
        building::dry(world, self.anchor)
            && suitable
            && (self.preset != Preset::Pier
                || (fishing::pier_reaches_water(world, self.anchor, self.turn)
                    && fishing::pier_approach_clear(world, area, self.anchor, self.turn)))
            && !fishing::plan_covers_tree(world, &self.plan)
            && village::doorstep_reachable(world, self)
            && Self::design(world, area, self.anchor, self.preset, self.turn).as_ref()
                == Some(&self.plan)
    }
}

pub struct SiteSearch {
    sites: std::vec::IntoIter<Point>,
    pub preset: Preset,
    pub checked: usize,
}

fn centered_sites(area: &ShoreArea) -> std::vec::IntoIter<Point> {
    let mut sites: Vec<_> = (area.min[1]..area.max[1])
        .flat_map(|y| (area.min[0]..area.max[0]).map(move |x| [x, y]))
        .collect();
    sites.sort_by_key(|&[x, y]| {
        let dx = (2 * x + 1).abs_diff(area.min[0] + area.max[0]);
        let dy = (2 * y + 1).abs_diff(area.min[1] + area.max[1]);
        (dx * dx + dy * dy, y, x)
    });
    sites.into_iter()
}

impl SiteSearch {
    pub fn new(area: &ShoreArea, preset: Preset) -> Self {
        Self {
            sites: centered_sites(area),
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
                    if fishing::plan_covers_tree(world, &plan) {
                        continue;
                    }
                    return Ok(Some(Proposal {
                        preset: self.preset,
                        anchor,
                        turn,
                        plan,
                        access: Plan::new(),
                        habitat: None,
                    }));
                }
            }
        }
        Ok(None)
    }
}

pub enum Search {
    Single(SiteSearch),
    Fishing(FishingRecipe, fishing::FishingSearch),
    Grove(naturalist::GroveSearch),
    HarborGrove(cooperation::HarborGroveSearch),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FishingRecipe {
    Landing,
    Village,
}

impl FishingRecipe {
    pub fn label(self) -> &'static str {
        match self {
            Self::Landing => "Fiskeläge",
            Self::Village => "Fiskeby",
        }
    }

    pub fn search(self, area: &ShoreArea) -> Search {
        let search = match self {
            Self::Landing => fishing::FishingSearch::new(area),
            Self::Village => fishing::FishingSearch::village(area),
        };
        Search::Fishing(self, search)
    }
}

impl Search {
    pub fn step(
        &mut self,
        world: &World,
        area: &ShoreArea,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        match self {
            Self::Single(search) => search
                .step(world, area)
                .map(|result| result.map(|part| vec![part])),
            Self::Fishing(_, search) => search.step(world, area),
            Self::Grove(search) => search.step(world, area),
            Self::HarborGrove(search) => search.step(world, area),
        }
    }

    pub fn progress(&self) -> (&'static str, usize) {
        match self {
            Self::Single(s) => (s.preset.label(), s.checked),
            Self::Fishing(recipe, s) => (recipe.label(), s.checked),
            Self::Grove(s) => ("Strandbryn", s.checked),
            Self::HarborGrove(s) => s.progress(),
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::HarborGrove(_) => "Fiskeläge med strandbryn",
            _ => self.progress().0,
        }
    }
}
