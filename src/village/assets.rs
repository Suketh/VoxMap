//! Förlagor för byar: landmärken mitt i byn och rekvisita på gårdarna.
//!
//! Varje förlaga skriver kolumner i en `Plan` runt en punkt, vriden i
//! kvartsvarv. Material tas ur stilpaketet där det går, så att samma kyrka
//! blir skiffertäckt i en nordisk by och tegeltäckt i en tempererad.
use super::Rng;
use crate::{
    building::{offset, prop_col, Column, Material, Plan, Spot, VillageStyle, FOLLOW},
    style::BiomeStyle,
};

/// Landmärket som ger en by dess mitt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landmark {
    Church,
    Chapel,
    Well,
    Fountain,
    Market,
    Maypole,
    Statue,
    Pond,
    Oak,
    Hearth,
    Runestone,
    Beacon,
    Shrine,
}
impl Landmark {
    pub fn label(self) -> &'static str {
        match self {
            Self::Church => "kyrka",
            Self::Chapel => "kapell",
            Self::Well => "brunn",
            Self::Fountain => "fontän",
            Self::Market => "torg",
            Self::Maypole => "majstång",
            Self::Statue => "staty",
            Self::Pond => "damm",
            Self::Oak => "ek",
            Self::Hearth => "härd",
            Self::Runestone => "runsten",
            Self::Beacon => "fyrbåk",
            Self::Shrine => "helgedom",
        }
    }
    /// Fotavtryckets halva sida i celler, så att husen håller avstånd.
    pub fn radius(self) -> i32 {
        match self {
            Self::Church => 15,
            Self::Chapel => 10,
            Self::Market => 12,
            Self::Pond => 10,
            Self::Oak => 8,
            Self::Fountain | Self::Maypole => 7,
            _ => 5,
        }
    }
    /// Möjliga landmärken för en stil och bystorlek, med vikter.
    pub fn choices(style: VillageStyle, big: bool) -> &'static [(Landmark, u32)] {
        use Landmark::*;
        match (style, big) {
            (VillageStyle::Nordic, true) => &[
                (Church, 3),
                (Hearth, 2),
                (Runestone, 2),
                (Market, 2),
                (Well, 2),
            ],
            (VillageStyle::Nordic, false) => &[(Hearth, 3), (Runestone, 2), (Well, 2), (Oak, 1)],
            (VillageStyle::Coastal, true) => {
                &[(Beacon, 3), (Market, 3), (Chapel, 2), (Fountain, 1)]
            }
            (VillageStyle::Coastal, false) => &[(Beacon, 2), (Well, 2), (Statue, 1)],
            (VillageStyle::Desert, _) => &[(Fountain, 4), (Market, 3), (Statue, 1)],
            (VillageStyle::Jungle, _) => &[(Shrine, 4), (Pond, 2), (Oak, 1)],
            (_, true) => &[
                (Church, 4),
                (Market, 3),
                (Fountain, 2),
                (Maypole, 2),
                (Well, 2),
                (Pond, 1),
                (Statue, 1),
            ],
            (_, false) => &[
                (Well, 3),
                (Oak, 2),
                (Chapel, 2),
                (Pond, 2),
                (Maypole, 1),
                (Statue, 1),
            ],
        }
    }
}

/// Ett ställe att skriva förlagor: centrum, vridning och stil.
pub struct Site<'a> {
    pub plan: &'a mut Plan,
    pub at: Spot,
    pub turn: i32,
    pub style: VillageStyle,
}
impl Site<'_> {
    fn put(&mut self, x: i32, y: i32, c: Option<Column>) {
        self.plan.insert(offset(self.at, x, y, self.turn), c);
    }
    // Bottom, eave and top read best next to each other at the call sites.
    #[allow(clippy::too_many_arguments)]
    fn col(
        &mut self,
        x: i32,
        y: i32,
        bottom: u8,
        eave: u8,
        top: u8,
        side: Material,
        cap: Material,
    ) {
        self.put(x, y, prop_col(bottom, eave, top, side, cap));
    }
    fn palette(&self) -> crate::style::Palette {
        BiomeStyle::of(self.style).palette
    }
    /// En stenlagd plan, rund eller kvadratisk.
    fn plaza(&mut self, r: i32, round: bool, rng: &mut Rng) {
        let stone = if self.style == VillageStyle::Desert {
            Material::Sandstone
        } else {
            Material::Stone
        };
        for y in -r..=r {
            for x in -r..=r {
                if round && x * x + y * y > r * r + r {
                    continue;
                }
                let worn = rng.chance(0.12);
                self.col(
                    x,
                    y,
                    0,
                    2,
                    2,
                    stone,
                    if worn { Material::Gravel } else { stone },
                );
            }
        }
    }
}

