use crate::building::{noise, offset, Column, Material, Plan, Spot};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;
mod village;

type Section = (u8, u8, u8, Material, Material);
const SHORE_STONE: [[Option<Section>; 9]; 9] =
    include!(concat!(env!("OUT_DIR"), "/shore_stone.rs"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Beacon,
    Boathouse,
    SilverBirch,
    WindJuniper,
    Boulder,
    Cairn,
    Barrels,
    Crates,
    Pier,
    Keep,
    ArchBridge,
    TimberHall,
    Smithy,
    WattleFence,
    ReedBed,
    ShoreStone,
    FisherCottage,
}

impl Preset {
    pub fn is_building(self) -> bool {
        matches!(
            self,
            Self::Beacon
                | Self::Boathouse
                | Self::Keep
                | Self::TimberHall
                | Self::Smithy
                | Self::FisherCottage
        )
    }
    pub fn project_version(self) -> u32 {
        match self {
            Self::FisherCottage => 14,
            Self::ShoreStone => 12,
            Self::TimberHall | Self::Smithy | Self::WattleFence | Self::ReedBed => 11,
            Self::Keep | Self::ArchBridge => 9,
            _ => 8,
        }
    }
    pub fn spans_water(self) -> bool {
        matches!(self, Self::Pier | Self::ArchBridge)
    }
    pub const GROUPS: [(&'static str, &'static [Self]); 5] = [
        (
            "Byggnader",
            &[
                Self::TimberHall,
                Self::FisherCottage,
                Self::Smithy,
                Self::Beacon,
                Self::Boathouse,
                Self::Keep,
            ],
        ),
        (
            "Träd och buskar, strandväxter",
            &[Self::SilverBirch, Self::WindJuniper, Self::ReedBed],
        ),
        ("By- och gårdsdetaljer", &[Self::WattleFence]),
        ("Sten", &[Self::Boulder, Self::Cairn, Self::ShoreStone]),
        (
            "Hamn och broar",
            &[Self::Barrels, Self::Crates, Self::Pier, Self::ArchBridge],
        ),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Beacon => "Kustfyr",
            Self::Boathouse => "Sjöbod",
            Self::SilverBirch => "Silverbjörk",
            Self::WindJuniper => "Vindpinad en",
            Self::Boulder => "Mossigt flyttblock",
            Self::Cairn => "Stenröse",
            Self::Barrels => "Tunngrupp",
            Self::Crates => "Lastlådor",
            Self::Pier => "Träbrygga",
            Self::Keep => "Tornborg",
            Self::ArchBridge => "Valvbro",
            Self::TimberHall => "Korsvirkesgård",
            Self::Smithy => "Bysmedja",
            Self::WattleFence => "Flätgärde",
            Self::ReedBed => "Vassrugge",
            Self::ShoreStone => "Strandsten",
            Self::FisherCottage => "Fiskarstuga",
        }
    }
    pub fn extent(self) -> Spot {
        match self {
            Self::Beacon => (7, 7),
            Self::Boathouse => (11, 6),
            Self::SilverBirch => (7, 7),
            Self::WindJuniper => (8, 5),
            Self::Boulder => (7, 5),
            Self::Cairn => (4, 4),
            Self::Barrels => (5, 4),
            Self::Crates => (5, 4),
            Self::Pier => (4, 17),
            Self::Keep => (17, 13),
            Self::ArchBridge => (5, 64),
            Self::TimberHall => (16, 11),
            Self::Smithy => (12, 8),
            Self::WattleFence => (8, 1),
            Self::ReedBed => (6, 5),
            Self::ShoreStone => (4, 4),
            Self::FisherCottage => (8, 7),
        }
    }
    pub fn stamp(self, plan: &mut Plan, at: Spot, turn: i32, floor: u16) {
        let (w, _) = self.extent();
        let floor = if self == Self::ReedBed {
            crate::building::FOLLOW
        } else {
            floor
        };
        for y in self.depth_range() {
            for x in -w..=w {
                if let Some((bottom, eave, top, side, cap)) = self.section(x, y) {
                    plan.insert(
                        offset(at, x, y, turn),
                        Some(Column {
                            owner: 0,
                            floor,
                            bottom,
                            eave,
                            top,
                            side,
                            cap,
                        }),
                    );
                }
            }
        }
    }
    pub fn depth_range(self) -> std::ops::RangeInclusive<i32> {
        let depth = self.extent().1;
        if self.spans_water() {
            -2..=depth
        } else {
            -depth..=depth
        }
    }
    fn section(self, x: i32, y: i32) -> Option<Section> {
        use Material::*;
        let grain = (noise(x, y) % 4) as u8;
        let (a, b) = (x.abs(), y.abs());
        let radius = (x as f32).hypot(y as f32);
        let cell = match self {
            Self::ShoreStone => return SHORE_STONE[(y + 4) as usize][(x + 4) as usize],
            Self::TimberHall => return village::timber_hall(x, y),
            Self::FisherCottage => return village::fisher_cottage(x, y),
            Self::Smithy => return village::smithy(x, y),
            Self::WattleFence | Self::ReedBed => return crate::surroundings::section(self, x, y),
            Self::Keep => {
                let (tx, ty) = ((a - 13) as f32, (b - 9) as f32);
                let tower = tx.hypot(ty);
                if tower <= 4.1 {
                    let eave = if y < 0 { 68 } else { 57 };
                    (
                        0,
                        eave,
                        eave + 9 + ((4.1 - tower) * 6.) as u8,
                        if tower > 2.8 && (tx == 0. || ty == 0.) {
                            Mortar
                        } else {
                            Limestone
                        },
                        Slate,
                    )
                } else if a <= 6 && b <= 6 && y <= 3 {
                    let roof = 95 + (6 - a) as u8 * 4;
                    (
                        0,
                        84,
                        roof,
                        if a == 6 && y.rem_euclid(5) == 0 {
                            DockPlank
                        } else {
                            Limestone
                        },
                        Tile,
                    )
                } else if a <= 14 && b <= 10 && (a >= 12 || b >= 8) {
                    if y > 0 && a < 3 {
                        return None;
                    }
                    let merlon = (if a >= 12 { y } else { x }).rem_euclid(5) < 3;
                    (0, 31, if merlon { 39 } else { 33 }, Limestone, Granite)
                } else {
                    return None;
                }
            }
            Self::ArchBridge => {
                let along = y.clamp(0, 64) as f32 / 64.;
                let arch = (1. - (2. * along - 1.).powi(2)).max(0.);
                let deck = 4 + (arch * 14.).round() as u8;
                let bottom = if (5..60).contains(&y) {
                    (arch * 11.).round() as u8
                } else {
                    0
                };
                let rail = if a == 5 {
                    6 + u8::from(y.rem_euclid(12) == 0) * 3
                } else {
                    0
                };
                (
                    bottom,
                    deck - 1,
                    deck + rail,
                    Limestone,
                    if a == 5 { Granite } else { Gravel },
                )
            }
            Self::Pier => {
                if a > 3 && y < 11 {
                    return None;
                }
                let piling = (a == 3 && matches!(y, -1 | 6)) || (a == 4 && matches!(y, 11 | 16));
                if piling {
                    (0, 10, 16, Timber, Timber)
                } else {
                    (4, 6, if y % 3 == 0 { 7 } else { 8 }, Timber, DockPlank)
                }
            }
            Self::Beacon => {
                // Broad plinth, stepped tower, projecting gallery and a copper lantern roof.
                if radius > 7.3 {
                    return None;
                }
                if radius > 6.2 {
                    (0, 8, 11, Limestone, Granite)
                } else if radius > 5.1 {
                    (0, 19, 22, Limestone, Limestone)
                } else if radius > 4.0 {
                    if y > 0 && a <= 1 {
                        (0, 20, 76, DockPlank, Limestone)
                    } else {
                        (0, 70, 76, Limestone, Slate)
                    }
                } else {
                    let top = 114 + ((4.1 - radius) * 4.) as u8;
                    (0, 103, top, AmberGlass, Verdigris)
                }
            }
            Self::Boathouse => {
                // Recess the front beneath a roof extension; leave its outer posts standing.
                let exposed = a == 11 || b == 6 || x > 7;
                let post = x == 10 && b == 4;
                let top = (35 + (6 - b) * 4) as u8;
                let wall = if x == 7 && b <= 2 {
                    Door
                } else if y == 5 && matches!(x, -5 | -4 | 2 | 3) {
                    Glass
                } else {
                    DockPlank
                };
                (
                    if exposed && !post { 29 } else { 0 },
                    32,
                    top,
                    if post { Timber } else { wall },
                    Thatch,
                )
            }
            Self::SilverBirch | Self::WindJuniper => {
                let birch = self == Self::SilverBirch;
                // Crown lobes overlap vertically. The exposed underside leaves room beneath the branches.
                let crowns = if birch {
                    [
                        (0., 0., 4.1, 4.3, 68., 38.),
                        (-3., 1., 3.5, 4., 59., 26.),
                        (3., -2., 3.5, 3.6, 61., 27.),
                        (1., 3., 3.6, 3.5, 56., 22.),
                    ]
                } else {
                    [
                        (-4., 0., 4.4, 3., 34., 14.),
                        (0., -2., 4.8, 3.2, 43., 14.),
                        (4., 1., 3.9, 3.7, 29., 12.),
                        (-1., 2., 4.6, 3., 24., 13.),
                    ]
                };
                let mut top = 0.0_f32;
                let mut bottom = f32::MAX;
                for (cx, cy, rx, ry, z, thickness) in crowns {
                    let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                    if d <= 1. {
                        let dz = (1. - d).sqrt() * thickness;
                        top = top.max(z + dz);
                        bottom = bottom.min(z - dz);
                    }
                }
                if top == 0. {
                    return None;
                }
                let trunk = if birch {
                    a <= 1 && y == 0 || x == 2 && y == -1
                } else {
                    (1..=3).contains(&x) && b <= 1
                };
                let bark = if birch { BirchBark } else { Timber };
                (
                    if trunk { 0 } else { bottom as u8 },
                    bottom as u8,
                    (top as u8 + grain + 1).max(bottom as u8 + 1),
                    bark,
                    if birch { Birch } else { Juniper },
                )
            }
            Self::Boulder => {
                let d = ((x as f32 + y as f32 * 0.25) / 7.1).powi(2) + (y as f32 / 5.1).powi(2);
                if d > 1. {
                    return None;
                }
                let top = (6. + (1. - d).sqrt() * 24.) as u8 + grain;
                (
                    0,
                    top - 4,
                    top,
                    Granite,
                    if x + y < 4 { MossRock } else { Granite },
                )
            }
            Self::Cairn => {
                if radius > 4.3 {
                    return None;
                }
                let top = if (x - 1).abs() + b <= 1 {
                    36
                } else if radius < 2.5 {
                    24
                } else {
                    11
                };
                (
                    0,
                    top - 5,
                    top,
                    Granite,
                    if y > 0 { MossRock } else { Limestone },
                )
            }
            Self::Barrels => {
                let (&(_, _, height), dist) = [(-3, 1, 20_u8), (2, 1, 20), (0, -2, 27)]
                    .iter()
                    .map(|c| (c, (x - c.0).pow(2) + (y - c.1).pow(2)))
                    .filter(|(_, d)| *d <= 5)
                    .max_by_key(|(c, _)| c.2)?;
                (
                    0,
                    height - 2,
                    height,
                    BarrelStave,
                    if dist >= 4 { Timber } else { DockPlank },
                )
            }
            Self::Crates => {
                let (left, top) = if x <= 0 && b <= 3 {
                    (-5, 18)
                } else if x >= 1 && (-4..=0).contains(&y) {
                    (1, 28)
                } else {
                    return None;
                };
                let brace = (x - left - y).rem_euclid(5) == 0 || x == left;
                (
                    0,
                    top - 3,
                    top + u8::from(brace),
                    DockPlank,
                    if brace { Timber } else { DockPlank },
                )
            }
        };
        Some(cell)
    }
}
