use crate::{
    project,
    view::Camera,
    world::{Base, World},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

const LOCK: &str = "session.lock";
const MAP: &str = "world.voxmap";
const INFO: &str = "info.json";
const SESSION: &str = "session-";
const PARTIAL: &str = ".writing-";

#[derive(Deserialize, Serialize)]
struct Info {
    name: String,
    saved_at: SystemTime,
}

pub(crate) struct Session {
    dir: PathBuf,
    lock: Option<File>,
    // After a fallback this can be older than the highest published number.
    last_good: Mutex<Option<u64>>,
}

pub(crate) struct Candidate {
    session: Session,
    info: Info,
}

fn point(dir: &Path, generation: u64) -> PathBuf {
    dir.join(format!("point-{generation}"))
}

fn generations(dir: &Path) -> io::Result<Vec<u64>> {
    let mut list = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Some(n) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.strip_prefix("point-"))
                .and_then(|s| s.parse::<u64>().ok())
            {
                list.push(n);
            }
        }
    }
    list.sort_unstable_by(|a, b| b.cmp(a));
    Ok(list)
}

fn read_info(dir: &Path) -> io::Result<Info> {
    Ok(serde_json::from_reader(File::open(dir.join(INFO))?)?)
}

fn info_from_map(dir: &Path, name: Option<&str>) -> Info {
    Info {
        name: name.unwrap_or("Okänd värld").into(),
        saved_at: fs::metadata(dir.join(MAP))
            .and_then(|m| m.modified())
            .unwrap_or(UNIX_EPOCH),
    }
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

impl Session {
    pub(crate) fn create(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        let dir = tempfile::Builder::new().prefix(SESSION).tempdir_in(root)?;
        let lock = File::create_new(dir.path().join(LOCK))?;
        lock.lock()?;
        // Scanners may now acquire the lock when this process exits, even before its first save.
        lock.set_len(1)?;
        Ok(Self {
            dir: dir.keep(),
            lock: Some(lock),
            last_good: Mutex::new(None),
        })
    }

    pub(crate) fn checkpoint(
        &self,
        name: &str,
        write: impl FnOnce(&Path) -> project::Result<()>,
    ) -> project::Result<()> {
        let mut last_good = self.last_good.lock().unwrap_or_else(|e| e.into_inner());
        let points = generations(&self.dir)?;
        let generation = points
            .first()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("För många återställningspunkter i samma arbetspass.")?;
        let temp = tempfile::Builder::new()
            .prefix(PARTIAL)
            .tempdir_in(&self.dir)?;
        write(&temp.path().join(MAP))?;
        let info = File::create_new(temp.path().join(INFO))?;
        serde_json::to_writer(
            &info,
            &Info {
                name: name.into(),
                saved_at: SystemTime::now(),
            },
        )?;
        info.sync_all()?;
        drop(info);
        #[cfg(unix)]
        sync_directory(temp.path())?;

        // Publishing the directory makes the matching map, name and time visible together.
        fs::rename(temp.path(), point(&self.dir, generation))?;
        let _ = temp.keep();
        #[cfg(unix)]
        sync_directory(&self.dir)?;
        let previous_good = last_good.replace(generation);
        for older in points {
            if Some(older) != previous_good {
                // Publication succeeded even if old files must be pruned on the next save.
                let _ = fs::remove_dir_all(point(&self.dir, older));
            }
        }
        Ok(())
    }

    pub(crate) fn clear(&self) -> io::Result<()> {
        let mut last_good = self.last_good.lock().unwrap_or_else(|e| e.into_inner());
        // Remove the newest last so an interrupted discard still offers the best copy.
        for n in generations(&self.dir)?.into_iter().rev() {
            fs::remove_dir_all(point(&self.dir, n))?;
        }
        *last_good = None;
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !generations(&self.dir).is_ok_and(|points| points.is_empty()) {
            return;
        }
        clean_staging(&self.dir);
        drop(self.lock.take());
        let _ = fs::remove_file(self.dir.join(LOCK));
        let _ = fs::remove_dir(&self.dir);
    }
}

// Run only with exclusive ownership. A killed writer can leave a large staged map behind.
fn clean_staging(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with(PARTIAL)
                && entry.file_type().is_ok_and(|t| t.is_dir())
            {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
}

pub(crate) fn scan(root: &Path) -> io::Result<Vec<Candidate>> {
    let entries = match fs::read_dir(root) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        result => result?,
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !entry.file_name().to_string_lossy().starts_with(SESSION)
            || !entry.file_type().is_ok_and(|ty| ty.is_dir())
        {
            continue;
        }
        let dir = entry.path();
        let Some(candidate) = inspect(&dir).or_else(|e| match e.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied => Ok(None),
            _ => Err(e),
        })?
        else {
            continue;
        };
        found.push(candidate);
    }
    found.sort_unstable_by_key(|c| std::cmp::Reverse(c.saved_at()));
    Ok(found)
}

