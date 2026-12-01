use super::{egui, project, Editor};
use crate::recovery::{self, Candidate, Session};
use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime},
};

const INTERVAL: Duration = Duration::from_secs(15);

struct Writer {
    revision: u64,
    handle: JoinHandle<Result<(), String>>,
}

pub(super) struct Recovery {
    root: PathBuf,
    session: Option<Arc<Session>>,
    writer: Option<Writer>,
    next_due: Option<Instant>,
    pub(super) completed: Option<u64>,
    pub(super) candidates: Vec<Candidate>,
    pub(super) restored_name: Option<String>,
    confirm_delete: Option<usize>,
    prompt_error: Option<String>,
}

fn local_root() -> io::Result<PathBuf> {
    #[cfg(windows)]
    let root = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let root = std::env::home_dir().map(|p| p.join("Library/Application Support"));
    #[cfg(not(any(windows, target_os = "macos")))]
    let root = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::home_dir().map(|p| p.join(".local/state")));
    root.filter(|p| p.is_absolute())
        .map(|p| p.join("VoxMap").join("recovery"))
        .ok_or_else(|| io::Error::other("Sökvägen till användarens lokala data saknas."))
}

fn local_time(time: SystemTime) -> String {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0))
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|| "Okänd tid".into())
}

impl Recovery {
    fn write(
        &mut self,
        ctx: &egui::Context,
        title: String,
        revision: u64,
        snapshot: project::Snapshot,
    ) -> io::Result<()> {
        if self.session.is_none() {
            self.session = Some(Arc::new(Session::create(&self.root)?));
        }
        let session = Arc::clone(self.session.as_ref().unwrap());
        let ctx = ctx.clone();
        let handle = std::thread::Builder::new()
            .name("voxmap-recovery".into())
            .spawn(move || {
                let result = session
                    .checkpoint(&title, |path| snapshot.save(path))
                    .map_err(|e| e.to_string());
                ctx.request_repaint();
                result
            })?;
        self.writer = Some(Writer { revision, handle });
        Ok(())
    }

    fn clear(&mut self) -> io::Result<()> {
        // A late write must finish before the project is discarded or marked clean.
        if let Some(writer) = self.writer.take() {
            let _ = writer.handle.join();
        }
        self.completed = None;
        self.next_due = None;
        self.restored_name = None;
        if let Some(session) = self.session.take() {
            session.clear()?;
        }
        Ok(())
    }
}

impl Editor {
    pub(crate) fn enable_local_recovery(&mut self) {
        if let Err(e) = local_root().and_then(|root| self.enable_recovery(&root)) {
            self.status = format!("Kunde inte starta automatisk återställning. {e}");
        }
    }

    pub(super) fn enable_recovery(&mut self, root: &Path) -> io::Result<()> {
        let candidates = recovery::scan(root)?;
        self.recovery = Some(Recovery {
            root: root.into(),
            candidates,
            session: None,
            writer: None,
            next_due: None,
            completed: None,
            restored_name: None,
            confirm_delete: None,
            prompt_error: None,
        });
        Ok(())
    }

    pub(super) fn clear_checkpoint(&mut self) {
        if let Some(recovery) = &mut self.recovery {
            if let Err(e) = recovery.clear() {
                self.status = format!("En tidigare återställningskopia kunde inte tas bort. {e}");
            }
        }
    }

