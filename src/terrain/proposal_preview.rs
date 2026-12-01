use super::{
    canopy_detail, pitch, pitched, roof_profile, sample, Camera, Finish, Frame, Mesh, Prism,
    Sample, Surface, World,
};
use crate::building::{representative, Column, Plan, Spot};
use eframe::egui::{pos2, vec2, Rect};
use std::{borrow::Cow, collections::HashMap};

#[derive(Default)]
pub(super) struct Layer {
    pub(super) mesh: Mesh,
    // Prefix ends in mesh order. Keys are (row, column) in the turned terrain grid.
    spans: Vec<((i32, i32), usize, usize)>,
    next: usize,
}

impl Layer {
    /// Append the proposals behind the next opaque scene column. Equal keys are
    /// emitted on the next call, after their own ground, including on a cache hit.
    pub(super) fn append_before(&mut self, key: (i32, i32), scene: &mut Mesh) {
        let start = self.next;
        while self.next < self.spans.len() && self.spans[self.next].0 < key {
            self.next += 1;
        }
        if self.next == start {
            return;
        }
        let (_, vertex, index) = if start == 0 {
            ((0, 0), 0, 0)
        } else {
            self.spans[start - 1]
        };
        let (_, end_vertex, end_index) = self.spans[self.next - 1];
        let first = scene.vertices.len() as u32;
        scene
            .vertices
            .extend_from_slice(&self.mesh.vertices[vertex..end_vertex]);
        scene.indices.extend(
            self.mesh.indices[index..end_index]
                .iter()
                .map(|&i| first + (i - vertex as u32)),
        );
    }
}

fn display_plan<'a>(w: &World, plan: &'a Plan, level: usize) -> Cow<'a, Plan> {
    let mut changes = Cow::Borrowed(plan);
    for l in 1..=level {
        let mut coarse = Plan::new();
        for &(x, y) in changes.keys() {
            let at = (x >> 1, y >> 1);
            coarse.entry(at).or_insert_with(|| {
                representative(at, |p| {
                    changes
                        .get(&p)
                        .copied()
                        .unwrap_or_else(|| w.build.get(l - 1, p))
                })
            });
        }
        // If a real column dominates the aggregate, committing this part would
        // leave those pixels unchanged at this zoom.
        coarse.retain(|p, col| *col != w.build.get(l, *p));
        changes = Cow::Owned(coarse);
    }
    changes
}

/// Standalone proposal layer for the flat map and isolated previews.
pub fn proposal_mesh(rect: Rect, cam: Camera, w: &World, plan: &Plan) -> Mesh {
    layer(rect, cam, w, plan, 0).mesh
}

