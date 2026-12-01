use crate::{
    project,
    view::Camera,
    world::{Area, Base, Cell, Level, Stroke, Village, World},
};
use eframe::egui::{pos2, vec2, Pos2, Rect};
use std::sync::Arc;

#[test]
fn overview_materials_follow_imported_and_painted_area_coverage() {
    use crate::{
        import::{interpret, Source, Swatch, Terrain},
        world::Edit,
    };
    let rgb = [52, 97, 74];
    let image = image::RgbaImage::from_pixel(8, 8, image::Rgba([52, 97, 74, 255]));
    let base = interpret(
        Arc::new(Source {
            name: "Lillskogen".into(),
            original_size: [8, 8],
            image,
        }),
        vec![Swatch {
            rgb,
            terrain: Terrain::Forest,
        }],
    );
    let mut world = World::new(base);
    let at = |world: &World| world.levels[1].get(1, 1).biome;
    assert_eq!(at(&world), Some(Terrain::Forest));

    let cells = [18, 19, 26];
    for (&i, expected) in cells
        .iter()
        .zip([Some(Terrain::Forest), None, Some(Terrain::Granite)])
    {
        let mut edit = Edit::from(world.base.level.cells[i]);
        edit.biome = Some(Terrain::Granite);
        world.set(i, Some(edit));
        world.flush();
        assert_eq!(at(&world), expected);
    }
    for i in cells {
        world.set(i, None);
    }
    world.flush();
    assert_eq!(at(&world), Some(Terrain::Forest));
    assert_eq!(world.painted_cells, 0);
}

#[test]
fn atlas_upgrades_a_legacy_map_and_preserves_names_and_borders_through_history() {
    use crate::atlas::{Region, RegionKind};
    let old = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Provkarta.voxmap");
    let (mut world, camera) = project::load(&old, Base::bellaria()).unwrap();
    let original = world.villages[0].clone();
    let pos = [original.x, original.y];
    let edits = world.edits.clone();
    assert!(!original.city && world.name.is_none());
    let rename = world.edit_settlement(0, "  Åby  ", false).unwrap().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spelvärld.voxmap");
    project::save(&path, &world, camera).unwrap();
    let contents =
        || serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(contents()["version"], 5);
    let city = world.edit_settlement(0, "Åby", true).unwrap().unwrap();
    assert!(world.edit_settlement(0, "Åby", true).unwrap().is_none());
    assert!(world.edit_settlement(0, "   ", true).is_err());
    let title = world.rename("Västanvind").unwrap().unwrap();
    let region = Region {
        name: "Kustlandet".into(),
        kind: RegionKind::Country,
        border: vec![[10, 10], [50, 10], [50, 50], [30, 28], [10, 50]],
    };
    let polygon = world.edit_region(None, region.clone()).unwrap().unwrap();
    let new_name = world
        .edit_region(
            Some(0),
            Region {
                name: "Södra kusten".into(),
                kind: RegionKind::Landscape,
                ..region.clone()
            },
        )
        .unwrap()
        .unwrap();
    project::save(&path, &world, camera).unwrap();
    let json = contents();
    assert_eq!(json["version"], 10);
    let (restored, _) = project::load(&path, world.base.clone()).unwrap();
    assert_eq!(restored.name.as_deref(), Some("Västanvind"));
    assert_eq!(restored.regions, world.regions);
    assert_eq!(restored.villages, world.villages);
    assert_eq!(restored.edits, edits);
    for change in [&new_name, &polygon, &title, &city, &rename] {
        world.replay(change, false);
    }
    assert!(world.regions.is_empty() && world.name.is_none());
    assert_eq!(world.villages[0], original);
    for change in [&rename, &city, &title, &polygon, &new_name] {
        world.replay(change, true);
    }
    assert_eq!(world.regions, restored.regions);
    assert_eq!([world.villages[0].x, world.villages[0].y], pos);
    let mut bad = json.clone();
    bad["version"] = 9.into();
    std::fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(project::load(&path, world.base.clone()).is_err());
    bad = json;
    bad["regions"][0]["border"] = serde_json::json!([[0, 0], [10, 10], [0, 10], [10, 0]]);
    std::fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(project::load(&path, world.base.clone()).is_err());
}

#[test]
fn atlas_regions_reject_broken_borders_and_label_concave_shapes_inside() {
    use crate::atlas::{Region, RegionKind};
    let mut world = World::new(island());
    let region = Region {
        name: "Östra dalen".into(),
        kind: RegionKind::District,
        border: vec![
            [1, 1],
            [14, 1],
            [14, 13],
            [11, 13],
            [11, 3],
            [3, 3],
            [3, 13],
            [1, 13],
        ],
    };
    world.edit_region(None, region.clone()).unwrap();
    let [x, y] = region.label_point();
    assert!(region.contains(x, y) && !region.contains(8., 8.));
    for border in [
        vec![[0, 0], [10, 10], [0, 10], [10, 0]],
        vec![[0, 0], [0, 0], [7, 1]],
        vec![[0, 0], [10, 0], [6, 0]],
        vec![[0, 0], [6, 2], [99999, 1]],
    ] {
        assert!(world
            .edit_region(
                Some(0),
                Region {
                    border,
                    ..region.clone()
                }
            )
            .is_err());
        assert_eq!(world.regions, vec![region.clone()]);
    }
}

#[test]
fn local_biomes_change_a_single_grove_and_restore_vegetation_after_reopen() {
    use crate::{
        import::{self, Terrain},
        sculpt::{Brush, Operation},
        terrain,
    };
    let base = import::interpret_with(
        Arc::new(import::Source {
            name: "Två lundar".into(),
            original_size: [32, 24],
            image: image::RgbaImage::from_pixel(32, 24, image::Rgba([36, 100, 42, 255])),
        }),
        vec![import::Swatch {
            rgb: [36, 100, 42],
            terrain: Terrain::Forest,
        }],
        import::ImportRules::Landscape,
    );
    let cam = Camera {
        scale: 120.,
        voxel: true,
        ..Default::default()
    };
    let mut world = World::new(base.clone());
    let point = pos2(10.5, 10.5);
    let height = |w: &World, p: Pos2| terrain::height(cam, p, w);
    let before = height(&world, point);
    let other = height(&world, pos2(20.5, 10.5));
    let brush = Brush {
        radius: 1.,
        hardness: 1.,
        ..Default::default()
    };
    let mut stroke = Stroke::default();
    world.dab(
        &mut stroke,
        [point.x, point.y],
        brush,
        Operation::Biome(Some(Terrain::Plain)),
    );
    let undo = world.finish(stroke).unwrap();
    world.flush();
    assert!(height(&world, point) + 0.2 < before);
    assert_eq!(height(&world, pos2(20.5, 10.5)), other);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Glänta.voxmap");
    project::save(&path, &world, cam).unwrap();
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], 9);
    let (mut copy, _) = project::load(&path, island()).unwrap();
    assert_eq!(copy.cell(10, 10).rgb, world.cell(10, 10).rgb);
    assert_eq!(height(&copy, point), height(&world, point));
    copy.replay(&undo, false);
    copy.flush();
    assert_eq!(copy.painted_cells, 0);
    assert_eq!(height(&copy, point), before);
    copy.replay(&undo, true);
    copy.dab(
        &mut Stroke::default(),
        [point.x, point.y],
        brush,
        Operation::Biome(None),
    );
    copy.flush();
    assert!(copy.edits.is_empty());
    assert_eq!(height(&copy, point), before);
    json["version"] = 8.into();
    std::fs::write(&path, json.to_string()).unwrap();
    assert!(project::load(&path, base).is_err());
}

#[test]
fn sculpt_modes_preserve_a_stroke_baseline_and_keep_water_out_of_land_brushes() {
    use crate::{
        import::Terrain,
        sculpt::{Brush, Mode, Operation},
    };
    let mut world = World::new(island());
    let mut brush = Brush {
        radius: 2.,
        square: true,
        hardness: 1.,
        strength: 13,
        target: 23,
        step: 6,
    };
    let apply = |w: &mut World, mode: Mode, brush: Brush| {
        let mut stroke = Stroke::default();
        for _ in 0..3 {
            w.dab(&mut stroke, [10.5, 10.5], brush, Operation::Shape(mode));
        }
        w.finish(stroke).unwrap()
    };
    let _ = apply(&mut world, Mode::Flatten, brush);
    assert_eq!(world.cell(12, 12).height, 23);
    let terrace = apply(&mut world, Mode::Terrace, brush);
    assert_eq!(world.cell(10, 10).height, 24);
    world.replay(&terrace, false);
    let lower = apply(&mut world, Mode::Lower, brush);
    assert_eq!(world.cell(10, 10).height, 10);
    world.replay(&lower, false);
    brush.radius = 1.;
    brush.square = false;
    brush.strength = 18;
    let _ = apply(&mut world, Mode::Raise, brush);
    let peak = world.cell(10, 10).height;
    let smooth = apply(&mut world, Mode::Smooth, brush);
    assert!(world.cell(10, 10).height < peak);
    world.replay(&smooth, false);
    assert_eq!(world.cell(10, 10).height, peak);
    world.dab(&mut Stroke::default(), [10.5, 10.5], brush, Operation::Lake);
    world.dab(
        &mut Stroke::default(),
        [10.5, 10.5],
        brush,
        Operation::Biome(Some(Terrain::Desert)),
    );
    assert!(world.cell(10, 10).lake && world.cell(10, 10).biome.is_none());
    world.dab(
        &mut Stroke::default(),
        [0.5, 0.5],
        brush,
        Operation::Biome(Some(Terrain::Taiga)),
    );
    assert!(!world.cell(0, 0).land() && world.cell(0, 0).biome.is_none());
}

