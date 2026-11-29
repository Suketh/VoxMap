use crate::{
    building::{Column, Construction, Plan},
    view::Camera,
    world::{Base, Edit, Village, World, MAX_HEIGHT},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    error::Error,
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
    sync::Arc,
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SOURCE: &str = "Bellaria-sammansatt/4/v1";

#[derive(Serialize, Deserialize)]
struct Project {
    version: u32,
    source: String,
    size: [usize; 2],
    camera: Camera,
    edits: BTreeMap<usize, Edit>,
    villages: Vec<Village>,
    #[serde(default)]
    construction: Packed,
    #[serde(default)]
    houses: Vec<crate::houses::House>,
    #[serde(default)]
    seed: Option<u32>,
}
#[derive(Default, Serialize, Deserialize)]
struct Packed {
    palette: Vec<Column>,
    // Row, first x coordinate, run length, palette index.
    runs: Vec<(i32, i32, i32, usize)>,
}
impl Packed {
    fn encode(layer: &Construction) -> Self {
        let mut packed = Self::default();
        let mut entries: Vec<_> = layer.cells().iter().collect();
        entries.sort_unstable_by_key(|&(&(x, y), _)| (y, x));
        let mut indices = std::collections::HashMap::new();
        for (&(x, y), &c) in entries {
            let id = *indices.entry(c).or_insert_with(|| {
                packed.palette.push(c);
                packed.palette.len() - 1
            });
            if let Some((row, start, len, p)) = packed.runs.last_mut() {
                if *row == y && *start + *len == x && *p == id {
                    *len += 1;
                    continue;
                }
            }
            packed.runs.push((y, x, 1, id));
        }
        packed
    }
    fn decode(self, width: i32, height: i32) -> Result<Plan> {
        if self.palette.iter().any(|c| !c.valid()) {
            return Err("Ogiltigt byggmaterial.".into());
        }
        let mut plan = Plan::new();
        let mut prev = None;
        for (y, start, len, id) in self.runs {
            let end = start.checked_add(len).ok_or("Ogiltig byggrad.")?;
            if y < 0
                || y >= height
                || start < 0
                || len < 1
                || end > width
                || prev.is_some_and(|(row, x)| y < row || y == row && start < x)
            {
                return Err("Ogiltiga byggrutor i kartfilen.".into());
            }
            let col = *self.palette.get(id).ok_or("Okänt byggmaterial.")?;
            plan.extend((start..end).map(|x| ((x, y), Some(col))));
            prev = Some((y, end));
        }
        Ok(plan)
    }
}
pub fn save(path: &Path, world: &World, camera: Camera) -> Result<()> {
    let data = Project {
        version: 3,
        source: if world.base.seed.is_some() {
            "landskap/v1"
        } else {
            SOURCE
        }
        .into(),
        size: [world.base.level.w, world.base.level.h],
        camera,
        edits: world.edits.clone(),
        villages: world.villages.clone(),
        seed: world.base.seed,
        construction: Packed::encode(&world.build),
        houses: world
            .houses
            .values()
            .filter(|h| h.live(world))
            .cloned()
            .collect(),
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut out = BufWriter::new(temp.as_file_mut());
        serde_json::to_writer(&mut out, &data)?;
        out.flush()?;
    }
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}
pub fn load(path: &Path, base: Arc<Base>) -> Result<(World, Camera)> {
    let data: Project = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    if !(1..=3).contains(&data.version) {
        return Err("Okänd projektversion.".into());
    }
    let base = match (data.source.as_str(), data.seed) {
        (SOURCE, None) if base.seed.is_none() => base,
        (SOURCE, None) => Base::bellaria(),
        ("landskap/v1", Some(seed)) if data.version >= 2 => {
            if base.seed == Some(seed) {
                base
            } else {
                Base::generated(seed)
            }
        }
        _ => return Err("Okänt kartunderlag.".into()),
    };
    let l = &base.level;
    if data.size != [l.w, l.h] {
        return Err("Okänt kartunderlag eller filformat.".into());
    }
    let cam = data.camera;
    if !cam.scale.is_finite()
        || !(0.06..=crate::building::MAX_ZOOM).contains(&cam.scale)
        || !cam.center.into_iter().all(f32::is_finite)
    {
        return Err("Ogiltigt kameraläge i kartfilen.".into());
    }
    let mut world = World::new(base);
    for (i, e) in data.edits {
        if !world.base.level.cells.get(i).is_some_and(|c| c.land())
            || e.height > MAX_HEIGHT
            || (data.version == 1 && e.lake && e.height != 3)
        {
            return Err("Ogiltig terräng i kartfilen.".into());
        }
        world.set(i, Some(e));
    }
    for v in data.villages {
        if v.x >= world.base.level.w as u32
            || v.y >= world.base.level.h as u32
            || v.name.trim().is_empty()
            || v.name.chars().count() > 64
        {
            return Err("Ogiltig by i kartfilen.".into());
        }
        world.add_village(v)?;
    }
    world.flush();
    let plan = data.construction.decode(
        world.base.level.w as i32 * 16,
        world.base.level.h as i32 * 16,
    )?;
    for h in data.houses {
        if data.version != 3 || !h.validate(&world) || world.houses.insert(h.id, h).is_some() {
            return Err("Ogiltiga hus i kartfilen.".into());
        }
    }
    if plan.iter().any(|(&p, v)| {
        v.is_some_and(|c| c.owner != 0 && world.houses.get(&c.owner).is_none_or(|h| !h.contains(p)))
    }) {
        return Err("Okänd huscell i kartfilen.".into());
    }
    world.build.apply(plan);
    if data.version < 3 {
        world.recognize_houses();
    }
    let mut cam = cam;
    cam.clamp(&world);
    Ok((world, cam))
}
