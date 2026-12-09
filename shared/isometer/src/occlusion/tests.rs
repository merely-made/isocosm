// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H10's occlusion draws (the hunks plan): over drawn edits and drawn
//! movers, the volume rebuilt brick by dirty brick equals one rebuilt whole;
//! a hunk moving at a grid placement covers its footprint exactly; the
//! kernel's words equal the definition's bit for bit; and no crate of the
//! sim can reach this crate to name the type. Each beside a control.

use super::*;
use isometer_core::hunk::{CubeRotation, HunkId, Orientation, Placement, Quat};
use isometer_space::fixture::Grid;
use isometer_space::volume::Volume;
use isometer_space::{Edit, Op, Shape, draw};

const SIDE: u64 = 32;
const DEPTH: i64 = 24;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

/// The occupancy view's solid bit, as the volume reads it.
fn solid(volume: &Volume) -> impl Fn([i64; 3]) -> bool + '_ {
    let m = volume.materials;
    move |at| {
        volume
            .material(at)
            .is_some_and(|c| c != m.air && c != m.water)
    }
}

fn whole(volume: &Volume) -> [[i64; 3]; 2] {
    [
        [0, volume.datum, 0],
        [SIDE as i64, volume.ceiling(), SIDE as i64],
    ]
}

fn ring(volume: &Volume) -> ([i64; 3], [i64; 3]) {
    let [lo, hi] = whole(volume);
    (
        lo.map(|v| v.div_euclid(BRICK)),
        hi.map(|v| (v - 1).div_euclid(BRICK) + 1),
    )
}

/// A drawn edit near the surface: a carve or a fill, sphere or box.
fn edit(seed: u64, i: u64, volume: &Volume) -> Edit {
    let [x, z] = [0, 1].map(|k| 5 + r(seed, "column", &[i, k], SIDE - 10) as i64);
    let top = (volume.datum..volume.ceiling())
        .rev()
        .find(|y| solid(volume)([x, *y, z]))
        .unwrap_or(volume.datum);
    let centre = [x, top - 2 + r(seed, "height", &[i], 5) as i64, z];
    let shape = if r(seed, "shape", &[i], 2) == 0 {
        Shape::Sphere {
            centre,
            radius: 1 + r(seed, "radius", &[i], 3),
        }
    } else {
        let half = [0, 1, 2].map(|k| 1 + r(seed, "half", &[i, k], 3) as i64);
        Shape::Box {
            min: [0, 1, 2].map(|k| centre[k] - half[k]),
            max: [0, 1, 2].map(|k| centre[k] + half[k]),
        }
    };
    let op = if r(seed, "op", &[i], 3) == 0 {
        Op::Fill(3)
    } else {
        Op::Carve
    };
    Edit { op, shape }
}

fn quat(seed: u64, i: u64) -> Quat {
    Quat::normalized([0, 1, 2, 3].map(|k| r(seed, "quat", &[i, k], 2001) as i64 - 1000))
        .unwrap_or_else(|| CubeRotation::all().next().unwrap().quat())
}

fn content(seed: u64, i: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], 7) as u32);
    HunkContent::from_fn(size, |v| {
        let d = r(
            seed,
            "voxel",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            3,
        );
        if d == 0 { 0 } else { 2 }
    })
}

fn hunk(content: &HunkContent, at: [i64; 3], orientation: Orientation, rest: Rest) -> Hunk {
    let grid = content.size;
    Hunk {
        id: HunkId(1),
        content: content.volume_ref(),
        pivot: grid.map(|g| i64::from(g / 2) * MOTION_SCALE),
        placement: Placement { at, orientation },
        rest,
        cause: None,
        origin: None,
        revision: 0,
    }
}