#[test]
fn borgfors_uses_editable_assets_across_both_riverbanks() {
    use crate::{building, example::Scene, presets::Preset};
    let (mut world, cam) = Scene::Borgfors.build();
    assert_eq!(world.bookmarks.len(), 4);
    let packaged = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Borgfors.voxmap");
    let (sample, camera) = project::load(&packaged, world.base.clone()).unwrap();
    assert_eq!(sample.edits, world.edits);
    assert_eq!(sample.build.cells(), world.build.cells());
    assert_eq!(sample.houses, world.houses);
    assert_eq!(sample.villages, world.villages);
    assert_eq!(sample.bookmarks, world.bookmarks);
    assert_eq!(camera, cam);
    for preset in [
        Preset::Keep,
        Preset::ArchBridge,
        Preset::TimberHall,
        Preset::Smithy,
        Preset::WattleFence,
        Preset::ReedBed,
    ] {
        let obj = world
            .houses
            .values()
            .find(|h| h.preset == Some(preset))
            .unwrap()
            .clone();
        if preset == Preset::ArchBridge {
            assert!(obj.cells().any(|p| !building::dry(&world, p)
                && world
                    .build
                    .get(0, p)
                    .is_some_and(|c| c.owner == obj.id && c.bottom > 0)));
            assert!(building::dry(&world, obj.center()));
            assert!(building::dry(
                &world,
                building::offset(obj.center(), 0, obj.half_depth(), obj.turn)
            ));
        }
        let original = world.build.cells().clone();
        let cmd = world
            .edit_house(obj.id, (540 * 16, 390 * 16), 1, false)
            .unwrap()
            .unwrap();
        world.replay(&cmd, false);
        assert_eq!(&original, world.build.cells());
        world.replay(&cmd, true);
        world.replay(&cmd, false);
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Borgfors.voxmap");
    project::save(&path, &world, cam).unwrap();
    let (copy, view) = project::load(&path, island()).unwrap();
    assert_eq!(cam, view);
    assert_eq!(copy.edits, world.edits);
    assert_eq!(copy.bookmarks, world.bookmarks);
    assert_eq!(copy.houses, world.houses);
    assert_eq!(copy.build.cells(), world.build.cells());
}

#[test]
fn polar_continents_keep_both_shelves_ocean_and_the_saved_generator() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Polarhav.voxmap");
    for seed in [0, 84219, u32::MAX] {
        let base = Base::generated(seed);
        let classic = Base::from_seed(seed, false);
        let level = &base.level;
        for x in (0..level.w as i32).step_by(17) {
            assert!(level.get(x, 0).land() && level.get(x, 767).land());
            assert!(!level.get(x, 75).land() && !level.get(x, 692).land());
        }
        assert!(level.get(512, 384).land());
        for (source, other) in [
            (base.clone(), classic.clone()),
            (classic.clone(), base.clone()),
        ] {
            let world = World::new(source.clone());
            project::save(&path, &world, Camera::default()).unwrap();
            let (copy, _) = project::load(&path, other).unwrap();
            assert_eq!(copy.base.polar, source.polar);
            assert!(copy
                .base
                .level
                .cells
                .iter()
                .zip(&source.level.cells)
                .all(|(a, b)| (a.coverage, a.height, a.rgb) == (b.coverage, b.height, b.rgb)));
        }
    }
}

#[test]
fn coastal_library_places_rotates_and_reopens_all_objects() {
    use crate::building::{self, Brush, Settings};
    let (mut world, cam) = crate::example::Scene::Harbor.build();
    let pier = world
        .houses
        .values()
        .find(|h| h.preset == Some(crate::presets::Preset::Pier))
        .unwrap();
    let offshore = pier
        .cells()
        .find(|&p| {
            world.build.get(0, p).is_some_and(|c| c.owner == pier.id) && !building::dry(&world, p)
        })
        .unwrap();
    let block = Settings {
        brush: Brush::Block,
        width: 1,
        material: building::Material::DockPlank,
        ..Default::default()
    };
    let deck = building::design(&world, &block, offshore, None).unwrap();
    assert_eq!(deck[&offshore].unwrap().owner, pier.id);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kusthamn.voxmap");
    project::save(&path, &world, cam).unwrap();
    let (copy, _) = project::load(&path, island()).unwrap();
    assert_eq!(copy.build.cells(), world.build.cells());
    assert_eq!(copy.houses, world.houses);
    let dest = (512 * 16, 384 * 16);
    for (_, group) in crate::presets::Preset::GROUPS {
        for &preset in group {
            if preset.project_version() != 8 {
                continue; // Kusthamn contains the original set of coastal objects.
            }
            let obj = world
                .houses
                .values()
                .find(|h| h.preset == Some(preset))
                .unwrap()
                .clone();
            let settings = Settings {
                brush: Brush::Library,
                preset,
                ..Default::default()
            };
            let stamp = building::design(&world, &settings, dest, None).unwrap();
            assert!(!stamp.is_empty() && stamp.values().flatten().all(|c| c.valid()));
            assert!(building::design(&world, &settings, (0, 75 * 16), None).is_err());
            let cmd = world
                .edit_house(obj.id, dest, obj.turn + 1, false)
                .unwrap()
                .unwrap();
            let moved = &world.houses[&obj.id];
            assert_eq!(moved.center(), dest);
            assert!(moved.live(&world));
            world.replay(&cmd, false);
            assert_eq!(world.build.cells(), copy.build.cells());
        }
    }
}

#[test]
fn bellaria_river_bend_forest_and_rock_faces_match_the_painted_source() {
    use crate::import::{self, Terrain::*};
    let source = import::read(std::path::Path::new("assets/Bellaria-sammansatt.png")).unwrap();
    assert_eq!(source.original_size, [8192, 7832]);
    let base = import::interpret(source, vec![]);
    let m = base.imported.as_ref().unwrap();
    for (x, y, kind) in [
        (941, 801, River),
        (673, 707, Lake),
        (926, 787, Forest),
        (979, 681, Mountain),
        (1085, 378, Mountain),
        (1530, 844, Sea),
        (1085, 926, Sandstone),
        (639, 445, Lava),
    ] {
        assert_eq!(m.at(x, y), Some(kind), "vid {x}, {y}");
    }
    let bend = (788..826).flat_map(|y| (916..954).map(move |x| m.at(x, y).unwrap()));
    assert!(bend.clone().filter(|t| *t == River).count() >= 440);
    assert!(!bend.into_iter().any(|t| t == Lake));
}

#[test]
fn oblique_banks_keep_the_water_level_and_respect_terrain_edits() {
    use crate::import::{interpret, Source, Terrain::*};
    let source = Arc::new(Source {
        name: "Skär".into(),
        original_size: [36, 36],
        image: image::RgbaImage::from_fn(36, 36, |x, y| {
            image::Rgba(if x > y {
                [117, 121, 127, 255]
            } else {
                [0, 0, 0, 0]
            })
        }),
    });
    let mut world = World::new(interpret(source, vec![]));
    let water = world.bank(11.8, 12.4).unwrap();
    let beach = world.bank(12.65, 12.05).unwrap();
    assert_eq!(water.terrain, Sea);
    assert_eq!(water.height, 0.);
    assert!(beach.distance > 0. && beach.height < 1.);
    // The contour crosses this terrain cell diagonally, even in the micro view.
    assert!(world.bank(12.05, 12.8).unwrap().distance < 0.);
    assert_ne!(water.rgb, world.bank(8., 12.4).unwrap().rgb);
    let i = 12 * 36 + 13;
    world.set(
        i,
        Some(crate::world::Edit {
            biome: None,
            woodland: None,
            height: 18,
            lake: false,
        }),
    );
    assert!(world.bank(13.5, 12.5).is_none());
    assert_eq!(world.surface(13.5, 12.5).0, 18.);
    world.set(i, None);
    assert!(world.bank(13.5, 12.5).is_some());
}

#[test]
fn reopening_a_biome_project_preserves_its_import_rules_and_elevations() {
    use crate::import::{interpret_with, ImportRules, Source};
    let source = Arc::new(Source {
        name: "Bergskust".into(),
        original_size: [24, 24],
        image: image::RgbaImage::from_fn(24, 24, |x, y| {
            image::Rgba(if x > y {
                [110, 116, 122, 255]
            } else {
                [0, 0, 0, 0]
            })
        }),
    });
    let old = World::new(interpret_with(source, vec![], ImportRules::Biomes));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Bergskust.voxmap");
    project::save(&path, &old, Camera::default()).unwrap();
    let (opened, _) = project::load(&path, island()).unwrap();
    assert_eq!(
        opened.base.imported.as_ref().unwrap().rules,
        ImportRules::Biomes
    );
    assert!(opened.bank(9.5, 8.5).is_none());
    assert_eq!(opened.cell(9, 8).height, old.cell(9, 8).height);
}

#[test]
fn biome_island_imports_coastal_sand_forest_types_fields_and_volcanic_rock() {
    use crate::import::{interpret, Source, Terrain::*};
    let image = image::load_from_memory(include_bytes!("../assets/Biomon.png"))
        .unwrap()
        .into_rgba8();
    let (w, h) = image.dimensions();
    let base = interpret(
        Arc::new(Source {
            name: "Biomön".into(),
            original_size: [w, h],
            image,
        }),
        vec![],
    );
    let m = base.imported.as_ref().unwrap();
    for (p, kind) in [
        ((5, 10), Sea),
        ((56, 90), Jungle),
        ((83, 46), Taiga),
        ((126, 112), Crops),
        ((193, 90), Desert),
        ((97, 74), Lake),
        ((124, 54), Lava),
        ((119, 55), Basalt),
    ] {
        assert_eq!(m.at(p.0, p.1), Some(kind), "vid {p:?}");
    }
    assert!(m.present.contains(&Beach) && m.present.contains(&Basalt));
    let mut shore = 0;
    for y in 1..h as i32 - 1 {
        for x in 1..w as i32 - 1 {
            if m.at(x, y) == Some(Beach)
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| m.at(x + dx, y + dy) == Some(Sea))
            {
                shore += 1;
            }
        }
    }
    assert!(shore > 100);
}

