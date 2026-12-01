use super::{batch, centered_sites, fishing, near_water, Point, Proposal, ShoreArea};
use crate::{
    building::{self, offset, Plan, Spot, SUB},
    presets::Preset,
    world::World,
};
use std::{
    iter::Peekable,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Band {
    Reed,
    Birch,
    Juniper,
}

#[derive(Clone, Copy)]
pub(super) struct Habitat {
    band: Band,
    pub(super) harbor_foot: Option<Spot>,
}

impl Habitat {
    pub(super) fn water_steps(self, world: &World, spot: Spot) -> Option<i32> {
        water_distance(world, spot, *self.band.range().end())
    }

    pub(super) fn suits(self, world: &World, area: &ShoreArea, part: &Proposal) -> bool {
        self.band.suits(world, part)
            && self
                .harbor_foot
                .is_none_or(|foot| super::cooperation::same_bank(world, area, foot, part.anchor))
    }
}

fn wet(world: &World, (x, y): Spot) -> bool {
    let map = &world.base.level;
    (0..map.w as i32 * SUB).contains(&x)
        && (0..map.h as i32 * SUB).contains(&y)
        && !building::dry(world, (x, y))
}

/// Shortest four-connected distance to an actual wet construction cell.
/// A cap keeps the work local even when a previously previewed bank dries up.
fn water_distance(world: &World, (x, y): Spot, limit: i32) -> Option<i32> {
    for r in 0..=limit {
        for dx in -r..=r {
            let dy = r - dx.abs();
            if wet(world, (x + dx, y + dy)) || (dy != 0 && wet(world, (x + dx, y - dy))) {
                return Some(r);
            }
        }
    }
    None
}

impl Band {
    fn species(self) -> Preset {
        match self {
            Self::Reed => Preset::ReedBed,
            Self::Birch => Preset::SilverBirch,
            Self::Juniper => Preset::WindJuniper,
        }
    }

    fn range(self) -> std::ops::RangeInclusive<i32> {
        match self {
            Self::Reed => 1..=10,
            Self::Birch => 12..=21,
            Self::Juniper => 22..=38,
        }
    }

    fn suits(self, world: &World, part: &Proposal) -> bool {
        let band = self.range();
        if part.preset != self.species()
            || !water_distance(world, part.anchor, *band.end()).is_some_and(|d| band.contains(&d))
        {
            return false;
        }
        let [left, top, right, bottom] = batch::footprint(part);
        // Preserve natural stems even in gaps between the new plant's leaves.
        for ty in top.div_euclid(SUB)..=(bottom - 1).div_euclid(SUB) {
            for tx in left.div_euclid(SUB)..=(right - 1).div_euclid(SUB) {
                let trunk = crate::import::trunk_cell(tx, ty);
                if (left..right).contains(&trunk.0)
                    && (top..bottom).contains(&trunk.1)
                    && fishing::visible_tree(world, (tx, ty), trunk)
                {
                    return false;
                }
            }
        }
        // An existing object's lot may include a courtyard or empty canopy corners.
        !world.houses.values().any(|house| {
            let (ax, ay) = house.local((left, top));
            let (bx, by) = house.local((right - 1, bottom - 1));
            let depth = house.half_depth();
            let near = if house.preset.is_some_and(Preset::spans_water) {
                -2
            } else {
                -depth
            };
            ax.min(bx) <= house.half_width()
                && ax.max(bx) >= -house.half_width()
                && ay.min(by) <= depth
                && ay.max(by) >= near
                && house.live(world)
        })
    }
}

fn grove(
    world: &World,
    area: &ShoreArea,
    reed: Spot,
    turn: i32,
    side: i32,
    fits: &impl Fn(&Proposal) -> bool,
) -> Option<Vec<Proposal>> {
    // +Y faces water. Mirroring the two inland plants fits either bend of a river.
    if !wet(world, offset(reed, 0, 10, turn)) {
        return None;
    }
    let mut parts = Vec::with_capacity(3);
    for (band, x, y) in [
        (Band::Reed, 0, 0),
        (Band::Birch, 15 * side, -10),
        (Band::Juniper, -12 * side, -22),
    ] {
        let anchor = offset(reed, x, y, turn);
        let preset = band.species();
        let plan = Proposal::design(world, area, anchor, preset, turn)?;
        let part = Proposal {
            preset,
            anchor,
            turn,
            plan,
            access: Plan::new(),
            habitat: Some(Habitat {
                band,
                harbor_foot: None,
            }),
        };
        if !fits(&part)
            || !band.suits(world, &part)
            || parts.iter().any(|p| batch::overlaps(&part, p))
        {
            return None;
        }
        parts.push(part);
    }
    Some(parts)
}

pub struct GroveSearch {
    sites: Peekable<std::vec::IntoIter<Point>>,
    variant: usize,
    pub checked: usize,
}

impl GroveSearch {
    pub(super) fn new(area: &ShoreArea) -> Self {
        Self::with_sites(centered_sites(area))
    }

    pub(super) fn with_sites(sites: std::vec::IntoIter<Point>) -> Self {
        Self {
            sites: sites.peekable(),
            variant: 0,
            checked: 0,
        }
    }

    pub(super) fn step(
        &mut self,
        world: &World,
        area: &ShoreArea,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        self.step_with(world, area, |_| true)
    }

    pub(super) fn step_with(
        &mut self,
        world: &World,
        area: &ShoreArea,
        fits: impl Fn(&Proposal) -> bool,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        const SHIFTS: [i32; 3] = [0, -SUB / 3, SUB / 3];
        let start = Instant::now();
        for attempt in 0..128 {
            if attempt != 0 && start.elapsed() >= Duration::from_millis(3) {
                break;
            }
            let &[x,y] = self.sites.peek().ok_or("Här ryms inget strandbryn. Markera en vattenkant med fri mark för träd och buskar.")?;
            if self.variant == 0 {
                self.checked += 1;
                if !near_water(world, x as i32, y as i32) {
                    self.sites.next();
                    continue;
                }
            }
            let turn = (self.variant % 4) as i32;
            let side = [1, -1][self.variant / 4 % 2];
            let shift = SHIFTS[self.variant / 8];
            self.variant += 1;
            if self.variant == 8 * SHIFTS.len() {
                self.sites.next();
                self.variant = 0;
            }
            let center = (x as i32 * SUB + SUB / 2, y as i32 * SUB + SUB / 2);
            if let Some(parts) = grove(
                world,
                area,
                offset(center, 0, shift, turn),
                turn,
                side,
                &fits,
            ) {
                return Ok(Some(parts));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atlas::RegionKind,
        example::Scene,
        import::{self, Source, Swatch, Terrain},
        project,
        shore::Intent,
        world::Edit,
    };
    use std::sync::Arc;

    fn coast(turn: i32) -> World {
        let (nx, ny) = offset((0, 0), 0, 1, turn);
        let pixels = image::RgbaImage::from_fn(32, 32, |x, y| {
            if (x as i32 - 15) * nx + (y as i32 - 15) * ny > 0 {
                image::Rgba([0; 4])
            } else {
                image::Rgba([148, 157, 94, 255])
            }
        });
        World::new(import::interpret(
            Arc::new(Source {
                name: "Strandäng".into(),
                original_size: [32, 32],
                image: pixels,
            }),
            vec![Swatch {
                rgb: [148, 157, 94],
                terrain: Terrain::Plain,
            }],
        ))
    }

    fn search(world: &World, area: &ShoreArea) -> Result<Vec<Proposal>, &'static str> {
        let mut job = Intent::ShoreGrove.search(area)?;
        assert_eq!(job.progress(), ("Strandbryn", 0));
        loop {
            if let Some(parts) = job.step(world, area)? {
                return Ok(parts);
            }
        }
    }

    #[test]
    fn three_distinct_shore_bands_face_actual_water_on_all_four_coasts() {
        for turn in 0..4 {
            let world = coast(turn);
            let area = ShoreArea::rectangle([4, 5], [26, 25], &world).unwrap();
            let parts = search(&world, &area).unwrap();
            let repeated = search(&world, &area).unwrap();
            assert_eq!(parts.len(), 3);
            let (nx, ny) = offset((0, 0), 0, 1, turn);
            for (i, (preset, band)) in [
                (Preset::ReedBed, 1..=10),
                (Preset::SilverBirch, 12..=21),
                (Preset::WindJuniper, 22..=38),
            ]
            .into_iter()
            .enumerate()
            {
                let part = &parts[i];
                assert_eq!((part.preset, part.turn), (preset, turn));
                assert_eq!(
                    (part.anchor, &part.plan),
                    (repeated[i].anchor, &repeated[i].plan)
                );
                let normal = part.anchor.0 * nx + part.anchor.1 * ny;
                let first_wet = if nx + ny > 0 { 16 * SUB } else { 1 - 15 * SUB };
                assert!(band.contains(&(first_wet - normal)));
                assert_eq!(part.water_steps(&world), Some(first_wet - normal));
                assert!(part.valid_for(&world, &area));
                assert!(parts[..i].iter().all(|other| !batch::overlaps(part, other)));
            }
        }
    }

    #[test]
    fn borgfors_grove_can_approve_only_the_birch_and_reopen_its_undoable_stamp() {
        let (mut world, cam) = Scene::Borgfors.build();
        let area = ShoreArea::rectangle([495, 378], [512, 394], &world).unwrap();
        let before = world.build.cells().clone();
        let houses = world.houses.clone();
        let edits = world.edits.clone();
        let birch = search(&world, &area)
            .unwrap()
            .into_iter()
            .find(|p| p.preset == Preset::SilverBirch)
            .unwrap();
        let anchor = birch.anchor;
        let cmd = batch::apply_selected(&mut world, &area, vec![birch]).unwrap();
        assert_eq!(world.houses.len(), houses.len() + 1);
        assert!(world
            .houses
            .values()
            .any(|h| h.preset == Some(Preset::SilverBirch) && h.center() == anchor));
        let planted = world.build.cells().clone();
        world.replay(&cmd, false);
        assert_eq!(world.build.cells(), &before);
        assert_eq!(world.houses, houses);
        world.replay(&cmd, true);
        assert_eq!(world.build.cells(), &planted);
        assert_eq!(world.edits, edits);
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("Strandbryn.voxmap");
        project::save(&file, &world, cam).unwrap();
        let (copy, _) = project::load(&file, world.base.clone()).unwrap();
        assert_eq!(copy.houses, world.houses);
        assert_eq!(copy.build.cells(), &planted);
    }

    #[test]
    fn dry_or_submerged_selections_and_late_reserves_cannot_create_a_grove() {
        let mut world = coast(0);
        for (a, b) in [([3, 3], [7, 7]), ([3, 22], [12, 28])] {
            let area = ShoreArea::rectangle(a, b, &world).unwrap();
            assert!(search(&world, &area).is_err());
        }
        let area = ShoreArea::rectangle([4, 5], [26, 25], &world).unwrap();
        let plants = search(&world, &area).unwrap();
        let mut reserve = area.region.clone();
        reserve.kind = RegionKind::Reserve;
        world.edit_region(None, reserve).unwrap();
        assert!(batch::apply_selected(&mut world, &area, plants).is_err());
        assert!(search(&world, &area).is_err());
        assert!(world.build.cells().is_empty() && world.houses.is_empty());
    }

    #[test]
    fn grove_spares_existing_trunks_and_object_lots_even_in_empty_canopy_corners() {
        let mut world = coast(0);
        let area = ShoreArea::rectangle([4, 5], [26, 25], &world).unwrap();
        let trunk = (6..24)
            .map(|tx| import::trunk_cell(tx, 14))
            .find(|&(_, y)| (y - 238).abs() <= 7)
            .unwrap();
        let anchor = (trunk.0 - 7, 238);
        let preset = Preset::SilverBirch;
        let birch = Proposal {
            preset,
            anchor,
            turn: 0,
            plan: Proposal::design(&world, &area, anchor, preset, 0).unwrap(),
            access: Plan::new(),
            habitat: Some(Habitat {
                band: Band::Birch,
                harbor_foot: None,
            }),
        };
        assert!(birch.valid_for(&world, &area) && !birch.plan.contains_key(&trunk));
        let tile = (trunk.0 / SUB, trunk.1 / SUB);
        let edit = Edit {
            biome: Some(Terrain::Tree),
            ..Edit::from(world.cell(tile.0, tile.1))
        };
        let index = tile.1 as usize * world.base.level.w + tile.0 as usize;
        world.set(index, Some(edit));
        assert!(fishing::visible_tree(&world, tile, trunk));
        assert!(!birch.valid_for(&world, &area));
        world.set(index, None);

        // The two lots share exactly one row of empty canopy margin.
        let existing = (anchor.0 + 14, anchor.1);
        let settings = crate::shore::settings(preset, 0);
        let stamp = building::design(&world, &settings, existing, None).unwrap();
        world.place_stamp(&settings, existing, stamp, None);
        assert!(Proposal::design(&world, &area, anchor, preset, 0).is_some());
        assert!(batch::apply_selected(&mut world, &area, vec![birch]).is_err());
        assert_eq!(world.houses.len(), 1);
    }

    #[test]
    fn juniper_alone_rechecks_its_distance_if_open_water_moves_inland() {
        let mut world = coast(0);
        let area = ShoreArea::rectangle([4, 5], [26, 25], &world).unwrap();
        let juniper = search(&world, &area).unwrap().pop().unwrap();
        let (gx, gy) = (juniper.anchor.0 / SUB, juniper.anchor.1 / SUB);
        // Change just the neighbouring tile, outside the shrub's rectangular lot.
        // Pick the more distant horizontal neighbour so the entire plant stays dry.
        let dx = if juniper.anchor.0.rem_euclid(SUB) < SUB / 2 {
            1
        } else {
            -1
        };
        let x = gx + dx;
        let cell = world.cell(x, gy);
        let index = gy as usize * world.base.level.w + x as usize;
        world.set(
            index,
            Some(Edit {
                lake: true,
                ..Edit::from(cell)
            }),
        );
        assert!(juniper.plan.keys().all(|&p| building::dry(&world, p)));
        assert!(!juniper.habitat.unwrap().suits(&world, &area, &juniper));
        assert!(batch::apply_selected(&mut world, &area, vec![juniper]).is_err());
        assert!(world.houses.is_empty() && world.build.cells().is_empty());
    }
}