/// Drawn movers about the ground's top, below `ceiling`: moving hunks under
/// free turns and posed part boxes, some reaching past the ring.
fn movers(seed: u64, round: u64, ceiling: i64) -> Vec<Mover> {
    (0..1 + r(seed, "movers", &[round], 5))
        .filter_map(|i| {
            let k = round * 16 + i;
            let at = [
                r(seed, "x", &[k], SIDE + 12) as i64 - 6,
                ceiling - 14 + r(seed, "y", &[k], 14) as i64,
                r(seed, "z", &[k], SIDE + 12) as i64 - 6,
            ];
            let q = quat(seed, k);
            if r(seed, "kind", &[k], 2) == 0 {
                let held = content(seed, k);
                let placed = at.map(|v| v * MOTION_SCALE + r(seed, "sub", &[k], 65_536) as i64);
                Mover::hunk(
                    &hunk(&held, placed, Orientation::Free(q), Rest::Moving),
                    &held,
                )
            } else {
                let m = q
                    .matrix()
                    .map(|row| row.map(|v| v as f32 / (1u64 << 30) as f32));
                let scale = 0.5 + r(seed, "scale", &[k], 4) as f32 * 0.25;
                let mut world_from_box = [[0.0; 4]; 4];
                for c in 0..3 {
                    world_from_box[c] = [m[0][c] * scale, m[1][c] * scale, m[2][c] * scale, 0.0];
                }
                world_from_box[3] = [at[0] as f32 + 0.3, at[1] as f32 + 0.6, at[2] as f32, 1.0];
                let size = [0, 1, 2].map(|j| 1.0 + r(seed, "box", &[k, j], 6) as f32);
                Mover::part(world_from_box, size)
            }
        })
        .collect()
}

/// A volume laid whole from `volume` and composed once under `movers`.
fn rebuilt(volume: &Volume, movers: &[Mover]) -> Occlusion {
    let (min, max) = ring(volume);
    let mut fresh = Occlusion::new(min, max).unwrap();
    fresh.lay(whole(volume), solid(volume));
    fresh.compose(movers).unwrap();
    fresh
}

fn same(a: &Occlusion, b: &Occlusion) -> bool {
    let (min, max) = a.ring();
    (min[0]..max[0]).all(|x| {
        (min[1]..max[1]).all(|y| (min[2]..max[2]).all(|z| a.brick([x, y, z]) == b.brick([x, y, z])))
    })
}

/// Each round edits the ground and moves the movers: the volume rebuilt by
/// its dirty bricks equals one laid and composed whole. Controls: movers
/// set bits the ground lacks, those bits clear once they leave, and a
/// volume that skips a round's dirty boxes differs.
#[test]
fn rebuilding_dirty_bricks_equals_rebuilding_the_whole_over_drawn_edits() {
    for seed in [5_u64, 17, 23] {
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut volume = Volume::lift(&grid, 0, [0, 0], [SIDE as i64; 2], DEPTH, &[]).unwrap();
        volume.drain_dirty();
        let (min, max) = ring(&volume);
        let mut occlusion = Occlusion::new(min, max).unwrap();
        occlusion.lay(whole(&volume), solid(&volume));
        let mut stale = occlusion.clone();
        let (mut raised, mut skipped) = (0, false);
        for round in 0..6 {
            for i in 0..4 {
                volume
                    .apply(&grid, 0, &edit(seed, round * 8 + i, &volume))
                    .unwrap();
            }
            let dirty = volume.drain_dirty();
            for boxed in &dirty {
                occlusion.lay(*boxed, solid(&volume));
            }
            let movers = movers(seed, round, volume.ceiling());
            occlusion.compose(&movers).unwrap();
            let fresh = rebuilt(&volume, &movers);
            assert!(
                same(&occlusion, &fresh),
                "seed {seed}, round {round}: dirty rebuild differs"
            );
            let ground = rebuilt(&volume, &[]);
            raised += (0..SIDE as i64)
                .flat_map(|x| (volume.datum..volume.ceiling()).map(move |y| (x, y)))
                .flat_map(|(x, y)| (0..SIDE as i64).map(move |z| [x, y, z]))
                .filter(|c| occlusion.get(*c) && !ground.get(*c))
                .count();
            stale.compose(&movers).unwrap();
            skipped |= !dirty.is_empty() && !same(&stale, &fresh);
        }
        assert!(raised > 0, "seed {seed}: no mover raised a bit");
        assert!(skipped, "seed {seed}: skipping the dirty boxes went unseen");
        occlusion.compose(&[]).unwrap();
        assert!(
            same(&occlusion, &rebuilt(&volume, &[])),
            "seed {seed}: movers left bits behind"
        );
    }
}

