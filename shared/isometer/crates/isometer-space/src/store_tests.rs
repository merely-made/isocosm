// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H3's checks over seeded draws (the hunks plan): the stored volume
//! against the replay it replaces, which is kept here as the oracle and
//! nowhere else; undo by patch; a saved store read back. Each beside a
//! control that must fail.

use super::*;
use crate::edit::{Moved, Op, Shape};
use crate::fixture::Grid;
use crate::volume::Volume;
use crate::{Atlas, draw};
use isometer_core::hunk::{CubeRotation, HunkContent, Quat};

const SIDE: u64 = 64;
const RETAIN: usize = 1024;
/// Rock held under each window's lowest soil: deep enough that no drawn
/// edit reaches below it, which the replay refuses.
const DEPTH: i64 = 128;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

/// A drawn content up to 6 a side, about half solid, of the grid's soil,
/// rock and a third material.
fn content(seed: u64, i: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], 6) as u32);
    HunkContent::from_fn(size, |v| {
        let d = r(
            seed,
            "voxel",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            6,
        );
        if d < 3 { 0 } else { d as u8 - 1 }
    })
}

/// Drawn histories: SP4's spheres, boxes and routes with oriented boxes,
/// walls and edits by content among them, near the drawn sites' surfaces,
/// some reaching across borders. The grid learns each drawn content.
fn history(seed: u64, grid: &mut Grid, n: u64) -> Vec<(SiteId, Edit)> {
    let mut out = crate::edit::tests::edits(seed, grid, n);
    for i in 0..n / 2 {
        let site = r(seed, "site", &[i], grid.width * grid.height);
        let [x, z] = [1, 2].map(|k| r(seed, "column", &[i, k], SIDE + 8) as i64 - 4);
        let top = crate::edit::SiteRule::of(grid, site)
            .unwrap()
            .top(x.clamp(0, SIDE as i64 - 1), z.clamp(0, SIDE as i64 - 1));
        let y = top - 3 + r(seed, "height", &[i], 6) as i64;
        let (shape, op) = match r(seed, "kind", &[i], 4) {
            0 => {
                let q = Quat::normalized(
                    [0, 1, 2, 3].map(|k| r(seed, "quat", &[i, k], 2001) as i64 - 1000),
                )
                .unwrap_or_else(|| CubeRotation::all().next().unwrap().quat());
                let shape = Shape::OrientedBox {
                    centre: [2 * x, 2 * y, 2 * z],
                    half: [0, 1, 2].map(|k| 1 + r(seed, "half", &[i, k], 8)),
                    orientation: q.canonical(),
                };
                (shape, Op::Carve)
            },
            1 => {
                let points = (0..1 + r(seed, "points", &[i], 3))
                    .map(|j| [x + 3 * j as i64, y, z + r(seed, "bend", &[i, j], 5) as i64])
                    .collect();
                let shape = Shape::Wall {
                    points,
                    thickness: 1 + r(seed, "thick", &[i], 3),
                    height: 1 + r(seed, "tall", &[i], 4),
                };
                (shape, Op::Fill(2 + r(seed, "fill", &[i], 2) as u8))
            },
            k => {
                let held = content(seed, i);
                let address = held.volume_ref();
                grid.contents.insert(address, held);
                let rotation = CubeRotation::all()
                    .nth(r(seed, "rotation", &[i], 24) as usize)
                    .unwrap();
                let shape = Shape::Content {
                    content: address,
                    at: [x, y, z],
                    rotation,
                    flipped: false,
                };
                (shape, if k == 2 { Op::Stamp } else { Op::Carve })
            },
        };
        let at = r(seed, "slot", &[i], out.len() as u64 + 1) as usize;
        out.insert(at, (site, Edit { op, shape }));
    }
    out
}

fn written(grid: &Grid, history: &[(SiteId, Edit)]) -> BTreeMap<SiteId, SiteStore<u8>> {
    let mut stores = BTreeMap::new();
    for (site, edit) in history {
        write(grid, &mut stores, *site, edit, RETAIN).unwrap();
    }
    stores
}

fn full(grid: &Grid, site: SiteId, store: &SiteStore<u8>) -> Volume {
    Volume::stored(grid, site, [0, 0], [SIDE as i64; 2], DEPTH, store).unwrap()
}

#[test]
fn the_stored_volume_is_the_replayed_volume() {
    let mut differed = 0;
    for (seed, torus) in [(3101, false), (3102, true)] {
        let mut grid = Grid::drawn(seed, 2, 2, SIDE, torus);
        let history = history(seed, &mut grid, 30);
        let stores = written(&grid, &history);
        let none = empty(RETAIN);
        assert!(stores.values().any(|s| s.deviation_count() > 0));
        for site in grid.sites() {
            let store = stores.get(&site).unwrap_or(&none);
            let replay =
                Volume::lift(&grid, site, [0, 0], [SIDE as i64; 2], DEPTH, &history).unwrap();
            let stored = full(&grid, site, store);
            assert!(stored.same_cells(&replay), "site {site} of seed {seed}");
            let paged =
                Volume::paged_stored(&grid, site, [0, 0], [SIDE as i64; 2], DEPTH, store).unwrap();
            for x in 0..SIDE as i64 {
                for z in 0..SIDE as i64 {
                    assert_eq!(paged.surface(x, z), replay.surface(x, z), "{site}: {x},{z}");
                    for y in replay.datum..replay.ceiling() + 2 {
                        assert_eq!(
                            paged.material([x, y, z]),
                            replay.material([x, y, z]),
                            "{site}: {x},{y},{z}"
                        );
                    }
                }
            }
            let chunk = read::chunk(&grid, site, 0, [0, 0], Some(store)).unwrap();
            assert_eq!(chunk, grid.lift_edited(site, 0, [0, 0], &history).unwrap());
            // Control: the store without its last write is not the replay.
            let short = written(&grid, &history[..history.len() - 1]);
            let without = full(&grid, site, short.get(&site).unwrap_or(&none));
            differed += u32::from(!without.same_cells(&replay));
        }
    }
    assert!(
        differed > 0,
        "dropping a write changed nothing, so the check is blind"
    );
}