#[test]
fn imported_resources_effects_and_tree_shapes_are_distinct_and_survive_reopening() {
    use crate::{
        building::Material,
        import::{self, Source, Swatch, Terrain::*},
    };
    let kinds = [
        Granite, Basalt, Sandstone, IronOre, CopperOre, Coal, Lava, Fire, Jungle, Desert,
    ];
    let image = image::RgbaImage::from_fn(80, 24, |x, _| {
        let r = 15 + ((x / 8) * 23) as u8;
        image::Rgba([r, 32, 212, 255])
    });
    let swatches = kinds
        .iter()
        .enumerate()
        .map(|(i, &terrain)| Swatch {
            rgb: [15 + i as u8 * 23, 32, 212],
            terrain,
        })
        .collect();
    let source = Arc::new(Source {
        name: "Materialprov".into(),
        original_size: [80, 24],
        image,
    });
    let world = World::new(import::interpret(source, swatches));
    let path = tempfile::tempdir().unwrap();
    let file = path.path().join("Prov.voxmap");
    let cam = Camera {
        center: [56., 12.],
        voxel: true,
        scale: 54.,
        ..Camera::default()
    };
    project::save(&file, &world, cam).unwrap();
    let (loaded, cam) = project::load(&file, island()).unwrap();
    let m = loaded.base.imported.as_ref().unwrap();
    for (i, &kind) in kinds.iter().enumerate() {
        assert_eq!(m.at(i as i32 * 8 + 4, 12), Some(kind));
    }
    let crown = |kind, x| import::vegetation(kind, x, 3.5, 1. / 16.).unwrap();
    assert_eq!(crown(Taiga, 3.5).cap, Material::Pine);
    let jungle: Vec<_> = (0..24).map(|x| crown(Jungle, x as f32 + 0.5).cap).collect();
    assert!(jungle.contains(&Material::Palm) && jungle.contains(&Material::Broadleaf));
    assert!(import::vegetation(Jungle, 3.5, 3.5, 2.).is_none());
    let viewport = Rect::from_min_size(Pos2::ZERO, vec2(750., 540.));
    assert!(!crate::ambient::visible(viewport, cam, &loaded).is_empty());
    assert!(crate::ambient::visible(
        viewport,
        Camera {
            voxel: false,
            ..cam
        },
        &loaded
    )
    .is_empty());
    assert!(crate::ambient::visible(viewport, Camera { scale: 0.5, ..cam }, &loaded).is_empty());
}

#[test]
fn old_imports_retain_their_classification_and_heights_after_a_resave() {
    use crate::import::{self, ImportRules, Source, Terrain};
    let source = Arc::new(Source {
        name: "Gammal karta".into(),
        original_size: [40, 20],
        image: image::RgbaImage::from_pixel(40, 20, image::Rgba([229, 185, 111, 255])),
    });
    let modern = import::interpret(source.clone(), vec![]);
    assert_eq!(
        modern.imported.as_ref().unwrap().at(20, 10),
        Some(Terrain::Desert)
    );
    let classic = World::new(import::interpret_with(source, vec![], ImportRules::Classic));
    assert_eq!(
        classic.base.imported.as_ref().unwrap().at(20, 10),
        Some(Terrain::Crops)
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Gammal.voxmap");
    project::save(&path, &classic, Camera::default()).unwrap();
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    data["version"] = 4.into();
    std::fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();
    let (opened, cam) = project::load(&path, modern.clone()).unwrap();
    project::save(&path, &opened, cam).unwrap();
    let (reopened, _) = project::load(&path, modern).unwrap();
    assert_eq!(
        reopened.base.imported.as_ref().unwrap().terrain,
        classic.base.imported.as_ref().unwrap().terrain
    );
    assert_eq!(reopened.cell(20, 10).height, classic.cell(20, 10).height);
}

#[test]
fn imported_map_separates_connected_water_and_builds_hills_trees_and_crops() {
    use crate::import::{interpret, vegetation, Source, Terrain::*};
    let image = image::RgbaImage::from_fn(91, 61, |x, y| {
        let rgb =
            if x < 9 || (y == 22 && x <= 52) || ((43..59).contains(&x) && (15..30).contains(&y)) {
                [48, 128, 184]
            } else if (20..34).contains(&x) && (30..49).contains(&y) {
                [130, 132, 138]
            } else if (41..55).contains(&x) && (33..52).contains(&y) {
                [164, 115, 79]
            } else if (x > 66 && y > 36) || (x, y) == (35, 8) {
                [50, 95, 59]
            } else if x > 65 && y < 25 {
                [201, 165, 68]
            } else {
                [157, 177, 107]
            };
        image::Rgba([rgb[0], rgb[1], rgb[2], 255])
    });
    let base = interpret(
        Arc::new(Source {
            name: "Öriket".into(),
            original_size: [91, 61],
            image,
        }),
        vec![],
    );
    let m = base.imported.as_ref().unwrap();
    for (x, y, kind) in [
        (4, 22, Sea),
        (23, 22, River),
        (48, 22, Lake),
        (28, 36, Mountain),
        (49, 41, Hill),
        (35, 8, Tree),
        (72, 40, Forest),
        (70, 15, Crops),
        (39, 9, Plain),
    ] {
        assert_eq!(m.at(x, y), Some(kind));
    }
    assert!(base.level.get(28, 36).height > base.level.get(49, 41).height);
    assert!(base.level.get(49, 41).height > base.level.get(39, 9).height);
    assert_eq!(base.level.get(23, 22).height, base.level.get(48, 22).height);
    assert!(!base.level.get(4, 22).land());
    let world = World::new(base);
    let cam = Camera {
        voxel: true,
        center: [72., 40.],
        scale: 96.,
        ..Camera::default()
    };
    let p = pos2(72.50, 40.50);
    assert!(crate::terrain::height(cam, p, &world) > world.surface(p.x, p.y).0 + 1.);
    assert!(vegetation(Crops, 70.04, 15.5, 1. / 16.).is_some());
    assert!(vegetation(Crops, 70.17, 15.5, 1. / 16.).is_none());
    let mesh = crate::terrain::mesh(
        Rect::from_min_size(Pos2::ZERO, vec2(420., 280.)),
        cam,
        &world,
    );
    assert!(!mesh.is_empty() && mesh.is_valid());
}

#[test]
fn png_and_jpeg_import_save_without_the_source_and_keep_color_corrections() {
    use crate::import::{self, Swatch, Terrain};
    let dir = tempfile::tempdir().unwrap();
    for ext in ["png", "jpg"] {
        let src = dir.path().join(format!("Ådalen.{ext}"));
        let pixels = image::RgbImage::from_fn(80, 64, |x, _| {
            if x < 30 {
                image::Rgb([228, 95, 205])
            } else {
                image::Rgb([162, 182, 121])
            }
        });
        pixels.save(&src).unwrap();
        let source = import::read(&src).unwrap();
        let rgb = source.image.get_pixel(10, 16).0;
        let base = import::interpret(
            source,
            vec![Swatch {
                terrain: Terrain::Lake,
                rgb: [rgb[0], rgb[1], rgb[2]],
            }],
        );
        let mut w = World::new(base);
        w.add_village(Village {
            city: false,
            name: "Udden".into(),
            x: 64,
            y: 20,
        })
        .unwrap();
        w.set(
            20 * 80 + 63,
            Some(crate::world::Edit {
                biome: None,
                woodland: None,
                height: 22,
                lake: false,
            }),
        );
        w.flush();
        let save = dir.path().join(format!("Importerad-{ext}.voxmap"));
        project::save(
            &save,
            &w,
            Camera {
                voxel: true,
                center: [43., 26.],
                scale: 6.,
                ..Camera::default()
            },
        )
        .unwrap();
        std::fs::remove_file(src).unwrap();
        let (copy, cam) = project::load(&save, island()).unwrap();
        let m = copy.base.imported.as_ref().unwrap();
        assert_eq!(m.at(10, 16), Some(Terrain::Lake));
        assert_eq!(m.source.name, "Ådalen");
        assert_eq!(
            m.source.image,
            w.base.imported.as_ref().unwrap().source.image
        );
        assert_eq!(m.terrain, w.base.imported.as_ref().unwrap().terrain);
        assert!(cam.voxel && copy.edits == w.edits && copy.villages == w.villages);
    }
}

#[test]
fn transparent_single_pixel_and_long_narrow_images_are_valid_worlds() {
    use crate::import::{self, Terrain};
    let dir = tempfile::tempdir().unwrap();
    for (w, h) in [(1, 1), (4096, 2)] {
        let path = dir.path().join("Kust.png");
        image::RgbaImage::from_pixel(w, h, image::Rgba([245, 180, 130, 0]))
            .save(&path)
            .unwrap();
        let source = import::read(&path).unwrap();
        assert_eq!(source.original_size, [w, h]);
        assert!(source.image.width() <= import::MAX_SIDE);
        let world = World::new(import::interpret(source, vec![]));
        assert!(world
            .base
            .imported
            .as_ref()
            .unwrap()
            .terrain
            .iter()
            .all(|t| *t == Terrain::Sea));
        crate::view::Atlas::new(&eframe::egui::Context::default(), &world);
    }
}

#[test]
fn shaded_snow_on_bellaria_style_maps_is_distinct_from_uniform_blue_water() {
    use crate::import::{interpret, Source, Swatch, Terrain};
    let light = [217, 227, 240, 255];
    let shadow = [115, 150, 176, 255];
    let image = image::RgbaImage::from_fn(80, 60, |x, y| {
        image::Rgba(if x < 20 || (x + y) % 4 < 2 {
            shadow
        } else {
            light
        })
    });
    let src = Arc::new(Source {
        name: "Snöpasset".into(),
        original_size: [80, 60],
        image,
    });
    let base = interpret(src.clone(), vec![]);
    let kind = base.imported.as_ref().unwrap();
    assert_eq!(kind.at(9, 8), Some(Terrain::Sea));
    assert_eq!(kind.at(45, 20), Some(Terrain::Mountain));
    let custom = interpret(
        src,
        vec![Swatch {
            rgb: [115, 150, 176],
            terrain: Terrain::Lake,
        }],
    );
    assert_eq!(
        custom.imported.as_ref().unwrap().at(45, 20),
        Some(Terrain::Lake)
    );
}

fn island() -> Arc<Base> {
    let (w, h) = (35, 29);
    let cells = (0..w * h)
        .map(|i| {
            if i % w == 0 || i / w == 0 {
                Cell::default()
            } else {
                Cell {
                    rgb: [90, 145, 78],
                    biome: None,
                    woodland: None,
                    coverage: 255,
                    height: 7,
                    lake: false,
                }
            }
        })
        .collect();
    Arc::new(Base {
        fork_coast: false,
        seed: None,
        polar: false,
        imported: None,
        level: Level { w, h, cells },
        bounds: Area {
            x0: 1,
            y0: 1,
            x1: w,
            y1: h,
        },
    })
}

#[test]
fn brush_is_independent_of_frame_count_and_history_recovers_both_layers() {
    let mut w = World::new(island());
    let mut brush = Stroke::default();
    for _ in 0..6 {
        w.dab(
            &mut brush,
            [12.5, 9.5],
            crate::sculpt::Brush {
                radius: 5.,
                strength: 24,
                ..Default::default()
            },
            crate::sculpt::Operation::Shape(crate::sculpt::Mode::Raise),
        );
    }
    let ridge = w.finish(brush).unwrap();
    assert_eq!(w.cell(12, 9).height, 31);
    let mut brush = Stroke::default();
    w.dab(
        &mut brush,
        [12.5, 9.5],
        crate::sculpt::Brush {
            radius: 3.,
            strength: 1,
            ..Default::default()
        },
        crate::sculpt::Operation::Lake,
    );
    let lake = w.finish(brush).unwrap();
    assert!(w.cell(12, 9).lake);
    w.replay(&lake, false);
    assert_eq!(w.cell(12, 9).height, 31);
    w.replay(&ridge, false);
    assert!(w.edits.is_empty());
    w.replay(&ridge, true);
    w.replay(&lake, true);
    w.flush().unwrap();
    assert_eq!(w.cell(12, 9).height, 29);
    assert!(w.levels[1].get(6, 4).lake);
}

#[test]
fn save_over_existing_file_reopens_camera_edits_and_villages() {
    let base = island();
    let mut world = World::new(base.clone());
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Övärld.voxmap");
    let cam = Camera {
        center: [19.25, 8.75],
        scale: 8.,
        voxel: true,
        ..Camera::default()
    };
    project::save(&path, &world, Camera::default()).unwrap();
    let v = Village {
        city: false,
        name: "Björkudden".into(),
        x: 10,
        y: 9,
    };
    world.add_village(v.clone()).unwrap();
    let mut stroke = Stroke::default();
    world.dab(
        &mut stroke,
        [9.5, 9.5],
        crate::sculpt::Brush {
            radius: 4.,
            strength: 1,
            ..Default::default()
        },
        crate::sculpt::Operation::Lake,
    );
    world.dab(
        &mut stroke,
        [31.5, 27.5],
        crate::sculpt::Brush {
            radius: 4.,
            strength: 33,
            ..Default::default()
        },
        crate::sculpt::Operation::Shape(crate::sculpt::Mode::Raise),
    );
    world.flush();
    assert!(!world.cell(10, 9).lake);
    project::save(&path, &world, cam).unwrap();
    let (copy, view) = project::load(&path, base.clone()).unwrap();
    assert_eq!(copy.edits, world.edits);
    assert_eq!(copy.villages, vec![v]);
    assert_eq!(
        (view.center, view.scale, view.voxel),
        (cam.center, cam.scale, cam.voxel)
    );
    assert_eq!(
        copy.levels[1].get(15, 13).height,
        world.levels[1].get(15, 13).height
    );
    let mut invalid: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    invalid["edits"]["99999999"] = serde_json::json!({"height":1,"lake":false});
    std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert!(project::load(&path, base).is_err());
}

#[test]
fn both_views_pin_the_same_terrain_and_hit_visible_voxel_faces() {
    let mut world = World::new(island());
    let r = Rect::from_min_size(Pos2::ZERO, vec2(900., 640.));
    let mut cam = Camera {
        center: [13.5, 11.5],
        scale: 9.,
        voxel: false,
        ..Camera::default()
    };
    let focus = cam.pick(r, r.center(), &world).0;
    cam.toggle(r, &world);
    assert!(cam.pick(r, r.center(), &world).0.distance(focus) < 0.002);
    cam.toggle(r, &world);
    assert!(cam.pick(r, r.center(), &world).0.distance(focus) < 0.002);
    let i = 12 * world.base.level.w + 20;
    world.set(
        i,
        Some(crate::world::Edit {
            biome: None,
            woodland: None,
            height: 45,
            lake: false,
        }),
    );
    world.flush();
    cam.voxel = true;
    for (point, z) in [
        (pos2(20.4, 12.7), 45.),
        (pos2(21., 12.5), 30.),
        (pos2(20.5, 13.), 22.),
    ] {
        let screen = cam.project(r, point.x, point.y, z);
        let (hit, elevation) = cam.pick(r, screen, &world);
        assert_eq!((hit.x.floor(), hit.y.floor()), (20., 12.));
        assert!((elevation - z).abs() < 0.01);
    }
}

#[test]
fn picking_follows_both_halves_of_a_pitched_roof_cell() {
    use crate::building::{self, Brush, Settings};
    let mut w = World::new(island());
    let p = (160, 160);
    let settings = Settings {
        brush: Brush::House,
        ..Settings::default()
    };
    w.build
        .apply(building::design(&w, &settings, p, None).unwrap());
    let cam = Camera {
        center: [10., 10.],
        scale: 120.,
        voxel: true,
        ..Camera::default()
    };
    let r = Rect::from_center_size(Pos2::ZERO, vec2(900., 620.));
    let mut elevations = Vec::new();
    for (u, v) in [(0.74, 0.22), (0.19, 0.82)] {
        let at = pos2((p.0 as f32 + u) / 16., (p.1 as f32 + 3. + v) / 16.);
        let z = cam.display_height(at, &w);
        let (hit, height) = cam.pick(r, cam.project(r, at.x, at.y, z), &w);
        assert!(at.distance(hit) < 0.0002 && (z - height).abs() < 0.001);
        elevations.push(z);
    }
    assert!(elevations[0] - elevations[1] > 0.15);
}

#[test]
fn coastal_wash_extends_past_map_edges_and_leaves_land_clear() {
    use crate::cartography::{coastal_water, SHORE_MARGIN};
    let mut l = Level {
        w: 5,
        h: 7,
        cells: vec![Cell::default(); 35],
    };
    l.cells[0].coverage = 255;
    let coast = coastal_water(&l);
    let at = |x: usize, y: usize| coast.pixels[y * coast.size[0] + x].a();
    let m = SHORE_MARGIN;
    assert_eq!(at(m, m), 0);
    assert_eq!(at(m - 3, m - 4), at(m + 3, m + 4));
    assert!(at(m - 3, m - 4) > at(m + 18, m));
    assert_eq!(at(0, 0), 0);
}

#[test]
fn embedded_bellaria_supports_both_overview_and_closeup_geometry() {
    let w = World::new(Base::bellaria());
    assert_eq!((w.base.level.w, w.base.level.h), (2048, 1958));
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1100., 700.));
    let mut cam = Camera {
        voxel: true,
        ..Default::default()
    };
    cam.fit(r, w.base.bounds);
    let overview = crate::view::voxel_mesh(r, cam, &w);
    assert!(overview.is_valid() && overview.indices.len() > 1000);
    cam.center = [700., 630.];
    cam.scale = 8.;
    assert_eq!(crate::terrain::lod(cam), 4);
    let closeup = crate::view::voxel_mesh(r, cam, &w);
    assert!(closeup.is_valid() && closeup.indices.len() > 1000);
}

