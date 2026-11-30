use super::{sample, Camera, Mesh, Pos2, Rect, Sample, Vertex, World};
use std::{collections::HashMap, ops::Range};

#[derive(Default)]
pub struct PanCache {
    samples: Samples,
    columns: Columns,
    projection: Option<(f32, f32, f32)>,
}

impl PanCache {
    /// Edits and world changes drop the cache. Zoom may reuse samples at the
    /// same terrain and canopy detail, but faces and lighting depend on scale.
    pub fn mesh(&mut self, rect: Rect, cam: Camera, w: &World) -> Mesh {
        self.mesh_with_mapping(rect, cam, w, &crate::drape::Mapping::plain())
    }
    pub fn mesh_with_mapping(
        &mut self,
        rect: Rect,
        cam: Camera,
        w: &World,
        paint: &crate::drape::Mapping,
    ) -> Mesh {
        self.render(rect, cam, w, paint, None)
    }
    pub fn mesh_with_proposal(
        &mut self,
        rect: Rect,
        cam: Camera,
        w: &World,
        plan: &crate::building::Plan,
    ) -> Mesh {
        let layer = super::proposal_preview::layer(rect, cam, w, plan, super::world_lod(cam, w));
        self.render(rect, cam, w, &crate::drape::Mapping::plain(), Some(layer))
    }
    fn render(
        &mut self,
        rect: Rect,
        cam: Camera,
        w: &World,
        paint: &crate::drape::Mapping,
        proposal: Option<super::proposal_preview::Layer>,
    ) -> Mesh {
        let projection = (cam.scale, cam.heading(), cam.blend);
        let columns = if paint.drapes() || paint.material != eframe::egui::vec2(1., 1.) {
            None
        } else if self.projection == Some(projection) {
            Some(&mut self.columns)
        } else {
            self.projection = Some(projection);
            self.columns = Columns::default();
            None
        };
        super::render(rect, cam, w, paint, &mut self.samples, columns, proposal)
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
