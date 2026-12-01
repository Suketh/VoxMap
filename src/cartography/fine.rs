//! Det fina kartlagret för mellanzoomen.
//!
//! Den regionala kartbilden har en texel per kartruta. När en ruta blir flera
//! skärmpixlar stor syns kanterna som trappsteg. Det här lagret täcker bara det
//! synliga området, med 2–16 texlar per ruta, och drar gränserna mellan
//! marktyper som mjuka kurvor:
//!
//! 1. Små brusfläckar tar den omgivande marktypen (`speck_limit`).
//! 2. Varje texel röstar bilinjärt mellan de fyra närmaste rutornas marktyper,
//!    med en svag brusförskjutning så att kanten blir organisk.
//! 3. Färgen blandas bara mellan rutor av den vinnande marktypen, så ytorna
//!    behåller sin ton och kanten blir skarp. En tunn mörkare kontur följer
//!    gränsen, som på en målad karta.
use crate::{building::noise, import::Terrain, view::Camera, world::World};
use eframe::egui::{
    self, pos2, Color32, ColorImage, Painter, Pos2, Rect, TextureHandle, TextureOptions,
};

/// Fönstrets sida i texlar.
const SIDE: usize = 2048;
/// Lagret tonas in från denna skala, där en ruta är några pixlar stor.
const FROM: f32 = 2.2;
const FULL: f32 = 3.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Window {
    /// Övre vänstra rutan och antal rutor per sida.
    pub x0: i32,
    pub y0: i32,
    pub n: i32,
    /// Texlar per ruta.
    pub k: i32,
}
impl Window {
    /// Täcker fönstret de synliga rutorna `lo..hi`?
    pub fn covers(self, lo: Pos2, hi: Pos2) -> bool {
        lo.x >= self.x0 as f32
            && lo.y >= self.y0 as f32
            && hi.x <= (self.x0 + self.n) as f32
            && hi.y <= (self.y0 + self.n) as f32
    }
    /// Så många texlar per ruta som fönstret rymmer med marginal kring de
    /// synliga rutorna, men inte fler än skärmen visar.
    pub fn choose(lo: Pos2, hi: Pos2, scale: f32) -> Self {
        let span = (hi.x - lo.x).max(hi.y - lo.y).max(1.);
        let mut k = 16;
        while k > 2 && (span * 1.8 * k as f32 > SIDE as f32 || k as f32 > scale * 1.5) {
            k /= 2;
        }
        let n = (SIDE as i32) / k;
        let snap = (n / 8).max(1);
        let centre = pos2((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5);
        Self {
            x0: ((centre.x as i32 - n / 2).div_euclid(snap)) * snap,
            y0: ((centre.y as i32 - n / 2).div_euclid(snap)) * snap,
            n,
            k,
        }
    }
}

/// Bygger fönster i bakgrunden. Världen läses i anropet (parallellt); städning
/// och texlar görs i en egen tråd, medan det förra fönstret fortsätter visas.
#[derive(Default)]
pub(crate) struct Builder {
    pending: Option<(Window, u64, std::sync::mpsc::Receiver<ColorImage>)>,
}
impl Builder {
    /// Startar ett bygge om inte samma fönster redan är på gång.
    pub fn request(&mut self, w: &World, win: Window, key: u64) {
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.0 == win && p.1 == key)
        {
            return;
        }
        let raw = raw_tiles(w, win);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(texels(raw, win));
        });
        self.pending = Some((win, key, rx));
    }
    /// Ett färdigt fönster, om bygget är klart.
    pub fn poll(&mut self) -> Option<(Window, u64, ColorImage)> {
        let (win, key, rx) = self.pending.as_ref()?;
        match rx.try_recv() {
            Ok(image) => {
                let done = (*win, *key, image);
                self.pending = None;
                Some(done)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pending = None;
                None
            }
        }
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

#[derive(Default)]
pub struct FineMap {
    texture: Option<TextureHandle>,
    window: Option<(Window, u64)>,
    builder: Builder,
}

/// En ruta som det fina lagret ser den.
#[derive(Clone, Copy)]
struct Tile {
    class: u16,
    rgba: [f32; 4],
}

fn class_of(kind: Option<Terrain>, land: bool, lake: bool) -> u16 {
    let k = kind.map_or(255, |k| k as u16);
    k | (land as u16) << 8 | (lake as u16) << 9
}

/// Synlighet vid denna kamera: bara i den platta kartvyn, i mellanzoomen.
pub fn visibility(cam: Camera) -> f32 {
    if cam.voxel {
        return 0.;
    }
    ((cam.scale - FROM) / (FULL - FROM)).clamp(0., 1.)
}

impl FineMap {
    fn show(&mut self, ctx: &egui::Context, image: ColorImage) {
        match &mut self.texture {
            Some(t) => t.set(image, TextureOptions::LINEAR),
            None => {
                self.texture = Some(ctx.load_texture("Fin karta", image, TextureOptions::LINEAR))
            }
        }
    }
    /// Ritar lagret ovanpå den regionala kartbilden. `key` ändras när världen
    /// har redigerats, så att fönstret byggs om.
    pub fn paint(&mut self, p: &Painter, r: Rect, cam: Camera, w: &World, key: u64, sync: bool) {
        let alpha = visibility(cam);
        let ctx = p.ctx();
        if alpha <= 0.01 {
            return;
        }
        let (lo, hi) = (
            cam.plane(r, r.left_top(), 0.),
            cam.plane(r, r.right_bottom(), 0.),
        );
        let wanted = Window::choose(lo, hi, cam.scale);
        let fits =
            |(win, stamp): &(Window, u64)| *stamp == key && win.k == wanted.k && win.covers(lo, hi);
        if let Some((win, stamp, image)) = self.builder.poll() {
            self.show(ctx, image);
            self.window = Some((win, stamp));
        }
        if !self.window.as_ref().is_some_and(fits) {
            // The first window, and exported pictures, are built at once; later
            // ones in the background while the previous window stays up.
            if sync || self.texture.is_none() {
                let image = render(w, wanted);
                self.show(ctx, image);
                self.window = Some((wanted, key));
            } else {
                self.builder.request(w, wanted, key);
            }
        }
        if self.builder.busy() {
            ctx.request_repaint();
        }
        let Some((win, _)) = self.window else {
            return;
        };
        let Some(texture) = &self.texture else {
            return;
        };
        let a = cam.project(r, win.x0 as f32, win.y0 as f32, 0.);
        let b = cam.project(r, (win.x0 + win.n) as f32, (win.y0 + win.n) as f32, 0.);
        p.image(
            texture.id(),
            Rect::from_two_pos(a, b),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::from_white_alpha((alpha * 255.) as u8),
        );
    }
}

/// Rutorna i fönstret plus en ram, med brusrutor bortfiltrerade.
/// Rutorna i fönstret plus en ram på två rutor, som världen visar dem. Det här
/// är steget som läser världen; raderna delas på flera trådar.
fn raw_tiles(w: &World, win: Window) -> Vec<Tile> {
    let side = win.n + 4;
    let (mw, mh) = (w.base.level.w as i32, w.base.level.h as i32);
    let level = &w.levels[0];
    let mut raw = vec![
        Tile {
            class: 0,
            rgba: [0.; 4],
        };
        (side * side) as usize
    ];
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(16);
    let rows = (side as usize).div_ceil(threads);
    std::thread::scope(|scope| {
        for (band, chunk) in raw.chunks_mut(rows * side as usize).enumerate() {
            scope.spawn(move || {
                for (i, tile) in chunk.iter_mut().enumerate() {
                    let x = win.x0 - 2 + (i % side as usize) as i32;
                    let y = win.y0 - 2 + (band * rows + i / side as usize) as i32;
                    let (cx, cy) = (x.clamp(0, mw - 1) as usize, y.clamp(0, mh - 1) as usize);
                    let c = level.cells[cy * level.w + cx];
                    let inside = x >= 0 && y >= 0 && x < mw && y < mh;
                    let color = if inside {
                        crate::cartography::map_texel(w, c, cx, cy)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let kind = crate::cartography::texel_kind(w, c, cx, cy);
                    *tile = Tile {
                        class: class_of(kind, c.land() && inside, c.lake),
                        rgba: color.to_array().map(f32::from),
                    };
                }
            });
        }
    });
    raw
}

/// Städar rutorna (se modulens beskrivning) utan att läsa världen.
fn tidy(raw: Vec<Tile>, win: Window) -> (Vec<Tile>, i32) {
    let side = win.n + 4;
    // Brus i tolkningen: små sammanhängande fläckar tar den marktyp som
    // omger dem. Träd och skog får vara små (ett ensamt träd är avsiktligt),
    // öppen mark och vatten måste vara större för att räknas.
    let mut out = raw.clone();
    let mut seen = vec![false; raw.len()];
    let mut queue = Vec::new();
    let mut component = Vec::new();
    for start in 0..raw.len() {
        if seen[start] {
            continue;
        }
        let class = raw[start].class;
        component.clear();
        queue.clear();
        queue.push(start);
        seen[start] = true;
        let mut around: Vec<(u16, usize)> = Vec::new();
        while let Some(i) = queue.pop() {
            component.push(i);
            let (x, y) = (i as i32 % side, i as i32 / side);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= side || ny >= side {
                    continue;
                }
                let j = (ny * side + nx) as usize;
                if raw[j].class == class {
                    if !seen[j] {
                        seen[j] = true;
                        queue.push(j);
                    }
                } else {
                    around.push((raw[j].class, j));
                }
            }
        }
        if component.len() >= speck_limit(class) || around.is_empty() {
            continue;
        }
        // Den vanligaste grannen tar över, med sin egen ton.
        around.sort_by_key(|a| a.0);
        let mut best = (0, around[0]);
        let mut run = (0, around[0]);
        for &a in &around {
            if a.0 == run.1 .0 {
                run.0 += 1;
            } else {
                run = (1, a);
            }
            if run.0 > best.0 {
                best = run;
            }
        }
        let fill = raw[best.1 .1];
        for &i in &component {
            out[i] = fill;
        }
    }
    (out, side)
}

/// Hur många rutor en fläck av marktypen måste ha för att inte räknas som brus.
fn speck_limit(class: u16) -> usize {
    use Terrain::*;
    if class & 0x100 == 0 && class & 0x200 == 0 {
        return 3; // hav och kust ritas av kustlagret
    }
    match class & 0xff {
        k if k == Tree as u16 || k == Forest as u16 || k == Taiga as u16 || k == Jungle as u16 => 3,
        k if k == Mountain as u16 || k == Hill as u16 => 5,
        k if k == Lake as u16 || k == Water as u16 || k == River as u16 => 7,
        _ => 12,
    }
}

/// Bilinjärt värdebrus i 0..1.
fn value_noise(x: f32, y: f32, seed: i32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - ix as f32, y - iy as f32);
    let s = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (s(fx), s(fy));
    let h = |i: i32, j: i32| (noise(i.wrapping_add(seed), j) >> 8) as f32 / 16_777_215.;
    (h(ix, iy) * (1. - u) + h(ix + 1, iy) * u) * (1. - v)
        + (h(ix, iy + 1) * (1. - u) + h(ix + 1, iy + 1) * u) * v
}

