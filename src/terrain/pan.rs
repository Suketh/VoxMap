use super::{sample, Camera, Mesh, Pos2, Rect, Sample, Vertex, World};
use std::{collections::HashMap, ops::Range};

#[derive(Default)]
pub struct PanCache {
    samples: Samples,
    columns: Columns,
    lighting: Lighting,
    projection: Option<(f32, f32, f32)>,
    drape: Option<(crate::drape::Mapping, f32)>,
}

impl PanCache {
    #[cfg(test)]
    pub fn mesh(&mut self, rect: Rect, cam: Camera, w: &World) -> Mesh {
        self.mesh_scene(rect, cam, w, None, None)
    }
    #[cfg(test)]
    pub fn mesh_with_proposal(
        &mut self,
        rect: Rect,
        cam: Camera,
        w: &World,
        plan: &crate::building::Plan,
    ) -> Mesh {
        self.mesh_scene(rect, cam, w, Some(plan), None)
    }
    pub fn mesh_scene(
        &mut self,
        rect: Rect,
        cam: Camera,
        w: &World,
        plan: Option<&crate::building::Plan>,
        drape: Option<(crate::drape::Mapping, f32)>,
    ) -> Mesh {
        let proposal = plan.map(|plan| {
            super::proposal_preview::layer(rect, cam, w, plan, super::world_lod(cam, w))
        });
        let projection = (cam.scale, cam.heading(), cam.blend);
        let columns = if self.projection == Some(projection) && self.drape == drape {
            Some(&mut self.columns)
        } else {
            self.projection = Some(projection);
            self.drape = drape;
            self.columns = Columns::default();
            None
        };
        super::render(
            rect,
            cam,
            w,
            &mut self.samples,
            columns,
            Some(&mut self.lighting),
            proposal,
            drape,
        )
    }
}

// Values are indexed in the turned terrain grid, before screen projection.
// Only ground and object-top heights are traced per receiver.
#[derive(Default)]
pub(super) struct Lighting {
    x: Range<i32>,
    y: Range<i32>,
    key: (i32, bool, bool),
    cells: Vec<[f32; 2]>,
}

impl Lighting {
    pub(super) fn begin(&mut self, x: Range<i32>, y: Range<i32>, key: (i32, bool, bool)) -> bool {
        // Keep at most 2 MiB per buffer, including when resizing the window.
        let len = x.len() * y.len();
        if len > 262_144 {
            *self = Self::default();
            return false;
        }
        if self.x == x && self.y == y && self.key == key {
            return true;
        }
        let mut next = vec![[-1.; 2]; len];
        let left = self.x.start.max(x.start);
        let right = self.x.end.min(x.end);
        if self.key == key && left < right {
            let width = (right - left) as usize;
            for row in self.y.start.max(y.start)..self.y.end.min(y.end) {
                let old =
                    (row - self.y.start) as usize * self.x.len() + (left - self.x.start) as usize;
                let new = (row - y.start) as usize * x.len() + (left - x.start) as usize;
                next[new..new + width].copy_from_slice(&self.cells[old..old + width]);
            }
        }
        self.x = x;
        self.y = y;
        self.key = key;
        self.cells = next;
        true
    }

    pub(super) fn at(&mut self, x: i32, y: i32) -> &mut [f32; 2] {
        &mut self.cells[(y - self.y.start) as usize * self.x.len() + (x - self.x.start) as usize]
    }
}

#[derive(Default)]
pub(super) struct Samples {
    level: usize,
    canopy: u8,
    quadrant: i32,
    x: Range<i32>,
    y: Range<i32>,
    cells: Vec<Sample>,
}

impl Samples {
    pub(super) fn fetch(
        &mut self,
        w: &World,
        level: usize,
        canopy: u8,
        frame: super::Frame,
        x: Range<i32>,
        y: Range<i32>,
    ) -> &[Sample] {
        if self.level != level || self.canopy != canopy || self.quadrant != frame.q {
            *self = Self {
                level,
                canopy,
                quadrant: frame.q,
                ..Default::default()
            };
        }
        if self.x != x || self.y != y {
            let first = self.x.start.clamp(x.start, x.end);
            let end = self.x.end.clamp(first, x.end);
            let mut cells = Vec::with_capacity(x.len() * y.len());
            for row in y.clone() {
                let at = |col| {
                    let (wx, wy) = frame.cell(col, row);
                    sample(w, level, wx, wy, canopy)
                };
                if !self.y.contains(&row) || first == end {
                    cells.extend(x.clone().map(at));
                    continue;
                }
                cells.extend((x.start..first).map(at));
                let start =
                    (row - self.y.start) as usize * self.x.len() + (first - self.x.start) as usize;
                cells.extend_from_slice(&self.cells[start..start + (end - first) as usize]);
                cells.extend((end..x.end).map(at));
            }
            self.x = x;
            self.y = y;
            self.cells = cells;
        }
        &self.cells
    }
}

