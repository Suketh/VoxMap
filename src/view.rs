use crate::world::{Area, World, MAX_HEIGHT, OCEAN};
use eframe::egui::{
    self, epaint::Mesh, pos2, vec2, Color32, ColorImage, Painter, Pos2, Rect, Stroke,
    TextureHandle, TextureOptions, Vec2,
};
use serde::{Deserialize, Serialize};

pub(crate) const TILT: f32 = 0.68;
/// The voxel view's original heading: turned 25° so two house walls show.
pub const SKEW: f32 = 25.;
fn default_turn() -> f32 {
    SKEW
}
fn one() -> f32 {
    1.
}
fn is_default_turn(turn: &f32) -> bool {
    *turn == SKEW
}
pub const SEA: Color32 = Color32::from_rgb(OCEAN[0], OCEAN[1], OCEAN[2]);

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Camera {
    pub center: [f32; 2],
    pub scale: f32,
    pub voxel: bool,
    /// Voxel view heading in degrees, clockwise on screen. 0 keeps north up.
    #[serde(default = "default_turn", skip_serializing_if = "is_default_turn")]
    pub turn: f32,
    /// How far the voxel view has tipped from the flat map: 0 = map, 1 = voxel view.
    #[serde(skip, default = "one")]
    pub blend: f32,
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Bookmark {
    pub name: String,
    pub camera: Camera,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            center: [0., 0.],
            scale: 1.,
            voxel: false,
            turn: SKEW,
            blend: 1.,
        }
    }
}
impl Camera {
    pub fn valid(self) -> bool {
        self.turn.is_finite()
            && (0.0..=1.0).contains(&self.blend)
            && self.center.into_iter().all(f32::is_finite)
            && (0.06..=crate::building::MAX_ZOOM).contains(&self.scale)
    }
    pub(crate) fn relief(self) -> f32 {
        (0.86 / self.scale.max(1.).powf(0.34)).max(0.25) * self.blend
    }
    /// Heading actually drawn, in degrees within (-180, 180], tipping back to 0 with `blend`.
    pub(crate) fn heading(self) -> f32 {
        let t = (self.turn + 180.).rem_euclid(360.) - 180.;
        let t = if t <= -180. { 180. } else { t };
        t * self.blend
    }
    /// (cos, sin) of the drawn heading.
    pub(crate) fn axes(self) -> (f32, f32) {
        let (s, c) = self.heading().to_radians().sin_cos();
        (c, s)
    }
    pub(crate) fn tilt(self) -> f32 {
        1. + (TILT - 1.) * self.blend
    }
    pub fn project(self, rect: Rect, x: f32, y: f32, z: f32) -> Pos2 {
        let (dx, dy) = (x - self.center[0], y - self.center[1]);
        let offset = if self.voxel {
            let (c, s) = self.axes();
            vec2(
                c * dx - s * dy,
                (s * dx + c * dy) * self.tilt() - z * self.relief(),
            )
        } else {
            vec2(dx, dy)
        };
        rect.center() + offset * self.scale
    }
    pub(crate) fn plane(self, rect: Rect, p: Pos2, z: f32) -> Pos2 {
        let v = (p - rect.center()) / self.scale;
        let d = if self.voxel {
            let (c, s) = self.axes();
            let depth = (v.y + z * self.relief()) / self.tilt();
            vec2(c * v.x + s * depth, -s * v.x + c * depth)
        } else {
            v
        };
        pos2(self.center[0], self.center[1]) + d
    }
    pub fn footprint(self, r: Rect) -> [Pos2; 4] {
        [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ]
        .map(|p| self.plane(r, p, 0.))
    }
    pub fn fit(&mut self, r: Rect, b: Area) {
        self.center = [(b.x0 + b.x1) as f32 * 0.5, (b.y0 + b.y1) as f32 * 0.5];
        let (w, h) = ((b.x1 - b.x0) as f32, (b.y1 - b.y0) as f32);
        let (w, h) = if self.voxel {
            let (c, s) = self.axes();
            let (c, s) = (c.abs(), s.abs());
            (
                c * w + s * h,
                (s * w + c * h) * self.tilt() + MAX_HEIGHT as f32 * self.blend,
            )
        } else {
            (w, h)
        };
        self.scale = (r.width() / w).min(r.height() / h) * 0.91;
    }
    pub fn clamp(&mut self, world: &World) {
        self.center[0] = self.center[0].clamp(0., world.base.level.w as f32);
        self.center[1] = self.center[1].clamp(0., world.base.level.h as f32);
        self.scale = self.scale.clamp(0.06, crate::building::MAX_ZOOM);
    }
    pub fn pin(&mut self, r: Rect, screen: Pos2, point: Pos2, z: f32) {
        let target = self.plane(r, screen, z);
        self.center[0] += point.x - target.x;
        self.center[1] += point.y - target.y;
    }
    pub fn pan(&mut self, r: Rect, delta: Vec2) {
        let p = self.plane(r, r.center() - delta, 0.);
        self.center = [p.x, p.y];
    }
    // Trace the displayed height field front to back. Crossings of vertical voxel faces
    // use the cell facing the camera, including at coarse overview resolutions.
    pub fn pick(self, r: Rect, screen: Pos2, world: &World) -> (Pos2, f32) {
        crate::terrain::pick(self, r, screen, world)
    }
    #[cfg(test)]
    pub fn toggle(&mut self, r: Rect, world: &World) {
        let (p, _) = self.pick(r, r.center(), world);
        self.voxel = !self.voxel;
        let z = self.display_height(p, world);
        self.pin(r, r.center(), p, z);
        self.clamp(world);
    }
    pub fn display_height(self, p: Pos2, world: &World) -> f32 {
        if !self.voxel {
            return 0.;
        }
        crate::terrain::height(self, p, world)
    }
}

