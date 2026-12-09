// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H4's checks over seeded draws (the hunks plan): a resting hunk is
//! standable and blocks sight; a move re-derives only the dirty places and
//! equals a whole derivation; a derived hunk keeps no bytes until it is
//! disturbed and none once returned; overlapping footprints are refused,
//! across a border too. Each beside a control that must fail.

use super::occupancy::cells_in;
use super::*;
use crate::draw;
use crate::edit::SiteRule;
use crate::fixture::Grid;
use crate::places::{Cap, Cover, Places, Rules, ray, stance};
use crate::store::{self, SiteStore};
use crate::volume::Volume;
use isometer_core::hunk::{CubeRotation, MOTION_SCALE, Orientation, Placement, Support};

const SIDE: u64 = 64;
const DEPTH: i64 = 32;
const ROCK: u8 = 3;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

/// A drawn solid block up to 5 a side, rock with soil through it.
fn block(seed: u64, i: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "block", &[i, k], 5) as u32);
    HunkContent::from_fn(size, |v| {
        if r(
            seed,
            "grain",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            4,
        ) == 0
        {
            2
        } else {
            ROCK
        }
    })
}

fn rotation(seed: u64, i: u64) -> CubeRotation {
    CubeRotation::all()
        .nth(r(seed, "turn", &[i], 24) as usize)
        .unwrap()
}

/// `content` at `rotation`, resting on the baseline over column `[x, z]` of
/// `site`: its origin raised until every cell it lands on, in its own site
/// and across each border it reaches, is above that column's soil.
fn resting(
    grid: &Grid,
    site: SiteId,
    id: HunkId,
    content: &HunkContent,
    turn: CubeRotation,
    [x, z]: [i64; 2],
) -> Hunk {
    let mut hunk = Hunk {
        id,
        content: content.volume_ref(),
        pivot: [0; 3],
        placement: Placement {
            at: [x, 0, z].map(|v| v * MOTION_SCALE),
            orientation: Orientation::Cube(turn),
        },
        rest: Rest::Resting {
            on: Support::Ground,
        },
        cause: None,
        origin: None,
        revision: 0,
    };
    let side = SIDE as i64;
    let mut lift = i64::MIN;
    for s in around(grid, site) {
        let rule = SiteRule::of(grid, s).unwrap();
        for (at, _) in cells_in(grid, s, site, footprint(&hunk).unwrap(), content) {
            if (0..side).contains(&at[0]) && (0..side).contains(&at[2]) {
                lift = lift.max(rule.top(at[0], at[2]) + 1 - at[1]);
            }
        }
    }
    hunk.placement.at[1] = lift * MOTION_SCALE;
    hunk
}

fn view(
    grid: &Grid,
    site: SiteId,
    tables: &BTreeMap<SiteId, HunkTable>,
    min: [i64; 2],
    max: [i64; 2],
) -> Occupancy {
    let store = store::empty(0);
    let volume = Volume::stored(grid, site, min, max, DEPTH, &store).unwrap();
    Occupancy::over(grid, volume, &store, tables, &()).unwrap()
}

/// Puts an allocated hunk of drawn content in `site`'s table.
fn allocate(
    grid: &mut Grid,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    site: SiteId,
    seed: u64,
    i: u64,
    at: [i64; 2],
) -> Hunk {
    let content = block(seed, i);
    grid.contents.insert(content.volume_ref(), content.clone());
    let table = tables.entry(site).or_default();
    let id = table.allocate().unwrap();
    let hunk = resting(grid, site, id, &content, rotation(seed, i), at);
    table.put(grid, site, hunk.clone(), content).unwrap();
    hunk
}