    pub(super) fn recovery_tick(&mut self, ctx: &egui::Context, now: Instant) {
        let Some(recovery) = self.recovery.as_mut() else {
            return;
        };
        if self.revision == self.saved {
            if recovery.session.is_some() || recovery.next_due.is_some() {
                self.clear_checkpoint();
            }
            return;
        }
        if let Some(writer) = &recovery.writer {
            if !writer.handle.is_finished() {
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
            let writer = recovery.writer.take().unwrap();
            let result = writer
                .handle
                .join()
                .unwrap_or_else(|_| Err("Bakgrundstråden avbröts.".into()));
            match result {
                Ok(()) => recovery.completed = Some(writer.revision),
                Err(e) => self.status = format!("Kunde inte skriva återställningskopian. {e}"),
            }
        }
        if recovery.completed == Some(self.revision) {
            recovery.next_due = None;
            return;
        }
        let due = *recovery.next_due.get_or_insert(now + INTERVAL);
        if now < due {
            ctx.request_repaint_after(due - now);
            return;
        }
        if self.gesture.is_some() || self.build_drag.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }
        recovery.next_due = None;
        let title = self.map_title().to_owned();
        let snapshot = project::Snapshot::capture(&self.world, self.camera);
        let recovery = self.recovery.as_mut().unwrap();
        if let Err(e) = recovery.write(ctx, title, self.revision, snapshot) {
            self.status = format!("Kunde inte skriva återställningskopian. {e}");
            recovery.next_due = Some(now + INTERVAL);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }

    pub(super) fn postpone_recovery(&mut self) {
        if let Some(recovery) = &mut self.recovery {
            recovery.candidates.clear();
            recovery.confirm_delete = None;
            recovery.prompt_error = None;
        }
    }

    pub(super) fn restore_checkpoint(
        &mut self,
        ctx: &egui::Context,
        index: usize,
    ) -> project::Result<bool> {
        let recovery = self.recovery.as_mut().ok_or("Återställning är avstängd.")?;
        let candidate = recovery
            .candidates
            .get_mut(index)
            .ok_or("Arbetspasset saknas.")?;
        let (world, camera, time, fallback) = candidate.restore(self.world.base.clone())?;
        let title = candidate.name().to_owned();
        let session = recovery.candidates.remove(index).into_session();
        self.postpone_recovery();
        self.replace_world(ctx, world, camera, None);
        self.import_dialog = None;
        self.serial += 1;
        self.revision = self.serial;
        let recovery = self.recovery.as_mut().unwrap();
        recovery.completed = Some(self.revision);
        recovery.session = Some(Arc::new(session));
        recovery.restored_name = Some(title);
        self.status = if fallback {
            format!("Den senaste kopian var skadad. Återställde kopian från {}. Spara den som en egen karta.", local_time(time))
        } else {
            format!(
                "Återställde kopian från {}. Spara den som en egen karta.",
                local_time(time)
            )
        };
        Ok(fallback)
    }

    pub(super) fn recovery_prompt(&mut self, ctx: &egui::Context) -> bool {
        let Some(recovery) = self.recovery.as_mut().filter(|r| !r.candidates.is_empty()) else {
            return false;
        };
        let mut open = None;
        let mut delete = None;
        let mut later = false;
        egui::CentralPanel::default().show(ctx, |_| {});
        egui::Modal::new(egui::Id::new("projektaterstallning")).show(ctx, |ui| {
            ui.set_width(440.);
            ui.heading("Återställ osparat arbete");
            ui.label("Välj en karta från ett avbrutet arbetspass. Den öppnas som en kopia.");
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(280.)
                .show(ui, |ui| {
                    for (i, candidate) in recovery.candidates.iter().enumerate() {
                        ui.strong(candidate.name());
                        ui.label(local_time(candidate.saved_at()));
                        ui.horizontal(|ui| {
                            if recovery.confirm_delete == Some(i) {
                                if ui.button("Ta bort kopian permanent").clicked() {
                                    delete = Some(i);
                                }
                                if ui.button("Avbryt").clicked() {
                                    recovery.confirm_delete = None;
                                }
                            } else {
                                if ui.button("Öppna som kopia").clicked() {
                                    open = Some(i);
                                }
                                if ui.button("Ta bort…").clicked() {
                                    recovery.confirm_delete = Some(i);
                                }
                            }
                        });
                        ui.separator();
                    }
                });
            if let Some(reason) = &recovery.prompt_error {
                ui.colored_label(super::GOLD, reason);
            }
            later = ui.button("Påminn nästa gång").clicked();
        });
        if let Some(i) = delete {
            match recovery.candidates[i].clear() {
                Ok(()) => {
                    recovery.candidates.remove(i);
                    recovery.confirm_delete = None;
                    recovery.prompt_error = None;
                }
                Err(e) => recovery.prompt_error = Some(format!("Kunde inte ta bort kopian. {e}")),
            }
        } else if let Some(i) = open {
            if let Err(e) = self.restore_checkpoint(ctx, i) {
                self.recovery.as_mut().unwrap().prompt_error =
                    Some(format!("Kunde inte läsa kartan. {e}"));
            }
        } else if later {
            self.postpone_recovery();
        }
        if open.is_some() || delete.is_some() || later {
            ctx.request_repaint();
        }
        true
    }
}
