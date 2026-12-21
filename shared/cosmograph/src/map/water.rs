use crate::{Result, simulation::Genesis, terrain::View};
use isometer_space::Atlas;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeaArea {
    pub height: i64,
    pub wet: [u128; 2],
    pub total: u128,
}

impl SeaArea {
    pub fn founding(genesis: &Genesis, regions_per_site: usize) -> Result<Self> {
        let view = View::of(genesis)?;
        let side = u128::from(view.footprint.side);
        let mut wet = [0u128; 2];
        let height = view.water(*view.sites.keys().next().ok_or("empty founding")?)?;
        for &id in view.sites.keys() {
            if view.water(id)? != height {
                return Err("the founding has multiple local water levels".into());
            }
            let limits = view
                .lattice(id)?
                .submerged_columns(height, regions_per_site);
            for i in 0..2 {
                wet[i] = wet[i].checked_add(limits[i]).ok_or("sea area overflow")?;
            }
        }
        let count = view.grid.map_or(view.sites.len() as u128, |g| u128::from(g.width) * u128::from(g.height));
        let total = (side * side).checked_mul(count).ok_or("founding area overflow")?;
        if let Some(grid) = view.grid {
            let unknown = (count - view.sites.len() as u128) * side * side;
            if grid.elevation[0] == grid.elevation[1] && grid.relief[1] == 0 && grid.shape == genesis.world.shape
                && view.sites.keys().all(|&id| view.elevation(id) == Ok(grid.elevation[0]) && view.relief(id) == Ok(0))
            {
                if height > grid.elevation[0] {
                    wet = wet.map(|n| n + unknown);
                }
            } else {
                wet[1] += unknown;
            }
        }
        Ok(Self { height, wet, total })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Founding,
        map::{Grid, Layout, Sea},
    };

    fn draw(level: i64, relief: i64) -> Genesis {
        let grid = Grid {
            shape: "shape:torus".into(),
            width: 2,
            height: 2,
            side: 32,
            elevation: [0, 0],
            relief: [relief, relief],
            sea: Sea::Height { sea_height: level },
        };
        Founding {
            seed: 1403,
            sites: 4,
            map: Some(Layout::Grid(grid)),
            ..Default::default()
        }
        .generate()
        .unwrap()
    }

    #[test]
    fn count_land_once_across_wraps_and_never_flood_equality() {
        for (level, expected) in [(-1, 0), (0, 0), (1, 4096)] {
            let g = draw(level, 0);
            let area = SeaArea::founding(&g, 1).unwrap();
            assert_eq!(
                area,
                SeaArea {
                    height: level,
                    wet: [expected; 2],
                    total: 4096
                }
            );
        }
    }

    #[test]
    fn changing_the_height_does_not_redraw_the_coast() {
        let low = draw(-1, 8);
        let high = draw(1, 8);
        let before = View::of(&low).unwrap();
        let after = View::of(&high).unwrap();
        let mut exact = 0;
        for id in 0..4 {
            let lattice = after.lattice(id).unwrap();
            assert_eq!(lattice, before.lattice(id).unwrap());
            for z in 0..32 {
                for x in 0..32 {
                    exact += u128::from(lattice.numerator(x, z) < lattice.denominator());
                }
            }
        }
        let bounded = SeaArea::founding(&high, 8).unwrap();
        assert!(bounded.wet[0] <= exact && exact <= bounded.wet[1]);
        assert_eq!(SeaArea::founding(&high, 2048).unwrap().wet, [exact; 2]);
        assert!(SeaArea::founding(&low, 2048).unwrap().wet[1] <= exact);
    }

    #[test]
    fn the_signed_level_and_wet_footprint_survive_a_world_save() {
        use crate::{Execution, Session};
        let session = Session::new(draw(-2, 8), Execution::Grouped).unwrap();
        let area = SeaArea::founding(session.sim.genesis(), 2048).unwrap();
        assert_eq!(area.height, -2);
        let json = serde_json::to_vec(&session.save()).unwrap();
        let reopened = Session::load_json(&json, Execution::Grouped).unwrap();
        assert_eq!(reopened.save(), session.save());
        assert_eq!(SeaArea::founding(reopened.sim.genesis(), 2048).unwrap(), area);
    }

    #[test]
    fn the_suggestion_is_the_chosen_sites_smoothed_elevation_after_shaping() {
        for seed in (0..96).chain([175_745_444_879_347_014]) {
            for grid in [
                Grid::drawn_region(seed, 3, 2).unwrap(),
                Founding::starter_grid(seed),
            ] {
                let count = grid.width * grid.height;
                let chosen = crate::draw(seed, "map:sea", &[]) % u64::from(count);
                let world = grid.lay(seed, count).unwrap();
                let sea_height = world.sites[&chosen].conditions["terrain:elevation"];
                assert_eq!(grid.sea, Sea::Height { sea_height });
                assert!(world.sites.values().all(|s| s.conditions["terrain:water"] == sea_height));
            }
        }
    }

    #[test]
    fn old_rank_zero_resolves_the_minimum_site_not_the_datum() {
        let old = r#"{"shape":"shape:plane","width":2,"height":2,"side":32,"elevation":[40,80],"relief":[0,0],"sea_per_mille":0}"#;
        let grid: Grid = serde_json::from_str(old).unwrap();
        let layout = grid.lay(1403, 4).unwrap();
        let min = layout
            .sites
            .values()
            .map(|s| s.conditions["terrain:elevation"])
            .min()
            .unwrap();
        assert!(min >= 40);
        assert!(
            layout
                .sites
                .values()
                .all(|s| s.conditions["terrain:water"] == min)
        );
    }
}
