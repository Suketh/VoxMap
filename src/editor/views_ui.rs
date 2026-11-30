use super::*;
use crate::view::Bookmark;
use std::path::Path;

#[derive(Clone)]
pub(super) struct Capture {
    path: PathBuf,
    rect: Rect,
    pixels_per_point: f32,
    frame_size: [usize; 2],
    requested: std::time::Instant,
}
impl Capture {
    pub(super) fn new(path: PathBuf, rect: Rect, ctx: &egui::Context) -> Self {
        let pixels_per_point = ctx.pixels_per_point();
        let size = ctx.screen_rect().size() * pixels_per_point;
        Self {
            path,
            rect,
            pixels_per_point,
            frame_size: [size.x.round() as usize, size.y.round() as usize],
            requested: std::time::Instant::now(),
        }
    }
    pub(super) fn save(&self, image: &egui::ColorImage) -> project::Result<(u32, u32)> {
        let pixel = |v: f32| (v * self.pixels_per_point).round().max(0.) as usize;
        let (x0, y0, x1, y1) = (
            pixel(self.rect.left()),
            pixel(self.rect.top()),
            pixel(self.rect.right()),
            pixel(self.rect.bottom()),
        );
        if self.frame_size != image.size
            || x1 > image.size[0]
            || y1 > image.size[1]
            || x1 <= x0
            || y1 <= y0
        {
            return Err("Fönstret ändrade storlek. Exportera vyn igen.".into());
        }
        let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32);
        let buffer = image::RgbImage::from_fn(w, h, |x, y| {
            let c = image[(x0 + x as usize, y0 + y as usize)];
            image::Rgb([c.r(), c.g(), c.b()])
        });
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        buffer.write_to(file.as_file_mut(), image::ImageFormat::Png)?;
        file.as_file().sync_all()?;
        file.persist(&self.path)?;
        Ok((w, h))
    }
}

impl Editor {
    pub(super) fn views_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("Vyer", |ui| {
            let mut remove = None;
            let mut go = None;
            for (i, entry) in self.world.bookmarks.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(self.camera == entry.camera, &entry.name)
                        .clicked()
                    {
                        go = Some(entry.camera);
                        ui.close_menu();
                    }
                    if ui.small_button("×").on_hover_text("Ta bort vyn").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(camera) = go {
                self.finish();
                self.motion = None;
                self.camera = camera;
                self.fit = false;
            }
            if let Some(i) = remove {
                self.finish();
                let entry = self.world.bookmarks.remove(i);
                self.record(Command::Bookmark(i, entry, false));
                self.status = "Vyn togs bort.".into();
            }
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut self.bookmark_name)
                    .hint_text("Namn på ny vy")
                    .char_limit(48),
            );
            let name = self.bookmark_name.trim();
            let enabled = !name.is_empty()
                && self.world.bookmarks.len() < 32
                && !self.world.bookmarks.iter().any(|b| b.name == name);
            if ui
                .add_enabled(enabled, egui::Button::new("Spara kameraläge"))
                .clicked()
            {
                let entry = Bookmark {
                    name: name.to_owned(),
                    camera: Camera {
                        blend: 1.,
                        ..self.camera
                    },
                };
                self.finish();
                self.record(Command::Bookmark(
                    self.world.bookmarks.len(),
                    entry.clone(),
                    true,
                ));
                self.world.bookmarks.push(entry);
                self.bookmark_name.clear();
                self.status = "Kameraläget lades till i projektet.".into();
                ui.close_menu();
            }
            ui.separator();
            ui.checkbox(&mut self.export_names, "Ortnamn och områden i PNG");
            if ui.button("Exportera vy som PNG…").clicked() {
                ui.close_menu();
                self.finish();
                let mut dialog = rfd::FileDialog::new()
                    .add_filter("PNG", &["png"])
                    .set_file_name("Världsvy.png");
                if let Some(dir) = self.path.as_deref().and_then(Path::parent) {
                    dialog = dialog.set_directory(dir);
                }
                if let Some(path) = dialog.save_file() {
                    if !path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
                    {
                        self.status = "Välj ett filnamn som slutar med .png.".into();
                        return;
                    }
                    self.export_path = Some(path);
                    ui.ctx().request_repaint();
                }
            }
        });
    }
    pub(super) fn export_frame(&mut self, ctx: &egui::Context) -> bool {
        if self
            .capture_started
            .is_some_and(|t| t.elapsed().as_secs() > 10)
        {
            self.capture_started = None;
            self.status = "Grafikkortets bild uteblev. Exportera vyn igen.".into();
        }
        if self.export_path.is_none() && self.capture_started.is_none() {
            return false;
        }
        self.sync();
        let r = self.canvas.intersect(ctx.screen_rect());
        if !r.is_positive() {
            self.export_path = None;
            self.status = "Världsvyn måste vara synlig för att exporteras.".into();
            return false;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let painter = ui.painter_at(r);
                self.paint_world(&painter, r, ctx, true);
                if self.export_names {
                    let occupied = self.region_layer(&painter, r, true);
                    self.markers(&painter, r, true, occupied);
                }
            });
        // Glow reads the framebuffer on a later repaint. Keep drawing the clean scene
        // until the matching screenshot arrives so the editor overlays cannot leak in.
        if let Some(path) = self.export_path.take() {
            let data = Capture::new(path, r, ctx);
            self.capture_started = Some(data.requested);
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(data)));
        }
        ctx.request_repaint();
        true
    }
    pub(super) fn receive_export(&mut self, ctx: &egui::Context) {
        let result = ctx.input(|i| {
            i.events.iter().find_map(|event| {
                let egui::Event::Screenshot {
                    user_data, image, ..
                } = event
                else {
                    return None;
                };
                Some((
                    user_data.data.as_ref()?.downcast_ref::<Capture>()?.clone(),
                    image.clone(),
                ))
            })
        });
        if let Some((capture, image)) = result {
            if self.capture_started != Some(capture.requested) {
                return;
            }
            self.capture_started = None;
            self.status = match capture.save(&image) {
                Ok((w, h)) => format!("PNG sparad · {w} × {h} · {}", capture.path.display()),
                Err(e) => format!("Bilden kunde inte sparas. {e}"),
            };
        }
    }
}
