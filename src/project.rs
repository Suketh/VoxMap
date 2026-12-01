use crate::{
    atlas::{Region, RegionKind},
    building::{Column, Plan, Spot},
    view::Camera,
    world::{Base, Edit, Village, World, MAX_HEIGHT},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
    sync::Arc,
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[cfg(test)]
mod compatibility;
const SOURCE: &str = "Bellaria-sammansatt/4/v1";
const LATEST_VERSION: u32 = 17;

// The fork wrote a heading even at the default angle. Its version-5 seeded
// files shared the upstream source name but used different coastal elevations.
#[derive(Serialize, Deserialize)]
struct StoredCamera {
    center: [f32; 2],
    scale: f32,
    voxel: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    turn: Option<f32>,
}

impl From<Camera> for StoredCamera {
    fn from(cam: Camera) -> Self {
        Self {
            center: cam.center,
            scale: cam.scale,
            voxel: cam.voxel,
            turn: (cam.turn != crate::view::SKEW).then_some(cam.turn),
        }
    }
}

impl From<StoredCamera> for Camera {
    fn from(cam: StoredCamera) -> Self {
        Self {
            center: cam.center,
            scale: cam.scale,
            voxel: cam.voxel,
            turn: cam.turn.unwrap_or(crate::view::SKEW),
            ..Self::default()
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Project {
    version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    regions: Vec<Region>,
    source: String,
    size: [usize; 2],
    camera: StoredCamera,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    views: Vec<crate::view::Bookmark>,
    edits: BTreeMap<usize, Edit>,
    villages: Vec<Village>,
    #[serde(default)]
    construction: Packed,
    #[serde(default)]
    houses: Vec<crate::houses::House>,
    #[serde(default)]
    seed: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<EmbeddedImage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    roads: Vec<crate::roads::Road>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    night_after_x: Option<f32>,
}

#[derive(Serialize, Deserialize)]
struct EmbeddedImage {
    name: String,
    original_size: [u32; 2],
    png: String,
    swatches: Vec<crate::import::Swatch>,
}
impl EmbeddedImage {
    fn encode(m: &crate::import::Imported) -> Result<Self> {
        let mut bytes = Vec::new();
        m.source.image.write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )?;
        Ok(Self {
            name: m.source.name.clone(),
            original_size: m.source.original_size,
            png: STANDARD.encode(bytes),
            swatches: m.swatches.clone(),
        })
    }
    fn into_base(self, size: [usize; 2], rules: crate::import::ImportRules) -> Result<Arc<Base>> {
        use image::ImageDecoder;
        if size
            .iter()
            .any(|&n| n == 0 || n > crate::import::MAX_SIDE as usize)
            || self.original_size.contains(&0)
            || self.swatches.len() > 32
            || self.png.len() > 32 * 1024 * 1024
        {
            return Err("Ogiltigt bildunderlag.".into());
        }
        let bytes = STANDARD.decode(self.png)?;
        let decoder = image::codecs::png::PngDecoder::new(std::io::Cursor::new(bytes))?;
        if decoder.dimensions() != (size[0] as u32, size[1] as u32) {
            return Err("Bildens mått stämmer inte med kartan.".into());
        }
        let image = image::DynamicImage::from_decoder(decoder)?.into_rgba8();
        let source = crate::import::Source {
            name: self.name,
            original_size: self.original_size,
            image,
        };
        Ok(crate::import::interpret_with(
            Arc::new(source),
            self.swatches,
            rules,
        ))
    }
}
#[derive(Default, Serialize, Deserialize)]
struct Packed {
    palette: Vec<Column>,
    // Row, first x coordinate, run length, palette index.
    runs: Vec<(i32, i32, i32, usize)>,
}
impl Packed {
    fn material_version(&self, houses: &[crate::houses::House]) -> u32 {
        use crate::building::Material::*;
        self.palette
            .iter()
            .chain(
                houses
                    .iter()
                    .flat_map(|h| h.underneath.iter().map(|(_, c)| c)),
            )
            .flat_map(|c| [c.side, c.cap])
            .map(|m| match m {
                ShoreRockDark | ShoreRock | ShoreRockLight => 12,
                Wicker => 11,
                m if m.coastal() => 8,
                _ => 5,
            })
            .max()
            .unwrap_or(5)
    }
    fn encode(cells: &HashMap<Spot, Column>) -> Self {
        let mut packed = Self::default();
        let mut entries: Vec<_> = cells.iter().collect();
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
fn has_reserve(regions: &[Region]) -> bool {
    regions.iter().any(|r| r.kind == RegionKind::Reserve)
}

/// Owns the editable data at a particular instant. Terrain and the imported
/// source image are immutable and can stay shared while the editor continues.
pub(crate) struct Snapshot {
    project: Project,
    base: Arc<Base>,
    cells: HashMap<Spot, Column>,
}

impl Snapshot {
    pub(crate) fn capture(world: &World, camera: Camera) -> Self {
        Self {
            project: project_metadata(world, camera),
            base: Arc::clone(&world.base),
            cells: world.build.cells().clone(),
        }
    }

    pub(crate) fn save(self, path: &Path) -> Result<()> {
        write_project(path, self.project, &self.base, &self.cells)
    }
}

pub fn save(path: &Path, world: &World, camera: Camera) -> Result<()> {
    write_project(
        path,
        project_metadata(world, camera),
        &world.base,
        world.build.cells(),
    )
}

fn project_metadata(world: &World, camera: Camera) -> Project {
    let houses: Vec<_> = world
        .houses
        .values()
        .filter(|h| h.live(world))
        .cloned()
        .collect();
    let version = if world.edits.values().any(|e| e.woodland.is_some()) {
        17
    } else if !world.roads.is_empty()
        || world.night_after_x.is_some()
        || (world.painted_cells > 0
            && world
                .edits
                .values()
                .any(|e| e.biome == Some(crate::import::Terrain::Mountain)))
        || (world.base.fork_coast && world.base.polar)
        || world
            .base
            .imported
            .as_ref()
            .is_some_and(|m| m.rules.clean())
    {
        16
    } else if world.base.fork_coast
        || camera.turn != crate::view::SKEW
        || world
            .bookmarks
            .iter()
            .any(|v| v.camera.turn != crate::view::SKEW)
        || houses.iter().any(|h| {
            h.style != crate::building::VillageStyle::Classic
                || !matches!(
                    h.kind,
                    crate::building::HouseKind::Cottage | crate::building::HouseKind::Longhouse
                )
        })
    {
        15
    } else if has_reserve(&world.regions) {
        13
    } else if world.name.is_some()
        || !world.regions.is_empty()
        || world.villages.iter().any(|v| v.city)
    {
        10
    } else if world.painted_cells > 0 || !world.bookmarks.is_empty() {
        9
    } else if world.base.polar {
        8
    } else if houses.iter().any(|h| h.canopy.is_some()) {
        7
    } else if world
        .base
        .imported
        .as_ref()
        .is_some_and(|m| m.rules == crate::import::ImportRules::Landscape)
    {
        6
    } else {
        5
    };
    Project {
        version,
        name: world.name.clone(),
        regions: world.regions.clone(),
        source: if let Some(m) = &world.base.imported {
            match m.rules {
                crate::import::ImportRules::Classic => "kartbild/v1",
                crate::import::ImportRules::Biomes => "kartbild/v2",
                crate::import::ImportRules::Landscape => "kartbild/v3",
                crate::import::ImportRules::CleanBiomes => "kartbild/biomer-v4",
                crate::import::ImportRules::CleanLandscape => "kartbild/landskap-v4",
            }
        } else if world.base.fork_coast && world.base.polar {
            "landskap/fork-v2"
        } else if world.base.fork_coast {
            "landskap/fork-v1"
        } else if world.base.polar {
            "landskap/v2"
        } else if world.base.seed.is_some() {
            "landskap/v1"
        } else {
            SOURCE
        }
        .into(),
        size: [world.base.level.w, world.base.level.h],
        camera: camera.into(),
        views: world.bookmarks.clone(),
        edits: world.edits.clone(),
        villages: world.villages.clone(),
        seed: world.base.seed,
        image: None,
        construction: Packed::default(),
        houses,
        roads: world.roads.clone(),
        night_after_x: world.night_after_x,
    }
}

fn write_project(
    path: &Path,
    mut data: Project,
    base: &Base,
    cells: &HashMap<Spot, Column>,
) -> Result<()> {
    data.image = base
        .imported
        .as_ref()
        .map(EmbeddedImage::encode)
        .transpose()?;
    data.construction = Packed::encode(cells);
    data.version = data
        .houses
        .iter()
        .filter_map(|h| h.preset)
        .map(|preset| preset.project_version())
        .fold(
            data.version
                .max(data.construction.material_version(&data.houses)),
            u32::max,
        );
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
    if !(1..=LATEST_VERSION).contains(&data.version) {
        return Err("Okänd projektversion.".into());
    }
    if data.version < 13 && has_reserve(&data.regions) {
        return Err("Skyddsområden kräver projektformat 13.".into());
    }
    let materials = data.construction.material_version(&data.houses);
    // Older writers sometimes left flätverk only in the ground restored under
    // a house. Accept those files and upgrade them on their next save.
    if (materials == 12 && data.version < 12)
        || (data.version < 11 && data.construction.material_version(&[]) == 11)
    {
        return Err(format!("Byggmaterialet kräver projektformat {materials}.").into());
    }
    if data.version < 10
        && (data.name.is_some() || !data.regions.is_empty() || data.villages.iter().any(|v| v.city))
    {
        return Err("Atlasuppgifterna kräver projektformat 10.".into());
    }
    // The fork always stored the camera heading. Upstream first wrote it in format 15.
    // Older fork builds shared image source IDs. Restore the current fork's
    // interpretation when its writer is identifiable, then save an explicit ID.
    let from_fork = data.version <= 12 && data.camera.turn.is_some();
    let base = match (data.source.as_str(), data.seed) {
        (source @ ("kartbild/biomer-v4" | "kartbild/landskap-v4"), None) if data.version >= 16 => {
            let rules = if source == "kartbild/biomer-v4" {
                crate::import::ImportRules::CleanBiomes
            } else {
                crate::import::ImportRules::CleanLandscape
            };
            data.image
                .ok_or("Bildunderlaget saknas.")?
                .into_base(data.size, rules)?
        }
        ("kartbild/v1", None) if data.version >= 4 => {
            data.image
                .ok_or("Bildunderlaget saknas.")?
                .into_base(data.size, crate::import::ImportRules::Classic)?
        }
        ("kartbild/v3", None) if data.version >= 6 => data
            .image
            .ok_or("Projektet saknar sin kartbild.")?
            .into_base(
                data.size,
                if from_fork {
                    crate::import::ImportRules::CleanLandscape
                } else {
                    crate::import::ImportRules::Landscape
                },
            )?,
        ("kartbild/v2", None) if data.version == 5 || data.version >= 7 => {
            data.image.ok_or("Bildunderlaget saknas.")?.into_base(
                data.size,
                if from_fork {
                    crate::import::ImportRules::CleanBiomes
                } else {
                    crate::import::ImportRules::Biomes
                },
            )?
        }
        (SOURCE, None) if base.is_bellaria() => base,
        (SOURCE, None) => Base::bellaria(),
        (
            source @ ("landskap/v1" | "landskap/v2" | "landskap/fork-v1" | "landskap/fork-v2"),
            Some(seed),
        ) if data.version >= 2
            && match source {
                "landskap/v2" => data.version >= 8,
                "landskap/fork-v1" => data.version >= 15,
                "landskap/fork-v2" => data.version >= 16,
                _ => true,
            } =>
        {
            let polar = matches!(source, "landskap/v2" | "landskap/fork-v2");
            let fork_coast = matches!(source, "landskap/fork-v1" | "landskap/fork-v2") || from_fork;
            if base.seed == Some(seed) && base.polar == polar && base.fork_coast == fork_coast {
                base
            } else if fork_coast {
                Base::from_fork_seed(seed, polar)
            } else {
                Base::from_seed(seed, polar)
            }
        }
        _ => return Err("Okänt kartunderlag.".into()),
    };
    let l = &base.level;
    if data.size != [l.w, l.h] {
        return Err("Okänt kartunderlag eller filformat.".into());
    }
    if data
        .night_after_x
        .is_some_and(|x| data.version < 16 || !(0.0..=l.w as f32).contains(&x))
    {
        return Err("Ogiltig mörkerzon i kartfilen.".into());
    }
    let cam = Camera::from(data.camera);
    if !cam.valid() {
        return Err("Ogiltigt kameraläge i kartfilen.".into());
    }
    let mut world = World::new(base);
    if let Some(text) = data.name {
        world.name = Some(crate::atlas::name(&text)?.to_owned());
    }
    for region in data.regions {
        region.validate(&world)?;
        world.regions.push(region);
    }
    if data.views.len() > 32 || (!data.views.is_empty() && data.version < 9) {
        return Err("Ogiltiga sparade vyer.".into());
    }
    for mut view in data.views {
        if !view.camera.valid()
            || view.name.trim().is_empty()
            || view.name.chars().count() > 48
            || world.bookmarks.iter().any(|b| b.name == view.name)
        {
            return Err("Ogiltig sparad vy.".into());
        }
        view.camera.clamp(&world);
        world.bookmarks.push(view);
    }
    for (i, e) in data.edits {
        if !world.base.level.cells.get(i).is_some_and(|c| c.land())
            || e.height > MAX_HEIGHT
            || e.biome
                .is_some_and(|k| data.version < 9 || !crate::import::Terrain::PALETTE.contains(&k))
            || (data.version == 1 && e.lake && e.height != 3)
        {
            return Err("Ogiltig terräng i kartfilen.".into());
        }
        if let Some(profile) = e.woodland {
            if data.version < 17 || profile.density > 100 {
                return Err("Ogiltigt skogsbestånd i kartfilen.".into());
            }
            let width = world.base.level.w;
            let kind = e.biome.or_else(|| {
                world
                    .base
                    .imported
                    .as_ref()?
                    .at((i % width) as i32, (i / width) as i32)
            });
            if !kind.is_some_and(crate::import::Terrain::woodland) {
                return Err("Skogsbeståndet saknar skogsbiom.".into());
            }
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
    for mut h in data.houses {
        if h.long && h.kind == crate::building::HouseKind::Cottage {
            h.kind = crate::building::HouseKind::Longhouse;
        }
        if data.version < 3
            || (data.version < 7 && h.canopy.is_some())
            || h.preset.is_some_and(|p| data.version < p.project_version())
            || !h.validate(&world)
            || world.houses.insert(h.id, h).is_some()
        {
            return Err("Ogiltiga hus i kartfilen.".into());
        }
    }
    if plan.iter().any(|(&p, v)| {
        v.is_some_and(|c| c.owner != 0 && world.houses.get(&c.owner).is_none_or(|h| !h.contains(p)))
    }) {
        return Err("Okänd huscell i kartfilen.".into());
    }
    world.build.apply(plan);
    if data.roads.len() > 100_000
        || (!data.roads.is_empty() && data.version < 12)
        || data
            .roads
            .iter()
            .any(|r| !r.valid(world.base.level.w, world.base.level.h))
    {
        return Err("Ogiltiga vägar i kartfilen.".into());
    }
    world.roads = data.roads;
    world.night_after_x = data.night_after_x;
    if data.version < 3 {
        world.recognize_houses();
    }
    let mut cam = cam;
    cam.clamp(&world);
    Ok((world, cam))
}
