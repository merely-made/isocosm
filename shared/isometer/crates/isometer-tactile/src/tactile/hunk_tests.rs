// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Hunk bodies over drawn collapses (the hunks plan's H7): drawn hunks
//! dropped on a drawn site come to sleep, and each quantized handback snaps
//! to a cube rotation on whole cells, clear and supported, the resting
//! invariant holding after each; the same drop hands back the same
//! placements on every run; a held hunk follows its holder and does not
//! fall. Each beside a control.

use super::*;
use isometer_core::hunk::{
    CubeRotation, Hunk, HunkContent, HunkId, MOTION_SCALE, Orientation, Placement, Quat, Rest,
    Settings,
};
use isometer_space::fixture::Grid;
use isometer_space::hunks::{HunkTable, admit, centroid, snap};
use isometer_space::store::{self, SiteStore};
use isometer_space::volume::Volume;
use isometer_space::{Atlas, SiteId, draw};
use std::collections::BTreeMap;

pub(super) const SIDE: i64 = 64;
pub(super) const STEP: f32 = 1.0 / 60.0;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

/// A drawn site's ground as a tactile world, fluids clear, in scaled time.
pub(super) fn site(seed: u64) -> (Grid, TactileWorld) {
    let grid = Grid::drawn(seed, 2, 2, SIDE as u64, false);
    let volume = Volume::stored(&grid, 0, [0, 0], [SIDE; 2], 32, &store::empty(0)).unwrap();
    let water = grid.materials().unwrap().water;
    let profile = GroundVoxelProfile::from_ground(volume.ground())
        .unwrap()
        .with_fluids([water]);
    let mut world = TactileWorld::from_profile(&profile).unwrap();
    world
        .set_frame(volume.to_ground([0, 0, 0]).map(|c| -i64::from(c)))
        .unwrap();
    world.set_gravity(GRAVITY).unwrap();
    (grid, world)
}

/// The top solid cell of column (x, z) of site 0.
fn top(grid: &Grid, x: i64, z: i64) -> i64 {
    let b = isometer_space::store::Baseline::of(grid, 0).unwrap();
    let m = grid.materials().unwrap();
    (0..512)
        .rev()
        .find(|y| ![m.air, m.water].contains(&b.material([x, *y, z])))
        .unwrap()
}

/// Drawn boxes stacked in the air over a drawn patch, each at a drawn cube
/// rotation nudged off it, moving.
pub(super) fn drops(seed: u64, grid: &Grid, n: u64) -> (HunkTable, Vec<(Hunk, HunkContent)>) {
    let mut table = HunkTable::default();
    let mut out = Vec::new();
    let [x, z] = [
        24 + r(seed, "x", &[], 12) as i64,
        24 + r(seed, "z", &[], 12) as i64,
    ];
    let floor = (x - 4..x + 8)
        .flat_map(|x| (z - 4..z + 8).map(move |z| (x, z)))
        .map(|(x, z)| top(grid, x, z))
        .max()
        .unwrap();
    for i in 0..n {
        let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], 4) as u32);
        let content = HunkContent::from_fn(size, |_| 3);
        let pivot = centroid(&content, &|_| 1);
        let turn = CubeRotation::all()
            .nth(r(seed, "turn", &[i], 24) as usize)
            .unwrap();
        let q = turn.quat().parts();
        let nudge = |k: u64| r(seed, "nudge", &[i, k], 1 << 25) as i64 - (1 << 24);
        let q = Quat::normalized([
            q[0] + nudge(0),
            q[1] + nudge(1),
            q[2] + nudge(2),
            q[3] + nudge(3),
        ])
        .unwrap();
        let at = [
            x + r(seed, "dx", &[i], 4) as i64,
            floor + 8 + 7 * i as i64,
            z + r(seed, "dz", &[i], 4) as i64,
        ];
        let hunk = Hunk {
            id: table.allocate().unwrap(),
            content: content.volume_ref(),
            pivot,
            placement: Placement {
                at: at.map(|c| c * MOTION_SCALE),
                orientation: Orientation::Free(q.canonical()),
            },
            rest: Rest::Moving,
            cause: None,
            origin: None,
            revision: 0,
        };
        table.put(grid, 0, hunk.clone(), content.clone()).unwrap();
        out.push((hunk, content));
    }
    (table, out)
}

/// What a step hands back: id, revision, placement, asleep.
type Handed = Vec<(HunkId, u64, Placement, bool)>;

fn fall(seed: u64, steps: usize) -> (Grid, HunkTable, Handed) {
    let (grid, mut world) = site(seed);
    let (table, hunks) = drops(seed, &grid, 5);
    for (hunk, content) in &hunks {
        let voxels = content.solid().count() as f32;
        world
            .set_hunk(
                hunk,
                content,
                mass(content, hunk.pivot, |_| 1, voxels).unwrap(),
                None,
            )
            .unwrap();
    }
    for _ in 0..steps {
        world.step(STEP).unwrap();
        if world.moved().iter().all(|m| m.3) {
            break;
        }
    }
    (grid, table, world.moved())
}