/// Heading (radians, as in `firstperson::Walker`) of the direction the view looks into.
pub fn looking(cam: Camera) -> f32 {
    if cam.voxel {
        let (c, s) = cam.axes();
        (-c).atan2(-s)
    } else {
        -std::f32::consts::FRAC_PI_2
    }
}
// Make the minimap from the same premultiplied texels as the main map.
// Align dirty rectangles to complete 4x4 blocks, including odd-sized imports.
fn map_images(world: &World, area: Area) -> ([usize; 2], ColorImage, ColorImage) {
    let level = &world.levels[0];
    let (x0, y0) = (area.x0 / 4 * 4, area.y0 / 4 * 4);
    let (x1, y1) = (
        area.x1.next_multiple_of(4).min(level.w),
        area.y1.next_multiple_of(4).min(level.h),
    );
    let size = [x1 - x0, y1 - y0];
    let mut full = ColorImage {
        size,
        pixels: Vec::with_capacity(size[0] * size[1]),
    };
    for y in y0..y1 {
        for x in x0..x1 {
            full.pixels.push(crate::cartography::map_texel(
                world,
                level.cells[y * level.w + x],
                x,
                y,
            ));
        }
    }
    let small_size = size.map(|n| n.div_ceil(4));
    let mut small = ColorImage {
        size: small_size,
        pixels: Vec::with_capacity(small_size[0] * small_size[1]),
    };
    for y in (0..size[1]).step_by(4) {
        for x in (0..size[0]).step_by(4) {
            let mut sums = [0u16; 4];
            let end = [(x + 4).min(size[0]), (y + 4).min(size[1])];
            for row in y..end[1] {
                for p in &full.pixels[row * size[0] + x..row * size[0] + end[0]] {
                    for (sum, v) in sums.iter_mut().zip(p.to_array()) {
                        *sum += u16::from(v);
                    }
                }
            }
            let count = ((end[0] - x) * (end[1] - y)) as u16;
            let [r, g, b, a] = sums.map(|sum| ((sum + count / 2) / count) as u8);
            small
                .pixels
                .push(Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    ([x0, y0], full, small)
}
const MAP_FILTER: TextureOptions =
    TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
pub struct Atlas {
    pub original: Option<TextureHandle>,
    pub full: TextureHandle,
    pub small: TextureHandle,
    pub coast: TextureHandle,
    pub relief: TextureHandle,
}
impl Atlas {
    pub fn new(ctx: &egui::Context, world: &World) -> Self {
        let (_, full, small) = map_images(
            world,
            Area {
                x0: 0,
                y0: 0,
                x1: world.base.level.w,
                y1: world.base.level.h,
            },
        );
        let l = &world.levels[1];
        let all = Area {
            x0: 0,
            y0: 0,
            x1: l.w,
            y1: l.h,
        };
        Self {
            original: world.base.imported.as_ref().map(|m| {
                let src = &m.source.image;
                ctx.load_texture(
                    "Importerad kartbild",
                    ColorImage::from_rgba_unmultiplied(
                        [src.width() as usize, src.height() as usize],
                        src.as_raw(),
                    ),
                    TextureOptions::LINEAR,
                )
            }),
            full: ctx.load_texture("Terrängkarta", full, MAP_FILTER),
            small: ctx.load_texture("Översikt", small, MAP_FILTER),
            coast: ctx.load_texture(
                "Kustvatten",
                crate::cartography::coastal_water(l),
                TextureOptions::LINEAR,
            ),
            relief: ctx.load_texture(
                "Höjdrelief",
                crate::cartography::relief(l, all),
                TextureOptions::LINEAR,
            ),
        }
    }
    pub fn update(&mut self, world: &World, a: Area) {
        let l = &world.levels[1];
        let radius = crate::cartography::RELIEF_RADIUS;
        let area = Area {
            x0: (a.x0 / 2).saturating_sub(radius),
            y0: (a.y0 / 2).saturating_sub(radius),
            x1: (a.x1.div_ceil(2) + radius).min(l.w),
            y1: (a.y1.div_ceil(2) + radius).min(l.h),
        };
        self.relief.set_partial(
            [area.x0, area.y0],
            crate::cartography::relief(l, area),
            TextureOptions::LINEAR,
        );
        let (origin, full, small) = map_images(world, a);
        self.full.set_partial(origin, full, MAP_FILTER);
        self.small
            .set_partial(origin.map(|n| n / 4), small, MAP_FILTER);
        // The coastal distance field depends only on base coverage. Brush edits
        // update height, biome and lake status, so its original texture still applies.
    }
}
pub fn map(p: &Painter, rect: Rect, camera: Camera, world: &World, atlas: &Atlas) {
    let extent = vec2(world.base.level.w as f32, world.base.level.h as f32);
    let a = camera.project(rect, 0., 0., 0.);
    p.image(
        atlas.full.id(),
        Rect::from_min_size(a, extent * camera.scale),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
}
pub fn voxel_mesh(rect: Rect, camera: Camera, world: &World) -> Mesh {
    crate::terrain::mesh(rect, camera, world)
}

pub fn grid(p: &Painter, r: Rect, cam: Camera) {
    let unit = 2f32.powf((110. / cam.scale).log2().round());
    let mut b = Rect::NOTHING;
    for pt in cam.footprint(r) {
        b.extend_with(pt);
    }
    let ink = Stroke::new(0.7_f32, Color32::from_rgb(37, 63, 73));
    for i in (b.left() / unit).floor() as i32..=(b.right() / unit).ceil() as i32 {
        let x = i as f32 * unit;
        p.line_segment(
            [
                cam.project(r, x, b.top(), 0.),
                cam.project(r, x, b.bottom(), 0.),
            ],
            ink,
        );
    }
    for i in (b.top() / unit).floor() as i32..=(b.bottom() / unit).ceil() as i32 {
        let y = i as f32 * unit;
        p.line_segment(
            [
                cam.project(r, b.left(), y, 0.),
                cam.project(r, b.right(), y, 0.),
            ],
            ink,
        );
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;
    use crate::{
        import::{interpret, Source, Swatch, Terrain},
        sculpt::{Brush, Operation},
        world::Stroke,
    };
    use std::sync::Arc;

    #[test]
    fn map_and_minimap_rebuild_the_same_odd_sized_patches_after_paint_and_undo() {
        let grass = [136, 159, 98];
        let source = Arc::new(Source {
            name: "Skogsgräns".into(),
            original_size: [19, 19],
            image: image::RgbaImage::from_fn(19, 19, |x, _| {
                image::Rgba([
                    grass[0],
                    grass[1],
                    grass[2],
                    match x {
                        0 => 0,
                        1 => 128,
                        _ => 255,
                    },
                ])
            }),
        });
        let mut world = World::new(interpret(
            source,
            vec![Swatch {
                rgb: grass,
                terrain: Terrain::Plain,
            }],
        ));
        let all = Area {
            x0: 0,
            y0: 0,
            x1: 19,
            y1: 19,
        };
        let (_, before, before_small) = map_images(&world, all);
        assert_eq!(before.pixels[0], Color32::TRANSPARENT);
        assert_eq!(before.pixels[1].a(), 128);
        assert_eq!(before_small.size, [5, 5]);
        let mut stroke = Stroke::default();
        world.dab(
            &mut stroke,
            [17., 17.],
            Brush {
                radius: 2.,
                ..Default::default()
            },
            Operation::Biome(Some(Terrain::Forest)),
        );
        let change = world.finish(stroke).unwrap();
        let dirty = world.flush().unwrap();
        let (at, patch, mini_patch) = map_images(&world, dirty);
        let (_, complete, mini) = map_images(&world, all);
        assert_ne!(before.pixels, complete.pixels);
        assert_ne!(before_small.pixels, mini.pixels);
        assert!(at[0] > 0 && at[1] > 0);
        for (part, entire, origin) in [
            (&patch, &complete, at),
            (&mini_patch, &mini, at.map(|n| n / 4)),
        ] {
            for y in 0..part.size[1] {
                let start = (origin[1] + y) * entire.size[0] + origin[0];
                assert_eq!(
                    &part.pixels[y * part.size[0]..(y + 1) * part.size[0]],
                    &entire.pixels[start..start + part.size[0]]
                );
            }
        }
        world.replay(&change, false);
        world.flush();
        let (_, full, small) = map_images(&world, all);
        assert_eq!(before.pixels, full.pixels);
        assert_eq!(before_small.pixels, small.pixels);
    }
}
