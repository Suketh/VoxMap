use super::{near_water, ShoreArea};
use crate::world::World;

#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub struct Survey {
    pub land: usize,
    pub water: usize,
    /// Included land tiles within two terrain tiles of water, even across the selection boundary.
    pub shore: usize,
}

impl Survey {
    pub fn read(world: &World, area: &ShoreArea) -> Self {
        let mut result = Self::default();
        for y in area.min[1]..area.max[1] {
            for x in area.min[0]..area.max[0] {
                if !area.region.contains(x as f32 + 0.5, y as f32 + 0.5) {
                    continue;
                }
                let (x, y) = (x as i32, y as i32);
                let cell = world.cell(x, y);
                if cell.lake || !cell.land() {
                    result.water += 1;
                } else {
                    result.land += 1;
                    result.shore += usize::from(near_water(world, x, y));
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atlas::{Region, RegionKind},
        example::Scene,
    };

    #[test]
    fn borgfors_survey_counts_ocean_river_banks_and_inland_inside_the_region() {
        let (world, _) = Scene::Borgfors.build();
        let inside = ShoreArea::rectangle([506, 370], [510, 374], &world).unwrap();
        let inland = Survey::read(&world, &inside);
        assert_eq!((inland.land, inland.water, inland.shore), (25, 0, 0));
        let coast = ShoreArea::new(
            Region {
                name: "Borgfors strand".into(),
                kind: RegionKind::District,
                border: vec![
                    [495, 378],
                    [513, 378],
                    [513, 395],
                    [506, 395],
                    [506, 387],
                    [495, 387],
                ],
            },
            &world,
        )
        .unwrap();
        let river = Survey::read(&world, &coast);
        assert_eq!(river.land + river.water, 18 * 17 - 11 * 8);
        assert!(river.water > 0 && river.shore > 0 && river.shore < river.land);
        let top = Survey::read(
            &world,
            &ShoreArea::rectangle([495, 378], [512, 386], &world).unwrap(),
        );
        let leg = Survey::read(
            &world,
            &ShoreArea::rectangle([506, 387], [512, 394], &world).unwrap(),
        );
        assert_eq!(river.water, top.water + leg.water);
        assert_eq!(river.shore, top.shore + leg.shore);

        let ocean = world
            .base
            .level
            .cells
            .iter()
            .position(|c| !c.land())
            .unwrap();
        let w = world.base.level.w;
        let ocean = [(ocean % w) as u32, (ocean / w) as u32];
        let tile = ShoreArea::rectangle(ocean, ocean, &world).unwrap();
        let sea = Survey::read(&world, &tile);
        assert_eq!((sea.land, sea.water, sea.shore), (0, 1, 0));
    }

    #[test]
    fn full_size_concave_survey_with_128_vertices() {
        let (world, _) = Scene::Borgfors.build();
        // Sawtooth borders span most rows, exercising the largest supported
        // extent and number of edges together.
        let x = |i: u32| 480 + if i == 63 { 64 } else { i };
        let border = (0..64)
            .map(|i| [x(i), 352 + i % 2 * 31])
            .chain((0..64).rev().map(|i| [x(i), 416 - i % 2 * 31]))
            .collect();
        let coast = ShoreArea::new(
            Region {
                name: "Flodvikar".into(),
                kind: RegionKind::Landscape,
                border,
            },
            &world,
        )
        .unwrap();
        assert_eq!(coast.size(), [64, 64]);
        assert_eq!(coast.region.border.len(), 128);
        let mut durations = Vec::new();
        for _ in 0..11 {
            let time = std::time::Instant::now();
            let result = std::hint::black_box(Survey::read(&world, &coast));
            durations.push(time.elapsed());
            assert!((1..4096).contains(&(result.land + result.water)));
            assert!(result.shore <= result.land);
        }
        durations.sort_unstable();
        println!(
            "Områdesanalys, 64 × 64 rutor och 128 hörn: median {:?}, max {:?}",
            durations[5], durations[10]
        );
    }
}