#[test]
fn a_drawn_collapse_comes_to_rest_and_each_handback_snaps_onto_the_grid() {
    let settings = Settings::default();
    for seed in 0..4 {
        let (grid, mut table, moved) = fall(seed, 1_200);
        assert_eq!(moved.len(), 5, "seed {seed}: every drop is dynamic");
        assert!(
            moved.iter().all(|m| m.3),
            "seed {seed}: all asleep: {moved:?}"
        );
        let stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
        // Admitted in id order, each against the ones admitted before it.
        for (id, revision, placement, _) in &moved {
            let mut tables = BTreeMap::from([(0, table.clone())]);
            let mut hunk = table.get(&grid, 0, *id).unwrap().unwrap();
            assert_eq!(hunk.revision, *revision);
            let content = table.content(&grid, hunk.content).unwrap().clone();
            hunk.placement = *placement;
            let rested = snap(&grid, 0, &stores, &tables, &hunk, &content, &settings, true)
                .unwrap()
                .unwrap_or_else(|| {
                    panic!("seed {seed}: hunk {} has a clear supported place", id.0)
                });
            let (turn, _) = rested
                .placement
                .on_grid(rested.pivot)
                .expect("a cube rotation on whole cells");
            assert_eq!(turn, CubeRotation::nearest(placement.orientation.quat()));
            admit(&grid, 0, &stores, &tables, &rested, &content).unwrap();
            table.put(&grid, 0, rested, content).unwrap();
            tables.insert(0, table.clone());
            // The resting invariant after each admission.
            for h in table.all(&grid, 0).unwrap().values() {
                assert!(h.keeps_rest());
            }
        }
        // The same drop on every run.
        assert_eq!(fall(seed, 1_200).2, moved, "seed {seed}");
        // Control: stopped mid-fall, the highest is still awake.
        let early = fall(seed, 6).2;
        assert!(early.iter().any(|m| !m.3), "seed {seed}");
    }
}

#[test]
fn a_held_hunk_follows_its_holder_and_does_not_fall() {
    for seed in 10..13 {
        let (grid, mut world) = site(seed);
        let (_, hunks) = drops(seed, &grid, 2);
        let (mut held, content) = hunks[0].clone();
        held.rest = Rest::Held {
            by: (isometer_core::hunk::BodyKey(1), isometer_core::PartId(0)),
            grip: [0; 3],
        };
        held.placement.orientation = Orientation::Cube(CubeRotation::IDENTITY);
        let voxels = content.solid().count() as f32;
        world
            .set_hunk(
                &held,
                &content,
                mass(&content, held.pivot, |_| 1, voxels).unwrap(),
                None,
            )
            .unwrap();
        let (loose, other) = hunks[1].clone();
        world
            .set_hunk(
                &loose,
                &other,
                mass(&other, loose.pivot, |_| 1, other.solid().count() as f32).unwrap(),
                None,
            )
            .unwrap();
        let mut target = held.placement;
        for step in 0..30 {
            target.at[0] += MOTION_SCALE / 8;
            world.hold(held.id, &target).unwrap();
            world.step(STEP).unwrap();
            let pose = world
                .world
                .state(world.hunks[&held.id].body)
                .unwrap()
                .transform;
            let want = world.transform(&target);
            for k in 0..3 {
                assert!(
                    (pose.translation[k] - want.translation[k]).abs() < 1e-3,
                    "seed {seed} step {step}"
                );
            }
        }
        // Not dynamic: never handed back. Control: the loose one falls.
        let moved = world.moved();
        assert!(moved.iter().all(|m| m.0 != held.id));
        let fell = moved.iter().find(|m| m.0 == loose.id).unwrap();
        assert!(fell.2.at[1] < loose.placement.at[1], "seed {seed}");
    }
}

#[test]
fn mass_from_books_scales_the_voxels_and_centres_on_the_weighted_pivot() {
    for seed in 20..30 {
        let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[k], 6) as u32);
        let content = HunkContent::from_fn(size, |v| {
            2 + (draw(
                seed,
                "m",
                &[u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            ) % 2) as u8
        });
        let weight = |m: u8| u64::from(m) * 3;
        let pivot = centroid(&content, &|m| weight(m));
        let total = 1.0 + r(seed, "total", &[], 1_000) as f32;
        let m = mass(&content, pivot, weight, total).unwrap();
        assert_eq!(m.mass, total);
        // The weighted centroid is the pivot, to rounding at 1/65 536.
        assert!(
            m.centre.iter().all(|c| c.abs() < 1e-3),
            "seed {seed}: {:?}",
            m.centre
        );
        assert!(m.inertia[..3].iter().all(|i| *i > 0.0));
        // Control: a pivot off the centroid moves the centre by as much.
        let off = [pivot[0] + MOTION_SCALE, pivot[1], pivot[2]];
        let moved = mass(&content, off, weight, total).unwrap();
        assert!((moved.centre[0] + 1.0).abs() < 1e-3);
    }
    let empty = HunkContent::empty([2, 2, 2]);
    assert!(mass(&empty, [0; 3], |_| 1, 1.0).is_err());
    assert!(mass(&HunkContent::from_fn([1, 1, 1], |_| 3), [0; 3], |_| 1, 0.0).is_err());
}
