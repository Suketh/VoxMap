use super::*;
use crate::{building::Material, terrain};

#[test]
fn panning_keeps_visible_geometry_and_rebuilds_after_edits_and_zoom() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(&ctx, Some("--byggexempel".into()));
    let mut rect = Rect::from_min_size(pos2(21., 42.), vec2(460., 292.));
    let paint = |ed: &mut Editor, r| {
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ed.sync();
            ed.paint_world(&ctx.debug_painter().with_clip_rect(r), r, ctx, false);
        });
        let cached = &ed.mesh.as_ref().unwrap().geometry;
        let drape = ed.mesh.as_ref().unwrap().drape.map(|_| {
            (
                ed.drape.as_ref().unwrap().mapping(),
                ed.ground_drape_alpha().unwrap(),
            )
        });
        let mut direct = terrain::mesh_scene(r, ed.camera, &ed.world, None, drape);
        if let Some((mapping, _)) = drape {
            mapping.rescale(&mut direct);
            assert_eq!(cached.texture_id, ed.drape.as_ref().unwrap().id());
        } else {
            assert_eq!(cached.texture_id, ed.materials.id());
        }
        assert_eq!(cached.indices, direct.indices);
        assert_eq!(cached.vertices, direct.vertices);
    };
    paint(&mut editor, rect);
    for (dx, dy) in [(0.11, 0.07), (-0.05, 0.14), (0.63, -0.64), (-5.8, 3.1)] {
        editor.camera.center[0] += dx;
        editor.camera.center[1] += dy;
        paint(&mut editor, rect);
    }
    let (at, _) = editor.camera.pick(rect, rect.center(), &editor.world);
    let spot = building::snapped(at.x, at.y, 1);
    let block = Settings {
        brush: Brush::Block,
        material: Material::Timber,
        width: 1,
        height: 42,
        ..Default::default()
    };
    let plan = building::design(&editor.world, &block, spot, None).unwrap();
    let change = editor.world.place_stamp(&block, spot, plan, None);
    editor.record(change);
    assert_eq!(
        editor.world.build.get(0, spot).unwrap().cap,
        Material::Timber
    );
    paint(&mut editor, rect);
    editor.history(false);
    paint(&mut editor, rect);
    let mut stroke = BrushStroke::default();
    let brush = crate::sculpt::Brush {
        radius: 1.,
        strength: 8,
        ..Default::default()
    };
    editor.world.dab(
        &mut stroke,
        [at.x, at.y],
        brush,
        crate::sculpt::Operation::Shape(crate::sculpt::Mode::Raise),
    );
    assert!(!stroke.original.is_empty());
    paint(&mut editor, rect);
    rect.max += vec2(28., 19.);
    // Cross all four detailed voxel levels and the boundary to the regional overview.
    for scale in [128., 64., 30.5, 22.5, 18., 10.45, 10.35, 105.] {
        editor.camera.scale = scale;
        paint(&mut editor, rect);
        assert_eq!(editor.mesh.as_ref().unwrap().pan.is_some(), scale >= 10.4);
        for delta in [-0.18, 0.37, -1.25] {
            editor.camera.center[1] += delta;
            paint(&mut editor, rect);
        }
    }
}