#[test]
fn a_tally_over_the_store_is_the_replayed_tally() {
    let mut grid = Grid::drawn(3103, 2, 2, SIDE, true);
    let history = history(3103, &mut grid, 24);
    let mut stores = BTreeMap::new();
    let mut moving = 0;
    for (i, (site, edit)) in history.iter().enumerate() {
        let stored = tally(&grid, &stores, *site, edit).unwrap();
        let replayed: Moved = crate::edit::tally(&grid, *site, &history[..i], edit).unwrap();
        assert_eq!(stored, replayed, "edit {i}");
        moving += u32::from(!stored.is_empty());
        write(&grid, &mut stores, *site, edit, RETAIN).unwrap();
    }
    assert!(
        moving > 0,
        "no edit moved matter, so a silent tally would pass"
    );
}

#[test]
fn an_edit_undone_by_its_patch_leaves_no_deviation() {
    let mut grid = Grid::drawn(3104, 2, 2, SIDE, false);
    let history = history(3104, &mut grid, 30);
    let mut undone = 0;
    for (site, edit) in &history {
        let mut stores = BTreeMap::new();
        let patches = write(&grid, &mut stores, *site, edit, RETAIN).unwrap();
        undo(&grid, &mut stores, &patches, RETAIN).unwrap();
        assert!(
            stores.values().all(|s| s.deviation_count() == 0),
            "{edit:?}"
        );
        undone += u32::from(!patches.is_empty());
    }
    assert!(undone > 10, "too few edits changed anything");
    // Over a drawn prior history, the newest write undone leaves the store
    // holding what it held.
    let (prior, last) = history.split_at(history.len() - 1);
    let mut stores = written(&grid, prior);
    let before: Vec<_> = stores
        .iter()
        .map(|(s, st)| {
            (
                *s,
                st.deviations()
                    .map(|(c, v)| (c, v.to_vec()))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let patches = write(&grid, &mut stores, last[0].0, &last[0].1, RETAIN).unwrap();
    assert!(!patches.is_empty(), "the last write changed nothing");
    // Control: before the undo the stores differ.
    let held = |stores: &BTreeMap<SiteId, SiteStore<u8>>| -> Vec<_> {
        stores
            .iter()
            .map(|(s, st)| {
                (
                    *s,
                    st.deviations()
                        .map(|(c, v)| (c, v.to_vec()))
                        .collect::<Vec<_>>(),
                )
            })
            .collect()
    };
    assert_ne!(held(&stores), before);
    undo(&grid, &mut stores, &patches, RETAIN).unwrap();
    assert_eq!(held(&stores), before);
}

#[test]
fn a_saved_store_reads_back_the_same_volume() {
    let mut grid = Grid::drawn(3105, 2, 2, SIDE, false);
    let history = history(3105, &mut grid, 30);
    let stores = written(&grid, &history);
    let bytes = postcard::to_allocvec(&stores).unwrap();
    let back: BTreeMap<SiteId, SiteStore<u8>> = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(back, stores);
    for (site, store) in &stores {
        assert!(full(&grid, *site, &back[site]).same_cells(&full(&grid, *site, store)));
    }
    // Control: a flipped byte inside a stored brick is refused or reads
    // another volume; it never passes as the same store.
    let mut spoiled = bytes.clone();
    let at = bytes.len() - 7;
    spoiled[at] ^= 1;
    let read: std::result::Result<BTreeMap<SiteId, SiteStore<u8>>, _> =
        postcard::from_bytes(&spoiled);
    assert!(read.map_or(true, |read| read != stores));
}

#[test]
fn a_baseline_brick_is_the_unedited_lift() {
    let grid = Grid::drawn(3106, 2, 1, SIDE, false);
    for site in grid.sites() {
        let baseline = Baseline::of(&grid, site).unwrap();
        let bare = Volume::lift(&grid, site, [0, 0], [SIDE as i64; 2], DEPTH, &[]).unwrap();
        for i in 0..40 {
            let chunk = [0, 1, 2]
                .map(|k| r(3106, "chunk", &[site, i, k], 8) as i64 + if k == 1 { 1 } else { 0 });
            let cells = baseline.brick(chunk);
            for (n, m) in cells.iter().enumerate() {
                let n = n as i64;
                let at = [
                    chunk[0] * EDGE + n % EDGE,
                    chunk[1] * EDGE + n / (EDGE * EDGE),
                    chunk[2] * EDGE + (n / EDGE) % EDGE,
                ];
                if at[1] >= bare.datum {
                    assert_eq!(Some(*m), bare.material(at), "{site} {at:?}");
                }
            }
        }
    }
}
