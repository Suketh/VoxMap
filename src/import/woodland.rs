use super::Terrain;
use crate::building::{noise, Column, Material, FOLLOW};

// The map uses the same openings between stands as the individual tree models.
pub(crate) fn stand(gx: i32, gy: i32) -> (u32, f32) {
    let row = gy.div_euclid(6);
    let stagger = gx + (row & 1) * 3;
    let stand = noise(stagger.div_euclid(8), row);
    let cx = stagger.rem_euclid(8) as f32 - (2. + (stand & 3) as f32 * 1.12);
    let cy = gy.rem_euclid(6) as f32 - (1.25 + ((stand >> 2) & 3) as f32 * 0.92);
    let glade = cx * cx * 0.34 + cy * cy * 0.65;
    (stand, glade)
}

// Evaluate at the terrain cell so every voxel agrees on its species and neighbours.
pub(super) fn tree(kind: Terrain, gx: i32, gy: i32, dx: f32, dy: f32, seed: u32) -> Option<Column> {
    let (stand, glade) = stand(gx, gy);
    if kind != Terrain::Tree && (glade < 0.72 || seed.is_multiple_of(13)) {
        return None;
    }

    // Mirror or exchange local axes to vary the sweep of branches without
    // rotating the surrounding terrain grid or evaluating trigonometry per voxel.
    let (u, v) = if seed & 2 == 0 { (dx, dy) } else { (dy, dx) };
    let u = if seed & 4 == 0 { u } else { -u };
    let v = if seed & 8 == 0 { v } else { -v };
    let age = ((seed >> 14) & 15) as f32 / 15.;
    let scrub = kind != Terrain::Tree && (glade < 1.6 || (seed >> 5).is_multiple_of(11));
    let pine =
        kind == Terrain::Taiga || (kind == Terrain::Forest && (seed >> 10).is_multiple_of(8));
    let birch = ((seed >> 12) + (stand & 3)) % 7 < 2;
    let (base, profile, depth, bark, leaves, trunk_radius) = if scrub {
        let spread = 0.20 + age * 0.12;
        let a = dome((u + 0.07) / spread, v / (spread * 0.80));
        let b = dome((u - 0.11) / (spread * 0.68), (v - 0.08) / (spread * 0.65));
        (
            3.,
            (a * 12.).max(b * 16.),
            2.,
            Material::Timber,
            Material::Juniper,
            0.055,
        )
    } else if pine {
        // Broad lower boughs, a narrower middle tier and a tall pointed leader.
        // An octagonal plan preserves the stepped profile in building zoom.
        let a = u.abs();
        let b = v.abs();
        let r = (a.max(b) + 0.39 * a.min(b)) / (0.32 + age * 0.085);
        if r >= 1. {
            return None;
        }
        let leader = if r < 0.36 {
            0.64 + (1. - r / 0.36) * 0.36
        } else if r < 0.67 {
            0.33 + (0.67 - r) * 0.70
        } else {
            0.08 + (1. - r) * 0.49
        };
        (
            15. + age * 7.,
            leader * (40. + age * 12.),
            5.,
            Material::Timber,
            Material::Pine,
            0.068,
        )
    } else if birch {
        // Two narrow sprays above a pale trunk, with one offset from the leader.
        let width = 0.235 + age * 0.06;
        let leader = dome((u - 0.035) / width, v / (width * 0.90));
        let bough = dome((u + 0.095) / (width * 0.80), (v + 0.11) / (width * 0.73));
        (
            26. + age * 10.,
            (leader * 31.).max(bough * 22.),
            7.,
            Material::BirchBark,
            Material::Birch,
            0.068,
        )
    } else {
        // Independent high points keep an oak's spreading boughs visible from above.
        let width = 0.26 + age * 0.07;
        let leader = dome(u / width, (v + 0.015) / (width * 0.88));
        let left = dome((u + 0.15) / (width * 0.75), (v - 0.10) / (width * 0.70));
        let right = dome((u - 0.16) / (width * 0.70), (v + 0.10) / (width * 0.72));
        (
            17. + age * 10.,
            (leader * 29.).max(left * 24.).max(right * 22.),
            7.,
            Material::Timber,
            Material::Leaf,
            0.095,
        )
    };
    if profile <= 0. {
        return None;
    }
    let trunk = dx * dx + dy * dy < trunk_radius * trunk_radius;
    let top = (base + profile).ceil() as u8;
    // Thin the tips of hanging branches where their upper surface tapers down.
    let underside = ((base + depth - profile * 0.70).max(base - depth) as u8).min(top - 1);
    Some(Column {
        floor: FOLLOW,
        owner: 0,
        bottom: if trunk { 0 } else { underside },
        eave: if trunk { base as u8 } else { underside },
        top,
        side: bark,
        cap: leaves,
    })
}

fn dome(u: f32, v: f32) -> f32 {
    (1. - u * u - v * v).max(0.).sqrt()
}

#[cfg(test)]
mod tests {
    use crate::{
        building::Material,
        import::{vegetation, Terrain},
    };
    use std::collections::HashSet;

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
