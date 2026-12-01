use crate::building::{noise, offset, Column, Material, Plan, Spot};
use crate::import::{woodland_column, Terrain, WoodlandProfile};
use serde::{Deserialize, Serialize};

fn stamp_flower_patch(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            if x * x + y * y > 5 {
                continue;
            }
            let cap = match (x + y * 2).rem_euclid(4) {
                0 => Apples,
                1 => AmberGlass,
                2 => MadderLinen,
                _ => Leaf,
            };
            let h = if x == 0 && y == 0 { 6 } else { 4 };
            plan.insert(
                (at.0 + x, at.1 + y),
                Some(Column {
                    owner: 0,
                    floor: crate::building::FOLLOW,
                    bottom: 0,
                    eave: h - 2,
                    top: h,
                    side: Leaf,
                    cap,
                }),
            );
        }
    }
}

fn tower_col(
    plan: &mut Plan,
    at: Spot,
    x: i32,
    y: i32,
    eave: u8,
    top: u8,
    side: Material,
    cap: Material,
) {
    plan.insert(
        (at.0 + x, at.1 + y),
        Some(Column {
            owner: 0,
            floor: crate::building::FOLLOW,
            bottom: 0,
            eave,
            top,
            side,
            cap,
        }),
    );
}

/// Runt vakttorn i sten med koniskt skiffertak och fönster.
fn stamp_round_watchtower(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -5i32..=5 {
            let d2 = x * x + y * y;
            if d2 > 26 {
                continue;
            }
            let dist = (d2 as f32).sqrt();
            let roof = (80. + (5.1 - dist) * 7.0).round() as u8;
            let side = if y >= 4 && x.abs() <= 1 {
                Door
            } else if (x.abs() >= 4 && y == 0) || (y <= -4 && x == 0) {
                Glass
            } else if (x + y).rem_euclid(2) == 0 {
                Stone
            } else {
                Limestone
            };
            tower_col(plan, at, x, y, 74, roof, side, Slate);
        }
    }
}

/// Fyrkantigt stentorn med krenelerad mur och varmt fyrfat på taket.
fn stamp_square_stone_tower(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -5i32..=5 {
            let edge = x.abs() == 5 || y.abs() == 5;
            let merlon = edge && (x + y).rem_euclid(2) == 0;
            let top = if merlon {
                84
            } else if edge {
                76
            } else {
                70
            };
            let side = if y == 5 && x.abs() <= 1 {
                Door
            } else if (x.abs() == 5 || y.abs() == 5) && (x == 0 || y == 0) {
                AmberGlass
            } else if x.abs() == 5 && y.abs() == 5 {
                Granite
            } else {
                Stone
            };
            tower_col(
                plan,
                at,
                x,
                y,
                68,
                top,
                side,
                if edge { Limestone } else { DockPlank },
            );
        }
    }
    tower_col(plan, at, 0, 0, 72, 74, Coal, Flame);
}

/// Tornruin i mossig sten med trasiga tinnar och grönska.
fn stamp_ruined_tower(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -5i32..=5 {
        for x in -5i32..=5 {
            let d2 = x * x + y * y;
            if d2 > 26 || (x > 2 && y > 2) {
                continue;
            }
            let h = 44 + ((x * 7 + y * 13).rem_euclid(18)) as u8;
            let mossy = (x + y).rem_euclid(3) == 0;
            let side = if mossy { MossRock } else { Stone };
            let cap = if (x * 3 + y).rem_euclid(5) == 0 {
                Leaf
            } else {
                MossRock
            };
            tower_col(plan, at, x, y, h - 4, h, side, cap);
        }
    }
}

