// Shared texture for the voxel view: the material atlas plus a window of the painted map,
// so the ground in the voxel view can show the same artwork as the map view.
#[cfg(test)]
use crate::{
    view::Camera,
    world::{World, MAX_HEIGHT},
};
use eframe::egui::{self, pos2, vec2, Pos2, Vec2};
#[cfg(test)]
use eframe::egui::{Color32, ColorImage, Rect, TextureHandle};
#[cfg(test)]
use std::collections::HashMap;

/// Side of the map window in texels.
#[cfg(test)]
const SLOT: usize = 2048;
/// Texels per terrain cell in the original art.
#[cfg(test)]
const ART: usize = 4;
/// Art tiles are 512 px, i.e. 128 terrain cells.
#[cfg(test)]
const ART_CELLS: usize = 512 / ART;

/// Which part of the map the window holds, in terrain cells, at `k` texels per cell.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Region {
    pub x0: usize,
    pub y0: usize,
    pub w: usize,
    pub h: usize,
    pub k: usize,
}

/// How mesh builders address the shared texture.
#[derive(Clone, Copy, Debug)]
pub struct Mapping {
    /// Scale for material-atlas coordinates (0..1 in the material atlas).
    pub material: Vec2,
    region: Option<Region>,
    origin: f32,
    size: Vec2,
}
impl Mapping {
    /// Material atlas only, as a texture of its own.
    pub fn plain() -> Self {
        Self {
            material: vec2(1., 1.),
            region: None,
            origin: 0.,
            size: vec2(1., 1.),
        }
    }
    /// Moves material-atlas coordinates of a mesh built for the material atlas alone.
    #[allow(dead_code)]
    pub fn rescale(&self, mesh: &mut egui::Mesh) {
        for v in &mut mesh.vertices {
            v.uv = pos2(v.uv.x * self.material.x, v.uv.y * self.material.y);
        }
    }
    pub fn drapes(&self) -> bool {
        self.region.is_some()
    }
    /// Texture coordinates of world points in the map window, if all of them are inside it.
    pub fn drape(&self, corners: [Pos2; 4]) -> Option<[Pos2; 4]> {
        let r = self.region?;
        let inside = |p: Pos2| {
            p.x >= r.x0 as f32
                && p.y >= r.y0 as f32
                && p.x <= (r.x0 + r.w) as f32
                && p.y <= (r.y0 + r.h) as f32
        };
        corners.iter().all(|&p| inside(p)).then(|| {
            corners.map(|p| {
                pos2(
                    (self.origin + (p.x - r.x0 as f32) * r.k as f32) / self.size.x,
                    (p.y - r.y0 as f32) * r.k as f32 / self.size.y,
                )
            })
        })
    }
}

/// Shared texture for the voxel view.
#[cfg(test)]
pub struct Drape {
    texture: TextureHandle,
    material: [usize; 2],
    size: [usize; 2],
    /// Whether the texture has room for the map window.
    wide: bool,
    region: Option<Region>,
    stamp: u64,
    /// Bumps whenever texture coordinates change, so cached meshes can be rebuilt.
    pub version: u64,
    tiles: HashMap<(u32, u32), image::RgbaImage>,
}

