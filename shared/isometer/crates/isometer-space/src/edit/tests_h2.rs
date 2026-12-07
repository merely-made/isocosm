// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H2's checks over seeded draws (hunks plan): edits by content, the
//! oriented box and the wall, each beside a control that must fail.

use super::tests::{SIDE, edits};
use super::*;
use crate::fixture::Grid;
use crate::lift::Materials;
use crate::volume::Volume;
use crate::{SiteId, draw};
use isometer_core::ground::AIR;
use std::collections::BTreeMap;

/// `edits(71, Grid::drawn(23, 3, 2, 64, false), 48)` as postcard bytes,
/// written by the code before `Stamp` and the three new shapes existed.
const BEFORE: &str = include_str!("pre_stamp_edits.hex");

fn hex(s: &str) -> Vec<u8> {
    (0..s.trim().len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> i64 {
    (draw(seed, domain, values) % n) as i64
}

fn rotation(seed: u64, i: u64) -> CubeRotation {
    CubeRotation::new(r(seed, "turn", &[i], 24) as u8).unwrap()
}

fn quat(seed: u64, i: u64) -> Quat {
    let c = [0, 1, 2, 3].map(|k| r(seed, "quat", &[i, k], 1 << 31) - (1 << 30));
    Quat::normalized(c).unwrap_or(Quat::IDENTITY)
}

/// Every cell `edit` writes over the columns it can touch, read with the
/// content `a` holds.
fn cells<A: Atlas + ?Sized>(a: &A, edit: &Edit, m: Materials) -> BTreeMap<[i64; 3], u8> {
    let [lo, hi] = edit.shape.extent(a).unwrap();
    let held = edit.shape.held(a).unwrap();
    let mut out = BTreeMap::new();
    for x in lo[0]..hi[0] {
        for z in lo[2]..hi[2] {
            for ([y0, y1], material) in written(edit, held, m, x, z) {
                assert!(lo[1] <= y0 && y1 <= hi[1], "{edit:?} ran past its extent");
                for y in y0..y1 {
                    out.insert([x, y, z], material);
                }
            }
        }
    }
    out
}

/// Content lifted from `v`'s solid cells (neither air nor water) under a
/// box at `at` of `size`, laid out so that cell `v` sits at
/// `at + rotation.cell(v)`.
fn lifted(v: &Volume, at: [i64; 3], size: [u32; 3], rotation: CubeRotation) -> HunkContent {
    let m = v.materials;
    HunkContent::from_fn(size, |c| {
        let w = rotation.cell(c.map(i64::from));
        match v.material([0, 1, 2].map(|k| at[k] + w[k])) {
            Some(x) if x != m.air && x != m.water => x,
            _ => AIR,
        }
    })
}

#[test]
fn edits_serialized_before_this_phase_read_the_same() {
    let bytes = hex(BEFORE);
    let read: Vec<(SiteId, Edit)> = postcard::from_bytes(&bytes).unwrap();
    let grid = Grid::drawn(23, 3, 2, SIDE, false);
    assert_eq!(read, edits(71, &grid, 48));
    assert_eq!(postcard::to_allocvec(&read).unwrap(), bytes);
    // Control: a stamp is a new variant, not a renumbered old one.
    let stamp = postcard::to_allocvec(&Op::Stamp).unwrap();
    for old in [Op::Carve, Op::Fill(2)] {
        assert_ne!(postcard::to_allocvec(&old).unwrap()[0], stamp[0]);
    }
}

#[test]
fn a_carve_then_a_stamp_of_the_same_content_restores_the_ground() {
    let mut grid = Grid::drawn(1401, 2, 2, SIDE, false);
    let full = ([0, 0], [SIDE as i64; 2]);
    let mut restored = 0;
    for i in 0..24u64 {
        let site = r(1401, "site", &[i], 4) as SiteId;
        let bare = Volume::lift(&grid, site, full.0, full.1, 16, &[]).unwrap();
        let size = [0, 1, 2].map(|k| 2 + r(1401, "size", &[i, k], 10) as u32);
        let turn = rotation(1401, i);
        let (x, z) = (8 + r(1401, "x", &[i], 40), 8 + r(1401, "z", &[i], 40));
        let at = [
            x,
            grid.elevation(site).unwrap() - 6 + r(1401, "y", &[i], 6),
            z,
        ];
        let content = lifted(&bare, at, size, turn);
        if content.solid().next().is_none() {
            continue;
        }
        let address = content.volume_ref();
        grid.contents.insert(address, content);
        let shape = Shape::Content {
            content: address,
            at,
            rotation: turn,
            flipped: false,
        };
        let carve = Edit {
            op: Op::Carve,
            shape: shape.clone(),
        };
        let stamp = Edit {
            op: Op::Stamp,
            shape,
        };
        carve.check(&grid).unwrap();
        stamp.check(&grid).unwrap();
        let both = vec![(site, carve.clone()), (site, stamp.clone())];
        let replayed = Volume::lift(&grid, site, full.0, full.1, 16, &both).unwrap();
        assert!(replayed.same_cells(&bare), "draw {i}");
        let mut applied = bare.clone();
        applied.apply(&grid, site, &carve).unwrap();
        // Control: the carve alone took something.
        assert!(!applied.same_cells(&bare), "draw {i}");
        applied.apply(&grid, site, &stamp).unwrap();
        assert!(applied.same_cells(&bare), "draw {i}");
        // What the carve takes, the stamp gives back.
        let took = tally(&grid, site, &[], &carve).unwrap();
        let gave = tally(&grid, site, &both[..1], &stamp).unwrap();
        for (m, n) in &took {
            assert_eq!(
                gave.get(m).copied().unwrap_or(0),
                -n,
                "draw {i}, material {m}"
            );
        }
        restored += 1;
    }
    assert!(restored > 12, "too few draws lifted any content");
}

#[test]
fn an_oriented_box_at_a_cube_rotation_selects_the_box() {
    let grid = Grid::drawn(1402, 1, 1, SIDE, false);
    let m = grid.materials().unwrap();
    let mut differs = 0;
    for i in 0..120u64 {
        let min = [0u64, 1, 2].map(|k| r(1402, "min", &[i, k], 40) - 20);
        let max = [0u64, 1, 2].map(|k| min[k as usize] + 1 + r(1402, "span", &[i, k], 12));
        let turn = rotation(1402, i);
        let w = turn.matrix();
        let world = [0, 1, 2].map(|k| (max[k] - min[k]) as u64);
        // Local half-extents: the world half along whichever axis each local
        // axis turns onto.
        let half = [0, 1, 2].map(|j| world[(0..3).find(|&k| w[k][j] != 0).unwrap()]);
        let boxed = Edit {
            op: Op::Carve,
            shape: Shape::Box { min, max },
        };
        let centre = [0, 1, 2].map(|k| min[k] + max[k]);
        let oriented = Edit {
            op: Op::Carve,
            shape: Shape::OrientedBox {
                centre,
                half,
                orientation: turn.quat(),
            },
        };
        oriented.check(&grid).unwrap();
        assert_eq!(
            cells(&grid, &oriented, m),
            cells(&grid, &boxed, m),
            "{oriented:?}"
        );
        // Control: the same box at a free quat selects other cells.
        let free = Edit {
            op: Op::Carve,
            shape: Shape::OrientedBox {
                centre,
                half,
                orientation: quat(1402, i),
            },
        };
        differs += u32::from(cells(&grid, &free, m) != cells(&grid, &boxed, m));
    }
    assert!(differs > 100);
}

/// The oracle for a box: the quat's own Q30 matrix, cell by cell.
fn in_box(centre: [i64; 3], half: [u64; 3], q: Quat, p: [i64; 3]) -> bool {
    let m = q.matrix();
    let d = [0, 1, 2].map(|k| i128::from(2 * p[k] + 1 - centre[k]));
    (0..3).all(|k| {
        let local: i128 = (0..3).map(|i| i128::from(m[i][k]) * d[i]).sum();
        local.abs() <= i128::from(half[k]) * (1 << 30)
    })
}

/// The oracle for a wall: nearest point on each segment by brute rational
/// comparison over the column.
fn in_wall(points: &[[i64; 3]], thickness: u64, height: u64, p: [i64; 3]) -> bool {
    let c = [2 * p[0] + 1, 2 * p[1] + 1, 2 * p[2] + 1].map(i128::from);
    let segs: Vec<_> = match points {
        [a] => vec![(*a, *a)],
        _ => points.windows(2).map(|w| (w[0], w[1])).collect(),
    };
    segs.iter().any(|(a, b)| {
        let a2 = a.map(|v| 2 * i128::from(v));
        let d = [2 * (b[0] - a[0]), 2 * (b[2] - a[2])].map(i128::from);
        let den = (d[0] * d[0] + d[1] * d[1]).max(1);
        let w = [c[0] - a2[0], c[2] - a2[2]];
        let tn = if d == [0, 0] {
            0
        } else {
            (w[0] * d[0] + w[1] * d[1]).clamp(0, den)
        };
        let off = [w[0] * den - tn * d[0], w[1] * den - tn * d[1]];
        let t = i128::from(thickness);
        let base = a2[1] * den + 2 * tn * i128::from(b[1] - a[1]);
        off[0] * off[0] + off[1] * off[1] <= t * t * den * den
            && base <= c[1] * den
            && c[1] * den < base + 2 * i128::from(height) * den
    })
}

fn drawn_new(seed: u64, i: u64) -> Shape {
    let p = |j: u64| [0, 1, 2].map(|k| r(seed, "point", &[i, j, k], 40) - 20);
    match r(seed, "kind", &[i], 2) {
        0 => Shape::OrientedBox {
            centre: p(0),
            half: [0, 1, 2].map(|k| 1 + r(seed, "half", &[i, k], 14) as u64),
            orientation: quat(seed, i),
        },
        _ => Shape::Wall {
            points: (0..1 + r(seed, "n", &[i], 4) as u64).map(p).collect(),
            thickness: r(seed, "thick", &[i], 6) as u64,
            height: r(seed, "height", &[i], 8) as u64,
        },
    }
}

#[test]
fn new_shapes_hold_exactly_the_cells_whose_centres_lie_inside() {
    let grid = Grid::drawn(1403, 1, 1, SIDE, false);
    let mut seen = 0;
    for i in 0..80 {
        let shape = drawn_new(1403, i);
        let [lo, hi] = shape.extent(&grid).unwrap();
        for x in lo[0] - 1..hi[0] + 1 {
            for z in lo[2] - 1..hi[2] + 1 {
                let runs = runs(&shape, x, z);
                for y in lo[1] - 2..hi[1] + 2 {
                    let ran = runs.iter().any(|r| (r[0]..r[1]).contains(&y));
                    let truth = match &shape {
                        Shape::OrientedBox {
                            centre,
                            half,
                            orientation,
                        } => in_box(*centre, *half, *orientation, [x, y, z]),
                        Shape::Wall {
                            points,
                            thickness,
                            height,
                        } => in_wall(points, *thickness, *height, [x, y, z]),
                        _ => unreachable!(),
                    };
                    assert_eq!(ran, truth, "{shape:?} at {x},{y},{z}");
                    seen += u32::from(ran);
                }
            }
        }
    }
    assert!(seen > 1000, "the draws held almost nothing");
}

/// Every square border: each side meeting each side, either way round.
fn borders() -> impl Iterator<Item = Border> {
    (0..4u8).flat_map(|side| {
        (0..4u8).flat_map(move |enters| {
            [false, true].map(|flipped| Border {
                side,
                enters,
                flipped,
            })
        })
    })
}

#[test]
fn new_shapes_read_across_any_border_hold_the_same_cells() {
    let mut grid = Grid::drawn(1404, 1, 1, SIDE, false);
    let m = grid.materials().unwrap();
    let mut shapes: Vec<Shape> = (0..40).map(|i| drawn_new(1404, i)).collect();
    for i in 0..20u64 {
        let size = [0, 1, 2].map(|k| 1 + r(1404, "size", &[i, k], 9) as u32);
        let content = HunkContent::from_fn(size, |v| {
            let d = draw(
                1404,
                "cell",
                &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            );
            if d.is_multiple_of(3) {
                AIR
            } else {
                1 + (d % 3) as u8
            }
        });
        let address = content.volume_ref();
        grid.contents.insert(address, content);
        let at = [0, 1, 2].map(|k| r(1404, "at", &[i, k], 30) - 15);
        shapes.push(Shape::Content {
            content: address,
            at,
            rotation: rotation(1404, i),
            flipped: i % 2 == 1,
        });
    }
    let mut mirrored = 0;
    for border in borders() {
        let l = linear(border, SIDE);
        let o = across([0; 3], border, SIDE as i64);
        for (i, shape) in shapes.iter().enumerate() {
            for op in [Op::Fill(2), Op::Stamp] {
                if op == Op::Stamp && !matches!(shape, Shape::Content { .. }) {
                    continue;
                }
                let home = Edit {
                    op,
                    shape: shape.clone(),
                };
                let read = home.across(border, SIDE);
                let mapped: BTreeMap<_, _> = cells(&grid, &home, m)
                    .into_iter()
                    .map(|(w, material)| {
                        let c = oriented::apply(l, w.map(|c| 2 * c + 1));
                        ([0, 1, 2].map(|k| (c[k] + 2 * o[k] - 1) / 2), material)
                    })
                    .collect();
                assert_eq!(
                    cells(&grid, &read, m),
                    mapped,
                    "shape {i} across {border:?}"
                );
                // Through and back is the shape it was, for content.
                if let Shape::Content { flipped, .. } = read.shape {
                    mirrored +=
                        u32::from(flipped != matches!(shape, Shape::Content { flipped: true, .. }));
                }
            }
        }
    }
    assert!(mirrored > 0, "no border mirrored any content");
}

#[test]
fn malformed_new_edits_are_refused() {
    let mut grid = Grid::drawn(1405, 1, 1, SIDE, false);
    let content = HunkContent::from_fn([2, 2, 2], |_| 3);
    let address = content.volume_ref();
    let shape = Shape::Content {
        content: address,
        at: [4, 4, 4],
        rotation: CubeRotation::IDENTITY,
        flipped: false,
    };
    let stamp = Edit {
        op: Op::Stamp,
        shape: shape.clone(),
    };
    assert!(
        stamp.check(&grid).is_err(),
        "content the site does not hold"
    );
    grid.contents.insert(address, content);
    stamp.check(&grid).unwrap();
    let boxed = Edit {
        op: Op::Stamp,
        shape: Shape::Box {
            min: [0; 3],
            max: [1; 3],
        },
    };
    assert!(boxed.check(&grid).is_err(), "a stamp of a box");
    let skewed = Quat {
        w: 1 << 29,
        x: 0,
        y: 0,
        z: 0,
    };
    let oriented = Edit {
        op: Op::Carve,
        shape: Shape::OrientedBox {
            centre: [0; 3],
            half: [2; 3],
            orientation: skewed,
        },
    };
    assert!(oriented.check(&grid).is_err(), "a quat of half length");
    let wall = Edit {
        op: Op::Carve,
        shape: Shape::Wall {
            points: vec![],
            thickness: 1,
            height: 1,
        },
    };
    assert!(wall.check(&grid).is_err(), "a wall of no points");
    let long = Edit {
        op: Op::Carve,
        shape: Shape::Wall {
            points: vec![[0, 0, 0], [SIDE as i64, 0, 0]],
            thickness: 1,
            height: 1,
        },
    };
    assert!(long.check(&grid).is_err(), "a wall spanning a side");
}

#[test]
fn every_new_edit_conserves_matter_cell_for_cell() {
    let mut grid = Grid::drawn(1406, 2, 2, SIDE, true);
    let full = ([0, 0], [SIDE as i64, SIDE as i64]);
    let mut list: Vec<(SiteId, Edit)> = Vec::new();
    for i in 0..18u64 {
        let site = r(1406, "site", &[i], 4) as SiteId;
        let (x, z) = (
            r(1406, "x", &[i], SIDE + 8) - 4,
            r(1406, "z", &[i], SIDE + 8) - 4,
        );
        let y = grid.elevation(site).unwrap() - 3 + r(1406, "y", &[i], 6);
        let shape = match i % 3 {
            0 => Shape::OrientedBox {
                centre: [2 * x, 2 * y, 2 * z],
                half: [3, 5, 2].map(|h| h + r(1406, "half", &[i], 4) as u64),
                orientation: quat(1406, i),
            },
            1 => Shape::Wall {
                points: vec![[x, y - 2, z], [x + 6, y, z + 3]],
                thickness: 2,
                height: 4,
            },
            _ => {
                let content =
                    HunkContent::from_fn([3, 4, 5], |v| 2 + ((v[0] + v[1] + v[2]) % 2) as u8);
                let address = content.volume_ref();
                grid.contents.insert(address, content);
                Shape::Content {
                    content: address,
                    at: [x, y, z],
                    rotation: rotation(1406, i),
                    flipped: false,
                }
            },
        };
        let op = match (i % 3, i % 2) {
            (2, 0) => Op::Stamp,
            (_, 0) => Op::Fill(2),
            _ => Op::Carve,
        };
        list.push((site, Edit { op, shape }));
    }
    let census = |prior: &[(SiteId, Edit)]| {
        let mut n = Moved::new();
        for site in grid.sites() {
            let v = Volume::lift(&grid, site, full.0, full.1, 16, prior).unwrap();
            for x in 0..SIDE as i64 {
                for z in 0..SIDE as i64 {
                    for y in v.datum..v.ceiling() {
                        *n.entry(v.material([x, y, z]).unwrap()).or_default() += 1;
                    }
                }
            }
        }
        n.remove(&0);
        n
    };
    let mut before = census(&[]);
    let mut moved_any = 0;
    for i in 0..list.len() {
        let (site, edit) = &list[i];
        let moved = tally(&grid, *site, &list[..i], edit).unwrap();
        let after = census(&list[..=i]);
        for m in 1..4u8 {
            let lost = before.get(&m).copied().unwrap_or(0) - after.get(&m).copied().unwrap_or(0);
            assert_eq!(
                moved.get(&m).copied().unwrap_or(0),
                lost,
                "edit {i}, material {m}"
            );
            moved_any += u32::from(lost != 0);
        }
        before = after;
    }
    assert!(
        moved_any > 6,
        "too few edits moved matter for the check to bite"
    );
}
