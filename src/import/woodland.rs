use super::{plant_offset, Terrain};
use crate::building::{noise, Column, Material, FOLLOW};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WoodlandMix {
    #[default]
    Mixed,
    Spruce,
    Birch,
    Oak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WoodlandProfile {
    pub density: u8,
    pub mix: WoodlandMix,
}

impl Default for WoodlandProfile {
    fn default() -> Self {
        Self {
            density: 65,
            mix: WoodlandMix::Mixed,
        }
    }
}

// Staggered seed areas control both the gaps and the local composition of a stand.
pub(crate) fn stand(gx: i32, gy: i32) -> (u32, f32) {
    let row = gy.div_euclid(6);
    let stagger = gx + (row & 1) * 3;
    let stand = noise(stagger.div_euclid(8), row);
    let cx = stagger.rem_euclid(8) as f32 - (2. + (stand & 3) as f32 * 1.12);
    let cy = gy.rem_euclid(6) as f32 - (1.25 + ((stand >> 2) & 3) as f32 * 0.92);
    (stand, cx * cx * 0.34 + cy * cy * 0.65)
}

#[derive(Clone, Copy)]
enum Form {
    Scrub,
    Spruce,
    Birch,
    Oak,
}

// Decide per terrain cell. Increasing density fills gaps without changing
// species or age under an existing trunk. Trees on an imported map may be solitary.
fn specimen(
    kind: Terrain,
    gx: i32,
    gy: i32,
    profile: WoodlandProfile,
    shore: f32,
) -> Option<(Form, u32)> {
    if profile.density == 0 || !kind.woodland() {
        return None;
    }
    let seed = noise(gx, gy);
    let (stand, glade) = stand(gx, gy);
    // Movable instances serialize this factor as a byte. Use the same thresholds
    // in the original stand and in a subsequently reconstructed crown.
    let shore = f32::from((shore * 255. + 0.5) as u8) / 255.;
    if kind != Terrain::Tree {
        // The middle brush setting keeps the occupied cells of existing inland
        // maps. Thin the stand margin first, then individuals further inside.
        let growth = if glade < 0.72 || seed.is_multiple_of(13) {
            65. + (seed % 35) as f32
        } else {
            let margin = 1. - (glade / 3.).min(1.);
            ((seed % 65) as f32 + 13. * margin).min(64.)
        };
        if growth >= f32::from(profile.density.min(100)) * (1. - shore * 0.72) {
            return None;
        }
    }
    let rank = (seed >> 14) % 100;
    let form = if kind != Terrain::Tree
        && (rank < (shore * shore * 86.) as u32
            || (profile.mix == WoodlandMix::Mixed && glade < 1.7 && rank < 68))
    {
        Form::Scrub
    } else {
        match profile.mix {
            WoodlandMix::Spruce => Form::Spruce,
            WoodlandMix::Birch => Form::Birch,
            WoodlandMix::Oak => Form::Oak,
            WoodlandMix::Mixed if kind == Terrain::Taiga => Form::Spruce,
            WoodlandMix::Mixed => {
                // A few outsiders break up a dominant local species. Birch also
                // colonises the inner margin between tall timber and the wet bank.
                let species = if rank < 74 { stand } else { seed >> 7 };
                if shore > 0.28 && rank < 58 {
                    Form::Birch
                } else {
                    match species % 8 {
                        0 | 1 => Form::Spruce,
                        2..=4 => Form::Birch,
                        _ => Form::Oak,
                    }
                }
            }
        }
    };
    Some((form, seed))
}

fn age(seed: u32) -> f32 {
    ((seed >> 19) & 15) as f32 / 15.
}

// Mean fraction of the cell under a crown. Includes the gaps of the same stand
// as the detailed geometry, so a painted clearing survives the zoom transition.
pub fn woodland_coverage(
    kind: Terrain,
    gx: i32,
    gy: i32,
    profile: WoodlandProfile,
    shore: f32,
) -> f32 {
    let Some((form, seed)) = specimen(kind, gx, gy, profile, shore) else {
        return 0.;
    };
    let (young, old) = match form {
        Form::Scrub => (0.14, 0.24),
        Form::Spruce => (0.17, 0.33),
        Form::Birch => (0.15, 0.27),
        Form::Oak => (0.28, 0.46),
    };
    young + age(seed) * (old - young)
}

pub fn woodland_column(
    kind: Terrain,
    x: f32,
    y: f32,
    step: f32,
    profile: WoodlandProfile,
    shore: f32,
) -> Option<Column> {
    if step > 1. {
        return None;
    }
    let (gx, gy) = (x.floor() as i32, y.floor() as i32);
    let (form, seed) = specimen(kind, gx, gy, profile, shore)?;
    let (ox, oy) = plant_offset(seed);
    let (dx, dy) = (x - gx as f32 - ox, y - gy as f32 - oy);
    // Eight orientations, including reflections. Keep all sampling anchored to
    // local coordinates so camera rotation and level of detail cannot move a limb.
    let (u, v) = if seed & 2 == 0 { (dx, dy) } else { (dy, dx) };
    let u = if seed & 4 == 0 { u } else { -u };
    let v = if seed & 8 == 0 { v } else { -v };
    let age = age(seed);
    let (base, rise, depth, limb, wood, leaves) = match form {
        Form::Scrub => {
            let w = 0.19 + age * 0.075;
            let peak = spray(u + 0.065, v, w, w * 0.82)
                .max(0.65 * spray(u - 0.12, v - 0.065, w * 0.7, w * 0.67))
                .max(0.48 * spray(u - 0.03, v + 0.115, w * 0.67, w * 0.55));
            (
                4.,
                peak.sqrt() * (11. + 5. * age),
                3.,
                false,
                Material::Timber,
                Material::Juniper,
            )
        }
        Form::Spruce => {
            // Alternating long diagonal and axial boughs below three successively
            // narrower whorls. Leave a bare stem under the downturned lowest skirt.
            let (a, b) = (u.abs(), v.abs());
            let major = a.max(b);
            let minor = a.min(b);
            let r = (major + 0.71 * minor.min(major - minor)) / (0.255 + age * 0.08);
            if r >= 1. {
                return None;
            }
            let leader = if r < 0.26 {
                1. - r * 1.12
            } else if r < 0.52 {
                0.64 - (r - 0.26) * 1.05
            } else if r < 0.76 {
                0.33 - (r - 0.52) * 0.71
            } else {
                0.13 - (r - 0.76) * 0.40
            };
            (
                11. + age * 5.,
                leader * (45. + age * 14.),
                5.,
                false,
                Material::Timber,
                Material::Pine,
            )
        }
        Form::Birch => {
            // A high, narrow leader above two offset, smaller sprays. Air between
            // the lower shoots exposes the white fork when viewed from the side.
            let w = 0.175 + age * 0.048;
            let leader = spray(u - 0.038, v, w, w * 1.08);
            let left = spray(u + 0.16, v + 0.07, w * 0.70, w * 0.74);
            let right = spray(u - 0.06, v - 0.175, w * 0.64, w * 0.72);
            let peak = leader.max(left * 0.52).max(right * 0.34);
            let fork = (-u > 0. && (v - u * 0.46).abs() < 0.038)
                || (v > 0. && (u - v * 0.34).abs() < 0.032);
            (
                24. + age * 10.,
                peak.sqrt() * (26. + age * 11.),
                7.,
                fork,
                Material::BirchBark,
                Material::Birch,
            )
        }
        Form::Oak => {
            // A low trunk forks towards asymmetric, rounded masses. The outer
            // boughs remain broad while the saddle between them exposes the fork.
            let w = 0.205 + age * 0.045;
            let leader = spray(u + 0.038, v + 0.015, w, w * 0.95);
            let left = spray(u + 0.195, v - 0.095, w * 0.86, w * 0.73);
            let right = spray(u - 0.17, v + 0.10, w * 0.88, w * 0.84);
            let front = spray(u - 0.085, v - 0.19, w * 0.79, w * 0.72);
            let peak = leader.max(left * 0.74).max(right * 0.91).max(front * 0.63);
            let fork = (v + u * 0.51).abs() < 0.053 || (v > 0. && (u - v * 0.45).abs() < 0.045);
            (
                14. + age * 9.,
                peak.sqrt() * (22. + age * 12.),
                7.,
                fork,
                Material::Timber,
                Material::Leaf,
            )
        }
    };
    if rise <= 0. {
        return None;
    }
    let radius2 = u * u + v * v;
    let trunk_radius = match form {
        Form::Scrub => 0.048,
        Form::Spruce | Form::Birch => 0.065,
        Form::Oak => 0.075 + age * 0.04,
    };
    let top = (base + rise).ceil() as u8;
    let underside = ((base + depth - rise * 0.58).max(base - depth * 0.65) as u8).min(top - 1);
    let (bottom, eave) = if radius2 < trunk_radius * trunk_radius {
        (0, base as u8)
    } else if limb && radius2 < 0.057 {
        let reach = (radius2 / 0.057).min(1.);
        ((base * (0.34 + reach * 0.53)) as u8, (base + 2.) as u8)
    } else {
        (underside, underside)
    };
    Some(Column {
        floor: FOLLOW,
        owner: 0,
        bottom,
        eave: eave.min(top),
        top,
        side: wood,
        cap: leaves,
    })
}

// Compare squared lobe heights first; take just one square root for a crown.
fn spray(x: f32, y: f32, half_width: f32, half_length: f32) -> f32 {
    (1. - (x / half_width).powi(2) - (y / half_length).powi(2)).max(0.)
}

#[cfg(test)]
mod tests {
    use super::{woodland_column, woodland_coverage, WoodlandMix, WoodlandProfile};
    use crate::{
        building::Material,
        import::{vegetation, Terrain},
    };
    use std::collections::HashSet;

    #[test]
    fn thinning_keeps_surviving_trees_and_shores_grade_into_scrub() {
        let profile = |density| WoodlandProfile {
            density,
            mix: WoodlandMix::Mixed,
        };
        let mut sparse = 0;
        let mut inland = 0;
        let mut bank = 0;
        let mut scrub = 0;
        for y in 0..32 {
            for x in 0..32 {
                let coverage = |density, shore| {
                    woodland_coverage(Terrain::Forest, x, y, profile(density), shore)
                };
                let sample = |density, shore| {
                    let (tx, ty) = crate::building::center(crate::import::trunk_cell(x, y));
                    woodland_column(Terrain::Forest, tx, ty, 1. / 16., profile(density), shore)
                };
                assert_eq!(coverage(0, 0.), 0.);
                assert!(sample(0, 0.).is_none());
                if coverage(25, 0.) > 0. {
                    sparse += 1;
                    assert_eq!(sample(25, 0.), sample(80, 0.));
                }
                assert_eq!(sample(80, 0.).is_some(), coverage(80, 0.) > 0.);
                inland += usize::from(coverage(80, 0.) > 0.);
                if let Some(tree) = sample(80, 1.) {
                    bank += 1;
                    scrub += usize::from(tree.cap == Material::Juniper);
                    assert!(coverage(80, 1.) > 0.);
                }
            }
        }
        assert!(sparse > 0 && sparse * 2 < inland);
        assert!(bank > 0 && bank * 2 < inland && scrub * 4 > bank * 3);
    }

    #[test]
    fn planted_species_have_distinct_voxel_silhouettes() {
        let shape = |mix| {
            let mut cells = 0;
            let mut height = 0;
            let mut bark = 0;
            let mut cap = None;
            for y in 0..16 {
                for x in 0..16 {
                    let (px, py) = crate::building::center((16 * 3 + x, 16 * 3 + y));
                    if let Some(c) = woodland_column(
                        Terrain::Tree,
                        px,
                        py,
                        1. / 16.,
                        WoodlandProfile { density: 100, mix },
                        0.,
                    ) {
                        assert!(c.valid());
                        cells += 1;
                        height = height.max(c.top);
                        bark += usize::from(c.eave > c.bottom && c.bottom > 0);
                        cap = Some(c.cap);
                    }
                }
            }
            (cells, height, bark, cap.unwrap())
        };
        let (spruce, spruce_height, _, needles) = shape(WoodlandMix::Spruce);
        let (birch, _, forks, birch_leaves) = shape(WoodlandMix::Birch);
        let (oak, oak_height, limbs, oak_leaves) = shape(WoodlandMix::Oak);
        assert_eq!(
            (needles, birch_leaves, oak_leaves),
            (Material::Pine, Material::Birch, Material::Leaf)
        );
        assert!(oak > spruce && oak > birch && spruce_height > oak_height);
        assert!(forks > 0 && limbs > 0);
    }

    #[test]
    fn woodland_forms_stands_with_clearings_and_stable_species() {
        let mut species = HashSet::new();
        let mut adjoining_gaps = 0;
        for y in 0..24 {
            for x in 0..32 {
                let center = |ix: i32, terrain, step| {
                    vegetation(terrain, ix as f32 + 0.5, y as f32 + 0.5, step)
                };
                let sample = center(x, Terrain::Forest, 1.);
                assert_eq!(sample, center(x, Terrain::Forest, 1. / 16.));
                let (_, glade) = super::stand(x, y);
                let legacy_trunk =
                    glade >= 0.72 && !crate::building::noise(x, y).is_multiple_of(13);
                assert_eq!(
                    woodland_coverage(Terrain::Forest, x, y, WoodlandProfile::default(), 0.) > 0.,
                    legacy_trunk
                );
                if let Some(c) = sample {
                    assert!(c.valid() && c.top < 5 * 16);
                    species.insert((c.side, c.cap));
                } else if center(x + 1, Terrain::Forest, 1.).is_none() {
                    adjoining_gaps += 1;
                }
                // A map's individually marked tree survives inside a glade.
                assert!(center(x, Terrain::Tree, 1.).is_some());
            }
        }
        for (trunk, crown) in [
            (Material::Timber, Material::Pine),
            (Material::BirchBark, Material::Birch),
            (Material::Timber, Material::Leaf),
            (Material::Timber, Material::Juniper),
        ] {
            assert!(species.contains(&(trunk, crown)));
        }
        assert!(adjoining_gaps > 12);
    }

    #[test]
    fn building_over_a_trunk_clears_the_whole_tree_and_undo_restores_it() {
        use crate::{
            building::{center, Column, Plan, FOLLOW},
            import::{interpret, trunk_cell, Source, Swatch},
            terrain::height,
            view::Camera,
            world::World,
        };
        use eframe::egui::pos2;
        let green = [35, 100, 42];
        let base = interpret(
            std::sync::Arc::new(Source {
                name: "Lund".into(),
                original_size: [16, 16],
                image: image::RgbaImage::from_pixel(16, 16, image::Rgba([35, 100, 42, 255])),
            }),
            vec![Swatch {
                rgb: green,
                terrain: Terrain::Tree,
            }],
        );
        let mut world = World::new(base);
        let camera = Camera {
            scale: 128.,
            voxel: true,
            ..Default::default()
        };
        let trunk = trunk_cell(5, 5);
        let road = Some(Column {
            floor: FOLLOW,
            owner: 0,
            bottom: 0,
            eave: 2,
            top: 2,
            side: Material::Gravel,
            cap: Material::Gravel,
        });
        let (px, py) = center((trunk.0 + 2, trunk.1));
        let tip = pos2(px, py);
        let original = height(camera, tip, &world);
        let ground = world.surface(px, py).0;
        assert!(original > ground + 0.5);
        world.build.apply(Plan::from([((5 * 16, 5 * 16), road)]));
        assert_eq!(height(camera, tip, &world), original);
        let change = world.build.apply(Plan::from([(trunk, road)]));
        assert!((height(camera, tip, &world) - ground).abs() < 0.02);
        world.build.replay(&change, false);
        assert_eq!(height(camera, tip, &world), original);
    }
}
