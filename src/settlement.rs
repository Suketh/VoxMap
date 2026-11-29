use crate::building::{self, VillageStyle};
use crate::import::Terrain;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettlementKind {
    Harbor,
    River,
    Farming,
    Mining,
}
impl SettlementKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Harbor => "⚓",
            Self::River => "〰",
            Self::Farming => "🌾",
            Self::Mining => "⛏",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Harbor => "Hamnstad",
            Self::River => "Flodby",
            Self::Farming => "Jordbruksby",
            Self::Mining => "Gruvby",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Suggestion {
    pub x: u32,
    pub y: u32,
    pub kind: SettlementKind,
    pub style: VillageStyle,
    pub name: String,
    pub reason: &'static str,
    pub score: f32,
}

const HARBOR_NAMES: &[&str] = &[
    "Vikhamn", "Sundvik", "Skärhamn", "Saltsjö", "Klipphamn", "Båtvik",
];
const RIVER_NAMES: &[&str] = &[
    "Åkrök", "Forsby", "Brovik", "Strandnäset", "Vadställe", "Älvnäs",
];
const FARM_NAMES: &[&str] = &[
    "Ängby", "Solåker", "Kornhult", "Grönbacka", "Söderby", "Löväng",
];
const MINE_NAMES: &[&str] = &[
    "Malmberg", "Järnvik", "Stenås", "Koppardal", "Gruvberget", "Granitkulle",
];

fn pick_name(kind: SettlementKind, x: i32, y: i32) -> String {
    let list = match kind {
        SettlementKind::Harbor => HARBOR_NAMES,
        SettlementKind::River => RIVER_NAMES,
        SettlementKind::Farming => FARM_NAMES,
        SettlementKind::Mining => MINE_NAMES,
    };
    let h = building::noise(x, y) as usize;
    list[h % list.len()].to_string()
}

