use crate::{view::Camera, world::World};
use eframe::egui::{Pos2, Rect};
use std::sync::Arc;

pub(super) const SIDE: usize = 160;

pub(super) struct HeightTile {
    pub origin: [i32; 2],
    pub step: i32,
    pub pixels: Vec<u8>,
    pub ceiling: f32,
    generation: u64,
}

#[derive(Default)]
pub struct Air {
    tile: Option<Arc<HeightTile>>,
}

pub struct AirView {
    pub(super) tile: Arc<HeightTile>,
    pub(super) camera: Camera,
    pub(super) span: [f32; 2],
    pub(super) near_plane: f32,
    pub(super) strength: f32,
}

impl Air {
    pub fn clear(&mut self) {
        self.tile = None;
    }

    pub fn view(&mut self, w: &World, rect: Rect, cam: Camera) -> Option<AirView> {
        // There is little air between houses in building zoom. Keep the full map
        // legible as well. The transitions are continuous while scrolling.
        let strength =
            ((cam.scale - 3.) / 7.).clamp(0., 1.) * ((90. - cam.scale) / 45.).clamp(0., 1.);
        if !cam.voxel || strength <= 0. || !rect.is_positive() {
            return None;
        }
        let mut bounds = Rect::NOTHING;
        for p in [
            rect.left_top(),
            rect.right_top(),
            rect.left_bottom(),
            rect.right_bottom(),
        ] {
            for z in [0., f32::from(crate::world::MAX_HEIGHT) + 16.] {
                bounds.extend_with(cam.plane(rect, p, z));
            }
        }
        // Include relief toward the sun, even when a ridge is outside the frame.
        bounds.min.x -= 32.;
        bounds.max.y += 18.;
        let mut step = 1;
        while bounds.width().max(bounds.height()) > (SIDE as f32 - 24.) * step as f32 {
            step *= 2;
        }
        let needs_tile = self.tile.as_ref().is_none_or(|t| {
            let low = Pos2::new(t.origin[0] as f32, t.origin[1] as f32);
            let coverage =
                Rect::from_min_size(low, eframe::egui::Vec2::splat((step * SIDE as i32) as f32));
            t.step != step
                || t.generation != w.build.generation
                || !coverage.shrink(step as f32).contains_rect(bounds)
        });
        if needs_tile {
            let half = SIDE as i32 / 2;
            let origin = [bounds.center().x, bounds.center().y]
                .map(|v| ((v / step as f32).floor() as i32 - half) * step);
            let lod = step.trailing_zeros() as usize;
            let level = &w.levels[lod.min(w.levels.len() - 1)];
            let mut pixels = Vec::with_capacity(SIDE * SIDE * 2);
            let mut highest = 0;
            for row in 0..SIDE as i32 {
                for col in 0..SIDE as i32 {
                    let (x, y) = (origin[0] / step + col, origin[1] / step + row);
                    let c = level.get(x, y);
                    let height = f32::from(c.height);
                    let top = if lod <= 2 && !w.build.cells().is_empty() {
                        w.build
                            .get(lod + 4, (x, y))
                            .map_or(height, |obj| height.max(obj.heights(height)[2]))
                    } else {
                        height
                    };
                    // Separate the visible roofline from bare rock so a coarse
                    // building footprint cannot cast a second mountain shadow.
                    let pixel = (top * 2.).round() as u8;
                    pixels.extend([pixel, c.height.saturating_mul(2)]);
                    highest = highest.max(pixel);
                }
            }
            self.tile = Some(Arc::new(HeightTile {
                origin,
                step,
                pixels,
                ceiling: f32::from(highest) * 0.5 + 1.,
                generation: w.build.generation,
            }));
        }
        let tile = self.tile.as_ref()?.clone();
        let span = [rect.width() / cam.scale, rect.height() / cam.scale];
        // Estimate the ground elevation around the central sight line; avoid
        // sudden changes of exposure when a narrow tower passes the centre.
        let center = rect.center();
        let estimate = w.surface(cam.center[0], cam.center[1]).0;
        let foot = cam.plane(rect, center, estimate);
        let elevation = w.surface(foot.x, foot.y).0;
        let near_plane = elevation * cam.relief() / crate::view::TILT + (span[1] * 0.34).min(11.);
        Some(AirView {
            tile,
            camera: cam,
            span,
            near_plane,
            strength,
        })
    }
}