pub fn landmark(site: &mut Site, kind: Landmark, rng: &mut Rng) {
    match kind {
        Landmark::Church => church(site, true, rng),
        Landmark::Chapel => church(site, false, rng),
        Landmark::Well => well(site, rng),
        Landmark::Fountain => fountain(site, rng),
        Landmark::Market => market(site, rng),
        Landmark::Maypole => maypole(site, rng),
        Landmark::Statue => statue(site, rng),
        Landmark::Pond => pond(site, rng),
        Landmark::Oak => oak(site, rng),
        Landmark::Hearth => hearth(site),
        Landmark::Runestone => runestone(site, rng),
        Landmark::Beacon => beacon(site),
        Landmark::Shrine => shrine(site),
    }
}

/// Långhus med sadeltak, fönster i långsidorna och dörr i gaveln. Kyrkan får
/// ett torn med spira bakom koret, kapellet en klockgavel.
fn church(site: &mut Site, tower: bool, rng: &mut Rng) {
    let pal = site.palette();
    let wall = if site.style == VillageStyle::Desert {
        Material::Sandstone
    } else if rng.chance(0.6) {
        Material::Stone
    } else {
        Material::Plaster
    };
    let roof = if rng.chance(0.5) {
        pal.roof
    } else {
        pal.alt_roof
    };
    let (half, len): (i32, i32) = if tower { (5, 9) } else { (4, 6) };
    let eave = if tower { 42 } else { 34 };
    for y in -len..=len {
        for x in -half..=half {
            let edge = x.abs() == half || y.abs() == len;
            let ridge = eave + ((half - x.abs()) * 7) as u8;
            let side = if edge && y == len && x.abs() <= 1 {
                Material::Door
            } else if edge && x.abs() == half && y.rem_euclid(3) == 1 && y.abs() < len {
                Material::Glass
            } else {
                wall
            };
            site.col(x, y, 0, eave, ridge, side, roof);
        }
    }
    if tower {
        // Torn bakom koret, med ljudöppningar och en spetsig spira.
        for y in -len - 6..=-len - 1 {
            for x in -3i32..=3 {
                let dy = (y + len + 3).abs();
                let ring = x.abs().max(dy);
                let side = if ring == 3 && (x == 0 || dy == 0) {
                    Material::Glass
                } else {
                    wall
                };
                let spire = 96 + ((3 - ring) * 14) as u8;
                site.col(x, y, 0, 92, spire, side, pal.roof);
            }
        }
    } else {
        // Klockgavel ovanpå framgaveln.
        site.col(0, len, 0, eave + 30, eave + 38, wall, roof);
    }
    // En liten kyrkogård: gravstenar i rader framför.
    for i in 0..6 {
        let (x, y) = (-half - 3 - (i % 2) * 2, -len + 2 + (i / 2) * 4);
        site.col(x, y, 0, 7, 9, Material::Granite, Material::Granite);
    }
}

fn well(site: &mut Site, rng: &mut Rng) {
    let roof = site.palette().roof;
    site.plaza(4, true, rng);
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            let c = if x == 0 && y == 0 {
                prop_col(0, 6, 6, Material::Stone, Material::Glass)
            } else if x.abs() == 1 && y == 0 {
                prop_col(0, 34, 44, Material::Timber, roof)
            } else {
                prop_col(0, 14, 14, Material::Stone, Material::Stone)
            };
            site.put(x, y, c);
        }
    }
    // Hink på kanten.
    site.col(2, 1, 0, 5, 6, Material::BarrelStave, Material::BarrelStave);
}

fn fountain(site: &mut Site, rng: &mut Rng) {
    let stone = if site.style == VillageStyle::Desert {
        Material::Sandstone
    } else {
        Material::Limestone
    };
    site.plaza(7, true, rng);
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let d = x * x + y * y;
            if d > 18 {
                continue;
            }
            let c = if d <= 1 {
                // Pelaren med skålen och vattnet överst.
                prop_col(0, 22, 26, stone, Material::Glass)
            } else if d >= 12 {
                prop_col(0, 10, 11, stone, stone)
            } else {
                prop_col(0, 5, 5, stone, Material::Glass)
            };
            site.put(x, y, c);
        }
    }
}

fn market(site: &mut Site, rng: &mut Rng) {
    site.plaza(10, false, rng);
    let awnings = [
        Material::MadderLinen,
        Material::IndigoLinen,
        Material::Linen,
        site.palette().roof,
    ];
    let spots = [(-6, -6), (6, -6), (-6, 6), (6, 6)];
    let count = 2 + rng.below(3) as usize;
    for &(x, y) in spots.iter().take(count) {
        let awning = awnings[rng.below(awnings.len() as u32) as usize];
        crate::building::place_stall(
            site.plan,
            offset(site.at, x, y, site.turn),
            site.turn,
            0,
            0,
            awning,
        );
    }
    // Varor: tunnor och lådor mellan stånden.
    for (x, y) in [(0, -3), (-2, 2), (3, 1)] {
        let mat = if rng.chance(0.5) {
            Material::BarrelStave
        } else {
            Material::Timber
        };
        site.col(x, y, 0, 8, 9, mat, Material::Apples);
    }
}

