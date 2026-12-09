// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H18's island flood measurement (the hunks plan; brief §16): the time a
//! flood takes at budgets up to the default, over the worst case the
//! budget allows, a structure larger than it that the flood walks cell by
//! cell before it anchors. A release measurement left out of the default
//! run.

use super::*;
use crate::fixture::Grid;
use crate::store::{self, SiteStore};
use isometer_core::hunk::Settings;
use std::time::Instant;

const SIDE: u64 = 64;
const ROCK: u8 = 3;

#[test]
#[ignore = "a release measurement: island flood time at its budget"]
fn measure_flood_time_at_its_budget() {
    let grid = Grid::drawn(5, 1, 1, SIDE, false);
    let rule = crate::edit::SiteRule::of(&grid, 0).unwrap();
    let side = SIDE as i64;
    let top = (1..side - 1)
        .flat_map(|x| (1..side - 1).map(move |z| (x, z)))
        .map(|(x, z)| rule.top(x, z))
        .max()
        .unwrap();
    // A block over the interior columns, clear of the ground and the edge
    // columns that anchor, taller than the default budget's cells.
    let budget = Settings::default().flood_budget;
    let across = side - 2;
    let tall = (budget as i64).div_euclid(across * across) + 1;
    let low = top + 2;
    let mut stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
    let fill = Edit {
        op: Op::Fill(ROCK),
        shape: Shape::Box {
            min: [1, low, 1],
            max: [side - 1, low + tall, side - 1],
        },
    };
    let started = Instant::now();
    store::write(&grid, &mut stores, 0, &fill, 4).unwrap();
    eprintln!(
        "H18 flood: {} cells filled in {:?}",
        across * across * tall,
        started.elapsed()
    );
    let cut = [[side / 2, low - 1, side / 2]];
    for shift in [14, 16, 18, 20] {
        let b = 1u64 << shift;
        let started = Instant::now();
        let found = islands(&grid, 0, &stores[&0], &cut, 6, b).unwrap();
        let took = started.elapsed();
        assert!(found.is_empty(), "a block over the budget holds");
        eprintln!(
            "H18 flood: budget 2^{shift} ({b} cells) walked and anchored in {took:?}, {:.0} ns a cell",
            took.as_nanos() as f64 / b as f64
        );
    }
    // Control: the same block under a budget past its size is an island.
    let started = Instant::now();
    let found = islands(&grid, 0, &stores[&0], &cut, 6, budget * 2).unwrap();
    eprintln!(
        "H18 flood: the whole block as one island in {:?}",
        started.elapsed()
    );
    assert_eq!(found.len(), 1);
}
