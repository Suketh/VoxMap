use super::{Brush, Operation};
use crate::{
    import::{interpret_with, ImportRules, Source, Swatch, Terrain, WoodlandMix, WoodlandProfile},
    project,
    view::Camera,
    world::{Stroke, World},
};
use std::sync::Arc;

#[test]
fn woodland_brush_repaints_clears_and_restores_an_imported_forest() {
    let rgb = [56, 106, 69];
    let base = interpret_with(
        Arc::new(Source {
            name: "Björklunden".into(),
            original_size: [16, 16],
            image: image::RgbaImage::from_pixel(16, 16, image::Rgba([56, 106, 69, 255])),
        }),
        vec![Swatch {
            rgb,
            terrain: Terrain::Forest,
        }],
        ImportRules::Landscape,
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Björklunden.voxmap");
    let mut world = World::new(base.clone());
    let brush = Brush {
        radius: 1.6,
        hardness: 1.,
        square: true,
        ..Default::default()
    };
    let paint = |world: &mut World, op| {
        let mut stroke = Stroke::default();
        world.dab(&mut stroke, [8., 8.], brush, op);
        world.flush();
        world.finish(stroke).unwrap()
    };
    let read =
        || serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path).unwrap()).unwrap();

    // Older maps may include a painted biome without a woodland profile.
    paint(&mut world, Operation::Biome(Some(Terrain::Taiga)));
    project::save(&path, &world, Camera::default()).unwrap();
    assert_eq!(read()["version"], 9);
    let (mut world, camera) = project::load(&path, base.clone()).unwrap();
    assert_eq!(world.cell(8, 8).woodland, None);
    assert_eq!(world.woodland_profile(8, 8), WoodlandProfile::default());

    let birch = WoodlandProfile {
        density: 88,
        mix: WoodlandMix::Birch,
    };
    let planted = paint(&mut world, Operation::Woodland(Terrain::Forest, birch));
    assert_eq!(world.cell(8, 8).woodland, Some(birch));
    assert_eq!(world.levels[1].get(4, 4).woodland, Some(birch));
    assert_eq!(world.cell(10, 8).woodland, None);
    let glade = WoodlandProfile {
        density: 0,
        ..birch
    };
    let cleared = paint(&mut world, Operation::Woodland(Terrain::Forest, glade));
    let after = world.edits.clone();
    assert_eq!(world.woodland_profile(8, 8), glade);
    assert_eq!(world.levels[1].get(4, 4).woodland, Some(glade));
    world.replay(&cleared, false);
    assert_eq!(world.woodland_profile(8, 8), birch);
    world.replay(&planted, false);
    assert_eq!(world.cell(8, 8).biome, Some(Terrain::Taiga));
    assert_eq!(world.cell(8, 8).woodland, None);
    world.replay(&planted, true);
    world.replay(&cleared, true);
    world.flush();
    project::save(&path, &world, camera).unwrap();
    assert_eq!(read()["version"], 17);
    let (mut copy, _) = project::load(&path, base.clone()).unwrap();
    assert_eq!(copy.edits, after);
    assert_eq!(copy.cell(8, 8).rgb, world.cell(8, 8).rgb);

    // Restoring the original biome also restores its implicit population.
    paint(&mut copy, Operation::Biome(None));
    assert!(copy.edits.is_empty());
    let hidden = copy.suppress_woodland(8, 8).unwrap();
    assert_eq!(copy.cell(8, 8).biome, None);
    assert_eq!(copy.woodland_profile(8, 8).density, 0);
    assert_eq!(copy.woodland_profile(9, 8), WoodlandProfile::default());
    assert!(copy.suppress_woodland(8, 8).is_none());
    copy.flush();
    assert_eq!(copy.levels[1].get(4, 4).woodland.unwrap().density, 49);
    project::save(&path, &copy, camera).unwrap();
    let (mut copy, _) = project::load(&path, base.clone()).unwrap();
    assert_eq!(copy.woodland_profile(8, 8).density, 0);
    copy.replay(&hidden, false);
    assert!(copy.edits.is_empty());

    let valid = read();
    let mut invalid = valid.clone();
    invalid["version"] = 16.into();
    std::fs::write(&path, invalid.to_string()).unwrap();
    assert!(project::load(&path, base.clone()).is_err());
    let mut invalid = valid;
    let cell_index = (8 * base.level.w + 8).to_string();
    invalid["edits"][cell_index]["woodland"]["density"] = 101.into();
    std::fs::write(&path, invalid.to_string()).unwrap();
    assert!(project::load(&path, base).is_err());
}
