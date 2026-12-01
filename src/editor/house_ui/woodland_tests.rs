use super::*;
use crate::{
    import::{interpret, Source, Swatch, Terrain, WoodlandMix, WoodlandProfile},
    project,
    sculpt::{Brush as LandBrush, Operation},
    terrain::woodland_at,
    world::Stroke as LandStroke,
};

#[test]
fn drag_a_painted_birch_and_reopen_its_exact_crown() {
    let ctx = egui::Context::default();
    let rgb = [123, 158, 95];
    let source = Source {
        name: "Ängen".into(),
        original_size: [24, 24],
        image: image::RgbaImage::from_pixel(24, 24, image::Rgba([rgb[0], rgb[1], rgb[2], 255])),
    };
    let base = interpret(
        Arc::new(source),
        vec![Swatch {
            rgb,
            terrain: Terrain::Plain,
        }],
    );
    let camera = Camera {
        scale: 96.,
        ..Default::default()
    };
    let mut ed = Editor::new(&ctx, None);
    ed.replace_world(&ctx, World::new(base.clone()), camera, None);
    ed.change_tool(Tool::Select);
    let profile = WoodlandProfile {
        density: 100,
        mix: WoodlandMix::Birch,
    };
    let mut stroke = LandStroke::default();
    ed.world.dab(
        &mut stroke,
        [9.5, 10.5],
        LandBrush {
            radius: 2.,
            hardness: 1.,
            square: true,
            ..Default::default()
        },
        Operation::Woodland(Terrain::Forest, profile),
    );
    ed.world.flush();
    ed.record(ed.world.finish(stroke).unwrap());
    let crown = |w: &World, gx, gy| -> building::Plan {
        (0..16)
            .flat_map(|dx| (0..16).map(move |dy| (dx, dy)))
            .filter_map(|(dx, dy)| {
                let (x, y) = building::center((16 * gx + dx, 16 * gy + dy));
                woodland_at(w, x, y, 1. / 16.).map(|c| ((dx - 8, dy - 8), Some(c)))
            })
            .collect()
    };
    let mut trees = (8..=11)
        .flat_map(|x| (9..=11).map(move |y| (x, y)))
        .map(|(x, y)| ((x, y), crown(&ed.world, x, y)))
        .filter(|(_, c)| !c.is_empty());
    let ((gx, gy), original) = trees.next().unwrap();
    let ((nx, ny), neighbour) = trees.next().unwrap();
    assert!(ed.world.build.cells().is_empty());
    let dest = ((gx + 6) * 16 + 8, gy * 16 + 8);
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1300., 700.));
    let anchor = (gx * 16 + 8, gy * 16 + 8);
    let highest = original
        .iter()
        .max_by_key(|(_, c)| c.unwrap().top)
        .unwrap()
        .0;
    let (x, y) = building::center((anchor.0 + highest.0, anchor.1 + highest.1));
    let mut t = 0.;
    let mut frame = |ed: &mut Editor, events| {
        t += 0.1;
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(rect),
                time: Some(t),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let (r, resp) =
                        ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                    ed.canvas = r;
                    ed.house_input(r, &resp);
                });
            },
        );
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: Default::default(),
    };
    let edits = ed.world.edits.clone();
    // At the first build zoom some crowns have completely faded into the terrain.
    // A ray that reaches the ground through one of those cells must stay empty.
    ed.camera.voxel = true;
    ed.camera.scale = 12.;
    ed.camera.center = [9., 10.];
    let level = crate::terrain::world_lod(ed.camera, &ed.world);
    let step = (1 << level) as f32 / 16.;
    let ground_click = (14..24)
        .flat_map(|x| (16..26).map(move |y| (x, y)))
        .find_map(|(x, y)| {
            let (x, y) = ((x as f32 + 0.5) * step, (y as f32 + 0.5) * step);
            woodland_at(&ed.world, x, y, step)?;
            let at = ed.camera.project(
                rect,
                x,
                y,
                crate::terrain::probe(&ed.world, level, pos2(x, y)).ground,
            );
            let (p, z) = ed.camera.pick(rect, at, &ed.world);
            (p.distance(pos2(x, y)) < 0.001
                && (z - crate::terrain::probe(&ed.world, level, p).ground).abs() < 0.0001)
                .then_some(at)
        })
        .expect("one procedural crown should be hidden at the first voxel zoom");
    ed.select_at(rect, ground_click);
    assert!(ed.selection().is_none());
    ed.camera.scale = camera.scale;
    for voxel in [false, true] {
        ed.camera.voxel = voxel;
        frame(&mut ed, vec![]);
        let focus = pos2(x + 2.5, y);
        ed.camera.pin(
            ed.canvas,
            ed.canvas.center(),
            focus,
            ed.world.surface(x, y).0,
        );
        let at = ed.camera.project(
            ed.canvas,
            x,
            y,
            ed.camera.display_height(pos2(x, y), &ed.world),
        );
        frame(
            &mut ed,
            vec![egui::Event::PointerMoved(at), button(at, true)],
        );
        frame(&mut ed, vec![button(at, false)]);
        assert_eq!(ed.selection().unwrap().door, anchor);
        assert!(ed.world.build.cells().is_empty());
        assert!(!ed.commit_house((nx * 16 + 8, ny * 16 + 8), 0, false));
        assert_eq!(ed.world.edits, edits);
        let delta = ed.ground_anchor(ed.canvas, dest) - ed.ground_anchor(ed.canvas, anchor);
        let count = ed.undo.len();
        frame(
            &mut ed,
            vec![egui::Event::PointerMoved(at), button(at, true)],
        );
        frame(&mut ed, vec![egui::Event::PointerMoved(at + delta)]);
        frame(&mut ed, vec![button(at + delta, false)]);
        let id = ed.selected_house.expect("drag should commit the tree");
        assert_eq!(ed.world.houses[&id].door, dest);
        assert_eq!(ed.undo.len(), count + 1);
        let verify = |w: &World| {
            assert!(crown(w, gx, gy).is_empty());
            assert_eq!(w.cell(gx, gy).biome, Some(Terrain::Forest));
            assert_eq!(crown(w, nx, ny), neighbour);
            assert_eq!(w.build.cells().len(), original.len());
            for (&(dx, dy), c) in &original {
                let col = w.build.get(0, (dest.0 + dx, dest.1 + dy)).unwrap();
                assert_eq!(col.owner, id);
                assert_eq!(building::Column { owner: 0, ..col }, c.unwrap());
            }
        };
        verify(&ed.world);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Flyttad björk.voxmap");
        project::save(&file, &ed.world, ed.camera).unwrap();
        let (saved, _) = project::load(&file, base.clone()).unwrap();
        verify(&saved);
        ed.history(false);
        assert!(ed.world.houses.is_empty() && ed.world.build.cells().is_empty());
        assert_eq!(ed.world.edits, edits);
        assert_eq!(crown(&ed.world, gx, gy), original);
        ed.history(true);
        verify(&ed.world);
        ed.history(false);
    }
}

