// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H7's geometric half over seeded draws (the hunks plan): a settled hunk
//! rests on the grid, clear and supported, the same on every run; a snap
//! with no clear candidate inside the radius is refused; the speed bound
//! admits exactly the displacements within it. Each beside a control.

use super::*;
use crate::draw;
use crate::fixture::Grid;
use crate::store::{self, Baseline, SiteStore};
use isometer_core::hunk::{
    ActId, CubeRotation, MOTION_SCALE, Orientation, Placement, Quat, Rest, Settings, Support,
};
use std::collections::BTreeSet;

const SIDE: u64 = 64;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

/// The top solid cell of column (x, z) of `site`, and whether air is above.
fn ground(grid: &Grid, site: SiteId, x: i64, z: i64) -> i64 {
    let b = Baseline::of(grid, site).unwrap();
    let m = grid.materials().unwrap();
    (0..512)
        .rev()
        .find(|y| b.material([x, *y, z]) != m.air)
        .unwrap()
}

fn solid(seed: u64, i: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], 4) as u32);
    HunkContent::from_fn(size, |_| 3)
}

/// A free placement near drawn cube rotation `turn`: its quat nudged and
/// its position off the cells by a drawn fraction.
fn loose(seed: u64, turn: CubeRotation, at: [i64; 3]) -> Placement {
    let q = turn.quat().parts();
    let nudge = |k: u64| (r(seed, "nudge", &[k], 1 << 24) as i64) - (1 << 23);
    let q = Quat::normalized([
        q[0] + nudge(0),
        q[1] + nudge(1),
        q[2] + nudge(2),
        q[3] + nudge(3),
    ])
    .unwrap()
    .canonical();
    let off = |k: u64| r(seed, "off", &[k], MOTION_SCALE as u64) as i64 - MOTION_SCALE / 2;
    Placement {
        at: [0, 1, 2].map(|k| at[k] * MOTION_SCALE + off(k as u64)),
        orientation: Orientation::Free(q),
    }
}

fn moving(content: &HunkContent, placement: Placement) -> Hunk {
    Hunk {
        id: HunkId(0),
        content: content.volume_ref(),
        pivot: [0; 3],
        placement,
        rest: Rest::Moving,
        cause: None,
        origin: None,
        revision: 0,
    }
}

#[test]
fn a_settled_hunk_rests_on_the_grid_clear_and_supported() {
    let settings = Settings::default();
    for seed in 0..6 {
        let grid = Grid::drawn(seed, 2, 2, SIDE, false);
        let stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
        let tables: BTreeMap<SiteId, HunkTable> = BTreeMap::new();
        let content = solid(seed, 0);
        let turn = CubeRotation::all()
            .nth(r(seed, "turn", &[], 24) as usize)
            .unwrap();
        let [x, z] = [
            16 + r(seed, "x", &[], 32) as i64,
            16 + r(seed, "z", &[], 32) as i64,
        ];
        let high = ground(&grid, 0, x, z) + 24;
        let hunk = moving(&content, loose(seed, turn, [x, high, z]));
        let settled = settle(&grid, 0, &stores, &tables, &hunk, &content, &settings)
            .unwrap()
            .expect("it settles");
        assert!(
            settled.keeps_rest() && matches!(settled.rest, Rest::Resting { .. }),
            "seed {seed}"
        );
        let (rot, _) = settled.placement.on_grid(settled.pivot).unwrap();
        assert_eq!(rot, turn, "seed {seed}: the nearest cube rotation");
        admit(&grid, 0, &stores, &tables, &settled, &content).unwrap();
        assert!(
            support(&grid, 0, &stores, &tables, &settled, &content)
                .unwrap()
                .is_some()
        );
        // One cell lower is not clear: it lies on what holds it.
        let mut lower = settled.clone();
        lower.placement.at[1] -= MOTION_SCALE;
        assert!(
            admit(&grid, 0, &stores, &tables, &lower, &content).is_err(),
            "seed {seed}"
        );
        // The same on every run.
        assert_eq!(
            settle(&grid, 0, &stores, &tables, &hunk, &content, &settings).unwrap(),
            Some(settled)
        );
        // Control: high in the air, a snap that needs support finds none
        // inside its radius.
        assert_eq!(
            snap(&grid, 0, &stores, &tables, &hunk, &content, &settings, true).unwrap(),
            None
        );
    }
}

#[test]
fn a_snap_with_no_clear_candidate_is_refused() {
    for seed in 10..14 {
        let grid = Grid::drawn(seed, 2, 2, SIDE, false);
        let stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
        let tables: BTreeMap<SiteId, HunkTable> = BTreeMap::new();
        let content = solid(seed, 0);
        let [x, z] = [
            16 + r(seed, "x", &[], 32) as i64,
            16 + r(seed, "z", &[], 32) as i64,
        ];
        let deep = ground(&grid, 0, x, z) - 12;
        let hunk = moving(&content, loose(seed, CubeRotation::IDENTITY, [x, deep, z]));
        let tight = Settings {
            snap_radius: 2,
            ..Settings::default()
        };
        assert_eq!(
            snap(&grid, 0, &stores, &tables, &hunk, &content, &tight, false).unwrap(),
            None,
            "seed {seed}"
        );
        assert_eq!(
            settle(&grid, 0, &stores, &tables, &hunk, &content, &tight).unwrap(),
            None
        );
        // Control: a radius that reaches the air above finds a clear place.
        let wide = Settings {
            snap_radius: 20,
            ..Settings::default()
        };
        let found = snap(&grid, 0, &stores, &tables, &hunk, &content, &wide, true)
            .unwrap()
            .expect("a place in reach");
        admit(&grid, 0, &stores, &tables, &found, &content).unwrap();
    }
}