pub(super) fn layer(rect: Rect, cam: Camera, w: &World, plan: &Plan, level: usize) -> Layer {
    let mut mesh = Mesh::default();
    let mut spans = Vec::new();
    // The construction pyramid has levels 0 through 6; regional views omit buildings.
    if plan.is_empty() || !rect.is_positive() || level > 6 {
        return Layer::default();
    }
    let plan = display_plan(w, plan, level);
    let frame = Frame::new(
        if cam.voxel {
            cam
        } else {
            Camera { blend: 0., ..cam }
        },
        rect,
    );
    let step = pitch(level);
    let rise = if cam.voxel {
        cam.scale * cam.relief()
    } else {
        0.
    };
    let ex = vec2(frame.c, frame.s * frame.tilt) * cam.scale * step;
    let ey = vec2(-frame.s, frame.c * frame.tilt) * cam.scale * step;
    let locally_owned = |mut c: Column| {
        if c.owner == 0 && !c.is_path() {
            // Presets acquire their real object ID at commit. Render their authored
            // detailing (e.g. iron hoops) the same way while keeping paths unowned.
            c.owner = u32::MAX;
        }
        c
    };

    let mut cells: Vec<_> = plan
        .iter()
        .filter_map(|(&(x, y), c)| {
            let c = locally_owned((*c)?);
            let center = frame.to_frame(pos2(x as f32 + 0.5, y as f32 + 0.5));
            Some((center.y.floor() as i32, center.x.floor() as i32, c))
        })
        .collect();
    cells.sort_unstable_by_key(|&(y, x, _)| (y, x));

    let mut samples = HashMap::<Spot, Sample>::new();
    let canopy = canopy_detail(cam);
    for (y, x, c) in cells {
        let (wx, wy) = frame.cell(x, y);
        let o = frame.project(x as f32 * step, y as f32 * step, 0.);
        if o.x + ex.x < rect.left() || o.x + ey.x > rect.right() || o.y + ex.y + ey.y < rect.top() {
            continue;
        }
        let base = [o, o + ex, o + ex + ey, o + ey];
        let mut prism = Prism {
            mesh: &mut mesh,
            base,
            quadrant: frame.q as usize,
            world: pos2(wx as f32 * step, wy as f32 * step),
            step,
            rise,
            detailed: level <= 3,
            ground_contact: [0.; 4],
        };
        if !cam.voxel {
            if o.y <= rect.bottom() {
                let skin = Surface::for_material(c.cap);
                prism.top([0.; 4], Finish::new(skin, c.cap.rgb(), 1.), false);
            }
            continue;
        }
        let mut at = |i, j| {
            let world_cell = frame.cell(i, j);
            *samples.entry(world_cell).or_insert_with(|| {
                let mut s = sample(w, level, world_cell.0, world_cell.1, canopy);
                if let Some(col) = plan.get(&world_cell) {
                    s.object = col.map(locally_owned);
                }
                s
            })
        };
        let current = at(x, y);
        let ceiling = if pitched(c, level) {
            // Adjoining roof cells share corners and can raise this cell's highest edge.
            (f32::from(c.floor) + 255.) / 16.
        } else {
            c.heights(current.z)[2]
        };
        if o.y - ceiling * rise > rect.bottom() {
            continue;
        }
        let neighbors = [at(x + 1, y), at(x, y + 1), at(x - 1, y), at(x, y - 1)];
        let profile = pitched(c, level).then(|| {
            roof_profile(c, x, y, |i, j| {
                let q = frame.cell(i, j);
                plan.get(&q)
                    .map_or_else(|| w.build.get(level, q), |col| col.map(locally_owned))
            })
        });
        let first = prism.mesh.vertices.len();
        prism.object(current, neighbors, c, (wx, wy), 1., profile);
        if mesh.vertices.len() != first {
            spans.push(((y, x), mesh.vertices.len(), mesh.indices.len()));
        }
    }
    // Vertex colours in egui are premultiplied; scale all channels together.
    for vertex in &mut mesh.vertices {
        vertex.color = vertex.color.gamma_multiply(0.65);
    }
    Layer {
        mesh,
        spans,
        next: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{Material, FOLLOW};
    use crate::world::{Area, Base, Cell, Level};
    use std::sync::Arc;

    fn flat_world() -> World {
        let size = 12;
        World::new(Arc::new(Base {
            seed: None,
            fork_coast: false,
            imported: None,
            polar: false,
            bounds: Area {
                x0: 0,
                y0: 0,
                x1: size,
                y1: size,
            },
            level: Level {
                w: size,
                h: size,
                cells: vec![
                    Cell {
                        height: 6,
                        coverage: 255,
                        ..Cell::default()
                    };
                    size * size
                ],
            },
        }))
    }

    fn block(side: Material, cap: Material) -> Column {
        Column {
            owner: 0,
            floor: FOLLOW,
            bottom: 0,
            eave: 24,
            top: 28,
            side,
            cap,
        }
    }

    fn canvas(turn: f32, voxel: bool) -> (Rect, Camera) {
        (
            Rect::from_min_size(pos2(0., 0.), vec2(900., 650.)),
            Camera {
                center: [4., 4.],
                scale: 80.,
                turn,
                voxel,
                ..Default::default()
            },
        )
    }

    #[test]
    fn proposals_use_the_material_atlas_and_follow_world_painter_order_at_all_headings() {
        let w = flat_world();
        let a = (40, 50);
        let b = (75, 58);
        let first = Plan::from([(a, Some(block(Material::Timber, Material::Tile)))]);
        let second = Plan::from([(b, Some(block(Material::Plaster, Material::Slate)))]);
        let mut both = first.clone();
        both.extend(&second);
        for angle in [32., 123., -151., -56.] {
            let (r, cam) = canvas(angle, true);
            let f = Frame::new(cam, r);
            let order = |(x, y): Spot| f.to_frame(pos2(x as f32 + 0.5, y as f32 + 0.5)).y;
            let (far, near) = if order(a) < order(b) {
                (&first, &second)
            } else {
                (&second, &first)
            };
            let mut reference = proposal_mesh(r, cam, &w, far);
            reference.append(proposal_mesh(r, cam, &w, near));
            let joined = proposal_mesh(r, cam, &w, &both);
            assert!(joined.is_valid() && joined.vertices.len() > 8);
            assert_eq!(joined.vertices, reference.vertices);
            assert_eq!(joined.indices, reference.indices);
            assert!(joined
                .vertices
                .iter()
                .all(|v| (120..190).contains(&v.color.a())));
            assert!(joined.vertices.iter().any(|v| v.uv.x > 0.05));
        }
    }

    fn top_alpha_at(mesh: &Mesh, probe: eframe::egui::Pos2) -> Option<u8> {
        mesh.indices
            .as_chunks::<3>()
            .0
            .iter()
            .rev()
            .find_map(|tri| {
                let [a, b, c] = tri.map(|i| mesh.vertices[i as usize]);
                let cross = |a: eframe::egui::Pos2, b: eframe::egui::Pos2| {
                    (b.x - a.x) * (probe.y - a.y) - (b.y - a.y) * (probe.x - a.x)
                };
                let edges = [
                    cross(a.pos, b.pos),
                    cross(b.pos, c.pos),
                    cross(c.pos, a.pos),
                ];
                (edges.iter().sum::<f32>().abs() > 0.001
                    && (edges.iter().all(|v| *v >= -0.0001) || edges.iter().all(|v| *v <= 0.0001)))
                .then_some(a.color.a())
            })
    }

    #[test]
    fn foreground_solids_hide_proposals_in_direct_and_cached_views() {
        let q = (64, 64);
        let point = pos2((q.0 as f32 + 0.43) / 16., (q.1 as f32 + 0.57) / 16.);
        let c = block(Material::Timber, Material::Tile);
        let plan = Plan::from([(q, Some(c))]);
        let rect = Rect::from_min_size(pos2(0., 0.), vec2(108., 108.));
        for turn in [25., 115., 205., 295.] {
            for scale in [160., 34.] {
                let mut world = flat_world();
                let mut cam = Camera {
                    scale,
                    turn,
                    voxel: true,
                    ..Default::default()
                };
                cam.pin(rect, rect.center(), point, 6. + f32::from(c.top) / 16.);
                let probe = cam.project(rect, point.x, point.y, 6. + f32::from(c.top) / 16.);
                let open = super::super::mesh_with_proposal(rect, cam, &world, &plan);
                assert!(
                    top_alpha_at(&open, probe).is_some_and(|a| a < 255),
                    "open {turn}°, {scale}"
                );

                let (cos, sin) = cam.axes();
                let front = point + vec2(sin, cos) * 0.75;
                let tower = Column {
                    top: 112,
                    eave: 112,
                    ..block(Material::Stone, Material::Stone)
                };
                let x = (front.x * 16.).floor() as i32;
                let y = (front.y * 16.).floor() as i32;
                let mut wall = Plan::new();
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        wall.insert((x + dx, y + dy), Some(tower));
                    }
                }
                world.build.apply(wall);
                let scene = super::super::mesh_with_proposal(rect, cam, &world, &plan);
                assert_eq!(
                    top_alpha_at(&scene, probe),
                    Some(255),
                    "direct {turn}°, {scale}"
                );
                let mut cache = super::super::pan::PanCache::default();
                // Populate the unmodified column cache, then reuse it with the translucent layer.
                cache.mesh(rect, cam, &world);
                cache.mesh(rect, cam, &world);
                let cached = cache.mesh_with_proposal(rect, cam, &world, &plan);
                assert_eq!(
                    top_alpha_at(&cached, probe),
                    Some(255),
                    "cached {turn}°, {scale}"
                );
                assert!(
                    cached.vertices.iter().any(|v| v.color.a() == 166),
                    "proposal in scene"
                );
                assert!(
                    cache
                        .mesh(rect, cam, &world)
                        .vertices
                        .iter()
                        .all(|v| v.color.a() != 166),
                    "before-view cache"
                );
            }
        }
    }

    #[test]
    fn rotated_drape_and_proposal_share_the_cached_scene_without_mixing_atlas_regions() {
        let w = flat_world();
        let r = Rect::from_min_size(pos2(0., 0.), vec2(120., 96.));
        let plan = Plan::from([((80, 80), Some(block(Material::Timber, Material::Tile)))]);
        let mut cam = Camera {
            scale: 26.,
            turn: 125.,
            voxel: true,
            ..Default::default()
        };
        cam.pin(r, r.center(), pos2(5., 5.), 6.);
        let ctx = eframe::egui::Context::default();
        let mut drape = crate::drape::Drape::new(&ctx);
        let _ = ctx.run(
            eframe::egui::RawInput {
                max_texture_side: Some(4096),
                ..Default::default()
            },
            |ctx| {
                assert!(drape.ensure_fine(ctx, &w, cam, r, 0, true));
            },
        );
        let mapping = drape.mapping();
        let paint = Some((mapping, 1.));
        let mut cache = super::super::pan::PanCache::default();
        cache.mesh_scene(r, cam, &w, None, paint);
        cache.mesh_scene(r, cam, &w, None, paint);
        let mut cached = cache.mesh_scene(r, cam, &w, Some(&plan), paint);
        let direct = super::super::mesh_scene(r, cam, &w, Some(&plan), paint);
        assert_eq!(cached.vertices, direct.vertices);
        assert_eq!(cached.indices, direct.indices);
        mapping.rescale(&mut cached);
        assert!(cached
            .vertices
            .iter()
            .any(|v| v.color.a() == 166 && v.uv.x < mapping.material.x));
        // Boundary cells taper into the sea. Only interior points have the
        // known height of six needed to invert the projection unambiguously.
        let interior = Rect::from_min_max(
            mapping.drape([pos2(1., 1.); 4]).unwrap()[0],
            mapping.drape([pos2(11., 11.); 4]).unwrap()[0],
        );
        let mut checked = 0;
        for v in cached.vertices.iter().filter(|v| interior.contains(v.uv)) {
            let at = cam.plane(r, v.pos, 6.);
            let expected = mapping.drape([at; 4]).unwrap()[0];
            assert!(expected.distance(v.uv) < 0.00001);
            checked += 1;
        }
        assert!(checked > 4);
    }

    #[test]
    fn high_foreground_terrain_hides_a_low_proposal() {
        let q = (64, 64);
        let point = pos2(4.03, 4.03);
        let c = block(Material::Timber, Material::Tile);
        let plan = Plan::from([(q, Some(c))]);
        let rect = Rect::from_min_size(pos2(0., 0.), vec2(108., 108.));
        let mut cam = Camera {
            scale: 150.,
            turn: 0.,
            voxel: true,
            ..Default::default()
        };
        let z = 6. + f32::from(c.top) / 16.;
        cam.pin(rect, rect.center(), point, z);
        let probe = cam.project(rect, point.x, point.y, z);
        let mut w = flat_world();
        assert_eq!(
            top_alpha_at(
                &super::super::mesh_with_proposal(rect, cam, &w, &plan),
                probe
            ),
            Some(166)
        );
        for y in 6..=8 {
            for x in 3..=5 {
                w.set(
                    y * w.base.level.w + x,
                    Some(crate::world::Edit {
                        height: 25,
                        ..Default::default()
                    }),
                );
            }
        }
        w.flush();
        assert_eq!(
            top_alpha_at(
                &super::super::mesh_with_proposal(rect, cam, &w, &plan),
                probe
            ),
            Some(255)
        );
    }

    #[test]
    fn a_taller_existing_column_wins_within_the_same_coarse_cell() {
        let mut world = flat_world();
        let low = block(Material::Timber, Material::Tile);
        let tower = Column {
            top: 112,
            eave: 112,
            ..block(Material::Stone, Material::Stone)
        };
        let plan = Plan::from([((64, 64), Some(low))]);
        world.build.apply(Plan::from([((67, 67), Some(tower))]));
        assert!(display_plan(&world, &plan, 2).is_empty());
        assert_eq!(
            display_plan(&world, &plan, 1).get(&(32, 32)),
            Some(&Some(low))
        );
    }
    #[test]
    fn map_uses_flat_material_caps_and_real_neighbors_hide_voxel_walls() {
        let mut w = flat_world();
        let c = block(Material::Timber, Material::Tile);
        let plan = Plan::from([((64, 64), Some(c))]);
        let (r, flat) = canvas(143., false);
        let map = proposal_mesh(r, flat, &w, &plan);
        let (_, other) = canvas(-65., false);
        assert_eq!(map.vertices, proposal_mesh(r, other, &w, &plan).vertices);
        assert_eq!(map.vertices.len(), 4);
        let (r, cam) = canvas(25., true);
        let exposed = proposal_mesh(r, cam, &w, &plan);
        w.build
            .apply(Plan::from([((65, 64), Some(c)), ((64, 65), Some(c))]));
        let backed = proposal_mesh(r, cam, &w, &plan);
        assert!(exposed.vertices.len() > backed.vertices.len());
        assert_eq!(backed.vertices.len(), 4);
    }
}
