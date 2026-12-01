// Shared texture for the voxel view: the material atlas plus a window of the fine map
// (`cartography::fine`), so tipped ground keeps the map view's smooth land-cover boundaries.
use crate::{
    view::Camera,
    world::{World, MAX_HEIGHT},
};
use eframe::egui::{self, pos2, vec2, Color32, ColorImage, Pos2, Rect, TextureHandle, Vec2};

/// Side of the map window in texels.
const SLOT: usize = 2048;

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
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mapping {
    /// Scale for material-atlas coordinates (0..1 in the material atlas).
    pub material: Vec2,
    region: Option<Region>,
    origin: f32,
    size: Vec2,
}
impl Mapping {
    /// Moves material-atlas coordinates of a mesh built for the material atlas alone.
    pub fn rescale(&self, mesh: &mut egui::Mesh) {
        for v in &mut mesh.vertices {
            v.uv = pos2(v.uv.x * self.material.x, v.uv.y * self.material.y);
        }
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
    builder: crate::cartography::fine::Builder,
}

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
            builder: Default::default(),
        }
    }
    #[cfg(test)]
    pub fn region(&self) -> Option<Region> {
        self.region
    }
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
    /// Fills the map window with the fine map (`cartography::fine`) around what
    /// the tipped camera shows, so voxel ground can take its smooth boundaries.
    /// Later windows are built in the background while the current one stays
    /// in use; the first one, and any while `sync` (picture export), at once.
    /// Returns whether there is a window to drape with.
    pub fn ensure_fine(
        &mut self,
        ctx: &egui::Context,
        world: &World,
        cam: Camera,
        r: Rect,
        stamp: u64,
        sync: bool,
    ) -> bool {
        use crate::cartography::fine::{render, Window};
        if !self.widen(ctx) {
            return false;
        }
        if let Some((win, key, image)) = self.builder.poll() {
            if key == stamp {
                self.install(win, key, image);
            }
        }
        let mut seen = Rect::NOTHING;
        for z in [0., MAX_HEIGHT as f32 * 0.25] {
            for p in [
                r.left_top(),
                r.right_top(),
                r.left_bottom(),
                r.right_bottom(),
            ] {
                seen.extend_with(cam.plane(r, p, z));
            }
        }
        let map = Rect::from_min_size(
            Pos2::ZERO,
            vec2(world.base.level.w as f32, world.base.level.h as f32),
        );
        let seen = seen.intersect(map);
        if !seen.is_positive() {
            return false;
        }
        let (lo, hi) = (seen.min, seen.max);
        let wanted = Window::choose(lo, hi, cam.scale);
        let wanted = Window {
            x0: wanted.x0.max(0),
            y0: wanted.y0.max(0),
            ..wanted
        };
        let covers = self.region.is_some_and(|have| {
            have.k == wanted.k as usize
                && Window {
                    x0: have.x0 as i32,
                    y0: have.y0 as i32,
                    n: have.w as i32,
                    k: have.k as i32,
                }
                .covers(lo, hi)
        });
        let same_window = self.region.is_some_and(|have| {
            (have.x0, have.y0, have.w, have.k)
                == (
                    wanted.x0 as usize,
                    wanted.y0 as usize,
                    wanted.n as usize,
                    wanted.k as usize,
                )
        });
        if !((covers || same_window) && self.stamp == stamp) {
            if sync || self.region.is_none() {
                let image = render(world, wanted);
                self.install(wanted, stamp, image);
            } else {
                self.builder.request(world, wanted, stamp);
            }
        }
        if self.builder.busy() {
            ctx.request_repaint();
        }
        self.region.is_some()
    }
    fn install(&mut self, win: crate::cartography::fine::Window, stamp: u64, image: ColorImage) {
        self.texture
            .set_partial([self.material[0], 0], image, crate::materials::options());
        self.region = Some(Region {
            x0: win.x0 as usize,
            y0: win.y0 as usize,
            w: win.n as usize,
            h: win.n as usize,
            k: win.k as usize,
        });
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
}