#[test]
fn copying_a_clipped_crown_and_moving_it_again_preserves_the_visible_branches() {
    let ctx = egui::Context::default();
    let rgb = [45, 114, 55];
    let base = interpret(
        Arc::new(Source {
            name: "Äldre skogskarta".into(),
            original_size: [24, 24],
            image: image::RgbaImage::from_pixel(24, 24, image::Rgba([rgb[0], rgb[1], rgb[2], 255])),
        }),
        vec![Swatch {
            rgb,
            terrain: Terrain::Plain,
        }],
    );
    let mut ed = Editor::new(&ctx, None);
    ed.replace_world(&ctx, World::new(base.clone()), Camera::default(), None);
    let mut stroke = LandStroke::default();
    ed.world.dab(
        &mut stroke,
        [8.5, 8.5],
        LandBrush {
            radius: 2.,
            hardness: 1.,
            square: true,
            ..Default::default()
        },
        Operation::Woodland(
            Terrain::Forest,
            WoodlandProfile {
                density: 100,
                mix: WoodlandMix::Oak,
            },
        ),
    );
    ed.world.flush();
    let tree = (7..=10)
        .flat_map(|x| (7..=10).map(move |y| (x, y)))
        .find_map(|(x, y)| {
            WoodlandSelection::hit(&ed.world, x as f32 + 0.5, y as f32 + 0.5, 1. / 16.)
        })
        .unwrap();
    let at = tree.house.door;
    let mut full = building::Plan::new();
    tree.house.preset.unwrap().stamp(&mut full, at, 0, 0);
    let root = crate::import::trunk_cell(at.0 / 16, at.1 / 16);
    let tip = *full
        .keys()
        .max_by_key(|p| (p.0 - root.0).pow(2) + (p.1 - root.1).pow(2))
        .unwrap();
    let path = building::Column {
        owner: 0,
        floor: building::FOLLOW,
        bottom: 0,
        eave: 1,
        top: 1,
        side: building::Material::Gravel,
        cap: building::Material::Gravel,
    };
    ed.world
        .build
        .apply([(tip, Some(path))].into_iter().collect());
    ed.selected_woodland =
        WoodlandSelection::hit(&ed.world, at.0 as f32 / 16., at.1 as f32 / 16., 1. / 16.);
    assert!(ed.selected_woodland.is_some());
    let expected: building::Plan = full
        .iter()
        .filter(|(p, _)| **p != tip)
        .map(|(p, c)| ((p.0 - at.0, p.1 - at.1), *c))
        .collect();
    let verify = |w: &World, id: u32, at, turn| {
        let actual: building::Plan = w
            .build
            .cells()
            .iter()
            .filter(|(_, c)| c.owner == id)
            .map(|(&p, c)| (p, Some(building::Column { owner: 0, ..*c })))
            .collect();
        let wanted: building::Plan = expected
            .iter()
            .map(|(&(dx, dy), c)| (building::offset(at, dx, dy, turn), *c))
            .collect();
        assert_eq!(actual, wanted);
        assert_eq!(w.build.get(0, tip), Some(path));
    };
    ed.copy_selected_house();
    let duplicate = (18 * 16, 13 * 16);
    ed.paste_copied_at(duplicate);
    let (&copy_id, _) = ed.world.houses.last_key_value().unwrap();
    verify(&ed.world, copy_id, duplicate, 0);
    let destination = (19 * 16, 17 * 16);
    assert!(ed.commit_house(destination, 0, false));
    let id = ed.selected_house.unwrap();
    verify(&ed.world, id, destination, 0);
    let next = (15 * 16, 19 * 16);
    assert!(ed.commit_house(next, 1, false));
    verify(&ed.world, id, next, 1);
    ed.copy_selected_house();
    let second_copy = (13 * 16, 14 * 16);
    ed.paste_copied_at(second_copy);
    let (&copy_id, _) = ed.world.houses.last_key_value().unwrap();
    verify(&ed.world, copy_id, second_copy, 1);

    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Beskuren ek.voxmap");
    project::save(&file, &ed.world, ed.camera).unwrap();
    let (loaded, _) = project::load(&file, base.clone()).unwrap();
    verify(&loaded, id, next, 1);
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let recipe = &mut json["houses"][0]["preset"]["WoodlandTree"];
    recipe["source"][0] = 65535.into();
    std::fs::write(&file, serde_json::to_vec(&json).unwrap()).unwrap();
    assert!(project::load(&file, base).is_err());
}