#[test]
fn a_resting_hunk_is_standable_and_blocks_the_sight_ray() {
    let (mut stands, mut blocked) = (0, 0);
    for seed in 0..8 {
        let mut grid = Grid::drawn(seed, 2, 2, SIDE, false);
        let mut tables = BTreeMap::new();
        let at = [0, 1].map(|k| 16 + r(seed, "spot", &[k], 32) as i64);
        let hunk = allocate(&mut grid, &mut tables, 0, seed, 0, at);
        let content = grid.contents[&hunk.content].clone();
        let composed = view(&grid, 0, &tables, [0, 0], [SIDE as i64; 2]);
        let plain = view(&grid, 0, &BTreeMap::new(), [0, 0], [SIDE as i64; 2]);
        let cells = hunk.footprint(&content).unwrap();
        for (cell, material) in &cells {
            assert_eq!(composed.volume().material(*cell), Some(*material));
            assert_eq!(composed.hunk_at(*cell), Some(hunk.id));
        }
        // The cell over each column's highest voxel is a stance; without the
        // hunk it is air over air.
        let mut tops = BTreeMap::new();
        for ([x, y, z], _) in &cells {
            let top = tops.entry([*x, *z]).or_insert(*y);
            *top = (*top).max(*y);
        }
        for ([x, z], y) in tops {
            assert!(stance(composed.volume(), [x, y + 1, z]), "seed {seed}");
            assert!(
                !stance(plain.volume(), [x, y + 1, z]),
                "seed {seed}: the control stands"
            );
            stands += 1;
        }
        // A ray through a footprint cell, clear without the hunk, is blocked.
        for (i, ([x, y, z], _)) in cells.iter().enumerate().take(8) {
            let axis = r(seed, "axis", &[i as u64], 2) as usize * 2;
            let mut from = [*x, *y, *z];
            let mut to = from;
            from[axis] -= 7;
            to[axis] += 7;
            if ray(plain.volume(), from, to) {
                assert!(
                    !ray(composed.volume(), from, to),
                    "seed {seed}: sight passed a hunk"
                );
                blocked += 1;
            }
        }
    }
    assert!(
        stands > 0 && blocked > 0,
        "no draw tested standing ({stands}) or sight ({blocked})"
    );
}

#[test]
fn a_move_rederives_only_the_dirty_places_and_equals_a_whole_derivation() {
    let rules = Rules {
        cap: Cap::Own([8, 8]),
        neck: Some(2),
        ..Rules::ruled(Cover::Roofed)
    };
    let (min, max) = ([8, 8], [40, 40]);
    let mut caught = 0;
    for seed in 20..24 {
        let mut grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut tables = BTreeMap::new();
        let mut ids = Vec::new();
        for i in 0..3 {
            let at = [0, 1].map(|k| 12 + r(seed, "start", &[i, k], 24) as i64);
            ids.push(allocate(&mut grid, &mut tables, 0, seed, i, at).id);
        }
        let store = store::empty(0);
        let mut moving = view(&grid, 0, &tables, min, max);
        let mut local = Places::derive(moving.volume(), rules).unwrap();
        let mut stale = local.clone();
        for step in 0..10 {
            let id = ids[r(seed, "which", &[step], 3) as usize];
            let was = tables[&0].hunks[&id].clone();
            let content = grid.contents[&was.content].clone();
            let at = [0, 1].map(|k| 10 + r(seed, "to", &[step, k], 28) as i64);
            let mut moved = resting(&grid, 0, id, &content, rotation(seed, 100 + step), at);
            moved.revision = was.revision;
            if admit(&grid, 0, &BTreeMap::new(), &tables, &moved, &content).is_err() {
                continue;
            }
            tables
                .get_mut(&0)
                .unwrap()
                .put(&grid, 0, moved, content)
                .unwrap();
            moving.update(&grid, &store, &tables, &()).unwrap();
            let dirty = moving.drain_dirty();
            local.rederive(moving.volume(), &dirty).unwrap();
            let fresh = view(&grid, 0, &tables, min, max);
            assert!(
                fresh.volume().same_cells(moving.volume()),
                "seed {seed} step {step}"
            );
            let whole = Places::derive(fresh.volume(), rules).unwrap();
            assert_eq!(local, whole, "seed {seed} step {step}");
            // Control: a stale dirty region misses what the move changed.
            stale.rederive(moving.volume(), &[]).unwrap();
            caught += u32::from(stale != whole);
            stale = whole;
        }
    }
    assert!(
        caught > 0,
        "no move changed a place, so staleness went untested"
    );
}