#[test]
fn the_speed_bound_admits_what_lies_within_it() {
    for seed in 20..60 {
        let last = Placement {
            at: [0, 1, 2].map(|k| r(seed, "at", &[k], 1 << 30) as i64),
            orientation: Orientation::Cube(CubeRotation::IDENTITY),
        };
        let d = [0, 1, 2]
            .map(|k| r(seed, "d", &[k], 40 * MOTION_SCALE as u64) as i64 - 20 * MOTION_SCALE);
        let next = Placement {
            at: [0, 1, 2].map(|k| last.at[k] + d[k]),
            ..last
        };
        let bound = r(seed, "bound", &[], 30);
        let d2: i128 = d.iter().map(|v| i128::from(*v).pow(2)).sum();
        let b = i128::from(bound) * i128::from(MOTION_SCALE);
        assert_eq!(within(&last, &next, bound), d2 <= b * b, "seed {seed}");
        assert!(within(&last, &last, 0));
    }
}

#[test]
fn a_cut_under_a_resting_stack_releases_it_and_a_cut_beside_it_does_not() {
    let settings = Settings::default();
    for seed in 30..34 {
        let grid = Grid::drawn(seed, 2, 2, SIDE, false);
        let mut stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
        let mut tables: BTreeMap<SiteId, HunkTable> = BTreeMap::new();
        let [x, z] = [
            16 + r(seed, "x", &[], 32) as i64,
            16 + r(seed, "z", &[], 32) as i64,
        ];
        let high = ground(&grid, 0, x, z) + 12;
        // Two drawn boxes of one width dropped in turn on the same columns:
        // the second lands on the first.
        let lower = solid(seed, 0);
        let [w, _, d] = lower.size;
        let upper = HunkContent::from_fn([w, 1 + r(seed, "tall", &[], 4) as u32, d], |_| 3);
        for (i, content) in [lower, upper].into_iter().enumerate() {
            let mut hunk = moving(
                &content,
                loose(
                    seed + i as u64,
                    CubeRotation::IDENTITY,
                    [x, high + 8 * i as i64, z],
                ),
            );
            hunk.id = tables.entry(0).or_default().allocate().unwrap();
            let settled = settle(&grid, 0, &stores, &tables, &hunk, &content, &settings)
                .unwrap()
                .expect("it settles");
            tables
                .get_mut(&0)
                .unwrap()
                .put(&grid, 0, settled, content)
                .unwrap();
        }
        let all = |t: &BTreeMap<SiteId, HunkTable>| t[&0].all(&grid, 0).unwrap();
        let first = all(&tables)[&HunkId(0)].clone();
        assert!(
            matches!(
                all(&tables)[&HunkId(1)].rest,
                Rest::Resting {
                    on: Support::Hunk(HunkId(0))
                }
            ),
            "seed {seed}"
        );
        let sites = BTreeSet::from([0]);
        let content = tables[&0].content(&grid, first.content).unwrap().clone();
        let cells = first.footprint(&content).unwrap();
        let bottom = cells.iter().map(|(c, _)| c[1]).min().unwrap();
        let m = grid.materials().unwrap();
        // Control: a cut well beside the stack releases nothing.
        let far = if x < 32 { x + 12 } else { x - 12 };
        let beside: BTreeMap<[i64; 3], u8> =
            (1..=3).map(|d| ([far, bottom - d, z], m.air)).collect();
        store::put(&grid, &mut stores, BTreeMap::from([(0, beside)]), 4).unwrap();
        assert!(
            unsupported(&grid, &sites, &stores, &mut tables, Some(ActId(7)))
                .unwrap()
                .is_empty(),
            "seed {seed}"
        );
        // The cells under the lower box, cut three deep.
        let under: BTreeMap<[i64; 3], u8> = cells
            .iter()
            .flat_map(|(c, _)| (1..=3).map(move |d| [c[0], bottom - d, c[2]]))
            .map(|c| (c, m.air))
            .collect();
        store::put(&grid, &mut stores, BTreeMap::from([(0, under)]), 4).unwrap();
        let released = unsupported(&grid, &sites, &stores, &mut tables, Some(ActId(7))).unwrap();
        assert_eq!(
            released,
            vec![(0, HunkId(0)), (0, HunkId(1))],
            "seed {seed}: the lower, then what it held"
        );
        for h in all(&tables).values() {
            assert_eq!(h.rest, Rest::Moving);
            assert_eq!(h.cause, Some(ActId(7)));
        }
    }
}