pub(crate) fn render(w: &World, win: Window) -> ColorImage {
    texels(raw_tiles(w, win), win)
}

/// Allt efter att världen har lästs: städning och texlar. Körs i bakgrunden.
fn texels(raw: Vec<Tile>, win: Window) -> ColorImage {
    let (tiles, side) = tidy(raw, win);
    let k = win.k as usize;
    let size = win.n as usize * k;
    let mut pixels = vec![Color32::TRANSPARENT; size * size];
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(16);
    let rows = size.div_ceil(threads);
    std::thread::scope(|scope| {
        for (band, chunk) in pixels.chunks_mut(rows * size).enumerate() {
            let tiles = &tiles;
            scope.spawn(move || {
                for (i, px) in chunk.iter_mut().enumerate() {
                    let (tx, ty) = (i % size, band * rows + i / size);
                    // Läge i rutor, relativt fönstrets ram (2 rutor).
                    let gx = (tx as f32 + 0.5) / k as f32;
                    let gy = (ty as f32 + 0.5) / k as f32;
                    let (wx, wy) = (gx + win.x0 as f32, gy + win.y0 as f32);
                    // Organisk kant: förskjut provpunkten upp till en kvarts ruta, i långa vågor.
                    let jx = (value_noise(wx * 0.8, wy * 0.8, 101) - 0.5) * 0.5;
                    let jy = (value_noise(wx * 0.8, wy * 0.8, 707) - 0.5) * 0.5;
                    *px = grain(shade(tiles, side, gx + 2. + jx, gy + 2. + jy), wx, wy);
                }
            });
        }
    });
    ColorImage {
        size: [size, size],
        pixels,
    }
}

