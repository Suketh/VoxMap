use super::*;
use crate::import::{self, Source, Swatch, Terrain};
use std::sync::mpsc::{self, Receiver, TryRecvError};

type Job = Receiver<Result<Arc<Base>, String>>;
pub(super) struct ImportDialog {
    pending: Option<Job>,
    base: Option<Arc<Base>>,
    images: Option<[egui::TextureHandle; 2]>,
    selected: Terrain,
    error: Option<String>,
}

fn worker(
    ctx: &egui::Context,
    f: impl FnOnce() -> Result<Arc<Base>, String> + Send + 'static,
) -> Job {
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _ = tx.send(f());
        ctx.request_repaint();
    });
    rx
}

impl ImportDialog {
    pub(super) fn open(ctx: &egui::Context, path: PathBuf) -> Self {
        Self {
            pending: Some(worker(ctx, move || {
                let source = import::read(&path).map_err(|e| e.to_string())?;
                Ok(import::interpret(source, vec![]))
            })),
            base: None,
            images: None,
            error: None,
            selected: Terrain::Water,
        }
    }
    pub(super) fn open_bytes(
        ctx: &egui::Context,
        name: &'static str,
        bytes: &'static [u8],
    ) -> Self {
        Self {
            pending: Some(worker(ctx, move || {
                let source = import::read_bytes(name, bytes).map_err(|e| e.to_string())?;
                Ok(import::interpret(source, vec![]))
            })),
            base: None,
            images: None,
            error: None,
            selected: Terrain::Water,
        }
    }
    fn preview(&mut self, ctx: &egui::Context, base: Arc<Base>) {
        let m = base.imported.as_ref().unwrap();
        let src = &m.source.image;
        let scale = (460. / src.width().max(src.height()) as f32).min(1.);
        let w = (src.width() as f32 * scale).round().max(1.) as usize;
        let h = (src.height() as f32 * scale).round().max(1.) as usize;
        let mut original = Vec::with_capacity(w * h);
        let mut terrain = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = (
                    (2 * x + 1) * src.width() as usize / (2 * w),
                    (2 * y + 1) * src.height() as usize / (2 * h),
                );
                let [r, g, b, a] = src.get_pixel(sx as u32, sy as u32).0;
                original.push(Color32::from_rgba_unmultiplied(r, g, b, a));
                let [r, g, b] = m.terrain[sy * src.width() as usize + sx].color();
                terrain.push(Color32::from_rgb(r, g, b));
            }
        }
        self.images = Some([("Kartbild", original), ("Terrängtolkning", terrain)].map(
            |(name, pixels)| {
                ctx.load_texture(
                    name,
                    egui::ColorImage {
                        size: [w, h],
                        pixels,
                    },
                    egui::TextureOptions::LINEAR,
                )
            },
        ));
        self.base = Some(base);
    }
    fn revise(&mut self, ctx: &egui::Context, source: Arc<Source>, swatches: Vec<Swatch>) {
        self.pending = Some(worker(ctx, move || Ok(import::interpret(source, swatches))));
    }
    fn preview_images(
        ui: &mut Ui,
        images: &[egui::TextureHandle; 2],
        source: &Source,
    ) -> Option<[u8; 3]> {
        let viewport = ui.ctx().screen_rect();
        let width = ((viewport.width() - 85.) * 0.5).clamp(95., 385.);
        let ratio = source.image.width() as f32 / source.image.height() as f32;
        let height = (width / ratio).min(viewport.height() * 0.39);
        let size = vec2((height * ratio).max(1.), height.max(1.));
        ui.set_max_width((size.x * 2. + 10.).max(460.).min(viewport.width() - 40.));
        let mut picked = None;
        ui.horizontal(|ui| {
            for (i, title) in ["Kartbild", "Tolkad terräng"].iter().enumerate() {
                ui.vertical(|ui| {
                    ui.strong(*title);
                    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                    ui.painter().rect_filled(rect, 0., view::SEA);
                    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
                    ui.painter().image(images[i].id(), rect, uv, Color32::WHITE);
                    if i != 0 || !response.clicked() {
                        return;
                    }
                    if let Some(p) = response.interact_pointer_pos() {
                        let (w, h) = source.image.dimensions();
                        let x = (((p.x - rect.left()) / rect.width() * w as f32) as u32).min(w - 1);
                        let y = (((p.y - rect.top()) / rect.height() * h as f32) as u32).min(h - 1);
                        let [r, g, b, a] = source.image.get_pixel(x, y).0;
                        if a >= 80 {
                            picked = Some([r, g, b]);
                        }
                    }
                });
            }
        });
        picked
    }

    fn settings(
        ui: &mut Ui,
        selected: &mut Terrain,
        count: usize,
        present: &[Terrain],
        atlas: egui::TextureId,
    ) -> bool {
        ui.horizontal_wrapped(|ui| {
            for &kind in present {
                let [r, g, b] = kind.color();
                ui.horizontal(|ui| {
                    let (swatch, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                    ui.painter()
                        .rect_filled(swatch, 2., Color32::from_rgb(r, g, b));
                    ui.label(kind.label());
                });
            }
        });
        ui.separator();
        ui.label("Har en kartfärg tolkats fel? Välj terrängtyp och klicka på färgen i kartbilden.");
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("terrangprov")
                .selected_text(selected.label())
                .show_ui(ui, |ui| {
                    for kind in std::iter::once(Terrain::Water).chain(Terrain::LEGEND) {
                        use crate::materials::Surface;
                        let texture = match kind {
                            Terrain::Jungle => Surface::Tropical,
                            Terrain::Taiga => Surface::Needles,
                            Terrain::Tree | Terrain::Forest => Surface::Leaves,
                            Terrain::Fire => Surface::Lava,
                            _ => Surface::for_terrain(kind),
                        };
                        if texture.sample_button(
                            ui,
                            atlas,
                            kind.color(),
                            kind.label(),
                            *selected == kind,
                        ) {
                            *selected = kind;
                            ui.close_menu();
                        }
                    }
                });
            let undo = ui
                .add_enabled(count > 0, egui::Button::new("Ångra färgprov"))
                .clicked();
            ui.small(format!("{count} / 32 färgprov"));
            undo
        })
        .inner
    }
    fn show(&mut self, ctx: &egui::Context, atlas: egui::TextureId) -> (bool, Option<Arc<Base>>) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok(base) => self.preview(ctx, base),
                        Err(e) => self.error = Some(e),
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.error = Some("Importen avbröts.".into());
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let mut cancel = false;
        let mut apply = None;
        let mut correction = None;
        let response = egui::Modal::new(egui::Id::new("kartbild_import")).show(ctx, |ui| {
            ui.heading("Importera kartbild");
            if let Some(error) = &self.error {
                ui.label(error);
            }
            if let (Some(base), Some(images)) = (&self.base, &self.images) {
                let imported = base.imported.as_ref().unwrap();
                let source = &imported.source;
                let [ow, oh] = source.original_size;
                ui.label(format!(
                    "{}  ·  {ow} × {oh} pixlar  ·  {} × {} terrängrutor",
                    source.name, base.level.w, base.level.h
                ));
                let picked = Self::preview_images(ui, images, source);
                let count = imported.swatches.len();
                let undo = ui
                    .add_enabled_ui(self.pending.is_none(), |ui| {
                        Self::settings(ui, &mut self.selected, count, &imported.present, atlas)
                    })
                    .inner;
                if undo {
                    let mut swatches = imported.swatches.clone();
                    swatches.pop();
                    correction = Some((source.clone(), swatches));
                } else if let Some(rgb) = picked.filter(|_| count < 32 && self.pending.is_none()) {
                    let mut swatches = imported.swatches.clone();
                    swatches.push(Swatch {
                        rgb,
                        terrain: self.selected,
                    });
                    correction = Some((source.clone(), swatches));
                }
            }
            if self.pending.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Tolkar kartbilden…");
                });
            }
            ui.horizontal(|ui| {
                let ready = self.base.is_some() && self.pending.is_none() && correction.is_none();
                if ui
                    .add_enabled(ready, egui::Button::new("Skapa voxelkarta"))
                    .clicked()
                {
                    apply = self.base.clone();
                }
                if ui.button("Avbryt").clicked() {
                    cancel = true;
                }
            });
        });
        if let Some((source, swatches)) = correction {
            self.revise(ctx, source, swatches);
        }
        (cancel || response.should_close(), apply)
    }
}

impl Editor {
    pub(super) fn pick_image(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Kartbilder", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            self.new_seed = None;
            self.finish();
            self.import_dialog = Some(ImportDialog::open(ctx, path));
        }
    }
    pub(super) fn import_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.import_dialog else {
            return;
        };
        let (cancel, apply) = dialog.show(ctx, self.materials.id());
        if let Some(base) = apply {
            if self.may_leave() {
                let status = format!(
                    "{} · importerad voxelkarta",
                    base.imported.as_ref().unwrap().source.name
                );
                self.replace_world(
                    ctx,
                    World::new(base),
                    Camera {
                        voxel: true,
                        ..Camera::default()
                    },
                    None,
                );
                self.fit = true;
                self.serial += 1;
                self.revision = self.serial;
                self.status = status;
                self.import_dialog = None;
            }
        } else if cancel {
            self.import_dialog = None;
        }
    }
}