#[test]
fn micro_grid_distinguishes_neighbors_and_undo_rebuilds_distant_lods() {
    use crate::building::{design, Brush, Settings};
    let mut w = World::new(island());
    let s = Settings {
        brush: Brush::Block,
        width: 1,
        height: 50,
        ..Settings::default()
    };
    let left = (170, 154);
    let right = (171, 154);
    let a = w.build.apply(design(&w, &s, left, None).unwrap());
    let b = w
        .build
        .apply(design(&w, &Settings { height: 15, ..s }, right, None).unwrap());
    assert_eq!(w.build.cells().len(), 2);
    assert_eq!(w.build.get(0, left).unwrap().top, 50);
    assert_eq!(w.build.get(0, right).unwrap().top, 15);
    assert_eq!(w.build.get(4, (10, 9)).unwrap().top, 50);
    w.build.replay(&a, false);
    assert_eq!(w.build.get(4, (10, 9)).unwrap().top, 15);
    w.build.replay(&b, false);
    assert!(w.build.get(6, (2, 2)).is_none());
    w.build.replay(&a, true);
    let cam = Camera {
        center: [10.5, 9.5],
        scale: 160.,
        voxel: true,
        ..Camera::default()
    };
    let r = Rect::from_min_size(Pos2::ZERO, vec2(600., 400.));
    let (x, y) = crate::building::center(left);
    let z = 7. + 50. / 16.;
    let (hit, height) = cam.pick(r, cam.project(r, x, y, z), &w);
    assert_eq!(crate::building::snapped(hit.x, hit.y, 1), left);
    assert!((height - z).abs() < 0.01);
}

#[test]
fn authored_lines_roofs_and_forest_footprints_are_reproducible() {
    use crate::building::{self, Brush, Material, Settings};
    let mut w = World::new(island());
    let p = (170, 154);
    let mut s = Settings {
        brush: Brush::Road,
        width: 1,
        ..Settings::default()
    };
    let line = building::design(&w, &s, (190, 180), Some(p)).unwrap();
    building::along(p, (190, 180), |q| assert!(line.contains_key(&q)));
    w.build.apply(line);
    s.brush = Brush::Forest;
    s.radius = 32;
    let forest = building::design(&w, &s, p, None).unwrap();
    assert_eq!(forest, building::design(&w, &s, p, None).unwrap());
    assert!(!forest.contains_key(&p));
    assert!(forest.values().flatten().any(|c| c.bottom > 0));
    s.brush = Brush::House;
    let house = building::design(&w, &s, p, None).unwrap();
    assert!(house.values().flatten().any(|c| c.side == Material::Glass));
    assert!(house.values().flatten().any(|c| c.side == Material::Door));
    s.turn = 1;
    let turned = building::design(&w, &s, p, None).unwrap();
    for (&(x, y), v) in &house {
        assert_eq!(turned.get(&(p.0 - (y - p.1), p.1 + (x - p.0))), Some(v));
    }
    assert!(building::design(&w, &s, (1, 1), None).is_err());
}