// Batch allocations across 16 × 16 microcells. A span keeps the original draw
// order within a column. The caller submits columns in the usual painter order.
const SIDE: i32 = 16;
#[derive(Clone, Copy, Default)]
struct Span {
    vertex: u32,
    index: u32,
    n_vertices: u32,
    n_indices: u32,
}
pub(super) struct Block {
    spans: [Span; (SIDE * SIDE) as usize],
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl Default for Block {
    fn default() -> Self {
        Self {
            spans: [Span::default(); (SIDE * SIDE) as usize],
            vertices: vec![],
            indices: vec![],
        }
    }
}
impl Block {
    fn span(x: i32, y: i32) -> usize {
        (y.rem_euclid(SIDE) * SIDE + x.rem_euclid(SIDE)) as usize
    }
    pub(super) fn reuse(&self, x: i32, y: i32, origin: Pos2, mesh: &mut Mesh) -> bool {
        let span = self.spans[Self::span(x, y)];
        if span.n_vertices == 0 {
            return false;
        }
        let first = mesh.vertices.len() as u32;
        let start = span.vertex as usize;
        mesh.vertices.extend(
            self.vertices[start..start + span.n_vertices as usize]
                .iter()
                .map(|v| Vertex {
                    pos: origin + v.pos.to_vec2(),
                    ..*v
                }),
        );
        let start = span.index as usize;
        mesh.indices.extend(
            self.indices[start..start + span.n_indices as usize]
                .iter()
                .map(|i| first + i),
        );
        true
    }
    pub(super) fn store(&mut self, x: i32, y: i32, mesh: &Mesh, vertex: usize, index: usize) {
        let id = Self::span(x, y);
        self.spans[id] = Span {
            vertex: self.vertices.len() as u32,
            index: self.indices.len() as u32,
            n_vertices: (mesh.vertices.len() - vertex) as u32,
            n_indices: (mesh.indices.len() - index) as u32,
        };
        self.vertices.extend_from_slice(&mesh.vertices[vertex..]);
        self.indices
            .extend(mesh.indices[index..].iter().map(|i| i - vertex as u32));
    }
}

#[derive(Default)]
pub(super) struct Columns {
    blocks: HashMap<(i32, i32), Block>,
    shadows: (bool, bool),
}
impl Columns {
    pub(super) fn begin(&mut self, x: Range<i32>, y: Range<i32>, cast: bool, canopy: bool) {
        if self.shadows != (cast, canopy) {
            self.blocks.clear();
            self.shadows = (cast, canopy);
        }
        self.blocks.retain(|&(bx, by), _| {
            bx * SIDE < x.end
                && (bx + 1) * SIDE > x.start
                && by * SIDE < y.end
                && (by + 1) * SIDE > y.start
        });
    }
    pub(super) fn block(&mut self, x: i32, y: i32) -> &mut Block {
        self.blocks
            .entry((x.div_euclid(SIDE), y.div_euclid(SIDE)))
            .or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn building_zoom_reuses_world_lighting_without_changing_the_mesh() {
        let (world, mut cam) = crate::example::Scene::Village.build();
        let frame = Rect::from_min_size(Pos2::ZERO, eframe::egui::vec2(460., 290.));
        let mut cache = PanCache::default();
        for (scale, turn) in [
            (98., 25.),
            (106., 25.),
            (120., 25.),
            (102., 27.),
            (98., 122.),
            (97., 25.),
        ] {
            cam.scale = scale;
            cam.turn = turn;
            cam.center[1] += 0.06;
            let mesh = cache.mesh(frame, cam, &world);
            let direct = super::super::mesh(frame, cam, &world);
            assert_eq!(mesh.vertices, direct.vertices);
            assert_eq!(mesh.indices, direct.indices);
        }
    }
}
