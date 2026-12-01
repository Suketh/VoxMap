//! Stilpaket per biom.
//!
//! Ett `BiomeStyle` samlar det som gör en biom igenkännbar: husens palett,
//! växtligheten i byarna och "värmen", alltså det som får en by att kännas
//! bebodd (rök ur skorstenar, lyktsken och folk på gatorna). Motorn är
//! gemensam. En ny biom är ett nytt paket med egna värden, inte ny kod.
//!
//! Den tempererade stilen (`Medieval`) är den först utformade och används som
//! mall. De andra paketen har ännu bara de värden de hade innan paketen fanns.
use crate::building::{Material, VillageStyle};

/// Husens material.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub wall: Material,
    pub frame: Material,
    pub roof: Material,
    /// Taket på vartannat hus, för variation.
    pub alt_roof: Material,
    pub chimney: Material,
}

/// Det som får en by att kännas bebodd.
#[derive(Clone, Copy, Debug)]
pub struct Warmth {
    /// Andel hus vars skorsten ryker.
    pub smoke: f32,
    /// Rökens färg, ljus och lite varm för vedrök.
    pub smoke_rgb: [u8; 3],
    /// Lyktskenets färg.
    pub glow_rgb: [u8; 3],
    /// Bybor per hundra celler gata.
    pub walkers: f32,
    /// Klädfärger för byborna.
    pub clothes: &'static [[u8; 3]],
}

#[derive(Clone, Copy, Debug)]
pub struct BiomeStyle {
    pub palette: Palette,
    /// Lövträd eller barrträd på byns gröna platser.
    pub tree: Material,
    pub warmth: Warmth,
}

/// Jordfärger: ylle, linne, vadmal, med en röd och en blå som lyser upp.
const TEMPERATE_CLOTHES: &[[u8; 3]] = &[
    [122, 78, 52],
    [176, 158, 120],
    [94, 104, 70],
    [150, 52, 40],
    [60, 82, 128],
    [204, 190, 160],
];
const NORDIC_CLOTHES: &[[u8; 3]] = &[[92, 72, 58], [150, 140, 120], [58, 74, 96], [128, 40, 36]];
const COASTAL_CLOTHES: &[[u8; 3]] = &[[64, 90, 120], [210, 204, 186], [150, 120, 84], [40, 58, 84]];
const DESERT_CLOTHES: &[[u8; 3]] = &[
    [226, 214, 188],
    [190, 150, 96],
    [150, 64, 48],
    [60, 96, 120],
];
const JUNGLE_CLOTHES: &[[u8; 3]] = &[
    [196, 120, 52],
    [120, 150, 70],
    [210, 190, 140],
    [150, 50, 60],
];

const TEMPERATE: BiomeStyle = BiomeStyle {
    palette: Palette {
        wall: Material::Plaster,
        frame: Material::Timber,
        roof: Material::Tile,
        // Gamla projekt (v2) känns igen mot just tegel och skiffer.
        alt_roof: Material::Slate,
        chimney: Material::Stone,
    },
    tree: Material::Leaf,
    warmth: Warmth {
        smoke: 0.7,
        smoke_rgb: [214, 208, 200],
        glow_rgb: [255, 196, 108],
        walkers: 4.5,
        clothes: TEMPERATE_CLOTHES,
    },
};
const NORDIC: BiomeStyle = BiomeStyle {
    palette: Palette {
        wall: Material::Timber,
        frame: Material::Stone,
        roof: Material::Slate,
        alt_roof: Material::Tile,
        chimney: Material::Stone,
    },
    tree: Material::Pine,
    warmth: Warmth {
        smoke: 0.85,
        smoke_rgb: [206, 206, 210],
        glow_rgb: [255, 186, 96],
        walkers: 2.5,
        clothes: NORDIC_CLOTHES,
    },
};
const COASTAL: BiomeStyle = BiomeStyle {
    palette: Palette {
        wall: Material::Plaster,
        frame: Material::Slate,
        roof: Material::Slate,
        alt_roof: Material::Tile,
        chimney: Material::Stone,
    },
    tree: Material::Leaf,
    warmth: Warmth {
        smoke: 0.5,
        smoke_rgb: [222, 222, 220],
        glow_rgb: [255, 204, 120],
        walkers: 3.5,
        clothes: COASTAL_CLOTHES,
    },
};
const DESERT: BiomeStyle = BiomeStyle {
    palette: Palette {
        wall: Material::Sandstone,
        frame: Material::Sand,
        roof: Material::Sandstone,
        alt_roof: Material::Tile,
        chimney: Material::Sandstone,
    },
    tree: Material::Palm,
    warmth: Warmth {
        smoke: 0.2,
        smoke_rgb: [228, 220, 204],
        glow_rgb: [255, 176, 84],
        walkers: 3.0,
        clothes: DESERT_CLOTHES,
    },
};
const JUNGLE: BiomeStyle = BiomeStyle {
    palette: Palette {
        wall: Material::Timber,
        frame: Material::Timber,
        roof: Material::Palm,
        alt_roof: Material::Tile,
        chimney: Material::Stone,
    },
    tree: Material::Palm,
    warmth: Warmth {
        smoke: 0.35,
        smoke_rgb: [200, 204, 196],
        glow_rgb: [255, 182, 92],
        walkers: 3.0,
        clothes: JUNGLE_CLOTHES,
    },
};

impl BiomeStyle {
    /// Paketet för en bystil. `Auto` har redan lösts mot terrängen när husen
    /// byggs; här faller den tillbaka på den tempererade stilen.
    pub fn of(style: VillageStyle) -> &'static BiomeStyle {
        match style {
            VillageStyle::Classic | VillageStyle::Auto | VillageStyle::Medieval => &TEMPERATE,
            VillageStyle::Nordic => &NORDIC,
            VillageStyle::Coastal => &COASTAL,
            VillageStyle::Desert => &DESERT,
            VillageStyle::Jungle => &JUNGLE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_has_a_package_with_people_and_colours() {
        for style in VillageStyle::ALL {
            let s = BiomeStyle::of(style);
            assert!(!s.warmth.clothes.is_empty());
            assert!((0.0..=1.0).contains(&s.warmth.smoke));
            assert!(s.warmth.walkers > 0.);
        }
    }
}