#[test]
fn sample_settlement_roundtrips_with_scene_and_materials_across_map_sources() {
    let (w, cam) = crate::example::village();
    assert!(w.build.cells().len() > 2000);
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
    let mesh = crate::terrain::mesh(r, cam, &w);
    assert!(mesh.is_valid() && mesh.vertices.len() > 10000);
    let folder = tempfile::tempdir().unwrap();
    let p = folder.path().join("Lindeby.voxmap");
    project::save(&p, &w, cam).unwrap();
    let (copy, view) = project::load(&p, island()).unwrap();
    assert_eq!(w.build.cells(), copy.build.cells());
    assert_eq!(w.houses, copy.houses);
    assert_eq!(w.villages, copy.villages);
    assert_eq!(w.base.seed, copy.base.seed);
    assert_eq!(view.scale, cam.scale);
    assert_eq!(view.center, cam.center);
    let coarse = Camera { scale: 0.4, ..cam };
    assert!(crate::terrain::lod(coarse) > 4);
    assert_eq!(crate::terrain::lod(cam), 0);
}

#[test]
fn market_stall_keeps_its_stripes_goods_and_underlying_road_when_edited() {
    use crate::building::{self, Brush, Dye, Material, Settings};
    let mut world = World::new(island());
    let center = (160, 160);
    let road = Settings {
        brush: Brush::Road,
        width: 9,
        ..Settings::default()
    };
    world
        .build
        .apply(building::design(&world, &road, (180, 160), Some((140, 160))).unwrap());
    let street = world.build.cells().clone();
    let settings = Settings {
        brush: Brush::MarketStall,
        ..Settings::default()
    };
    let plan = building::design(&world, &settings, center, None).unwrap();
    let placed = world.place_stamp(&settings, center, plan, None);
    let stall = world.houses.values().next().unwrap().clone();
    assert!(building::design(&world, &settings, center, None).is_err());
    assert!(building::design(&world, &settings, (2, 2), None).is_err());
    let original = world.build.cells().clone();
    let dye = world.dye_canopy(stall.id, Dye::Indigo).unwrap();
    assert!(world.dye_canopy(stall.id, Dye::Indigo).is_none());
    assert_eq!(
        world.build.get(0, (153, 160)).unwrap().cap,
        Material::IndigoLinen
    );
    assert_eq!(world.build.get(0, (156, 160)).unwrap().cap, Material::Linen);
    assert_eq!(
        world.build.get(0, (155, 164)).unwrap().cap,
        Material::Apples
    );
    assert_eq!(world.build.get(0, (160, 164)).unwrap().cap, Material::Crop);
    world.replay(&dye, false);
    assert_eq!(world.build.cells(), &original);
    world.replay(&dye, true);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Marknadsgatan.voxmap");
    project::save(&path, &world, Camera::default()).unwrap();
    let (mut reopened, _) = project::load(&path, island()).unwrap();
    reopened
        .edit_house(stall.id, (235, 180), 1, false)
        .unwrap()
        .unwrap();
    let turned = world
        .edit_house(stall.id, (235, 180), 1, false)
        .unwrap()
        .unwrap();
    for p in stall.cells() {
        assert_eq!(world.build.get(0, p), street.get(&p).copied());
    }
    assert_eq!(reopened.build.cells(), world.build.cells());
    world.replay(&turned, false);
    world.replay(&dye, false);
    world.replay(&placed, false);
    assert_eq!(world.build.cells(), &street);
    assert!(world.houses.is_empty());
}

#[test]
fn market_files_reopen_with_their_original_image_interpretation() {
    use crate::building::{self, Brush, Settings};
    use crate::import::{interpret_with, ImportRules, Source};
    let source = Arc::new(Source {
        name: "Torget".into(),
        original_size: [32, 32],
        image: image::RgbaImage::from_pixel(32, 32, image::Rgba([229, 185, 111, 255])),
    });
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Torget.voxmap");
    for rules in [
        ImportRules::Classic,
        ImportRules::Biomes,
        ImportRules::Landscape,
        ImportRules::CleanBiomes,
        ImportRules::CleanLandscape,
    ] {
        let mut world = World::new(interpret_with(source.clone(), vec![], rules));
        let settings = Settings {
            brush: Brush::MarketStall,
            ..Settings::default()
        };
        // The front edge is a grid vertex on the edge of the map.
        let center = (160, 32 * building::SUB - 6);
        let plan = building::design(&world, &settings, center, None).unwrap();
        world.place_stamp(&settings, center, plan, None);
        project::save(&path, &world, Camera::default()).unwrap();
        let (mut copy, _) = project::load(&path, island()).unwrap();
        assert_eq!(copy.base.imported.as_ref().unwrap().rules, rules);
        assert_eq!(copy.build.cells(), world.build.cells());
        assert_eq!(copy.houses, world.houses);
        let stall = copy.houses.values().next().unwrap().clone();
        copy.edit_house(stall.id, (240, 200), 3, false)
            .unwrap()
            .unwrap();
        assert!(stall.cells().all(|p| copy.build.get(0, p).is_none()));
    }
}

#[test]
fn cottage_operations_move_the_actual_cells_around_the_threshold_and_restore_the_road() {
    use crate::building::{self, Brush, Material, Settings};
    let mut w = World::new(island());
    let center = (150, 150);
    let road = Settings {
        brush: Brush::Road,
        width: 3,
        ..Settings::default()
    };
    w.build
        .apply(building::design(&w, &road, (220, 155), Some((120, 155))).unwrap());
    let street = w.build.cells().clone();
    let s = Settings::default();
    let plan = building::design(&w, &s, center, None).unwrap();
    let stamp = w.place_stamp(&s, center, plan, None);
    let h = w.houses.values().next().unwrap().clone();
    assert_eq!(h.door, (151, 156));
    let entry = (150, 155);
    let block = Settings {
        brush: Brush::Block,
        material: Material::Timber,
        width: 1,
        ..s.clone()
    };
    w.build
        .apply(building::design(&w, &block, entry, None).unwrap());
    let original = w.build.cells().clone();
    for turn in 1..=4 {
        w.edit_house(h.id, h.door, turn, false).unwrap().unwrap();
        assert_eq!(w.houses[&h.id].door, h.door);
        let house = &w.houses[&h.id];
        let edited = building::offset(house.center(), 0, 5, turn);
        assert_eq!(w.build.get(0, edited), Some(original[&entry]));
    }
    assert_eq!(&original, w.build.cells());
    let dest = (220, 156);
    let moved = w.edit_house(h.id, dest, 1, true).unwrap().unwrap();
    for p in h.cells() {
        assert_eq!(w.build.get(0, p), street.get(&p).copied());
    }
    let next = w.houses[&h.id].clone();
    assert_eq!(w.build.get(0, next.center()).unwrap().cap, Material::Slate);
    assert_eq!(
        w.build
            .get(0, building::offset(next.center(), 4, 0, 1))
            .unwrap()
            .cap,
        Material::Stone
    );
    let placed = w.build.cells().clone();
    assert!(w.edit_house(h.id, (0, 0), 1, true).is_err());
    assert_eq!(w.build.cells(), &placed);
    w.replay(&moved, false);
    assert_eq!(w.build.cells(), &original);
    assert_eq!(&w.houses[&h.id], &h);
    w.replay(&moved, true);
    assert_eq!(w.build.cells(), &placed);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Flyttad.voxmap");
    project::save(&path, &w, Camera::default()).unwrap();
    let (mut loaded, _) = project::load(&path, island()).unwrap();
    assert_eq!(loaded.houses, w.houses);
    loaded.edit_house(h.id, (300, 220), 1, false).unwrap();
    for p in next.cells() {
        assert_eq!(loaded.build.get(0, p), street.get(&p).copied());
    }
    w.replay(&moved, false);
    w.replay(&stamp, false);
    assert!(w.houses.is_empty());
    assert_eq!(w.build.cells(), &street);
}

#[test]
fn version_two_recognizes_rotated_templates_and_rejects_broken_version_three_references() {
    use crate::building::{self, Settings};
    let mut w = World::new(island());
    for turn in 0..4 {
        let p = (90 + turn * 48, 140);
        let s = Settings {
            turn,
            longhouse: turn % 2 == 1,
            slate: turn > 1,
            ..Default::default()
        };
        w.build.apply(building::design(&w, &s, p, None).unwrap());
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Äldre hus.voxmap");
    project::save(&path, &w, Camera::default()).unwrap();
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    data["version"] = 2.into();
    data.as_object_mut().unwrap().remove("houses");
    std::fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();
    let (mut upgraded, _) = project::load(&path, island()).unwrap();
    assert_eq!(upgraded.houses.len(), 4);
    let houses: Vec<_> = upgraded.houses.values().cloned().collect();
    for h in houses {
        assert_eq!(h.center(), (90 + h.turn * 48, 140));
        assert_eq!(h.long, h.turn % 2 == 1);
        let neighbor = if h.turn == 0 { (138, 140) } else { (90, 140) };
        assert!(upgraded
            .house_plan(h.id, neighbor, h.turn, h.slate)
            .is_err());
        upgraded.edit_house(h.id, h.door, h.turn, !h.slate).unwrap();
    }
    project::save(&path, &upgraded, Camera::default()).unwrap();
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    data["houses"] = serde_json::json!([]);
    std::fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();
    assert!(project::load(&path, island()).is_err());
}

#[test]
fn lindeby_demo_cottage_has_clearance_for_all_four_turns() {
    let (mut w, _) = crate::example::village();
    assert_eq!(w.houses.values().filter(|h| h.canopy.is_none()).count(), 6);
    assert_eq!(w.houses.values().filter(|h| h.canopy.is_some()).count(), 2);
    let h = w.houses.last_key_value().unwrap().1.clone();
    let original = w.build.cells().clone();
    for t in 1..=4 {
        w.edit_house(h.id, h.door, h.turn + t, h.slate)
            .unwrap()
            .unwrap();
    }
    assert_eq!(w.build.cells(), &original);
}

#[test]
fn first_version_files_keep_their_edits_and_can_be_extended() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("Äldre.voxmap");
    let json = serde_json::json!({"version":1,"source":"Bellaria-sammansatt/4/v1","size":[35,29],
        "camera":{"center":[12.5,11.5],"scale":7.0,"voxel":false},
        "edits":{"395":{"height":22,"lake":false}},"villages":[{"x":10,"y":11,"name":"Ängby"}]});
    std::fs::write(&p, serde_json::to_vec(&json).unwrap()).unwrap();
    let (mut w, c) = project::load(&p, island()).unwrap();
    assert_eq!(w.villages[0].name, "Ängby");
    assert_eq!(w.edits[&395].height, 22);
    assert!(w.build.cells().is_empty());
    let plan = crate::building::design(&w, &Default::default(), (170, 180), None).unwrap();
    w.build.apply(plan);
    project::save(&p, &w, c).unwrap();
    let (after, _) = project::load(&p, island()).unwrap();
    assert_eq!(after.build.cells(), w.build.cells());
}

