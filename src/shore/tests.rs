use super::*;
use crate::example::Scene;

fn find(world: &World, area: &ShoreArea, preset: Preset) -> Proposal {
    let mut search = SiteSearch::new(area, preset);
    loop {
        if let Some(p) = search.step(world, area).unwrap() {
            return p;
        }
    }
}

#[test]
fn shore_proposals_respect_area_occupation_and_one_step_history() {
    let (mut world, _) = Scene::Borgfors.build();
    assert!(ShoreArea::rectangle([0, 0], [64, 63], &world).is_err());
    let area = ShoreArea::rectangle([495, 378], [512, 394], &world).unwrap();
    let polygon = Region {
        name: "Viken".into(),
        kind: RegionKind::District,
        border: vec![
            [495, 378],
            [513, 378],
            [513, 395],
            [507, 395],
            [507, 385],
            [505, 385],
            [505, 395],
            [495, 395],
        ],
    };
    let polygon = ShoreArea::new(polygon, &world).unwrap();
    assert!(!polygon
        .region
        .encloses_build_box([503 * SUB, 384 * SUB], [511 * SUB, 389 * SUB]));
    for preset in [Preset::Boathouse, Preset::ReedBed, Preset::ShoreStone] {
        let cells = world.build.cells().clone();
        let houses = world.houses.clone();
        let proposal = find(&world, &area, preset);
        let stale = find(&world, &area, preset);
        for &(x, y) in proposal.plan.keys() {
            let (x, y) = building::center((x, y));
            assert!(area.region.contains(x, y));
        }
        assert!(near_water(
            &world,
            proposal.anchor.0 / SUB,
            proposal.anchor.1 / SUB
        ));
        let cmd = batch::apply_selected(&mut world, &area, vec![proposal]).unwrap();
        let approved = world.build.cells().clone();
        assert!(batch::apply_selected(&mut world, &area, vec![stale]).is_err());
        assert_eq!(world.build.cells(), &approved);
        world.replay(&cmd, false);
        assert_eq!(world.houses, houses);
        assert_eq!(world.build.cells(), &cells);
        world.replay(&cmd, true);
        assert_eq!(world.build.cells(), &approved);
    }
    let inland = ShoreArea::rectangle([506, 370], [510, 374], &world).unwrap();
    let mut search = SiteSearch::new(&inland, Preset::Boathouse);
    loop {
        match search.step(&world, &inland) {
            Ok(None) => continue,
            Err(_) => break,
            Ok(Some(_)) => panic!("Ingen sjöbod ska kunna placeras här."),
        }
    }
}