/// Ett svagt korn i två skalor, så att stora ytor inte blir platta.
fn grain(c: Color32, x: f32, y: f32) -> Color32 {
    let g = (value_noise(x * 3.1, y * 3.1, 31) - 0.5) * 0.09
        + (value_noise(x * 0.9, y * 0.9, 53) - 0.5) * 0.07;
    let f = 1. + g;
    let [r, gr, b, a] = c.to_array();
    let m = |v: u8| ((v as f32 * f).round() as u32).min(a as u32) as u8;
    Color32::from_rgba_premultiplied(m(r), m(gr), m(b), a)
}

/// Färgen i en punkt (i rutor, inklusive ramen).
fn shade(tiles: &[Tile], side: i32, x: f32, y: f32) -> Color32 {
    let (u, v) = (x - 0.5, y - 0.5);
    let (ix, iy) = (u.floor() as i32, v.floor() as i32);
    let (fx, fy) = (u - ix as f32, v - iy as f32);
    let corners = [
        (ix, iy, (1. - fx) * (1. - fy)),
        (ix + 1, iy, fx * (1. - fy)),
        (ix, iy + 1, (1. - fx) * fy),
        (ix + 1, iy + 1, fx * fy),
    ];
    let get = |x: i32, y: i32| tiles[(y.clamp(0, side - 1) * side + x.clamp(0, side - 1)) as usize];
    // Röster per marktyp.
    let mut votes: [(u16, f32); 4] = [(u16::MAX, 0.); 4];
    for &(cx, cy, wgt) in &corners {
        let c = get(cx, cy).class;
        if let Some(slot) = votes.iter_mut().find(|s| s.0 == c || s.0 == u16::MAX) {
            slot.0 = c;
            slot.1 += wgt;
        }
    }
    votes.sort_by(|a, b| b.1.total_cmp(&a.1));
    let winner = votes[0].0;
    let mut sum = [0f32; 4];
    let mut total = 0.;
    for &(cx, cy, wgt) in &corners {
        let t = get(cx, cy);
        if t.class == winner {
            for (s, v) in sum.iter_mut().zip(t.rgba) {
                *s += v * wgt;
            }
            total += wgt;
        }
    }
    let mut rgba = sum.map(|s| s / total.max(1e-6));
    // Kontur där två marktyper möts på land: mörkast mitt på gränsen.
    let second = votes[1];
    if second.0 != u16::MAX && second.1 > 0. && winner & 0x100 != 0 && second.0 & 0x100 != 0 {
        let margin = votes[0].1 - second.1;
        let ink = (1. - margin / 0.16).clamp(0., 1.) * 0.16;
        for c in &mut rgba[..3] {
            *c *= 1. - ink;
        }
    }
    let [r, g, b, a] = rgba.map(|c| c.round().clamp(0., 255.) as u8);
    Color32::from_rgba_premultiplied(r, g, b, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(class: u16, grey: f32) -> Tile {
        Tile {
            class,
            rgba: [grey, grey, grey, 255.],
        }
    }

    #[test]
    fn a_boundary_between_two_classes_is_crisp_and_keeps_each_tone() {
        // Vänster halva klass 1 (ljus), höger klass 2 (mörk).
        let side = 8;
        let tiles: Vec<Tile> = (0..side * side)
            .map(|i| {
                if i % side < 4 {
                    tile(0x101, 200.)
                } else {
                    tile(0x102, 60.)
                }
            })
            .collect();
        let left = shade(&tiles, side, 2.0, 4.);
        let right = shade(&tiles, side, 6.0, 4.);
        assert_eq!(left.r(), 200, "inne i en yta blandas inget");
        assert_eq!(right.r(), 60);
        // Strax vid gränsen: ingen grå mellanton, bara den mörkare konturen.
        let edge = shade(&tiles, side, 3.95, 4.);
        assert!(edge.r() > 150, "kanten tillhör en av ytorna ({})", edge.r());
    }

    #[test]
    fn a_window_built_in_the_background_matches_one_built_at_once() {
        let w = World::new(crate::world::Base::generated(4242));
        let win = Window {
            x0: 200,
            y0: 150,
            n: 256,
            k: 8,
        };
        let at_once = render(&w, win);
        let mut builder = Builder::default();
        builder.request(&w, win, 1);
        assert!(builder.busy());
        let started = std::time::Instant::now();
        let (done, key, image) = loop {
            if let Some(result) = builder.poll() {
                break result;
            }
            assert!(started.elapsed().as_secs() < 20, "the build finishes");
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!((done, key), (win, 1));
        assert!(!builder.busy());
        assert_eq!(image.pixels, at_once.pixels);
    }
}
