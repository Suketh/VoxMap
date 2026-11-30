use crate::world::{Area, Cell, Level, World, MAX_HEIGHT, OCEAN};
use eframe::egui::{
    self, epaint::Mesh, pos2, vec2, Color32, ColorImage, Painter, Pos2, Rect, Stroke,
    TextureHandle, TextureOptions, Vec2,
};
use serde::{Deserialize, Serialize};

const TILT: f32 = 0.68;
/// The voxel view's original heading: turned 25° so two house walls show.
pub const SKEW: f32 = 25.;
fn default_turn() -> f32 {
    SKEW
}
fn one() -> f32 {
    1.
}
pub const SEA: Color32 = Color32::from_rgb(OCEAN[0], OCEAN[1], OCEAN[2]);

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Camera {
    pub center: [f32; 2],
    pub scale: f32,
    pub voxel: bool,
    /// Voxel view heading in degrees, clockwise on screen. 0 keeps north up.
    #[serde(default = "default_turn")]
    pub turn: f32,
    /// How far the voxel view has tipped from the flat map: 0 = map, 1 = voxel view.
    #[serde(skip, default = "one")]
    pub blend: f32,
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
fn color(c: Cell) -> Color32 {
    Color32::from_rgba_unmultiplied(c.rgb[0], c.rgb[1], c.rgb[2], c.coverage)
}
fn image_area(level: &Level, area: Area) -> ColorImage {
    let mut pixels = Vec::with_capacity((area.x1 - area.x0) * (area.y1 - area.y0));
    for y in area.y0..area.y1 {
        pixels.extend(
            level.cells[y * level.w + area.x0..y * level.w + area.x1]
                .iter()
                .map(|&c| color(c)),
        );
    }
    ColorImage {
        size: [area.x1 - area.x0, area.y1 - area.y0],
        pixels,
    }
}
pub struct Atlas {
    pub original: Option<TextureHandle>,
    pub full: TextureHandle,
    pub small: TextureHandle,
    pub coast: TextureHandle,
    pub relief: TextureHandle,
}
impl Atlas {
    pub fn new(ctx: &egui::Context, world: &World) -> Self {
        let load = |n: usize, name: &str| {
            let l = &world.levels[n];
            ctx.load_texture(
                name,
                image_area(
                    l,
                    Area {
                        x0: 0,
                        y0: 0,
                        x1: l.w,
                        y1: l.h,
                    },
                ),
                TextureOptions::LINEAR,
            )
        };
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
            full: load(0, "Bellaria"),
            small: load(2, "Översikt"),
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
        self.full.set_partial(
            [a.x0, a.y0],
            image_area(&world.levels[0], a),
            TextureOptions::LINEAR,
        );
        let b = Area {
            x0: a.x0 / 4,
            y0: a.y0 / 4,
            x1: a.x1.div_ceil(4),
            y1: a.y1.div_ceil(4),
        };
        self.small.set_partial(
            [b.x0, b.y0],
            image_area(&world.levels[2], b),
            TextureOptions::LINEAR,
        );
        self.coast
            .set(crate::cartography::coastal_water(l), TextureOptions::LINEAR);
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
pub fn voxel_mesh(
    rect: Rect,
    camera: Camera,
    world: &World,
    paint: &crate::drape::Mapping,
) -> Mesh {
    crate::terrain::mesh(rect, camera, world, paint)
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