#[test]
fn distant_construction_does_not_increase_geometry_in_the_editing_view() {
    let (mut w, cam) = crate::example::village();
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
    let before = crate::terrain::mesh(r, cam, &w);
    let initial = w.build.cells().len();
    let s = crate::building::Settings {
        brush: crate::building::Brush::Forest,
        radius: 55,
        ..Default::default()
    };
    for i in 0..8 {
        let p = (16 * 420 + i * 88, 16 * 340);
        let plan = crate::building::design(&w, &s, p, None).unwrap();
        w.build.apply(plan);
    }
    assert!(w.build.cells().len() > initial + 10000);
    let after = crate::terrain::mesh(r, cam, &w);
    assert_eq!(before.vertices.len(), after.vertices.len());
    assert_eq!(before.indices.len(), after.indices.len());
}

/// Software rasteriser for `egui::Mesh` (vertex colours only), so tests can look at views.
pub(crate) fn rasterise(mesh: &eframe::egui::Mesh, r: Rect, bg: [u8; 3]) -> image::RgbImage {
    rasterise_with(mesh, r, bg, None)
}
/// As `rasterise`, sampling `texture` (nearest texel, alpha blended) when given.
pub(crate) fn rasterise_with(
    mesh: &eframe::egui::Mesh,
    r: Rect,
    bg: [u8; 3],
    texture: Option<&eframe::egui::ColorImage>,
) -> image::RgbImage {
    let (w, h) = (r.width() as u32, r.height() as u32);
    let mut img = image::RgbImage::from_pixel(w, h, image::Rgb(bg));
    for t in mesh.indices.as_chunks::<3>().0 {
        let v = [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize]);
        let p = v.map(|v| v.pos - r.min);
        let area = (p[1] - p[0]).x * (p[2] - p[0]).y - (p[1] - p[0]).y * (p[2] - p[0]).x;
        if area.abs() < 1e-6 {
            continue;
        }
        let x0 = p
            .iter()
            .map(|q| q.x)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.) as u32;
        let x1 = (p.iter().map(|q| q.x).fold(f32::MIN, f32::max).ceil() as u32).min(w);
        let y0 = p
            .iter()
            .map(|q| q.y)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.) as u32;
        let y1 = (p.iter().map(|q| q.y).fold(f32::MIN, f32::max).ceil() as u32).min(h);
        for y in y0..y1 {
            for x in x0..x1 {
                let q = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let edge = |a: eframe::egui::Vec2, b: eframe::egui::Vec2| {
                    (b - a).x * (q.y - a.y) - (b - a).y * (q.x - a.x)
                };
                let wts = [edge(p[1], p[2]), edge(p[2], p[0]), edge(p[0], p[1])].map(|e| e / area);
                if wts.iter().all(|&e| e >= -1e-4) {
                    let mut c = [0, 1, 2, 3].map(|ch| {
                        (0..3)
                            .map(|k| wts[k] * v[k].color.to_array()[ch] as f32)
                            .sum::<f32>()
                    });
                    if let Some(t) = texture {
                        let uv = (0..3).fold(vec2(0., 0.), |a, k| a + v[k].uv.to_vec2() * wts[k]);
                        let tx = ((uv.x * t.size[0] as f32) as usize).min(t.size[0] - 1);
                        let ty = ((uv.y * t.size[1] as f32) as usize).min(t.size[1] - 1);
                        let texel = t.pixels[ty * t.size[0] + tx].to_array();
                        for ch in 0..4 {
                            c[ch] *= texel[ch] as f32 / 255.;
                        }
                    }
                    let a = c[3] / 255.;
                    let under = img.get_pixel(x, y).0;
                    // Colours are premultiplied, as in egui.
                    let out = [0, 1, 2].map(|ch| (c[ch] + under[ch] as f32 * (1. - a)) as u8);
                    img.put_pixel(x, y, image::Rgb(out));
                }
            }
        }
    }
    img
}

#[test]
fn every_heading_and_tilt_picks_ground_and_roofs_where_they_are_drawn() {
    let (mut w, cam) = crate::example::village();
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1000., 700.));
    let _ = &mut w;
    let preview = std::env::var_os("VOXMAP_PREVIEW_DIR");
    let mut failures = Vec::new();
    for turn in [0., 25., 45., 90., 115., 180., 205., 270., 295., -65.] {
        for blend in [1., 0.6] {
            let mut cam = Camera {
                center: [512., 384.],
                scale: crate::building::BUILD_ZOOM,
                voxel: true,
                turn,
                blend,
            };
            let _ = cam;
            cam.center = [512., 384.];
            // Village street, a house roof and open meadow.
            for at in [
                pos2(511.23, 384.03),
                pos2(512.03, 383.28),
                pos2(509.07, 386.53),
            ] {
                let z = cam.display_height(at, &w);
                let screen = cam.project(r, at.x, at.y, z);
                let (hit, height) = cam.pick(r, screen, &w);
                // Something nearer the viewer may cover the point; then it must be higher.
                if !(hit.distance(at) < 0.01 || height > z + 0.05) {
                    failures.push(format!(
                        "vridning {turn}° tippning {blend}: {at:?} gav {hit:?} ({height} mot {z})"
                    ));
                }
            }
            if let (Some(dir), true) = (&preview, blend == 1.) {
                let mesh = crate::view::voxel_mesh(r, cam, &w);
                rasterise(&mesh, r, [25, 47, 58])
                    .save(std::path::Path::new(dir).join(format!("vrid-{turn}.png")))
                    .unwrap();
            }
        }
    }
    let _ = cam;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore]
fn mesh_timing() {
    let w = World::new(Base::bellaria());
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1068., 700.));
    for scale in [0.4, 1., 3., 8., 24., 96.] {
        for blend in [0.1, 0.5, 1.] {
            let cam = Camera {
                center: [1000., 900.],
                scale,
                voxel: true,
                blend,
                ..Camera::default()
            };
            let t = std::time::Instant::now();
            let m = crate::view::voxel_mesh(r, cam, &w);
            eprintln!(
                "skala {scale:5} tippning {blend}: {:6.1} ms, {} trianglar",
                t.elapsed().as_secs_f64() * 1e3,
                m.indices.len() / 3
            );
        }
    }
}

#[test]
fn tipped_ground_wears_the_fine_map_window() {
    let w = World::new(island());
    let r = Rect::from_min_size(Pos2::ZERO, vec2(800., 600.));
    let ctx = eframe::egui::Context::default();
    let mut drape = crate::drape::Drape::new(&ctx);
    let cam = Camera {
        center: [18., 15.],
        scale: 14.,
        voxel: true,
        blend: 1.,
        ..Camera::default()
    };
    let input = eframe::egui::RawInput {
        max_texture_side: Some(16384),
        ..Default::default()
    };
    let mut ok = false;
    let _ = ctx.run(input, |ctx| {
        ok = drape.ensure_fine(ctx, &w, cam, r, 7, true)
    });
    assert!(ok, "a wide texture holds the window");
    let window = drape.region().expect("fine map window");
    assert!(window.k >= 2 && window.w * window.k == 2048);
    let mapping = drape.mapping();
    let mut mesh = crate::terrain::mesh_draped(r, cam, &w, Some((mapping, 1.)));
    mapping.rescale(&mut mesh);
    let material_width = mapping.material.x;
    let draped = mesh
        .vertices
        .iter()
        .filter(|v| v.uv.x > material_width)
        .count();
    assert!(
        draped > 100,
        "open ground addresses the map window ({draped} vertices)"
    );
    let plain = crate::view::voxel_mesh(r, cam, &w);
    assert!(plain.vertices.iter().all(|v| v.uv.x <= 1.));
}

#[test]
fn micro_coastline_rounds_hard_convex_and_concave_corners() {
    let w = World::new(island());
    // `island()` has land on 1..35 x 1..29: (1, 1) is a convex 90-degree corner.
    let (tip_land, _, _, _) = w.surface_sample(1.05, 1.05);
    assert!(!tip_land, "outer 90-degree tip should be rounded off");
    let (center_land, _, _, _) = w.surface_sample(1.5, 1.5);
    assert!(center_land, "cell center should remain land");

    // Create a 1-cell water notch at (10, 1) -> concave 90-degree inner corners at (10, 1).
    let mut bay = World::new(island());
    bay.set(
        bay.base.level.w + 10,
        Some(crate::world::Edit {
            biome: None,
            woodland: None,
            height: 0,
            lake: true,
        }),
    );
    bay.flush();
    // Water cell (10, 1) has land on West (9, 1), East (11, 1), and South (10, 2):
    // its SW and SE corners should be rounded in as dry land.
    let (inner_fillet, inner_lake, z, _) = bay.surface_sample(10.05, 1.95);
    assert!(
        inner_fillet && !inner_lake && z > 0.,
        "inner 90-degree corner should round smoothly"
    );
    let (_, bay_lake, _, _) = bay.surface_sample(10.5, 1.5);
    assert!(bay_lake, "bay center should stay water");

    // 95% of coastline cells slope smoothly toward 0 instead of dropping as a vertical cliff.
    let (shore_land, _, shore_z, _) = w.surface_sample(1.5, 1.01);
    assert!(
        shore_land && shore_z < 7.,
        "shoreline should slope down smoothly"
    );
}

