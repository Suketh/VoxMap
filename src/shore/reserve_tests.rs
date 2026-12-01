use super::{batch, fishing, settings, Intent, Proposal, ShoreArea};
use crate::{
    atlas::{Region, RegionKind},
    building::{self, Plan, Spot, SUB},
    import::{self, Source},
    presets::Preset,
    world::World,
};
use std::sync::Arc;

fn straight_bank() -> (World, ShoreArea) {
    let image = image::RgbaImage::from_fn(22, 22, |_, y| {
        if y <= 10 {
            image::Rgba([148, 157, 94, 255])
        } else {
            image::Rgba([0, 0, 0, 0])
        }
    });
    let world = World::new(import::interpret(
        Arc::new(Source {
            name: "Strandtomt".into(),
            original_size: [22, 22],
            image,
        }),
        vec![],
    ));
    let area = ShoreArea::rectangle([3, 4], [18, 15], &world).unwrap();
    (world, area)
}

fn district(kind: RegionKind, left: u32, top: u32, right: u32, bottom: u32) -> Region {
    Region {
        name: "Fågelviken".into(),
        kind,
        border: vec![[left, top], [right, top], [right, bottom], [left, bottom]],
    }
}

fn stone(world: &World, area: &ShoreArea, anchor: Spot) -> Proposal {
    let preset = Preset::ShoreStone;
    let turn = 0;
    let plan = Proposal::design(world, area, anchor, preset, turn).unwrap();
    let proposal = Proposal {
        preset,
        anchor,
        turn,
        plan,
        access: Plan::new(),
        habitat: None,
    };
    assert!(proposal.valid_for(world, area));
    proposal
}

fn search(world: &World, area: &ShoreArea, intent: Intent) -> Result<Vec<Proposal>, &'static str> {
    let mut job = intent.search(area)?;
    loop {
        if let Some(parts) = job.step(world, area)? {
            return Ok(parts);
        }
    }
}

#[test]
fn touching_a_reserve_rejects_the_agent_while_manual_stamping_is_allowed() {
    let (mut world, area) = straight_bank();
    let edge = 11 * SUB;
    let at = (edge - 5, 9 * SUB + 8);
    let region = district(RegionKind::District, 11, 8, 14, 11);
    world.edit_region(None, region.clone()).unwrap();
    let p = stone(&world, &area, at);
    assert_eq!(batch::footprint(&p)[2], edge);
    world
        .edit_region(
            Some(0),
            Region {
                kind: RegionKind::Reserve,
                ..region
            },
        )
        .unwrap();
    assert!(!p.valid_for(&world, &area));
    assert!(Proposal::design(&world, &area, at, p.preset, p.turn).is_none());
    let outside = stone(&world, &area, (at.0 - 1, at.1));
    assert_eq!(batch::footprint(&outside)[2], edge - 1);
    let inside = (12 * SUB + 8, at.1);
    assert!(Proposal::design(&world, &area, inside, p.preset, p.turn).is_none());
    let s = settings(p.preset, p.turn);
    let manual = building::design(&world, &s, inside, None).unwrap();
    world.place_stamp(&s, inside, manual, None);
    assert_eq!(world.houses.len(), 1);
}

#[test]
fn a_reserve_added_after_preview_rejects_the_whole_batch_and_a_protected_selection() {
    let (mut world, area) = straight_bank();
    let first = stone(&world, &area, (6 * SUB + 8, 9 * SUB + 8));
    let last = stone(&world, &area, (14 * SUB + 8, 9 * SUB + 8));
    let inside = ShoreArea::rectangle([10, 6], [16, 13], &world).unwrap();
    assert_eq!(
        search(&world, &inside, Intent::FishingLanding)
            .unwrap()
            .len(),
        4
    );
    world
        .edit_region(None, district(RegionKind::Reserve, 9, 5, 18, 15))
        .unwrap();
    assert!(first.valid_for(&world, &area));
    assert!(!last.valid_for(&world, &area));
    let cells = world.build.cells().clone();
    let houses = world.houses.clone();
    let generation = world.build.generation;
    assert!(batch::apply_selected(&mut world, &area, vec![first, last]).is_err());
    for intent in [Intent::ShoreStone, Intent::FishingLanding] {
        assert!(search(&world, &inside, intent).is_err());
    }
    assert_eq!(world.build.cells(), &cells);
    assert_eq!(world.houses, houses);
    assert_eq!(world.build.generation, generation);
}

#[test]
fn touching_only_the_pier_approach_prevents_individual_approval() {
    let (mut world, area) = straight_bank();
    let anchor = (10 * SUB + 8, 10 * SUB + 6);
    let preset = Preset::Pier;
    let turn = 0;
    let plan = Proposal::design(&world, &area, anchor, preset, turn).unwrap();
    let pier = Proposal {
        preset,
        anchor,
        turn,
        plan,
        access: Plan::new(),
        habitat: None,
    };
    assert!(pier.valid_for(&world, &area));
    // The gangway starts at y=160; the first pier cell starts at y=164.
    // No construction cell intersects the reserve ending at y=160.
    assert_eq!(batch::footprint(&pier)[1], 164);
    let reserve = district(RegionKind::Reserve, 10, 9, 11, 10);
    world.edit_region(None, reserve).unwrap();
    assert!(!fishing::pier_approach_clear(&world, &area, anchor, turn));
    assert!(!pier.valid_for(&world, &area));
    assert!(batch::apply_selected(&mut world, &area, vec![pier]).is_err());
    assert!(world.build.cells().is_empty());
    assert!(world.houses.is_empty());
}
