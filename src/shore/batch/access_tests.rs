use super::*;
use crate::{
    building::{self, Brush, Settings},
    import::{self, Source, Swatch, Terrain},
    project,
    shore::Intent,
    view::Camera,
};
use std::{collections::BTreeSet, sync::Arc};

fn coast() -> (World, ShoreArea) {
    const PLAIN: [u8; 3] = [148, 157, 94];
    let image = image::RgbaImage::from_fn(40, 40, |_, y| {
        if y > 21 {
            image::Rgba([0; 4])
        } else {
            image::Rgba([148, 157, 94, 255])
        }
    });
    let world = World::new(import::interpret(
        Arc::new(Source {
            name: "Sjötorp".into(),
            original_size: [40, 40],
            image,
        }),
        vec![Swatch {
            rgb: PLAIN,
            terrain: Terrain::Plain,
        }],
    ));
    let area = ShoreArea::rectangle([3, 3], [36, 33], &world).unwrap();
    (world, area)
}

fn village(world: &World, area: &ShoreArea) -> Vec<Proposal> {
    let mut search = Intent::FishingVillage.search(area).unwrap();
    loop {
        if let Some(parts) = search.step(world, area).unwrap() {
            return parts;
        }
    }
}

#[test]
fn approving_just_a_cottage_keeps_its_complete_path_owned_by_the_ground() {
    let (mut world, area) = coast();
    let cottage = village(&world, &area)
        .into_iter()
        .find(|p| p.preset == Preset::FisherCottage)
        .unwrap();
    let access = cottage.access.clone();
    let tiles = cottage.plan.len();
    assert!(!access.is_empty());
    let cmd = apply_selected(&mut world, &area, vec![cottage]).unwrap();
    assert_eq!(world.houses.len(), 1);
    assert_eq!(world.build.cells().len(), tiles + access.len());
    for (&p, &c) in &access {
        let path = world.build.get(0, p).unwrap();
        assert!(path.is_path() && path.owner == 0 && Some(path) == c);
    }
    world.replay(&cmd, false);
    assert!(world.build.cells().is_empty() && world.houses.is_empty());
    world.replay(&cmd, true);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Sjötorp.voxmap");
    project::save(&path, &world, Camera::default()).unwrap();
    let (mut copy, _) = project::load(&path, world.base.clone()).unwrap();
    assert_eq!(world.houses, copy.houses);
    assert_eq!(world.build.cells(), copy.build.cells());

    let at = *access.keys().next().unwrap();
    let erase = Settings {
        brush: Brush::Erase,
        width: 1,
        ..Default::default()
    };
    let stroke = building::design(&copy, &erase, at, None).unwrap();
    let edit = copy.place_stamp(&erase, at, stroke, None);
    assert!(copy.build.get(0, at).is_none());
    let road = Settings {
        brush: Brush::Road,
        width: 1,
        ..Default::default()
    };
    let stroke = building::design(&copy, &road, at, Some(at)).unwrap();
    let repaint = copy.place_stamp(&road, at, stroke, None);
    assert!(copy.build.get(0, at).unwrap().is_path());
    copy.replay(&repaint, false);
    copy.replay(&edit, false);
    assert_eq!(copy.build.cells(), world.build.cells());
}

#[test]
fn shared_paths_have_one_delta_per_cell_and_late_obstruction_is_atomic() {
    let (mut world, area) = coast();
    let parts = village(&world, &area);
    let paths: BTreeSet<_> = parts
        .iter()
        .flat_map(|p| p.access.keys().copied())
        .collect();
    assert!(parts.iter().map(|p| p.access.len()).sum::<usize>() > paths.len());
    let expected = paths.len() + parts.iter().map(|p| p.plan.len()).sum::<usize>();
    let cmd = apply_selected(&mut world, &area, parts).unwrap();
    let Command::Houses(ref delta, _, _, _) = cmd else {
        panic!("Gemensamt byggkommando")
    };
    assert_eq!(delta.len(), expected);
    assert_eq!(
        delta.iter().map(|d| d.0).collect::<BTreeSet<_>>().len(),
        expected
    );
    world.replay(&cmd, false);
    assert!(world.houses.is_empty() && world.build.cells().is_empty());

    let parts = village(&world, &area);
    let at = *paths.first().unwrap();
    let block = Settings {
        brush: Brush::Block,
        width: 1,
        ..Default::default()
    };
    let obstacle = building::design(&world, &block, at, None).unwrap();
    world.place_stamp(&block, at, obstacle, None);
    let cells = world.build.cells().clone();
    let generation = world.build.generation;
    assert!(apply_selected(&mut world, &area, parts).is_err());
    assert_eq!(world.build.cells(), &cells);
    assert!(world.houses.is_empty());
    assert_eq!(world.build.generation, generation);
}

#[test]
fn paths_cannot_enter_their_own_or_another_selected_footprint() {
    let (mut world, area) = coast();
    for crossing in [Preset::FisherCottage, Preset::TimberHall] {
        let mut parts = village(&world, &area);
        let point = parts.iter().find(|p| p.preset == crossing).unwrap().anchor;
        let cottage = parts
            .iter_mut()
            .find(|p| p.preset == Preset::FisherCottage)
            .unwrap();
        cottage
            .access
            .insert(point, Some(building::road_column(point)));
        assert!(crate::shore::village::valid_access(
            &world,
            &area,
            &cottage.access
        ));
        assert!(apply_selected(&mut world, &area, parts).is_err());
        assert!(world.houses.is_empty() && world.build.cells().is_empty());
    }
}