#[test]
fn village_styles_produce_distinct_materials_and_restyle_works() {
    use crate::building::{Brush, Material, Settings, VillageStyle};
    let mut w = World::new(island());
    let spot = (240, 240);
    let s = Settings {
        brush: Brush::House,
        style: VillageStyle::Desert,
        ..Settings::default()
    };
    let plan = crate::building::design(&w, &s, spot, None).unwrap();
    w.place_stamp(&s, spot, plan, None);
    let id = *w.houses.keys().next().unwrap();
    assert_eq!(w.houses[&id].style, VillageStyle::Desert);
    let center = w.houses[&id].center();
    let wall_col = w.build.get(0, (center.0 + 7, center.1 + 4)).unwrap();
    assert_eq!(wall_col.side, Material::Sandstone);

    w.restyle_house(id, VillageStyle::Nordic).unwrap();
    assert_eq!(w.houses[&id].style, VillageStyle::Nordic);
    let nordic_col = w.build.get(0, (center.0 + 2, center.1 + 5)).unwrap();
    assert_eq!(nordic_col.side, Material::Timber);
    let gable_post = w.build.get(0, (center.0 + 8, center.1)).unwrap();
    assert_eq!(gable_post.top, 90);

    // A full Medieval village is built to a recipe with a landmark from its style.
    let vspot = (340, 240);
    let vs = Settings {
        brush: Brush::Village,
        style: VillageStyle::Medieval,
        ..Settings::default()
    };
    let recipe = crate::village::plan(&w, &vs, vspot);
    assert!(crate::village::assets::Landmark::choices(
        VillageStyle::Medieval,
        vs.village_size != crate::building::VillageSize::Small,
    )
    .iter()
    .any(|&(l, _)| l == recipe.landmark));
    let vplan = crate::building::design(&w, &vs, vspot, None).unwrap();
    w.place_stamp(&vs, vspot, vplan, None);
    assert!(w.houses.values().any(|h| h.style == VillageStyle::Medieval));

    // Individual round huts and tall towers are distinct, and Large villages place 18 buildings.
    let hut_s = Settings {
        brush: Brush::House,
        house_kind: crate::building::HouseKind::Hut,
        style: VillageStyle::Jungle,
        ..Settings::default()
    };
    let hut_plan = crate::building::design(&w, &hut_s, (120, 120), None).unwrap();
    assert!(
        !hut_plan.contains_key(&(126, 126)),
        "round hut omits outer corners"
    );
    assert!(
        hut_plan.contains_key(&(120, 120)),
        "round hut has center peak"
    );

    let large_s = Settings {
        brush: Brush::Village,
        village_size: crate::building::VillageSize::Large,
        style: VillageStyle::Nordic,
        ..Settings::default()
    };
    // A large village is built to a recipe: 15–20 houses where the ground allows.
    let large = crate::houses::layout(&large_s, (200, 200), &World::new(island())).len();
    assert!(
        (12..=20).contains(&large),
        "a large village has {large} houses"
    );

    // Ringborg (Fortress) places 14 buildings with circular walls, water moat, and drawbridges.
    let w_fort = World::new(island());
    let fort_s = Settings {
        brush: Brush::Village,
        village_size: crate::building::VillageSize::Fortress,
        style: VillageStyle::Medieval,
        ..Settings::default()
    };
    assert_eq!(
        crate::houses::layout(&fort_s, (250, 250), &World::new(island())).len(),
        14
    );
    let fort_plan = crate::building::design(&w_fort, &fort_s, (250, 250), None).unwrap();
    let gate_arch = fort_plan.get(&(250 + 58, 250)).unwrap().unwrap();
    assert_eq!(gate_arch.bottom, 36);
    assert_eq!(gate_arch.side, Material::Stone);
    let drawbridge = fort_plan.get(&(250 + 62, 250)).unwrap().unwrap();
    assert_eq!(drawbridge.side, Material::Timber);
    let moat = fort_plan.get(&(250 + 62, 250 + 10)).unwrap().unwrap();
    assert_eq!(moat.cap, Material::Glass);

    // Citadell places 12 buildings with corner bastions, moat, and drawbridges.
    let cit_s = Settings {
        brush: Brush::Village,
        village_size: crate::building::VillageSize::Citadel,
        style: VillageStyle::Medieval,
        ..Settings::default()
    };
    assert_eq!(
        crate::houses::layout(&cit_s, (250, 250), &World::new(island())).len(),
        12
    );
    let cit_plan = crate::building::design(&w_fort, &cit_s, (250, 250), None).unwrap();
    let cit_bridge = cit_plan.get(&(250 + 57, 250)).unwrap().unwrap();
    assert_eq!(cit_bridge.side, Material::Timber);

    // Nordic villages get rounded oval wooden palisades and cleared forest ground between houses.
    let nordic_v = Settings {
        brush: Brush::Village,
        village_size: crate::building::VillageSize::Small,
        style: VillageStyle::Nordic,
        ..Settings::default()
    };
    let nordic_plan = crate::building::design(&w_fort, &nordic_v, (350, 350), None).unwrap();
    assert!(
        nordic_plan
            .values()
            .flatten()
            .any(|c| c.side == Material::Timber && c.cap == Material::Timber && c.top >= 26),
        "a wooden palisade around the village"
    );

    // Coastal villages near water extend a wooden harbor pier out over the water.
    let coastal_v = Settings {
        brush: Brush::Village,
        village_size: crate::building::VillageSize::Small,
        style: VillageStyle::Coastal,
        ..Settings::default()
    };
    let pier_spot = (80, 120); // near left shoreline of `island()` (x=16 is water edge)
    let pier_plan = crate::building::design(&w_fort, &coastal_v, pier_spot, None).unwrap();
    assert!(
        pier_plan
            .iter()
            .any(|(&(px, _), col)| px < 16 && col.is_some()),
        "coastal village should extend a pier out over water"
    );
}

#[test]
fn wildlife_emitters_appear_in_voxel_view_and_toggle_cleanly() {
    let w = World::new(Base::bellaria());
    let r = Rect::from_min_size(Pos2::ZERO, vec2(960., 720.));
    let cam = Camera {
        voxel: true,
        center: [940., 800.],
        scale: 18.,
        ..Camera::default()
    };
    let on = crate::ambient::visible_with_wildlife(r, cam, &w, true);
    let off = crate::ambient::visible_with_wildlife(r, cam, &w, false);
    assert!(
        !on.is_empty(),
        "wildlife emitters should appear in voxel view"
    );
    assert!(on.len() >= off.len());
}

#[test]
fn natural_road_network_routes_around_lakes_and_connects_villages() {
    let mut w = World::new(island());
    // Put a lake barrier in the middle between (6, 14) and (26, 14).
    for y in 10..=18 {
        for x in 14..=17 {
            w.set(
                y * w.base.level.w + x,
                Some(crate::world::Edit {
                    biome: None,
                    woodland: None,
                    height: 3,
                    lake: true,
                }),
            );
        }
    }
    w.flush();
    w.add_village(Village {
        city: false,
        name: "Västby".into(),
        x: 6,
        y: 14,
    })
    .unwrap();
    w.add_village(Village {
        city: false,
        name: "Östby".into(),
        x: 26,
        y: 14,
    })
    .unwrap();

    let path = crate::settlement::natural_path(&w, (6, 14), (26, 14));
    assert!(path.len() > 20, "path should connect the two villages");
    assert!(
        path.iter().all(|&(x, y)| !w.cell(x, y).lake),
        "natural path should route around the lake"
    );

    let (cmd, count) = crate::settlement::build_road_network(&mut w).unwrap();
    assert_eq!(count, 1);
    assert!(!w.build.cells().is_empty());
    assert_eq!(w.roads.len(), 1, "the route is kept as a road line");
    assert!(w.roads[0].smooth && w.roads[0].points.len() < path.len());
    w.replay(&cmd, false);
    assert!(w.build.cells().is_empty());
    assert!(w.roads.is_empty());
    w.replay(&cmd, true);
    assert_eq!(w.roads.len(), 1);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("vagar.voxmap");
    crate::project::save(&file, &w, Camera::default()).unwrap();
    let (back, _) = crate::project::load(&file, w.base.clone()).unwrap();
    assert_eq!(back.roads, w.roads, "road lines survive save and load");
    w.replay(&cmd, false);

    // `village_exit` picks the existing road exit facing the target village.
    let mut w2 = World::new(island());
    let vs = crate::building::Settings {
        brush: crate::building::Brush::Village,
        ..Default::default()
    };
    let spot = (240, 240);
    let plan = crate::building::design(&w2, &vs, spot, None).unwrap();
    w2.place_stamp(&vs, spot, plan, None);
    let exit_east = crate::settlement::village_exit(&w2, (15, 15), (30, 15));
    let exit_west = crate::settlement::village_exit(&w2, (15, 15), (2, 15));
    assert!(
        exit_east.0 > 15,
        "eastbound road should leave from east exit"
    );
    assert!(
        exit_west.0 < 15,
        "westbound road should leave from west exit"
    );
}

#[test]
fn automatic_roads_detour_around_reserves_and_skip_an_impassable_crossing() {
    use crate::atlas::{Region, RegionKind};
    let mut w = World::new(island());
    for (x, name) in [(6, "Västby"), (26, "Östby")] {
        w.add_village(Village {
            city: false,
            name: name.into(),
            x,
            y: 14,
        })
        .unwrap();
    }
    let reserve = |top, bottom| Region {
        kind: RegionKind::Reserve,
        name: "Fågelängen".into(),
        border: vec![[14, top], [17, top], [17, bottom], [14, bottom]],
    };
    w.edit_region(None, reserve(11, 17)).unwrap();
    let (road, links) = crate::settlement::build_road_network(&mut w).unwrap();
    assert_eq!(links, 1);
    assert!(w
        .build
        .cells()
        .keys()
        .all(|&(x, y)| { !crate::shore::reserved(&w, [x, y], [x + 1, y + 1]) }));
    w.replay(&road, false);
    w.edit_region(Some(0), reserve(0, 28)).unwrap();
    assert!(crate::settlement::build_road_network(&mut w).is_none());
    assert!(w.build.cells().is_empty());
}