/// Högt klock- & stentorn med spetsigt blågrått tak och varma fönster.
fn stamp_mage_tower(plan: &mut Plan, at: Spot) {
    use Material::*;
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let dist = x.abs().max(y.abs());
            let top = (92 + (4 - dist) * 10) as u8;
            let side = if y == 4 && x == 0 {
                Door
            } else if (x.abs() == 4 && y == 0) || (y.abs() == 4 && x == 0) {
                AmberGlass
            } else if x.abs() == 4 && y.abs() == 4 {
                Limestone
            } else {
                Granite
            };
            tower_col(plan, at, x, y, 86, top, side, IndigoLinen);
        }
    }
}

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
    // Nya referensbyggnader & byhus
    ChimneyTimber,
    TwinTowerKeep,
    RedTownhouse,
    StuccoTower,
    BlueForge,
    FlowerCottage,
    SlateDwelling,
    Bakery,
    Tavern,
    Windmill,
    Greenhouse,
    Chapel,
    ThatchCottage,
    // Berg, grottor & gruvor
    MineShaft,
    MineYard,
    MossCave,
    CrystalCave,
    StreamCave,
    PassBastion,
    CampfireSite,
    SignalBeacon,
    // By- och gårdsdetaljer
    FruitStall,
    ClothStall,
    Well,
    Fountain,
    Maypole,
    LanternPost,
    Woodshed,
    Cart,
    KitchenGarden,
    OakBench,
    StoneGate,
    FlowerPatch,
    // Stentorn (flera varianter)
    RoundWatchtower,
    SquareStoneTower,
    RuinedTower,
    MageTower,
    // 52 nya assets i alla kategorier
    Watermill,
    BellTower,
    TimberBarn,
    Granary,
    Gatehouse,
    TownHall,
    DockWarehouse,
    BoathouseLong,
    StoneKeepTall,
    LogCabin,
    TimberGableHouse,
    Apothecary,
    Torch,
    Brazier,
    Bonfire,
    MineElevator,
    QuarryCut,
    LavaFissure,
    IceCave,
    CliffShrine,
    PineTree,
    AncientPine,
    WeepingWillow,
    AutumnMaple,
    PalmCluster,
    BerryBush,
    MossyLog,
    LilyPond,
    WagonLoad,
    WoodPile,
    AnvilStand,
    WaterTrough,
    Scarecrow,
    PumpkinPatch,
    FlowerArch,
    BenchSet,
    GallowsSign,
    Flagpole,
    StoneAltar,
    MarketTent,
    StandingStones,
    CliffPillar,
    BoulderCluster,
    BasaltSpire,
    MossySteps,
    RockArch,
    FishingBoat,
    RowBoat,
    HarborCrane,
    StoneJetty,
    TimberBridgeSmall,
    LighthouseSmall,
    /// Seed and habitat of a tree lifted out of a painted or imported forest.
    WoodlandTree {
        source: [u16; 2],
        terrain: Terrain,
        profile: WoodlandProfile,
        shore: u8,
    },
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
                | Self::ChimneyTimber
                | Self::TwinTowerKeep
                | Self::RedTownhouse
                | Self::StuccoTower
                | Self::BlueForge
                | Self::FlowerCottage
                | Self::SlateDwelling
                | Self::Bakery
                | Self::Tavern
                | Self::Windmill
                | Self::Greenhouse
                | Self::Chapel
                | Self::ThatchCottage
                | Self::PassBastion
                | Self::RoundWatchtower
                | Self::SquareStoneTower
                | Self::RuinedTower
                | Self::MageTower
                | Self::Watermill
                | Self::BellTower
                | Self::TimberBarn
                | Self::Granary
                | Self::Gatehouse
                | Self::TownHall
                | Self::DockWarehouse
                | Self::BoathouseLong
                | Self::StoneKeepTall
                | Self::LogCabin
                | Self::TimberGableHouse
                | Self::Apothecary
        )
    }
    pub fn project_version(self) -> u32 {
        match self {
            Self::WoodlandTree { .. } => 17,
            Self::FisherCottage => 14,
            Self::ShoreStone => 12,
            Self::TimberHall | Self::Smithy | Self::WattleFence | Self::ReedBed => 11,
            Self::Keep | Self::ArchBridge => 9,
            Self::Beacon
            | Self::Boathouse
            | Self::SilverBirch
            | Self::WindJuniper
            | Self::Boulder
            | Self::Cairn
            | Self::Barrels
            | Self::Crates
            | Self::Pier => 8,
            _ => 12,
        }
    }
    pub fn spans_water(self) -> bool {
        matches!(
            self,
            Self::Pier
                | Self::ArchBridge
                | Self::FishingBoat
                | Self::RowBoat
                | Self::StoneJetty
                | Self::TimberBridgeSmall
        )
    }
    pub const GROUPS: [(&'static str, &'static [Self]); 6] = [
        (
            "Byggnader",
            &[
                Self::TimberHall,
                Self::FisherCottage,
                Self::Smithy,
                Self::Beacon,
                Self::Boathouse,
                Self::Keep,
                Self::ChimneyTimber,
                Self::TwinTowerKeep,
                Self::RedTownhouse,
                Self::StuccoTower,
                Self::BlueForge,
                Self::FlowerCottage,
                Self::SlateDwelling,
                Self::Bakery,
                Self::Tavern,
                Self::Windmill,
                Self::Greenhouse,
                Self::Chapel,
                Self::ThatchCottage,
                Self::RoundWatchtower,
                Self::SquareStoneTower,
                Self::RuinedTower,
                Self::MageTower,
                Self::Watermill,
                Self::BellTower,
                Self::TimberBarn,
                Self::Granary,
                Self::Gatehouse,
                Self::TownHall,
                Self::DockWarehouse,
                Self::BoathouseLong,
                Self::StoneKeepTall,
                Self::LogCabin,
                Self::TimberGableHouse,
                Self::Apothecary,
            ],
        ),
        (
            "Berg, grottor & gruvor",
            &[
                Self::PassBastion,
                Self::MineShaft,
                Self::MineYard,
                Self::MossCave,
                Self::CrystalCave,
                Self::StreamCave,
                Self::CampfireSite,
                Self::SignalBeacon,
                Self::Torch,
                Self::Brazier,
                Self::Bonfire,
                Self::MineElevator,
                Self::QuarryCut,
                Self::LavaFissure,
                Self::IceCave,
                Self::CliffShrine,
            ],
        ),
        (
            "Träd och buskar, strandväxter",
            &[
                Self::FlowerPatch,
                Self::SilverBirch,
                Self::WindJuniper,
                Self::ReedBed,
                Self::OakBench,
                Self::PineTree,
                Self::AncientPine,
                Self::WeepingWillow,
                Self::AutumnMaple,
                Self::PalmCluster,
                Self::BerryBush,
                Self::MossyLog,
                Self::LilyPond,
            ],
        ),
        (
            "By- och gårdsdetaljer",
            &[
                Self::WattleFence,
                Self::FruitStall,
                Self::ClothStall,
                Self::Well,
                Self::Fountain,
                Self::Maypole,
                Self::LanternPost,
                Self::Woodshed,
                Self::Cart,
                Self::KitchenGarden,
                Self::StoneGate,
                Self::WagonLoad,
                Self::WoodPile,
                Self::AnvilStand,
                Self::WaterTrough,
                Self::Scarecrow,
                Self::PumpkinPatch,
                Self::FlowerArch,
                Self::BenchSet,
                Self::GallowsSign,
                Self::Flagpole,
                Self::StoneAltar,
                Self::MarketTent,
            ],
        ),
        (
            "Sten",
            &[
                Self::Boulder,
                Self::Cairn,
                Self::ShoreStone,
                Self::StandingStones,
                Self::CliffPillar,
                Self::BoulderCluster,
                Self::BasaltSpire,
                Self::MossySteps,
                Self::RockArch,
            ],
        ),
        (
            "Hamn och broar",
            &[
                Self::Barrels,
                Self::Crates,
                Self::Pier,
                Self::ArchBridge,
                Self::FishingBoat,
                Self::RowBoat,
                Self::HarborCrane,
                Self::StoneJetty,
                Self::TimberBridgeSmall,
                Self::LighthouseSmall,
            ],
        ),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::WoodlandTree { .. } => "Skogsträd",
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
            Self::ChimneyTimber => "Korsvirkeshus",
            Self::TwinTowerKeep => "Tvillingborg",
            Self::RedTownhouse => "Rött gathus",
            Self::StuccoTower => "Stentorn",
            Self::BlueForge => "Blå smedja",
            Self::FlowerCottage => "Blommig stuga",
            Self::SlateDwelling => "Skifferstuga",
            Self::Bakery => "Bageri",
            Self::Tavern => "Värdshus",
            Self::Windmill => "Stubbkvarn",
            Self::Greenhouse => "Växthus",
            Self::Chapel => "Bykapell",
            Self::ThatchCottage => "Halmtaksstuga",
            Self::MineShaft => "Gruva med vagnar",
            Self::MineYard => "Gruvgård (3 spår)",
            Self::MossCave => "Skogsgrotta",
            Self::CrystalCave => "Malmgrotta",
            Self::StreamCave => "Bäckgrotta",
            Self::PassBastion => "Passfästning",
            Self::CampfireSite => "Lägereld",
            Self::SignalBeacon => "Vårdkase",
            Self::FruitStall => "Fruktstånd",
            Self::ClothStall => "Tygstånd",
            Self::Well => "Bybrunn",
            Self::Fountain => "Stenfontän",
            Self::Maypole => "Majstång",
            Self::LanternPost => "Lyktstolpe",
            Self::Woodshed => "Vedbod",
            Self::Cart => "Hästvagn",
            Self::KitchenGarden => "Köksträdgård",
            Self::OakBench => "Ek med bänk",
            Self::StoneGate => "Stenmur med grind",
            Self::FlowerPatch => "Blomster",
            Self::RoundWatchtower => "Runt vakttorn",
            Self::SquareStoneTower => "Fyrkantigt stentorn",
            Self::RuinedTower => "Tornruin",
            Self::MageTower => "Klock- & stentorn",
            Self::Watermill => "Vattenkvarn",
            Self::BellTower => "Klockstapel",
            Self::TimberBarn => "Timmerlada",
            Self::Granary => "Härbre",
            Self::Gatehouse => "Stadsport",
            Self::TownHall => "Rådhus",
            Self::DockWarehouse => "Hamnmagasin",
            Self::BoathouseLong => "Lång båthall",
            Self::StoneKeepTall => "Högborg",
            Self::LogCabin => "Timmerstuga",
            Self::TimberGableHouse => "Gavelhus",
            Self::Apothecary => "Apotek",
            Self::Torch => "Fackla",
            Self::Brazier => "Fyrfat",
            Self::Bonfire => "Stor brasa",
            Self::MineElevator => "Gruvhiss",
            Self::QuarryCut => "Stenbrott",
            Self::LavaFissure => "Lavaspricka",
            Self::IceCave => "Isgrotta",
            Self::CliffShrine => "Bergshelgedom",
            Self::PineTree => "Hög gran",
            Self::AncientPine => "Gammal tall",
            Self::WeepingWillow => "Tårpil",
            Self::AutumnMaple => "Höstlönn",
            Self::PalmCluster => "Palmdunge",
            Self::BerryBush => "Bärbuske",
            Self::MossyLog => "Mossig låga",
            Self::LilyPond => "Näckrosdamm",
            Self::WagonLoad => "Lastad vagn",
            Self::WoodPile => "Vedtrave",
            Self::AnvilStand => "Städ & ässja",
            Self::WaterTrough => "Vattenho",
            Self::Scarecrow => "Fågelskrämma",
            Self::PumpkinPatch => "Pumpaland",
            Self::FlowerArch => "Blomsterbåge",
            Self::BenchSet => "Parkbänk",
            Self::GallowsSign => "Värdshusskylt",
            Self::Flagpole => "Flaggstång",
            Self::StoneAltar => "Runaltare",
            Self::MarketTent => "Marknadstält",
            Self::StandingStones => "Domarring",
            Self::CliffPillar => "Rauk / Stenstod",
            Self::BoulderCluster => "Stenskravel",
            Self::BasaltSpire => "Basaltspira",
            Self::MossySteps => "Mossig trappa",
            Self::RockArch => "Stenbåge",
            Self::FishingBoat => "Fiskebåt",
            Self::RowBoat => "Eka",
            Self::HarborCrane => "Hamnkran",
            Self::StoneJetty => "Stenpir",
            Self::TimberBridgeSmall => "Liten träbro",
            Self::LighthouseSmall => "Liten hamnfyr",
        }
    }
    pub fn extent(self) -> Spot {
        match self {
            Self::WoodlandTree { .. } => (8, 8),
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
            Self::ChimneyTimber => (15, 12),
            Self::TwinTowerKeep => (17, 13),
            Self::RedTownhouse => (13, 11),
            Self::StuccoTower => (11, 12),
            Self::BlueForge => (17, 12),
            Self::FlowerCottage => (12, 11),
            Self::SlateDwelling => (16, 14),
            Self::Bakery => (11, 9),
            Self::Tavern => (11, 11),
            Self::Windmill => (7, 6),
            Self::Greenhouse => (8, 6),
            Self::Chapel => (8, 7),
            Self::ThatchCottage => (10, 6),
            Self::MineShaft => (6, 12),
            Self::MineYard => (10, 8),
            Self::MossCave => (7, 6),
            Self::CrystalCave => (6, 6),
            Self::StreamCave => (6, 7),
            Self::PassBastion => (11, 6),
            Self::CampfireSite => (4, 4),
            Self::SignalBeacon => (3, 3),
            Self::FruitStall | Self::ClothStall | Self::Woodshed => (5, 3),
            Self::Well => (3, 3),
            Self::Fountain => (4, 4),
            Self::Maypole => (4, 2),
            Self::LanternPost => (1, 1),
            Self::Cart => (6, 2),
            Self::KitchenGarden => (6, 5),
            Self::OakBench => (5, 5),
            Self::StoneGate => (6, 1),
            Self::FlowerPatch => (2, 2),
            Self::RoundWatchtower => (5, 5),
            Self::SquareStoneTower => (5, 5),
            Self::RuinedTower => (5, 5),
            Self::MageTower => (5, 5),
            Self::Watermill => (7, 5),
            Self::BellTower => (3, 3),
            Self::TimberBarn => (9, 6),
            Self::Granary => (5, 4),
            Self::Gatehouse => (9, 4),
            Self::TownHall => (10, 7),
            Self::DockWarehouse => (9, 5),
            Self::BoathouseLong => (4, 8),
            Self::StoneKeepTall => (7, 7),
            Self::LogCabin => (7, 5),
            Self::TimberGableHouse => (6, 6),
            Self::Apothecary => (6, 7),
            Self::Torch => (1, 1),
            Self::Brazier => (1, 1),
            Self::Bonfire => (2, 2),
            Self::MineElevator => (3, 3),
            Self::QuarryCut => (6, 5),
            Self::LavaFissure => (5, 4),
            Self::IceCave => (5, 4),
            Self::CliffShrine => (3, 3),
            Self::PineTree => (3, 3),
            Self::AncientPine => (4, 4),
            Self::WeepingWillow => (4, 4),
            Self::AutumnMaple => (3, 3),
            Self::PalmCluster => (4, 3),
            Self::BerryBush => (2, 2),
            Self::MossyLog => (4, 1),
            Self::LilyPond => (4, 3),
            Self::WagonLoad => (4, 2),
            Self::WoodPile => (3, 2),
            Self::AnvilStand => (1, 1),
            Self::WaterTrough => (3, 1),
            Self::Scarecrow => (1, 1),
            Self::PumpkinPatch => (3, 3),
            Self::FlowerArch => (3, 1),
            Self::BenchSet => (3, 1),
            Self::GallowsSign => (1, 1),
            Self::Flagpole => (4, 1),
            Self::StoneAltar => (2, 2),
            Self::MarketTent => (4, 3),
            Self::StandingStones => (4, 4),
            Self::CliffPillar => (2, 2),
            Self::BoulderCluster => (3, 3),
            Self::BasaltSpire => (2, 2),
            Self::MossySteps => (2, 4),
            Self::RockArch => (5, 2),
            Self::FishingBoat => (2, 5),
            Self::RowBoat => (1, 3),
            Self::HarborCrane => (5, 1),
            Self::StoneJetty => (2, 6),
            Self::TimberBridgeSmall => (5, 2),
            Self::LighthouseSmall => (3, 3),
        }
    }
    pub fn stamp(self, plan: &mut Plan, at: Spot, turn: i32, floor: u16) {
        if let Self::WoodlandTree {
            source: [gx, gy],
            terrain,
            profile,
            shore,
        } = self
        {
            for y in 0..16 {
                for x in 0..16 {
                    if let Some(column) = woodland_column(
                        terrain,
                        f32::from(gx) + (x as f32 + 0.5) / 16.,
                        f32::from(gy) + (y as f32 + 0.5) / 16.,
                        1. / 16.,
                        profile,
                        f32::from(shore) / 255.,
                    ) {
                        plan.insert(offset(at, x - 8, y - 8, turn), Some(column));
                    }
                }
            }
            return;
        }
        if let Some(builder) = self.custom_builder() {
            let mut local = Plan::new();
            builder(&mut local, (0, 0));
            let follow = matches!(
                self,
                Self::MineShaft
                    | Self::MineYard
                    | Self::MossCave
                    | Self::CrystalCave
                    | Self::StreamCave
                    | Self::PassBastion
                    | Self::CampfireSite
                    | Self::SignalBeacon
                    | Self::Torch
                    | Self::Brazier
                    | Self::Bonfire
                    | Self::MineElevator
                    | Self::QuarryCut
                    | Self::LavaFissure
                    | Self::IceCave
                    | Self::CliffShrine
                    | Self::LilyPond
                    | Self::FishingBoat
                    | Self::RowBoat
                    | Self::StoneJetty
                    | Self::TimberBridgeSmall
            );
            let target_floor = if follow {
                crate::building::FOLLOW
            } else {
                floor
            };
            for ((x, y), col) in local {
                if let Some(mut c) = col {
                    c.floor = target_floor;
                    plan.insert(offset(at, x, y, turn), Some(c));
                }
            }
            return;
        }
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
    fn custom_builder(self) -> Option<fn(&mut Plan, Spot)> {
        use crate::{reference_assets as ra, reference_caves as rc, reference_map as rm};
        Some(match self {
            Self::ChimneyTimber => rm::stamp_chimney_timber,
            Self::TwinTowerKeep => rm::stamp_twin_tower_keep,
            Self::RedTownhouse => rm::stamp_red_townhouse,
            Self::StuccoTower => rm::stamp_stucco_tower,
            Self::BlueForge => rm::stamp_blue_forge,
            Self::FlowerCottage => rm::stamp_flower_cottage,
            Self::SlateDwelling => rm::stamp_slate_dwelling,
            Self::Bakery => ra::stamp_bakery,
            Self::Tavern => ra::stamp_tavern,
            Self::Windmill => ra::stamp_windmill,
            Self::Greenhouse => ra::stamp_greenhouse,
            Self::Chapel => ra::stamp_chapel,
            Self::ThatchCottage => ra::stamp_thatch_cottage,
            Self::MineShaft => rc::stamp_mine_shaft,
            Self::MineYard => rc::stamp_mine_yard,
            Self::MossCave => rc::stamp_moss_cave,
            Self::CrystalCave => rc::stamp_crystal_cave,
            Self::StreamCave => rc::stamp_stream_cave,
            Self::PassBastion => rc::stamp_pass_bastion,
            Self::CampfireSite => rc::stamp_campfire_site,
            Self::SignalBeacon => rc::stamp_signal_beacon,
            Self::FruitStall => ra::stamp_fruit_stall,
            Self::ClothStall => ra::stamp_cloth_stall,
            Self::Well => ra::stamp_well,
            Self::Fountain => ra::stamp_fountain,
            Self::Maypole => ra::stamp_maypole,
            Self::LanternPost => ra::stamp_lantern_post,
            Self::Woodshed => ra::stamp_woodshed,
            Self::Cart => ra::stamp_cart,
            Self::KitchenGarden => ra::stamp_kitchen_garden,
            Self::OakBench => ra::stamp_oak_bench,
            Self::StoneGate => ra::stamp_stone_gate,
            Self::FlowerPatch => stamp_flower_patch,
            Self::RoundWatchtower => stamp_round_watchtower,
            Self::SquareStoneTower => stamp_square_stone_tower,
            Self::RuinedTower => stamp_ruined_tower,
            Self::MageTower => stamp_mage_tower,
            Self::Watermill => crate::more_assets::stamp_watermill,
            Self::BellTower => crate::more_assets::stamp_bell_tower,
            Self::TimberBarn => crate::more_assets::stamp_timber_barn,
            Self::Granary => crate::more_assets::stamp_granary,
            Self::Gatehouse => crate::more_assets::stamp_gatehouse,
            Self::TownHall => crate::more_assets::stamp_town_hall,
            Self::DockWarehouse => crate::more_assets::stamp_dock_warehouse,
            Self::BoathouseLong => crate::more_assets::stamp_boathouse_long,
            Self::StoneKeepTall => crate::more_assets::stamp_stone_keep_tall,
            Self::LogCabin => crate::more_assets::stamp_log_cabin,
            Self::TimberGableHouse => crate::more_assets::stamp_timber_gable_house,
            Self::Apothecary => crate::more_assets::stamp_apothecary,
            Self::Torch => crate::more_assets::stamp_torch,
            Self::Brazier => crate::more_assets::stamp_brazier,
            Self::Bonfire => crate::more_assets::stamp_bonfire,
            Self::MineElevator => crate::more_assets::stamp_mine_elevator,
            Self::QuarryCut => crate::more_assets::stamp_quarry_cut,
            Self::LavaFissure => crate::more_assets::stamp_lava_fissure,
            Self::IceCave => crate::more_assets::stamp_ice_cave,
            Self::CliffShrine => crate::more_assets::stamp_cliff_shrine,
            Self::PineTree => crate::more_assets::stamp_pine_tree,
            Self::AncientPine => crate::more_assets::stamp_ancient_pine,
            Self::WeepingWillow => crate::more_assets::stamp_weeping_willow,
            Self::AutumnMaple => crate::more_assets::stamp_autumn_maple,
            Self::PalmCluster => crate::more_assets::stamp_palm_cluster,
            Self::BerryBush => crate::more_assets::stamp_berry_bush,
            Self::MossyLog => crate::more_assets::stamp_mossy_log,
            Self::LilyPond => crate::more_assets::stamp_lily_pond,
            Self::WagonLoad => crate::more_assets::stamp_wagon_load,
            Self::WoodPile => crate::more_assets::stamp_wood_pile,
            Self::AnvilStand => crate::more_assets::stamp_anvil_stand,
            Self::WaterTrough => crate::more_assets::stamp_water_trough,
            Self::Scarecrow => crate::more_assets::stamp_scarecrow,
            Self::PumpkinPatch => crate::more_assets::stamp_pumpkin_patch,
            Self::FlowerArch => crate::more_assets::stamp_flower_arch,
            Self::BenchSet => crate::more_assets::stamp_bench_set,
            Self::GallowsSign => crate::more_assets::stamp_gallows_sign,
            Self::Flagpole => crate::more_assets::stamp_flagpole,
            Self::StoneAltar => crate::more_assets::stamp_stone_altar,
            Self::MarketTent => crate::more_assets::stamp_market_tent,
            Self::StandingStones => crate::more_assets::stamp_standing_stones,
            Self::CliffPillar => crate::more_assets::stamp_cliff_pillar,
            Self::BoulderCluster => crate::more_assets::stamp_boulder_cluster,
            Self::BasaltSpire => crate::more_assets::stamp_basalt_spire,
            Self::MossySteps => crate::more_assets::stamp_mossy_steps,
            Self::RockArch => crate::more_assets::stamp_rock_arch,
            Self::FishingBoat => crate::more_assets::stamp_fishing_boat,
            Self::RowBoat => crate::more_assets::stamp_row_boat,
            Self::HarborCrane => crate::more_assets::stamp_harbor_crane,
            Self::StoneJetty => crate::more_assets::stamp_stone_jetty,
            Self::TimberBridgeSmall => crate::more_assets::stamp_timber_bridge_small,
            Self::LighthouseSmall => crate::more_assets::stamp_lighthouse_small,
            _ => return None,
        })
    }
    pub fn depth_range(self) -> std::ops::RangeInclusive<i32> {
        let depth = self.extent().1;
        if matches!(self, Self::Pier | Self::ArchBridge) {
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
            _ => return None,
        };
        Some(cell)
    }
}