fn maypole(site: &mut Site, rng: &mut Rng) {
    site.plaza(6, true, rng);
    site.col(0, 0, 0, 108, 114, Material::Timber, Material::Leaf);
    // Kransen och banden.
    for (x, y) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        site.col(x, y, 78, 82, 84, Material::Leaf, Material::Leaf);
    }
    for (x, y, m) in [
        (-3, 0, Material::MadderLinen),
        (3, 0, Material::IndigoLinen),
        (0, -3, Material::Linen),
        (0, 3, Material::MadderLinen),
    ] {
        site.col(x, y, 0, 3, 4, m, m);
    }
}

fn statue(site: &mut Site, rng: &mut Rng) {
    site.plaza(5, false, rng);
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            site.col(x, y, 0, 16, 18, Material::Limestone, Material::Limestone);
        }
    }
    let figure = if rng.chance(0.5) {
        Material::Verdigris
    } else {
        Material::Granite
    };
    site.col(0, 0, 18, 46, 54, figure, figure);
}

fn pond(site: &mut Site, rng: &mut Rng) {
    let (rx, ry) = (5 + rng.below(4) as i32, 3 + rng.below(3) as i32);
    for y in -ry - 1..=ry + 1 {
        for x in -rx - 1..=rx + 1 {
            let d = (x * x) as f32 / (rx * rx) as f32 + (y * y) as f32 / (ry * ry) as f32;
            if d <= 1. {
                site.col(x, y, 0, 1, 1, Material::MossRock, Material::Glass);
            } else if d <= 1.5 && rng.chance(0.35) {
                // Vass och stenar längs kanten.
                let reed = rng.chance(0.6);
                let (h, m) = if reed {
                    (14, Material::Juniper)
                } else {
                    (5, Material::MossRock)
                };
                site.col(x, y, 0, h, h, m, m);
            }
        }
    }
}

fn oak(site: &mut Site, rng: &mut Rng) {
    let crown = BiomeStyle::of(site.style).tree;
    let r = 6 + rng.below(2) as i32;
    for y in -r..=r {
        for x in -r..=r {
            let d = ((x * x + y * y) as f32).sqrt();
            if d > r as f32 + 0.3 {
                continue;
            }
            let trunk = x.abs() <= 1 && y.abs() <= 1 && (x == 0 || y == 0);
            let bottom = 30 + (d * 1.5) as u8;
            let top = (76 - (d * 3.) as u8 + rng.below(6) as u8).max(bottom + 8);
            if trunk {
                site.col(x, y, 0, 40.min(top), top, Material::Timber, crown);
            } else {
                site.col(x, y, bottom, top - 4, top, crown, crown);
            }
        }
    }
    // En bänk runt stammen.
    for (x, y) in [(-3, 0), (3, 0), (0, 3)] {
        site.col(x, y, 0, 6, 6, Material::Timber, Material::Timber);
    }
}

fn hearth(site: &mut Site) {
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            let c = if x == 0 && y == 0 {
                prop_col(0, 10, 14, Material::Coal, Material::Flame)
            } else {
                prop_col(0, 10, 10, Material::Stone, Material::Stone)
            };
            site.put(x, y, c);
        }
    }
    for (x, y) in [(-4, 0), (4, 0), (0, -4), (0, 4)] {
        site.col(x, y, 0, 7, 7, Material::Timber, Material::Timber);
    }
}

fn runestone(site: &mut Site, rng: &mut Rng) {
    site.col(
        0,
        0,
        0,
        40 + rng.below(10) as u8,
        46 + rng.below(10) as u8,
        Material::Granite,
        Material::Granite,
    );
    for (x, y) in [(-3, 2), (3, 2), (-2, -3), (2, -3)] {
        site.col(x, y, 0, 8, 10, Material::MossRock, Material::MossRock);
    }
}

fn beacon(site: &mut Site) {
    for y in -1i32..=1 {
        for x in -1i32..=1 {
            let c = if x == 0 && y == 0 {
                prop_col(0, 56, 66, Material::Plaster, Material::Flame)
            } else {
                prop_col(0, 36, 40, Material::Stone, Material::Slate)
            };
            site.put(x, y, c);
        }
    }
}

