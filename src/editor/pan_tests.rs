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
        let direct = terrain::mesh(r, ed.camera, &ed.world);
        assert_eq!(cached.indices, direct.indices);
        assert_eq!(cached.vertices.len(), direct.vertices.len());
        for (a, b) in cached.vertices.iter().zip(&direct.vertices) {
            assert_eq!((a.color, a.uv), (b.color, b.uv));
            // Local-to-screen addition can round differently from a cold projection.
            assert!((a.pos - b.pos).abs().max_elem() < 0.003);
        }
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
    for scale in [128., 144., 64., 105.] {
        editor.camera.scale = scale;
        paint(&mut editor, rect);
        editor.camera.center[1] -= 0.18;
        paint(&mut editor, rect);
    }
}