#[cfg(test)]
impl Drape {
    pub fn new(ctx: &egui::Context) -> Self {
        let material = crate::materials::image();
        let [mw, mh] = material.size;
        Self {
            texture: ctx.load_texture("Voxelatlas", material, crate::materials::options()),
            material: [mw, mh],
            size: [mw, mh],
            wide: false,
            region: None,
            stamp: u64::MAX,
            version: 0,
            tiles: HashMap::new(),
        }
    }
    #[cfg(test)]
    pub fn region(&self) -> Option<Region> {
        self.region
    }
    #[cfg(test)]
    pub fn size(&self) -> [usize; 2] {
        self.size
    }
    #[allow(dead_code)]
    pub fn id(&self) -> egui::TextureId {
        self.texture.id()
    }
    pub fn mapping(&self) -> Mapping {
        Mapping {
            material: vec2(
                self.material[0] as f32 / self.size[0] as f32,
                self.material[1] as f32 / self.size[1] as f32,
            ),
            region: self.region,
            origin: self.material[0] as f32,
            size: vec2(self.size[0] as f32, self.size[1] as f32),
        }
    }
    /// Makes sure the window covers what `cam` shows. `stamp` changes when the map is edited.
    pub fn ensure(&mut self, ctx: &egui::Context, world: &World, cam: Camera, r: Rect, stamp: u64) {
        if world.base.seed.is_some() || !cam.voxel || !self.widen(ctx) {
            if self.region.take().is_some() {
                self.version += 1;
            }
            return;
        }
        let (mw, mh) = (world.base.level.w, world.base.level.h);
        let mut seen = Rect::NOTHING;
        for z in [0., MAX_HEIGHT as f32 + 17.] {
            for p in [
                r.left_top(),
                r.right_top(),
                r.left_bottom(),
                r.right_bottom(),
            ] {
                seen.extend_with(cam.plane(r, p, z));
            }
        }
        let map = Rect::from_min_size(Pos2::ZERO, vec2(mw as f32, mh as f32));
        let seen = seen.intersect(map);
        if !seen.is_positive() {
            if self.region.take().is_some() {
                self.version += 1;
            }
            return;
        }
        let close = world.base.is_bellaria()
            && seen.width().max(seen.height()) * 1.5 <= (SLOT / ART) as f32;
        let wanted = if close {
            // Align to art tiles, with room to pan before the window has to move.
            let grow = seen.expand(seen.width().max(seen.height()) * 0.25);
            let snap = |v: f32| (v.max(0.) as usize / ART_CELLS) * ART_CELLS;
            let (x0, y0) = (snap(grow.left()), snap(grow.top()));
            let x1 = (grow.right().ceil() as usize).div_ceil(ART_CELLS) * ART_CELLS;
            let y1 = (grow.bottom().ceil() as usize).div_ceil(ART_CELLS) * ART_CELLS;
            let span = SLOT / ART;
            Region {
                x0,
                y0,
                w: (x1.min(mw) - x0).min(span),
                h: (y1.min(mh) - y0).min(span),
                k: ART,
            }
        } else {
            Region {
                x0: 0,
                y0: 0,
                w: mw.min(SLOT),
                h: mh.min(SLOT),
                k: 1,
            }
        };
        let covers = self.region.is_some_and(|have| {
            have.k == wanted.k
                && (wanted.k == 1
                    || (seen.left() >= have.x0 as f32
                        && seen.top() >= have.y0 as f32
                        && seen.right() <= (have.x0 + have.w) as f32
                        && seen.bottom() <= (have.y0 + have.h) as f32))
        });
        if covers && self.stamp == stamp {
            return;
        }
        let region = if covers { self.region.unwrap() } else { wanted };
        let image = self.compose(world, region);
        self.texture
            .set_partial([self.material[0], 0], image, crate::materials::options());
        self.region = Some(region);
        self.stamp = stamp;
        self.version += 1;
    }
    /// Grows the texture to hold the map window. The GPU's limit is only known once the
    /// first frame has run, so this happens on first use.
    fn widen(&mut self, ctx: &egui::Context) -> bool {
        if self.wide {
            return true;
        }
        let [mw, mh] = self.material;
        let max = ctx.input(|i| i.max_texture_side);
        if mw + SLOT > max || SLOT > max {
            return false;
        }
        let size = [mw + SLOT, mh.max(SLOT)];
        let material = crate::materials::image();
        let mut atlas = ColorImage::new(size, Color32::TRANSPARENT);
        for y in 0..mh {
            atlas.pixels[y * size[0]..y * size[0] + mw]
                .copy_from_slice(&material.pixels[y * mw..(y + 1) * mw]);
        }
        self.texture.set(atlas, crate::materials::options());
        self.size = size;
        self.wide = true;
        self.region = None;
        self.version += 1;
        true
    }
    pub(crate) fn compose(&mut self, world: &World, r: Region) -> ColorImage {
        let (w, h) = (r.w * r.k, r.h * r.k);
        let mut out = ColorImage::new([w, h], Color32::TRANSPARENT);
        let level = &world.levels[0];
        let cell = |x: usize, y: usize| level.cells[y * level.w + x];
        if r.k == 1 {
            for y in 0..h {
                for x in 0..w {
                    let c = cell(r.x0 + x, r.y0 + y);
                    out.pixels[y * w + x] =
                        crate::cartography::map_texel(world, c, r.x0 + x, r.y0 + y);
                }
            }
            return out;
        }
        let mut wanted = Vec::new();
        for &(tx, ty, bytes) in crate::detail::art_tiles() {
            let (tx, ty) = (tx as usize, ty as usize);
            if tx + ART_CELLS <= r.x0
                || ty + ART_CELLS <= r.y0
                || tx >= r.x0 + r.w
                || ty >= r.y0 + r.h
            {
                continue;
            }
            let key = (tx as u32, ty as u32);
            wanted.push(key);
            let art = self.tiles.entry(key).or_insert_with(|| {
                image::load_from_memory(bytes)
                    .expect("Inbyggd kartdetalj")
                    .into_rgba8()
            });
            for (px, py, p) in art.enumerate_pixels() {
                let (gx, gy) = (tx * ART + px as usize, ty * ART + py as usize);
                if gx < r.x0 * ART || gy < r.y0 * ART {
                    continue;
                }
                let (x, y) = (gx - r.x0 * ART, gy - r.y0 * ART);
                if x < w && y < h {
                    let [cr, cg, cb, ca] = p.0;
                    out.pixels[y * w + x] = Color32::from_rgba_unmultiplied(cr, cg, cb, ca);
                }
            }
        }
        self.tiles.retain(|k, _| wanted.contains(k));
        // Painted mountains and lakes cover the original art, as in the map view.
        for y in r.y0..r.y0 + r.h {
            let row = y * level.w;
            for (&i, _) in world.edits.range(row + r.x0..row + r.x0 + r.w) {
                let c = level.cells[i];
                let x = i - row - r.x0;
                let pigment = crate::cartography::map_texel(world, c, r.x0 + x, y);
                for dy in 0..ART {
                    for dx in 0..ART {
                        let at = ((y - r.y0) * ART + dy) * w + x * ART + dx;
                        out.pixels[at] = pigment
                            + out.pixels[at].gamma_multiply(1. - f32::from(pigment.a()) / 255.);
                    }
                }
            }
        }
        out
    }
}
