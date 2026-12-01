use super::*;
use crate::{
    import::{interpret_with, ImportRules, Source, Terrain, WoodlandProfile},
    world::Edit,
};

#[test]
fn terrain_brush_clearings_reveal_grass_beneath_both_types_of_woodland() {
    let source = Source {
        name: "Ängsprov".into(),
        original_size: [12; 2],
        image: image::RgbaImage::from_pixel(12, 12, image::Rgba([144, 164, 92, 255])),
    };
    let mut world = World::new(interpret_with(
        std::sync::Arc::new(source),
        vec![],
        ImportRules::CleanBiomes,
    ));
    let i = 6 * 12 + 6;
    let original = Edit::from(world.base.level.cells[i]);
    for (kind, density, expected) in [
        (Terrain::Forest, 100, Surface::WoodlandFloor),
        (Terrain::Taiga, 100, Surface::NeedleFloor),
        (Terrain::Forest, 0, Surface::Meadow),
        (Terrain::Taiga, 0, Surface::Meadow),
    ] {
        world.set(
            i,
            Some(Edit {
                biome: Some(kind),
                woodland: Some(WoodlandProfile {
                    density,
                    ..Default::default()
                }),
                ..original
            }),
        );
        world.flush();
        let s = sample(&world, 0, 6 * 16 + 8, 6 * 16 + 8, 255);
        assert!(s.ground_skin(true) == expected);
        assert!(Sample { lake: true, ..s }.ground_skin(true) == Surface::Water);
        assert!(
            Sample {
                sediment: Some(Surface::Gravel),
                ..s
            }
            .ground_skin(true)
                == Surface::Gravel
        );
    }
}

#[test]
fn a_straight_brush_boundary_has_an_irregular_grass_fringe() {
    let source = Source {
        name: "Skogsbryn".into(),
        original_size: [12; 2],
        image: image::RgbaImage::from_pixel(12, 12, image::Rgba([144, 164, 92, 255])),
    };
    let mut w = World::new(interpret_with(
        std::sync::Arc::new(source),
        vec![],
        ImportRules::CleanBiomes,
    ));
    for y in 2..10 {
        for x in 3..9 {
            let i = y * 12 + x;
            w.set(
                i,
                Some(Edit {
                    biome: Some(Terrain::Forest),
                    woodland: Some(WoodlandProfile {
                        density: if x < 6 { 0 } else { 100 },
                        ..Default::default()
                    }),
                    ..Edit::from(w.base.level.cells[i])
                }),
            );
        }
    }
    w.flush();
    let mut fringe = std::collections::BTreeSet::new();
    for y in 50..138 {
        let open = |x| sample(&w, 0, x, y, 255).ground_skin(true) == Surface::Meadow;
        assert!(open(88));
        assert!(!open(104));
        fringe.insert((89..=104).find(|&x| !open(x)).unwrap());
    }
    assert!(fringe.len() >= 3);
}

#[test]
fn sod_begins_at_the_same_texel_as_the_terrace_top_at_any_heading() {
    let base = [pos2(0., 0.), pos2(4., 1.), pos2(3., 3.), pos2(-1., 2.)];
    for skin in [Surface::Meadow, Surface::WoodlandFloor] {
        for quadrant in 0..4 {
            for edge in 0..2 {
                let mut mesh = Mesh::default();
                let mut prism = Prism {
                    mesh: &mut mesh,
                    base,
                    rise: 1.,
                    world: pos2(4.125, 3.4375),
                    quadrant,
                    step: 0.0625,
                    detailed: true,
                    ground_contact: [0.; 4],
                };
                let finish = Finish::new(skin, [134, 154, 95], 1.);
                prism.top([2.; 4], finish, false);
                prism.turf_face(edge, 1., 2., finish, 1.);
                // Top, exposed earth, turf. A deep cut exposes an earth band;
                // the last quad is the grass turned over the top of the cut.
                let vertices = &mesh.vertices;
                assert!(vertices.len() >= 12);
                let cap = &vertices[vertices.len() - 4..];
                for (i, v) in cap[..2].iter().enumerate() {
                    assert_eq!(v.uv, vertices[edge + 1 + i].uv);
                    assert_eq!(v.pos, vertices[edge + 1 + i].pos);
                }
                assert!((cap[0].pos.y - cap[3].pos.y + TURF_DEPTH).abs() < 0.00001);
            }
        }
    }
}

#[test]
fn tuft_anchors_hold_their_world_position_between_build_resolutions() {
    for woodland in [false, true] {
        let points = |level| {
            let mut list = Vec::new();
            let count = 32 >> level;
            let step = pitch(level);
            for y in 0..count {
                for x in 0..count {
                    if let Some((seed, [u, v])) = tuft_anchor(x, y, level, woodland) {
                        list.push((seed, pos2((x as f32 + u) * step, (y as f32 + v) * step)));
                    }
                }
            }
            list.sort_by_key(|v| v.0);
            list
        };
        let fine = points(0);
        assert!(!fine.is_empty());
        let coarse = points(1);
        assert_eq!(fine, coarse);
    }
}