#[test]
fn a_derived_hunk_keeps_no_bytes_until_disturbed_and_none_once_returned() {
    for seed in 40..44 {
        let mut grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut derived = Vec::new();
        for i in 0..3 {
            let content = block(seed, i);
            grid.contents.insert(content.volume_ref(), content.clone());
            let at = [0, 1].map(|k| 8 + 16 * i as i64 + r(seed, "lot", &[i, k], 8) as i64);
            derived.push(resting(
                &grid,
                0,
                HunkId::derived(seed, 0, i),
                &content,
                rotation(seed, i),
                at,
            ));
        }
        grid.derived.insert(0, derived.clone());
        let mut table = HunkTable::default();
        let bare = |t: &HunkTable| {
            postcard::to_allocvec(&HunkTable {
                revision: t.revision,
                next: t.next,
                ..HunkTable::default()
            })
            .unwrap()
        };
        assert!(table.is_bare());
        assert_eq!(table.all(&grid, 0).unwrap().len(), 3);
        let tables = BTreeMap::from([(0, table.clone())]);
        let composed = view(&grid, 0, &tables, [0, 0], [SIDE as i64; 2]);
        let first = &derived[0];
        let content = grid.contents[&first.content].clone();
        for (cell, _) in first.footprint(&content).unwrap() {
            assert_eq!(composed.hunk_at(cell), Some(first.id));
        }
        // Disturbed: a deviation and its content are stored.
        let mut away = first.clone();
        away.placement.at[1] += 3 * MOTION_SCALE;
        table.put(&grid, 0, away, content.clone()).unwrap();
        assert!(!table.is_bare());
        assert_ne!(
            postcard::to_allocvec(&table).unwrap(),
            bare(&table),
            "seed {seed}: the control stores nothing"
        );
        assert_eq!(table.get(&grid, 0, first.id).unwrap().unwrap().revision, 1);
        // Returned: nothing stored again.
        table.put(&grid, 0, first.clone(), content.clone()).unwrap();
        assert!(table.is_bare(), "seed {seed}");
        assert_eq!(postcard::to_allocvec(&table).unwrap(), bare(&table));
        assert_eq!(table.all(&grid, 0).unwrap()[&first.id], *first);
        // Removed: marked gone, not stored.
        table.remove(&grid, 0, derived[1].id).unwrap();
        assert!(!table.all(&grid, 0).unwrap().contains_key(&derived[1].id));
        assert!(
            table
                .put(
                    &grid,
                    0,
                    derived[1].clone(),
                    grid.contents[&derived[1].content].clone()
                )
                .is_err()
        );
    }
}

#[test]
fn overlapping_resting_footprints_are_refused_across_a_border_too() {
    let mut refused = 0;
    for seed in 60..66 {
        let mut grid = Grid::drawn(seed, 2, 1, SIDE, false);
        let mut tables = BTreeMap::new();
        // Near the east border of site 0, so it reaches site 1.
        let east = [SIDE as i64 - 2, 20 + r(seed, "z", &[], 20) as i64];
        let a = allocate(&mut grid, &mut tables, 0, seed, 0, east);
        let content = grid.contents[&a.content].clone();
        let stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
        // The same content on the same cells, as a second hunk.
        let mut b = a.clone();
        b.id = tables.get_mut(&0).unwrap().allocate().unwrap();
        assert!(admit(&grid, 0, &stores, &tables, &b, &content).is_err());
        // Sunk into the ground.
        let mut sunk = b.clone();
        sunk.placement.at[1] -= 2 * MOTION_SCALE
            + i64::from(content.size.iter().max().copied().unwrap()) * MOTION_SCALE;
        assert!(admit(&grid, 0, &stores, &tables, &sunk, &content).is_err());
        // Site 1's own hunk on the cells `a` reaches across the border.
        let copies = reaching(&grid, 1, &[(0, footprint(&a).unwrap())]);
        if let Some(Edit {
            shape: Shape::Content { at, rotation, .. },
            ..
        }) = copies.first()
        {
            let t1 = tables.entry(1).or_default();
            let mut c = a.clone();
            c.id = t1.allocate().unwrap();
            c.placement = Placement {
                at: at.map(|v| v * MOTION_SCALE),
                orientation: Orientation::Cube(*rotation),
            };
            let inside = c
                .footprint(&content)
                .unwrap()
                .iter()
                .any(|(p, _)| (0..SIDE as i64).contains(&p[0]));
            if inside {
                assert!(
                    admit(&grid, 1, &stores, &tables, &c, &content).is_err(),
                    "seed {seed}"
                );
                refused += 1;
            }
        }
        // Control: the second hunk somewhere clear is admitted.
        let clear = resting(&grid, 0, b.id, &content, rotation(seed, 0), [12, 12]);
        admit(&grid, 0, &stores, &tables, &clear, &content).unwrap();
    }
    assert!(refused > 0, "no draw reached across the border");
}

use crate::edit::reaching;
