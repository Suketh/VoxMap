use super::{
    batch,
    fishing::{self, FishingSearch},
    naturalist::GroveSearch,
    Proposal, ShoreArea,
};
use crate::{
    building::{self, offset, Spot, SUB},
    presets::Preset,
    world::World,
};

const REACH: i32 = 4 * SUB;
const NO_GROVE: &str = "Arkitekten hittade en hamntomt, men Naturvårdaren hittade inget ledigt strandbryn på samma strand. Markera en annan vik eller välj enbart Fiskeläge.";

fn distance_squared(a: Spot, b: Spot) -> i64 {
    let dx = i64::from(a.0) - i64::from(b.0);
    let dy = i64::from(a.1) - i64::from(b.1);
    dx * dx + dy * dy
}

/// Prove a land connection at construction-cell resolution. Try either
/// orthogonal bend so the proof cannot jump across a narrow inlet or island.
pub(super) fn same_bank(world: &World, area: &ShoreArea, a: Spot, b: Spot) -> bool {
    let clear = |a: Spot, b: Spot| {
        let min = [a.0.min(b.0), a.1.min(b.1)];
        let max = [a.0.max(b.0) + 1, a.1.max(b.1) + 1];
        area.region.encloses_build_box(min, max)
            && !super::reserved(world, min, max)
            && (min[1]..max[1]).all(|y| (min[0]..max[0]).all(|x| building::dry(world, (x, y))))
    };
    [(a.0, b.1), (b.0, a.1)]
        .iter()
        .any(|&corner| clear(a, corner) && clear(corner, b))
}

struct Harbor {
    buildings: Vec<Proposal>,
    pier: Spot,
    foot: Spot,
    approach: [i32; 4],
}

impl Harbor {
    fn set_aside(
        mut parts: Vec<Proposal>,
        area: &ShoreArea,
    ) -> Result<(Self, GroveSearch), &'static str> {
        let pier = parts
            .iter()
            .find(|p| p.preset == Preset::Pier)
            .ok_or("Förslaget saknar brygga.")?;
        let (pier, turn) = (pier.anchor, pier.turn);
        let foot = offset(pier, 0, -4, turn);
        let reed = parts
            .iter()
            .find(|p| p.preset == Preset::ReedBed)
            .ok_or("Förslaget saknar strandkant.")?
            .anchor;
        parts.retain(|p| p.preset != Preset::ReedBed);
        // Only visit tiles around the architect's chosen quay. Try the old reed
        // position first; the complete grove replaces that temporary reference.
        let mut sites = Vec::new();
        let radius = REACH + SUB;
        for y in (pier.1 - radius).div_euclid(SUB).max(area.min[1] as i32)
            ..=(pier.1 + radius)
                .div_euclid(SUB)
                .min(area.max[1] as i32 - 1)
        {
            for x in (pier.0 - radius).div_euclid(SUB).max(area.min[0] as i32)
                ..=(pier.0 + radius)
                    .div_euclid(SUB)
                    .min(area.max[0] as i32 - 1)
            {
                sites.push([x as u32, y as u32]);
            }
        }
        sites.sort_by_key(|&[x, y]| {
            (
                distance_squared((x as i32 * SUB + SUB / 2, y as i32 * SUB + SUB / 2), reed),
                y,
                x,
            )
        });
        Ok((
            Self {
                buildings: parts,
                pier,
                foot,
                approach: fishing::pier_approach(pier, turn),
            },
            GroveSearch::with_sites(sites.into_iter()),
        ))
    }

    fn allows(&self, world: &World, area: &ShoreArea, plant: &Proposal) -> bool {
        let lot = batch::footprint(plant);
        let [left, top, right, bottom] = lot;
        distance_squared(plant.anchor, self.pier) <= i64::from(REACH).pow(2)
            && !batch::rects_overlap(lot, self.approach)
            && self.buildings.iter().all(|harbor| {
                !batch::overlaps(harbor, plant)
                    && !harbor
                        .access
                        .keys()
                        .any(|&(x, y)| (left..right).contains(&x) && (top..bottom).contains(&y))
            })
            && same_bank(world, area, self.foot, plant.anchor)
    }
}

enum Stage {
    Architect,
    Naturalist(Harbor, GroveSearch),
    Complete,
}

pub struct HarborGroveSearch {
    stage: Stage,
    harbors: FishingSearch,
    tried_harbor: bool,
}