fn shrine(site: &mut Site) {
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            let ring = x.abs().max(y.abs());
            let c = match ring {
                0 => prop_col(0, 42, 46, Material::Granite, Material::Palm),
                1 => prop_col(0, 24, 24, Material::Granite, Material::Stone),
                _ if x.abs() == 2 && y.abs() == 2 => {
                    prop_col(0, 26, 32, Material::Stone, Material::Flame)
                }
                _ => prop_col(0, 10, 10, Material::Stone, Material::Stone),
            };
            site.put(x, y, c);
        }
    }
}

/// Rekvisita på en gård, bakom eller bredvid huset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Yard {
    Garden,
    Woodpile,
    Haystack,
    Cart,
    Barrels,
    Bench,
    Lantern,
    Flowers,
}
impl Yard {
    pub const ALL: [Yard; 8] = [
        Yard::Garden,
        Yard::Woodpile,
        Yard::Haystack,
        Yard::Cart,
        Yard::Barrels,
        Yard::Bench,
        Yard::Lantern,
        Yard::Flowers,
    ];
    /// Halv bredd och halvt djup i celler.
    pub fn extent(self) -> (i32, i32) {
        match self {
            Yard::Garden => (5, 4),
            Yard::Haystack => (2, 2),
            Yard::Cart => (2, 1),
            Yard::Woodpile | Yard::Bench | Yard::Flowers => (2, 0),
            Yard::Barrels => (1, 1),
            Yard::Lantern => (0, 0),
        }
    }
}

pub fn yard(site: &mut Site, kind: Yard, rng: &mut Rng) {
    match kind {
        Yard::Garden => {
            // Kålgård i rader med flätat staket runt.
            let (w, d) = kind.extent();
            for y in -d..=d {
                for x in -w..=w {
                    if x.abs() == w || y.abs() == d {
                        let post = (x + y).rem_euclid(3) == 0;
                        site.col(
                            x,
                            y,
                            0,
                            if post { 12 } else { 9 },
                            if post { 13 } else { 9 },
                            Material::Wicker,
                            Material::Wicker,
                        );
                    } else if y.rem_euclid(2) == 0 {
                        site.col(x, y, 0, 4, 6, Material::Crop, Material::Crop);
                    } else {
                        site.col(x, y, 0, 2, 2, Material::Earth, Material::Earth);
                    }
                }
            }
        }
        Yard::Woodpile => {
            for x in -2i32..=2 {
                site.col(x, 0, 0, 10, 11, Material::BirchBark, Material::Timber);
            }
        }
        Yard::Haystack => {
            for y in -2..=2 {
                for x in -2..=2 {
                    let d = x * x + y * y;
                    if d <= 5 {
                        site.col(
                            x,
                            y,
                            0,
                            10,
                            24 - (d * 2) as u8,
                            Material::Thatch,
                            Material::Thatch,
                        );
                    }
                }
            }
        }
        Yard::Cart => {
            for x in -2i32..=2 {
                for y in -1i32..=1 {
                    let wheel = x.abs() == 1 && y.abs() == 1;
                    let c = if wheel {
                        prop_col(0, 7, 7, Material::Timber, Material::Timber)
                    } else {
                        prop_col(
                            5,
                            9,
                            10,
                            Material::Timber,
                            if rng.chance(0.5) {
                                Material::Thatch
                            } else {
                                Material::Apples
                            },
                        )
                    };
                    site.put(x, y, c);
                }
            }
        }
        Yard::Barrels => {
            for (x, y) in [(0, 0), (1, 0), (0, 1)] {
                site.col(x, y, 0, 9, 10, Material::BarrelStave, Material::BarrelStave);
            }
        }
        Yard::Bench => {
            for x in -2i32..=2 {
                site.col(x, 0, 0, 6, 6, Material::Timber, Material::Timber);
            }
        }
        Yard::Lantern => site.col(0, 0, 0, 28, 35, Material::Timber, Material::Flame),
        Yard::Flowers => {
            let bloom = [
                Material::MadderLinen,
                Material::IndigoLinen,
                Material::Apples,
            ];
            for x in -2i32..=2 {
                let m = bloom[rng.below(3) as usize];
                site.col(x, 0, 0, 3, 5, Material::Leaf, m);
            }
        }
    }
}

/// Brodäck för en gatucell över vatten, i höjd med landfästena. Räcken
/// längs kanterna, där grannen inte är gata.
pub fn bridge_deck(deck: u16, rail: bool) -> Column {
    Column {
        owner: 0,
        floor: if deck == 0 { FOLLOW } else { deck },
        bottom: 0,
        eave: 3,
        top: if rail { 12 } else { 3 },
        side: Material::Timber,
        cap: if rail {
            Material::Timber
        } else {
            Material::DockPlank
        },
    }
}