/// A hunk moving at a cube turn on whole cells covers exactly the cells
/// its footprint would rest on, under every turn. Control: moved three
/// quarters of a cell, the cover moves a cell.
#[test]
fn a_hunk_at_a_grid_placement_covers_its_footprint() {
    for (i, turn) in CubeRotation::all().enumerate() {
        let held = content(41, i as u64);
        let at = [20, 30, 20].map(|v| v * MOTION_SCALE);
        let resting = hunk(
            &held,
            at,
            Orientation::Cube(turn),
            Rest::Resting {
                on: isometer_core::hunk::Support::Ground,
            },
        );
        let moving = Hunk {
            rest: Rest::Moving,
            ..resting.clone()
        };
        assert_eq!(
            Mover::hunk(&resting, &held),
            None,
            "a resting hunk is the view's"
        );
        let mover = Mover::hunk(&moving, &held).unwrap();
        let mut volume = Occlusion::new([0, 0, 0], [6, 6, 6]).unwrap();
        volume.compose(std::slice::from_ref(&mover)).unwrap();
        let mut covered: Vec<[i64; 3]> = (0..48)
            .flat_map(|x| (0..48).flat_map(move |y| (0..48).map(move |z| [x, y, z])))
            .filter(|c| volume.get(*c))
            .collect();
        let mut footprint: Vec<[i64; 3]> = resting
            .footprint(&held)
            .unwrap()
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        covered.sort();
        footprint.sort();
        assert_eq!(covered, footprint, "turn {i}");
        // Three quarters of a cell along world x: every cell centre falls
        // in the voxel one back, so the cover is the footprint a cell on.
        let off = Hunk {
            placement: Placement {
                at: [at[0] + MOTION_SCALE * 3 / 4, at[1], at[2]],
                ..moving.placement
            },
            ..moving.clone()
        };
        let mut shifted = Occlusion::new([0, 0, 0], [6, 6, 6]).unwrap();
        shifted
            .compose(&[Mover::hunk(&off, &held).unwrap()])
            .unwrap();
        let mut moved: Vec<[i64; 3]> = (0..48)
            .flat_map(|x| (0..48).flat_map(move |y| (0..48).map(move |z| [x, y, z])))
            .filter(|c| shifted.get(*c))
            .collect();
        moved.sort();
        let stepped: Vec<[i64; 3]> = footprint.iter().map(|c| [c[0] + 1, c[1], c[2]]).collect();
        assert_eq!(moved, stepped, "turn {i}");
        assert!(footprint.is_empty() || moved != covered, "turn {i}");
    }
}

/// Neither the sim nor the edition rules can name the volume: no crate
/// under `cosmograph` or `isocosm-system`, through any path dependency of
/// any kind, reaches this crate. Control: this crate's own manifest is
/// reached from the Isocosm root, which may name it.
#[test]
fn no_crate_of_the_sim_reaches_this_crate() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo = here.join("../..");
    for start in ["shared/cosmograph", "crates/isocosm-system"] {
        let reached = path_closure(&repo.join(start), &repo);
        assert!(
            !reached.iter().any(|p| p.ends_with("shared/isometer")),
            "{start} reaches isometer: {reached:?}"
        );
    }
    let products = path_closure(&repo.join("crates/isocosm-views"), &repo);
    assert!(
        products.iter().any(|p| p.ends_with("shared/isometer")),
        "{products:?}"
    );
}