impl HarborGroveSearch {
    pub(super) fn new(area: &ShoreArea) -> Self {
        Self {
            stage: Stage::Architect,
            harbors: FishingSearch::new(area),
            tried_harbor: false,
        }
    }

    pub(super) fn progress(&self) -> (&'static str, usize) {
        match &self.stage {
            Stage::Architect => ("Arkitekten planerar fiskeläget", self.harbors.checked),
            Stage::Naturalist(_, s) => ("Naturvårdaren planerar strandbrynet", s.checked),
            Stage::Complete => ("Fiskeläge med strandbryn", 0),
        }
    }

    pub(super) fn step(
        &mut self,
        world: &World,
        area: &ShoreArea,
    ) -> Result<Option<Vec<Proposal>>, &'static str> {
        match &mut self.stage {
            Stage::Architect => {
                if let Some(parts) = self.harbors.next_harbor(world, area).map_err(|why| {
                    if self.tried_harbor {
                        NO_GROVE
                    } else {
                        why
                    }
                })? {
                    self.tried_harbor = true;
                    let (harbor, nearby) = Harbor::set_aside(parts, area)?;
                    self.stage = Stage::Naturalist(harbor, nearby);
                }
                Ok(None)
            }
            Stage::Naturalist(harbor, nearby) => {
                match nearby.step_with(world, area, |part| harbor.allows(world, area, part)) {
                    Ok(Some(mut plants)) => {
                        for plant in &mut plants {
                            if let Some(habitat) = &mut plant.habitat {
                                habitat.harbor_foot = Some(harbor.foot);
                            }
                        }
                        let mut parts = std::mem::take(&mut harbor.buildings);
                        parts.extend(plants);
                        self.stage = Stage::Complete;
                        Ok(Some(parts))
                    }
                    Ok(None) => Ok(None),
                    Err(_) => {
                        self.stage = Stage::Architect;
                        Ok(None)
                    }
                }
            }
            Stage::Complete => Err("Planeringen är redan klar."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atlas::RegionKind,
        example::Scene,
        import::{self, Source},
        shore::Intent,
    };
    use std::sync::Arc;

    fn find(world: &World, area: &ShoreArea) -> Vec<Proposal> {
        let mut job = Intent::HarborGrove.search(area).unwrap();
        let mut saw_naturalist = false;
        assert_eq!(job.title(), "Fiskeläge med strandbryn");
        assert_eq!(job.progress(), ("Arkitekten planerar fiskeläget", 0));
        loop {
            saw_naturalist |= job.progress().0 == "Naturvårdaren planerar strandbrynet";
            if let Some(parts) = job.step(world, area).unwrap() {
                assert!(saw_naturalist);
                assert_eq!(job.title(), "Fiskeläge med strandbryn");
                return parts;
            }
        }
    }

    #[test]
    fn borgfors_specialists_share_one_bank_one_reed_and_one_undo() {
        let (mut world, _) = Scene::Borgfors.build();
        let area = ShoreArea::rectangle([526, 378], [539, 396], &world).unwrap();
        let before = world.build.cells().clone();
        let houses = world.houses.clone();
        let parts = find(&world, &area);
        assert_eq!(
            parts.iter().map(|p| p.preset).collect::<Vec<_>>(),
            [
                Preset::Boathouse,
                Preset::Pier,
                Preset::Crates,
                Preset::ReedBed,
                Preset::SilverBirch,
                Preset::WindJuniper
            ]
        );
        let pier = &parts[1];
        let foot = offset(pier.anchor, 0, -4, pier.turn);
        let approach = fishing::pier_approach(pier.anchor, pier.turn);
        for (i, p) in parts.iter().enumerate() {
            assert!(parts[..i].iter().all(|other| !batch::overlaps(p, other)));
            if p.habitat.is_some() {
                assert!(!batch::rects_overlap(batch::footprint(p), approach));
                assert!(distance_squared(p.anchor, pier.anchor) <= i64::from(REACH).pow(2));
                assert!(same_bank(
                    &world,
                    &area,
                    offset(pier.anchor, 0, -4, pier.turn),
                    p.anchor
                ));
            }
        }
        assert_eq!(world.build.cells(), &before);
        let command = batch::apply_selected(&mut world, &area, parts).unwrap();
        assert_eq!(world.houses.len(), houses.len() + 6);
        let planted = world.build.cells().clone();
        world.replay(&command, false);
        assert_eq!(world.houses, houses);
        assert_eq!(world.build.cells(), &before);
        world.replay(&command, true);
        assert_eq!(world.build.cells(), &planted);
        world.replay(&command, false);

        let (selected, rest): (Vec<_>, Vec<_>) = find(&world, &area)
            .into_iter()
            .partition(|p| matches!(p.preset, Preset::Boathouse | Preset::SilverBirch));
        let command = batch::apply_selected(&mut world, &area, selected).unwrap();
        assert_eq!(world.houses.len(), houses.len() + 2);
        for h in world
            .houses
            .values()
            .filter(|h| !houses.contains_key(&h.id))
        {
            assert!(matches!(
                h.preset,
                Some(Preset::Boathouse | Preset::SilverBirch)
            ));
        }
        world.replay(&command, false);
        assert_eq!(world.build.cells(), &before);
        assert_eq!(world.houses, houses);

        // Even a single plant retains the shared bank constraint after preview.
        let tile = [(foot.0 / SUB) as u32, (foot.1 / SUB) as u32];
        let mut reserve = ShoreArea::rectangle(tile, tile, &world).unwrap().region;
        reserve.kind = RegionKind::Reserve;
        let plant = rest
            .into_iter()
            .find(|p| {
                let [x, y, r, b] = batch::footprint(p);
                p.habitat.is_some() && !reserve.intersects_build_box([x, y], [r, b])
            })
            .expect("En planta utanför bryggfästets terrängruta");
        world.edit_region(None, reserve).unwrap();
        assert!(Proposal::design(&world, &area, plant.anchor, plant.preset, plant.turn).is_some());
        assert!(batch::apply_selected(&mut world, &area, vec![plant]).is_err());
        assert_eq!(world.build.cells(), &before);
        assert_eq!(world.houses, houses);
    }

    #[test]
    fn an_island_and_a_late_reserve_do_not_produce_a_partial_harbor() {
        let image = image::RgbaImage::from_fn(30, 28, |x, y| {
            if x == 15 || y > 18 {
                image::Rgba([0; 4])
            } else {
                image::Rgba([148, 157, 94, 255])
            }
        });
        let mut world = World::new(import::interpret(
            Arc::new(Source {
                name: "Sundet".into(),
                original_size: [30, 28],
                image,
            }),
            vec![],
        ));
        let area = ShoreArea::rectangle([3, 5], [26, 24], &world).unwrap();
        assert!(!same_bank(
            &world,
            &area,
            (14 * SUB, 14 * SUB),
            (16 * SUB + 3, 14 * SUB)
        ));
        let begin = |world: &World| {
            let mut job = HarborGroveSearch::new(&area);
            while matches!(job.stage, Stage::Architect) {
                assert!(job.step(world, &area).unwrap().is_none());
            }
            job
        };
        let mut job = begin(&world);
        let Stage::Naturalist(ref first, _) = job.stage else {
            unreachable!()
        };
        let pier = first.pier;
        let tile = [(first.foot.0 / SUB) as u32, (first.foot.1 / SUB) as u32];
        let mut closed = ShoreArea::rectangle(tile, tile, &world).unwrap().region;
        closed.kind = RegionKind::Reserve;
        world.edit_region(None, closed).unwrap();
        let alternate = loop {
            if let Some(parts) = job.step(&world, &area).unwrap() {
                break parts;
            }
        };
        assert_eq!(alternate.len(), 6);
        let pier_after = alternate.iter().find(|p| p.preset == Preset::Pier).unwrap();
        assert_ne!(pier_after.anchor, pier);
        for part in alternate {
            assert!(part.valid_for(&world, &area));
        }
        assert!(world.build.cells().is_empty() && world.houses.is_empty());

        let mut job = begin(&world);
        let mut reserve = area.region.clone();
        reserve.kind = RegionKind::Reserve;
        world.edit_region(None, reserve).unwrap();
        loop {
            match job.step(&world, &area) {
                Ok(None) => (),
                Err(reason) => {
                    assert_eq!(reason, NO_GROVE);
                    break;
                }
                Ok(Some(_)) => panic!("Överlämningen får inte lämna en halv hamn"),
            }
        }
        assert!(world.build.cells().is_empty() && world.houses.is_empty());
    }
}