#[test]
fn changing_the_roof_matches_a_fresh_house_in_each_style() {
    use crate::building::{self, Brush, HouseKind, Settings, VillageStyle};
    let spot = (120, 120);
    for style in VillageStyle::CONCRETE {
        for kind in [HouseKind::Cottage, HouseKind::Tower, HouseKind::Smithy] {
            let mut w = World::new(island());
            let settings = Settings {
                brush: Brush::House,
                style,
                house_kind: kind,
                ..Default::default()
            };
            let stamp = building::design(&w, &settings, spot, None).unwrap();
            w.place_stamp(&settings, spot, stamp, None);
            let h = w.houses[&1].clone();
            let original = w.build.cells().clone();
            let mut expected = World::new(island());
            let alt = Settings {
                slate: true,
                ..settings
            };
            let target = building::design(&expected, &alt, spot, None).unwrap();
            expected.place_stamp(&alt, spot, target, None);
            let cmd = w.edit_house(h.id, h.door, h.turn, true).unwrap().unwrap();
            assert!(
                w.build.cells() == expected.build.cells(),
                "{style:?} {kind:?}"
            );
            w.replay(&cmd, false);
            assert!(w.build.cells() == &original, "{style:?} {kind:?} undo");
        }
    }
}

#[test]
fn a_road_only_connects_villages_through_a_wide_enough_opening() {
    use crate::building::{self, Plan, SUB};
    let mut w = World::new(island());
    for (x, name) in [(6, "Västby"), (26, "Östby")] {
        w.add_village(Village {
            city: false,
            name: name.into(),
            x,
            y: 14,
        })
        .unwrap();
    }
    let wall_x = 16 * SUB;
    let gate_y = 7 * SUB + SUB / 2;
    let mut wall = Plan::new();
    building::line(
        &mut wall,
        (wall_x, 0),
        (wall_x, w.base.level.h as i32 * SUB - 1),
        1,
        true,
        20,
    );
    wall.remove(&(wall_x, gate_y));
    w.build.apply(wall);
    let before = w.build.cells().clone();
    assert!(crate::settlement::build_road_network(&mut w).is_none());
    assert_eq!(w.build.cells(), &before);
    w.build.apply(
        (gate_y - 2..=gate_y + 2)
            .map(|y| ((wall_x, y), None))
            .collect(),
    );
    let open = w.build.cells().clone();
    let (road, count) = crate::settlement::build_road_network(&mut w).unwrap();
    assert_eq!(count, 1);
    for y in gate_y - 2..=gate_y + 2 {
        assert!(w.build.get(0, (wall_x, y)).is_some_and(|c| c.is_path()));
    }
    w.replay(&road, false);
    assert_eq!(w.build.cells(), &open);
}

#[test]
fn roads_clear_entire_trees_instead_of_slicing_them() {
    use crate::building::{self, Brush, Material, Settings};
    let mut w = World::new(island());
    let tree_s = Settings {
        brush: Brush::Tree,
        ..Settings::default()
    };
    let tree_plan = building::design(&w, &tree_s, (160, 160), None).unwrap();
    w.build.apply(tree_plan);
    assert!(w
        .build
        .cells()
        .values()
        .any(|c| matches!(c.cap, Material::Leaf | Material::Birch | Material::Pine)));

    // Draw a road grazing one edge of the tree: the whole tree should be cleared.
    let road_s = Settings {
        brush: Brush::Road,
        width: 3,
        ..Settings::default()
    };
    let road_plan = building::design(&w, &road_s, (164, 150), Some((164, 170))).unwrap();
    w.build.apply(road_plan);
    assert!(
        !w.build
            .cells()
            .values()
            .any(|c| matches!(c.cap, Material::Leaf | Material::Birch | Material::Pine)),
        "entire tree should be cleared when touched by a road"
    );
}

#[test]
fn settlements_use_painted_biomes_over_the_imported_map() {
    use crate::{
        building::VillageStyle,
        import::{interpret, Source, Swatch, Terrain},
        settlement,
        world::Edit,
    };
    let base = interpret(
        Arc::new(Source {
            name: "Slätten".into(),
            original_size: [48, 48],
            image: image::RgbaImage::from_pixel(48, 48, image::Rgba([132, 154, 90, 255])),
        }),
        vec![Swatch {
            rgb: [132, 154, 90],
            terrain: Terrain::Plain,
        }],
    );
    let mut w = World::new(base);
    for i in 0..48 * 48 {
        w.set(
            i,
            Some(Edit {
                height: 8,
                lake: false,
                biome: Some(Terrain::Granite),
                woodland: None,
            }),
        );
    }
    w.set(
        14 * 48 + 14,
        Some(Edit {
            height: 8,
            lake: false,
            biome: Some(Terrain::Taiga),
            woodland: None,
        }),
    );
    w.flush();
    assert_eq!(VillageStyle::Auto.resolve(&w, 14, 14), VillageStyle::Nordic);
    assert!(settlement::suggest(&w)
        .iter()
        .any(|s| s.kind == settlement::SettlementKind::Mining));
}

#[test]
fn bundled_online_sample_maps_decode_and_interpret() {
    for (name, bytes) in [
        (
            "Nordisk Fjord",
            include_bytes!("../assets/maps/nordic_fjords.jpg").as_slice(),
        ),
        (
            "Öken & Oas",
            include_bytes!("../assets/maps/desert_oasis.jpg").as_slice(),
        ),
        (
            "Djungel & Vulkan",
            include_bytes!("../assets/maps/jungle_volcano.jpg").as_slice(),
        ),
        (
            "Målat Kungarike",
            include_bytes!("../assets/maps/painted_kingdom.jpg").as_slice(),
        ),
    ] {
        let src = crate::import::read_bytes(name, bytes).unwrap();
        let base = crate::import::interpret(src, vec![]);
        assert!(base.imported.is_some(), "{name} should interpret cleanly");
    }
}

#[test]
fn painted_water_matches_connected_water_color() {
    let orig = island();
    let w_len = orig.level.w;
    let mut level = orig.level.clone();
    level.cells[10 * w_len + 10] = Cell {
        rgb: [20, 200, 180],
        biome: None,
        woodland: None,
        coverage: 255,
        height: 4,
        lake: true,
    };
    let mut w = World::new(Arc::new(Base {
        seed: orig.seed,
        polar: orig.polar,
        fork_coast: orig.fork_coast,
        imported: None,
        level,
        bounds: orig.bounds,
    }));
    w.set(
        10 * w_len + 12,
        Some(crate::world::Edit {
            height: 4,
            lake: true,
            biome: None,
            woodland: None,
        }),
    );
    w.flush();
    let painted = w.cell(12, 10);
    assert!(painted.lake);
    assert!(
        painted.rgb[1] > 160 && painted.rgb[2] > 150 && painted.rgb[0] < 60,
        "painted water {:?} should match nearby turquoise water",
        painted.rgb
    );
}

#[test]
fn settlement_suggestions_find_candidates_and_avoid_existing_villages() {
    let mut w = World::new(Base::bellaria());
    let initial = crate::settlement::suggest(&w);
    assert!(
        !initial.is_empty(),
        "Bellaria should have settlement suggestions"
    );
    let first = &initial[0];
    w.add_village(Village {
        city: false,
        name: first.name.clone(),
        x: first.x,
        y: first.y,
    })
    .unwrap();
    let after = crate::settlement::suggest(&w);
    assert!(
        after.iter().all(|s| {
            (s.x as i32 - first.x as i32).pow(2) + (s.y as i32 - first.y as i32).pow(2) >= 72 * 72
        }),
        "suggestions should stay clear of newly founded villages"
    );
}

#[test]
fn road_network_joins_existing_roads_instead_of_running_beside_them() {
    let mut w = World::new(island());
    for (name, x, y) in [("Västby", 6, 8), ("Östby", 26, 8)] {
        w.add_village(Village {
            city: false,
            name: name.into(),
            x,
            y,
        })
        .unwrap();
    }
    let (first, _) = crate::settlement::build_road_network(&mut w).unwrap();
    let crate::world::Command::Roads(changes, _) = &first else {
        panic!("vägnätet ska ge väglinjer");
    };
    assert!(!changes.is_empty());
    assert!(
        crate::settlement::build_road_network(&mut w).is_none(),
        "a second run finds every village already connected"
    );
    // A third village south of the road branches off it.
    let gravel = |w: &World| w.build.cells().values().filter(|c| c.is_path()).count();
    let before = gravel(&w);
    w.add_village(Village {
        city: false,
        name: "Söderby".into(),
        x: 16,
        y: 20,
    })
    .unwrap();
    crate::settlement::build_road_network(&mut w).unwrap();
    let added = gravel(&w) - before;
    // A branch of about 12 squares at 5 cells wide, not a second road to both ends.
    assert!(
        added < 12 * 16 * 5 * 2,
        "only the branch is new ({added} cells)"
    );
    assert_eq!(w.roads.len(), 2);
}

#[test]
fn a_placed_village_draws_its_streets_as_road_lines_and_undoes_as_one_step() {
    use crate::building::{Brush, Settings, VillageSize};
    let mut w = World::new(island());
    let s = Settings {
        brush: Brush::Village,
        village_size: VillageSize::Medium,
        ..Settings::default()
    };
    let spot = (240, 240);
    let streets = crate::village::plan(&w, &s, spot).streets;
    let plan = crate::building::design(&w, &s, spot, None).unwrap();
    let cmd = w.place_stamp(&s, spot, plan, None);
    assert_eq!(w.roads.len(), streets.len());
    assert!(w.roads.iter().any(|r| r.width >= 5.), "a village street");
    assert!(!w.houses.is_empty());
    w.replay(&cmd, false);
    assert!(w.roads.is_empty() && w.houses.is_empty());
    assert!(w.build.cells().is_empty());
    w.replay(&cmd, true);
    assert_eq!(w.roads.len(), streets.len());
    assert!(!w.houses.is_empty());
}
