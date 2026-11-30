use crate::{example::Scene, terrain, view::Camera, world::World};
use eframe::egui::{vec2, Pos2, Rect};
use std::time::Instant;

#[test]
#[ignore = "Mät CPU-tid explicit med en optimerad byggnad"]
fn camera_route_1080p() {
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1920., 1080.));
    let measure = |label: &str, world: &World, start: Camera, pan: bool| {
        let mut timings = Vec::new();
        let mut triangles = 0;
        let mut cache = terrain::pan::PanCache::default();
        let mut first = 0.;
        for i in 0..35 {
            let mut cam = start;
            cam.center[0] += (i as f32 - 17.) * 10. / cam.scale;
            let t = Instant::now();
            let mesh = std::hint::black_box(if pan {
                cache.mesh(rect, cam, world)
            } else {
                terrain::mesh(rect, cam, world)
            });
            let elapsed = t.elapsed().as_secs_f64() * 1000.;
            if i == 0 {
                first = elapsed;
            }
            if i >= 3 {
                timings.push(elapsed);
                triangles += mesh.indices.len() / 3;
            }
        }
        timings.sort_by(f64::total_cmp);
        println!(
            "{label}: first {first:.2} ms, median {:.2} ms, p95 {:.2} ms, {} triangles",
            (timings[15] + timings[16]) / 2.,
            timings[30],
            triangles / 32
        );
    };
    let (harbor, cam) = Scene::Harbor.build();
    measure("Kusthamn", &harbor, cam, false);
    let (village, cam) = Scene::Village.build();
    measure("Lindeby", &village, cam, false);
    measure("Lindeby, byggpanorering", &village, cam, true);
    let (valley, cam) = Scene::Borgfors.build();
    measure("Borgfors, floddalen", &valley, cam, false);
    measure("Borgfors, floddalen med panorering", &valley, cam, true);
    let street = valley
        .bookmarks
        .iter()
        .find(|v| v.name == "Gårdsgatan")
        .unwrap();
    measure("Borgfors, gårdsgatan", &valley, street.camera, false);
    measure(
        "Borgfors, gårdsgatan med byggpanorering",
        &valley,
        street.camera,
        true,
    );
    let map = World::new(crate::world::Base::bellaria());
    let mut overview = Camera {
        voxel: true,
        ..Default::default()
    };
    overview.fit(rect, map.base.bounds);
    measure("Bellaria", &map, overview, false);
}
