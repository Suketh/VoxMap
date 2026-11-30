use crate::{
    view::Camera,
    world::{Area, World},
};
use eframe::egui::{
    pos2, vec2, Color32, ColorImage, Painter, Pos2, Rect, TextureHandle, TextureOptions,
};
use std::collections::HashMap;

include!(concat!(env!("OUT_DIR"), "/tiles.rs"));

/// Bellaria's original art in 512 px tiles: (x, y) of the top-left in terrain cells, PNG.
#[cfg(test)]
pub(crate) fn art_tiles() -> &'static [(u32, u32, &'static [u8])] {
    TILES
}

#[derive(Default)]
pub struct Detail {
    tiles: HashMap<(u32, u32), TextureHandle>,
    overlay: Option<TextureHandle>,
}
impl Detail {
    fn overlay_area(world: &World, a: Area) -> ColorImage {
        let width = a.x1 - a.x0;
        let mut image = ColorImage::new([width, a.y1 - a.y0], Color32::TRANSPARENT);
        let l = &world.levels[0];
        for y in a.y0..a.y1 {
            for (&i, _) in world.edits.range(y * l.w + a.x0..y * l.w + a.x1) {
                let c = l.cells[i];
                image.pixels[(y - a.y0) * width + i % l.w - a.x0] =
                    crate::cartography::map_texel(world, c, i % l.w, y);
            }
        }
        image
    }
    pub fn update(&mut self, world: &World, a: Area) {
        if let Some(overlay) = &mut self.overlay {
            overlay.set_partial(
                [a.x0, a.y0],
                Self::overlay_area(world, a),
                TextureOptions::NEAREST,
            );
        }
    }
    pub fn paint(
        &mut self,
        p: &Painter,
        r: Rect,
        cam: Camera,
        world: &World,
        grid: bool,
        decode_budget: usize,
    ) {
        // Bound the number of resident textures on large displays as well.
        if cam.scale < 2. || r.area() / (128. * cam.scale).powi(2) > 56. {
            return;
        }
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
        // Bellaria's tiles resolve the same drawn map at four times the
        // resolution. Keep the regional underpainting visible as they enter.
        let t = ((cam.scale - 2.) / 1.5).clamp(0., 1.);
        let opacity = (255. * t * t * (3. - 2. * t)).round() as u8;
        let mut decoded = 0;
        let mut wanted = Vec::new();
        for &(x, y, bytes) in TILES {
            let start = cam.project(r, x as f32, y as f32, 0.);
            let bounds = Rect::from_min_size(start, vec2(128., 128.) * cam.scale);
            if !bounds.intersects(r) {
                continue;
            }
            let key = (x, y);
            wanted.push(key);
            if let std::collections::hash_map::Entry::Vacant(e) = self.tiles.entry(key) {
                if decoded >= decode_budget {
                    p.ctx().request_repaint();
                    continue;
                }
                let raw = image::load_from_memory(bytes)
                    .expect("Inbyggd kartdetalj")
                    .into_rgba8();
                let size = [raw.width() as usize, raw.height() as usize];
                let tex = p.ctx().load_texture(
                    "Bellaria närbild",
                    ColorImage::from_rgba_unmultiplied(size, raw.as_raw()),
                    TextureOptions::LINEAR,
                );
                e.insert(tex);
                decoded += 1;
            }
            let tile = &self.tiles[&key];
            let exact = Rect::from_min_size(start, tile.size_vec2() * cam.scale / 4.);
            // Transparent pixels in the detailed artwork reveal the ocean, including islands' gaps.
            if opacity == 255 {
                p.rect_filled(exact, 0., crate::view::SEA);
                if grid {
                    let clipped = p.with_clip_rect(exact.intersect(r));
                    crate::view::grid(&clipped, r, cam);
                }
            }
            p.image(tile.id(), exact, uv, Color32::from_white_alpha(opacity));
        }
        self.tiles.retain(|key, _| wanted.contains(key));
        if !world.edits.is_empty() {
            let l = &world.levels[0];
            let overlay = self.overlay.get_or_insert_with(|| {
                p.ctx().load_texture(
                    "Terrängändringar",
                    Self::overlay_area(
                        world,
                        Area {
                            x0: 0,
                            y0: 0,
                            x1: l.w,
                            y1: l.h,
                        },
                    ),
                    TextureOptions::NEAREST,
                )
            });
            let origin = cam.project(r, 0., 0., 0.);
            p.image(
                overlay.id(),
                Rect::from_min_size(origin, vec2(l.w as f32, l.h as f32) * cam.scale),
                uv,
                Color32::WHITE,
            );
        }
    }
}
