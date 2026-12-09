// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H4 in the sim: a resting hunk in a site's table is in
//! the occupancy view the sim's volume reads, so places stand on it and
//! sight stops at it, and its content is answered by address; over drawn
//! spots and turns, each beside a control without the hunk.

use crate::Simulation;
use isometer_core::hunk::Hunk;
use isometer_core::hunk::{
    CubeRotation, HunkContent, MOTION_SCALE, Orientation, Placement, Rest, Support,
};
use isometer_space::Atlas;
use isometer_space::hunks::HunkTable;
use isometer_space::places::{Climb, Cover, Rules, ray, steps};

fn flat(seed: u64) -> Simulation {
    let g = crate::Founding {
        seed,
        sites: 4,
        population: 4,
        map: Some(crate::map::Layout::Grid(crate::map::Grid {
            shape: "shape:plane".into(),
            width: 2,
            height: 2,
            side: 64,
            elevation: [16, 16],
            relief: [0, 0],
            sea_per_mille: 0,
        })),
        ..Default::default()
    }
    .generate()
    .unwrap();
    Simulation::new(g, crate::Execution::Individuals).unwrap()
}

#[test]
fn a_resting_hunk_in_a_sites_table_is_in_the_sims_view() {
    let rules = Rules {
        climb: Climb { rise: 2, run: 1 },
        ..Rules::ruled(Cover::Roofed)
    };
    for seed in 70..74 {
        let mut sim = flat(seed);
        let draw = |domain: &str, n: u64| crate::draw(seed, domain, &[]) % n;
        let (top, rock) = {
            let atlas = sim.atlas().unwrap();
            (
                atlas.lift(0, 0, [0, 0]).unwrap().surface[0],
                atlas.materials().unwrap().rock,
            )
        };
        // A 2-tall block, turned about y, resting on the plane.
        let turn = CubeRotation::all()
            .filter(|r| r.apply([0, 1, 0]) == [0, 1, 0])
            .nth(draw("turn", 4) as usize)
            .unwrap();
        let content = HunkContent::from_fn([3, 2, 3], |_| rock);
        let [x, z] = [20 + draw("x", 20) as i64, 20 + draw("z", 20) as i64];
        let mut table = HunkTable::default();
        let id = table.allocate().unwrap();
        let hunk = Hunk {
            id,
            content: content.volume_ref(),
            pivot: [0; 3],
            placement: Placement {
                at: [x, top + 1, z].map(|v| v * MOTION_SCALE),
                orientation: Orientation::Cube(turn),
            },
            rest: Rest::Resting {
                on: Support::Ground,
            },
            cause: None,
            origin: None,
            revision: 0,
        };
        let cells = hunk.footprint(&content).unwrap();
        table
            .put(&sim.atlas().unwrap(), 0, hunk, content.clone())
            .unwrap();
        let (min, max) = ([x - 10, z - 10], [x + 10, z + 10]);
        let plain = sim.volume(0, min, max, 8).unwrap();
        sim.state.hunks.insert(0, table);
        assert_eq!(
            sim.atlas().unwrap().content(content.volume_ref()),
            Some(&content)
        );
        let viewed = sim.volume(0, min, max, 8).unwrap();
        for (cell, m) in &cells {
            assert_eq!(viewed.material(*cell), Some(*m));
            assert_eq!(
                plain.material(*cell),
                Some(sim.atlas().unwrap().materials().unwrap().air)
            );
        }
        let window = crate::operations::Window { min, max, depth: 8 };
        assert!(sim.site_volume(0, &window).unwrap().same_cells(&viewed));
        // A walker beside the block steps up onto it; without it, not.
        let [cx, _, cz] = cells[0].0;
        let onto = [cx, top + 3, cz];
        let beside = (1..6)
            .flat_map(|d| {
                [
                    [cx - d, top + 1, cz],
                    [cx + d, top + 1, cz],
                    [cx, top + 1, cz - d],
                    [cx, top + 1, cz + d],
                ]
            })
            .find(|at| steps(&viewed, rules, *at).iter().any(|(s, _)| *s == onto))
            .expect("no stance beside the block steps onto it");
        assert!(steps(&plain, rules, beside).iter().all(|(s, _)| *s != onto));
        // Sight across the block at its lower layer stops; without it, passes.
        let (from, to) = ([cx - 6, top + 1, cz], [cx + 6, top + 1, cz]);
        assert!(ray(&plain, from, to));
        assert!(!ray(&viewed, from, to), "seed {seed}");
    }
}