/// Analyzes the world in coarse resolution and returns top candidate locations for villages/towns.
pub fn suggest(w: &World) -> Vec<Suggestion> {
    let b = w.base.bounds;
    let bw = b.x1.saturating_sub(b.x0);
    let bh = b.y1.saturating_sub(b.y0);
    if bw < 24 || bh < 24 {
        return vec![];
    }
    let step = ((bw.max(bh) / 96).clamp(12, 24)) as i32;
    let margin = 14i32;
    let x0 = b.x0 as i32 + margin;
    let y0 = b.y0 as i32 + margin;
    let x1 = b.x1 as i32 - margin;
    let y1 = b.y1 as i32 - margin;
    if x0 >= x1 || y0 >= y1 {
        return vec![];
    }

    let imported = w.base.imported.as_ref();
    let mut candidates = Vec::new();

    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            if w.villages
                .iter()
                .any(|v| (v.x as i32 - x).pow(2) + (v.y as i32 - y).pow(2) < 72 * 72)
            {
                x += step;
                continue;
            }
            let center = w.cell(x, y);
            if !center.land() || center.lake {
                x += step;
                continue;
            }
            let (mut lo, mut hi) = (center.height, center.height);
            let mut dry = true;
            for dy in -3..=3 {
                for dx in -3..=3 {
                    let n = w.cell(x + dx, y + dy);
                    if !n.land() || n.lake {
                        dry = false;
                        break;
                    }
                    lo = lo.min(n.height);
                    hi = hi.max(n.height);
                }
                if !dry {
                    break;
                }
            }
            let spread = hi.saturating_sub(lo);
            if !dry || spread > 6 {
                x += step;
                continue;
            }

            let mut sea_count = 0i32;
            let mut river_or_lake = 0i32;
            let mut fertile = 0i32;
            let mut mountain_or_ore = 0i32;
            for dy in -12..=12 {
                for dx in -12..=12 {
                    let d2 = dx * dx + dy * dy;
                    if d2 > 144 {
                        continue;
                    }
                    let nx = x + dx;
                    let ny = y + dy;
                    let n = w.cell(nx, ny);
                    if !n.land() {
                        sea_count += 1;
                    } else if n.lake {
                        river_or_lake += 1;
                    }
                    if let Some(m) = imported {
                        match m.at(nx, ny) {
                            Some(Terrain::Sea) => sea_count += 1,
                            Some(Terrain::River | Terrain::Lake) => river_or_lake += 1,
                            Some(Terrain::Crops | Terrain::Plain) => fertile += 1,
                            Some(
                                Terrain::Mountain
                                | Terrain::IronOre
                                | Terrain::CopperOre
                                | Terrain::Coal
                                | Terrain::Granite,
                            ) => mountain_or_ore += 1,
                            _ => {}
                        }
                    } else {
                        if n.land() && !n.lake && n.height <= 12 {
                            fertile += 1;
                        }
                        if n.height >= 26 {
                            mountain_or_ore += 1;
                        }
                    }
                }
            }

            let flat_bonus = (6 - spread as i32) as f32 * 4.0;
            let (kind, reason, score) = if (18..=210).contains(&sea_count) {
                (
                    SettlementKind::Harbor,
                    "Skyddat kustläge nära öppet vatten",
                    65.0 + flat_bonus + (sea_count.min(120) as f32) * 0.35,
                )
            } else if river_or_lake >= 10 {
                (
                    SettlementKind::River,
                    "Färskvatten och jämn byggmark vid vattendrag",
                    58.0 + flat_bonus + (river_or_lake.min(80) as f32) * 0.45,
                )
            } else if mountain_or_ore >= 18 {
                (
                    SettlementKind::Mining,
                    "Nära berg och mineralfyndigheter",
                    52.0 + flat_bonus + (mountain_or_ore.min(90) as f32) * 0.4,
                )
            } else if fertile >= 40 && spread <= 3 {
                (
                    SettlementKind::Farming,
                    "Bördig och plan slätt lämplig för gårdar",
                    48.0 + flat_bonus + (fertile.min(200) as f32) * 0.18,
                )
            } else {
                x += step;
                continue;
            };

            let style = if kind == SettlementKind::Harbor {
                VillageStyle::Coastal
            } else {
                VillageStyle::Auto.resolve(w, x, y)
            };
            candidates.push(Suggestion {
                x: x as u32,
                y: y as u32,
                kind,
                style,
                name: pick_name(kind, x, y),
                reason,
                score,
            });
            x += step;
        }
        y += step;
    }

    candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut picked: Vec<Suggestion> = Vec::new();
    let min_sep = (bw.max(bh) as i32 / 14).clamp(64, 120);
    for c in candidates {
        if picked.iter().all(|p| {
            (p.x as i32 - c.x as i32).pow(2) + (p.y as i32 - c.y as i32).pow(2)
                >= min_sep * min_sep
        }) {
            picked.push(c);
            if picked.len() >= 10 {
                break;
            }
        }
    }
    picked
}

/// Automatically founds and builds up to `limit` suggested villages/towns on `w`.
pub fn populate(w: &mut World, limit: usize) -> usize {
    let list = suggest(w);
    let mut built = 0;
    for (idx, s) in list.into_iter().take(limit).enumerate() {
        let village = crate::world::Village {
            name: s.name.clone(),
            x: s.x,
            y: s.y,
        };
        if w.add_village(village.clone()).is_err() {
            continue;
        }
        let spot = building::snapped(s.x as f32 + 0.5, s.y as f32 + 0.5, 1);
        let sizes = match idx {
            0 => [
                building::VillageSize::Large,
                building::VillageSize::Medium,
                building::VillageSize::Small,
            ],
            1..=2 => [
                building::VillageSize::Medium,
                building::VillageSize::Small,
                building::VillageSize::Small,
            ],
            _ => [
                building::VillageSize::Small,
                building::VillageSize::Small,
                building::VillageSize::Small,
            ],
        };
        for size in sizes {
            let settings = building::Settings {
                brush: building::Brush::Village,
                style: s.style,
                village_size: size,
                ..building::Settings::default()
            };
            if let Ok(plan) = building::design(w, &settings, spot, None) {
                w.place_stamp(&settings, spot, plan, Some(village));
                break;
            }
        }
        built += 1;
    }
    built
}