/// Every crate directory `start` reaches by path dependencies, normal, dev
/// or build, workspace-inherited ones resolved from the repository root.
fn path_closure(start: &std::path::Path, repo: &std::path::Path) -> Vec<std::path::PathBuf> {
    let read = |dir: &std::path::Path| -> toml::Table {
        toml::from_str(&std::fs::read_to_string(dir.join("Cargo.toml")).unwrap()).unwrap()
    };
    let root = read(repo);
    let inherited = root
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(|d| d.as_table())
        .cloned()
        .unwrap_or_default();
    let mut seen: Vec<std::path::PathBuf> = Vec::new();
    let mut queue = vec![start.canonicalize().unwrap()];
    while let Some(dir) = queue.pop() {
        if seen.contains(&dir) {
            continue;
        }
        seen.push(dir.clone());
        let manifest = read(&dir);
        let mut tables: Vec<&toml::Table> = Vec::new();
        for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
            tables.extend(manifest.get(key).and_then(|t| t.as_table()));
        }
        for target in manifest
            .get("target")
            .and_then(|t| t.as_table())
            .into_iter()
            .flat_map(|t| t.values())
        {
            for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
                tables.extend(target.get(key).and_then(|t| t.as_table()));
            }
        }
        for (name, spec) in tables.into_iter().flatten() {
            let (base, spec) = if spec.get("workspace").and_then(|w| w.as_bool()) == Some(true) {
                (repo.to_path_buf(), inherited.get(name).cloned())
            } else {
                (dir.clone(), Some(spec.clone()))
            };
            if let Some(path) = spec
                .as_ref()
                .and_then(|s| s.get("path"))
                .and_then(|p| p.as_str())
                && let Ok(next) = base.join(path).canonicalize()
            {
                queue.push(next);
            }
        }
    }
    seen
}

/// The kernel's words equal the definition's bit for bit over drawn edits
/// and movers. Control: a packed input with one mover a cell off gives
/// other words, on both sides alike.
#[cfg(feature = "cubecl")]
#[test]
fn the_kernel_equals_the_definition_bit_for_bit() {
    let cache = kernel::Cache::new(cubecl::wgpu::WgpuDevice::default());
    let (mut compared, mut differs) = (0, 0);
    for seed in [5_u64, 17] {
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut volume = Volume::lift(&grid, 0, [0, 0], [SIDE as i64; 2], DEPTH, &[]).unwrap();
        volume.drain_dirty();
        let (min, max) = ring(&volume);
        let mut occlusion = Occlusion::new(min, max).unwrap();
        occlusion.lay(whole(&volume), solid(&volume));
        for round in 0..5 {
            for i in 0..4 {
                volume
                    .apply(&grid, 0, &edit(seed, round * 8 + i, &volume))
                    .unwrap();
            }
            for boxed in volume.drain_dirty() {
                occlusion.lay(boxed, solid(&volume));
            }
            let (bricks, packed) = occlusion
                .compose(&movers(seed, round, volume.ceiling()))
                .unwrap();
            let cpu = packed.compose();
            let gpu = cache
                .compose(&packed)
                .map(|h| cache.read(h))
                .unwrap_or_default();
            assert_eq!(gpu.len(), bricks.len() * WORDS);
            assert!(gpu == cpu, "seed {seed}, round {round}: the kernel differs");
            compared += cpu.iter().map(|w| w.count_ones()).sum::<u32>();
            if let Some(m) = packed.movers.get(9) {
                let mut off = packed.clone();
                off.movers[9] = m + SUB;
                let (cpu_off, gpu_off) = (off.compose(), cache.read(cache.compose(&off).unwrap()));
                assert_eq!(
                    cpu_off, gpu_off,
                    "seed {seed}, round {round}: the moved control"
                );
                differs += usize::from(cpu_off != cpu);
            }
        }
    }
    assert!(compared > 0, "no set bit was compared");
    assert!(differs > 0, "moving a mover a cell changed no word");
}