fn inspect(dir: &Path) -> io::Result<Option<Candidate>> {
    let file = File::options()
        .read(true)
        .write(true)
        .open(dir.join(LOCK))?;
    if file.metadata()?.len() == 0 {
        return Ok(None);
    }
    match file.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => return Ok(None),
        Err(fs::TryLockError::Error(e)) => return Err(e),
    }
    let session = Session {
        dir: dir.to_owned(),
        lock: Some(file),
        last_good: Mutex::new(None),
    };
    clean_staging(dir);
    let points = generations(dir)?;
    let Some(&newest) = points.first() else {
        return Ok(None);
    };
    let info = points
        .iter()
        .find_map(|&n| read_info(&point(dir, n)).ok())
        .unwrap_or_else(|| info_from_map(&point(dir, newest), None));
    Ok(Some(Candidate { session, info }))
}

impl Candidate {
    pub(crate) fn name(&self) -> &str {
        &self.info.name
    }
    pub(crate) fn saved_at(&self) -> SystemTime {
        self.info.saved_at
    }
    pub(crate) fn restore(
        &mut self,
        base: Arc<Base>,
    ) -> project::Result<(World, Camera, SystemTime, bool)> {
        let mut last_good = self
            .session
            .last_good
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let points = generations(&self.session.dir)?;
        let newest = points.first().copied();
        let mut choices: Vec<_> = points
            .into_iter()
            .map(|n| {
                let dir = point(&self.session.dir, n);
                let info = read_info(&dir).ok();
                (n, dir, info)
            })
            .collect();
        // Prefer complete generations. If all descriptions are damaged, salvage any readable map.
        choices.sort_by_key(|(_, _, info)| info.is_none());
        let mut first_error = None;
        for (n, dir, info) in choices {
            match project::load(&dir.join(MAP), base.clone()) {
                Ok((world, cam)) => {
                    *last_good = Some(n);
                    self.info = info.unwrap_or_else(|| info_from_map(&dir, world.name.as_deref()));
                    return Ok((world, cam, self.info.saved_at, Some(n) != newest));
                }
                Err(err) if first_error.is_none() => first_error = Some(err),
                Err(_) => {}
            }
        }
        Err(first_error.unwrap_or_else(|| "Återställningspunkten saknas.".into()))
    }
    pub(crate) fn into_session(self) -> Session {
        self.session
    }
    pub(crate) fn clear(&self) -> io::Result<()> {
        self.session.clear()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_removes_abandoned_first_write_only_after_the_session_is_unlocked() {
        let root = tempfile::tempdir().unwrap();
        let mut session = Session::create(root.path()).unwrap();
        let partial = session.dir.join(".writing-interrupted");
        fs::create_dir(&partial).unwrap();
        fs::write(partial.join(MAP), b"avbruten").unwrap();
        assert!(scan(root.path()).unwrap().is_empty());
        assert!(partial.exists());

        drop(session.lock.take()); // Simulate process exit without cleanup.
        assert!(scan(root.path()).unwrap().is_empty());
        assert!(!session.dir.exists());
        // A scanner must leave a freshly created lock alone until its owner has locked it.
        let starting = root.path().join("session-starting");
        fs::create_dir(&starting).unwrap();
        File::create_new(starting.join(LOCK)).unwrap();
        assert!(scan(root.path()).unwrap().is_empty());
        assert!(starting.join(LOCK).exists());
    }

    #[test]
    fn only_complete_inactive_checkpoints_are_discoverable() {
        let root = tempfile::tempdir().unwrap();
        let session = Session::create(root.path()).unwrap();
        let dir = session.dir.clone();
        let original = root.path().join("Mitt projekt.voxmap");
        fs::write(&original, b"manuell karta").unwrap();

        session
            .checkpoint("Ett", |path| Ok(fs::write(path, b"1")?))
            .unwrap();
        let failed = session.checkpoint("Avbruten", |path| {
            fs::write(path, b"delvis")?;
            Err("skrivfel".into())
        });
        assert!(failed.is_err());
        assert_eq!(generations(&dir).unwrap(), [1]);
        assert!(scan(root.path()).unwrap().is_empty());

        for n in 2..=3 {
            session
                .checkpoint(&format!("Ort {n}"), |p| Ok(fs::write(p, [n])?))
                .unwrap();
        }
        assert_eq!(generations(&dir).unwrap(), [3, 2]);
        drop(session);

        let selected = scan(root.path()).unwrap().pop().unwrap();
        assert_eq!(selected.name(), "Ort 3");
        assert!(scan(root.path()).unwrap().is_empty());
        drop(selected); // "Senare" keeps the checkpoint discoverable.
        let selected = scan(root.path()).unwrap().pop().unwrap();
        assert_eq!(selected.name(), "Ort 3");
        selected.clear().unwrap();
        drop(selected);

        assert!(!dir.exists());
        assert_eq!(fs::read(original).unwrap(), b"manuell karta");
    }

    #[test]
    fn recovered_generation_survives_the_next_failed_or_corrupt_checkpoint() {
        let root = tempfile::tempdir().unwrap();
        let session = Session::create(root.path()).unwrap();
        let (world, cam) = crate::reference_map::build();
        let dir = session.dir.clone();
        session
            .checkpoint("Tidigare by", |p| project::save(p, &world, cam))
            .unwrap();
        let good_time = read_info(&point(&dir, 1)).unwrap().saved_at;
        session
            .checkpoint("Trasig beskrivning", |p| project::save(p, &world, cam))
            .unwrap();
        fs::write(point(&dir, 2).join(INFO), b"avbruten").unwrap();
        drop(session);

        let mut candidate = scan(root.path()).unwrap().pop().unwrap();
        assert_eq!(candidate.name(), "Tidigare by");
        let (restored, camera, time, fallback) = candidate.restore(world.base.clone()).unwrap();
        assert!(fallback);
        assert_eq!(time, good_time);
        assert_eq!(camera, cam);
        assert_eq!(restored.houses, world.houses);
        let resumed = candidate.into_session();
        assert!(resumed
            .checkpoint("Fel", |_| Err("full disk".into()))
            .is_err());
        resumed
            .checkpoint("Ny punkt", |p| project::save(p, &world, cam))
            .unwrap();
        assert_eq!(generations(&dir).unwrap(), [3, 1]);
        fs::write(point(&dir, 3).join(MAP), b"skadad karta").unwrap();
        drop(resumed);

        let mut candidate = scan(root.path()).unwrap().pop().unwrap();
        assert_eq!(candidate.name(), "Ny punkt");
        let (_, _, time, fallback) = candidate.restore(world.base.clone()).unwrap();
        assert!(fallback);
        assert_eq!(time, good_time);
        assert_eq!(candidate.name(), "Tidigare by");
        fs::write(point(&dir, 1).join(MAP), b"skadad karta").unwrap();
        assert!(candidate.restore(world.base.clone()).is_err());
        drop(candidate);
        let mut candidate = scan(root.path()).unwrap().pop().unwrap();

        // Even a lone intact map should be recoverable when all descriptions are lost.
        fs::remove_file(point(&dir, 1).join(INFO)).unwrap();
        fs::remove_file(point(&dir, 3).join(INFO)).unwrap();
        let path = point(&dir, 1).join(MAP);
        project::save(&path, &world, cam).unwrap();
        let (_, _, time, fallback) = candidate.restore(world.base.clone()).unwrap();
        assert!(fallback);
        assert_eq!(time, fs::metadata(path).unwrap().modified().unwrap());
    }

    #[test]
    fn clearing_one_session_preserves_other_sessions() {
        let root = tempfile::tempdir().unwrap();
        let first = Session::create(root.path()).unwrap();
        let second = Session::create(root.path()).unwrap();
        first
            .checkpoint("Första", |p| Ok(fs::write(p, b"a")?))
            .unwrap();
        second
            .checkpoint("Andra", |p| Ok(fs::write(p, b"b")?))
            .unwrap();
        assert!(scan(root.path()).unwrap().is_empty());
        drop(second);
        let second = scan(root.path()).unwrap().pop().unwrap();
        first.clear().unwrap();
        drop(first);
        assert_eq!(second.name(), "Andra");
        drop(second);
        assert_eq!(scan(root.path()).unwrap().len(), 1);
    }
}
