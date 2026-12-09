// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The table side's geometry over seeded draws (the hunks plan's H16): the
//! undo of any drawn act restores the volume it found, and undoing the undo
//! restores the act's; a refused act leaves the board as it was; and of two
//! commits previewed at one revision the later is refused as stale when it
//! reaches what the earlier changed, and admitted when it does not.

use super::*;
use crate::draw;
use crate::edit::{Op, Shape, SiteRule};
use crate::fixture::Grid;
use isometer_core::hunk::{CubeRotation, Rest};

const SIDE: u64 = 64;
const DEPTH: i64 = 8;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

fn weight(m: u8) -> u64 {
    u64::from(m) + 1
}

fn top(grid: &Grid, x: i64, z: i64) -> i64 {
    SiteRule::of(grid, 0).unwrap().top(x, z)
}

/// The highest top under a prefab put down at `(x, z)`, turned any way.
fn high(grid: &Grid, x: i64, z: i64) -> i64 {
    let rule = SiteRule::of(grid, 0).unwrap();
    (x - 4..x + 5)
        .flat_map(|a| (z - 4..z + 5).map(move |b| (a, b)))
        .map(|(a, b)| rule.top(a, b))
        .max()
        .unwrap()
}

/// A drawn prefab, up to 4 a side, about two thirds solid.
fn prefab(seed: u64, i: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], 4) as u32);
    HunkContent::from_fn(size, |v| {
        let d = r(
            seed,
            "cell",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            6,
        );
        if d < 2 { 0 } else { 1 + d as u8 }
    })
}

fn turn(seed: u64, i: u64) -> CubeRotation {
    CubeRotation::all()
        .nth(r(seed, "turn", &[i], 24) as usize)
        .unwrap()
}

/// A drawn column well inside the site.
fn column(seed: u64, i: u64) -> [i64; 2] {
    [
        8 + r(seed, "x", &[i], SIDE - 16) as i64,
        8 + r(seed, "z", &[i], SIDE - 16) as i64,
    ]
}

enum Drawn {
    Edit(Edit, MatterTo),
    Act(TableAct),
}

/// The `i`th drawn act on `board`: a carve to the carver or a heap, a fill,
/// a lift, a prefab, an arrangement, a weld or a removal.
fn drawn(seed: u64, i: u64, grid: &Grid, board: &Board) -> Drawn {
    let [x, z] = column(seed, i);
    let y = top(grid, x, z);
    let any = board
        .tables
        .get(&0)
        .and_then(|t| t.all(grid, 0).ok())
        .and_then(|all| {
            let n = all.len() as u64;
            (n > 0).then(|| {
                all.into_iter()
                    .nth(r(seed, "pick", &[i], n) as usize)
                    .unwrap()
                    .1
            })
        });
    let radius = 1 + r(seed, "radius", &[i], 3);
    match r(seed, "kind", &[i], 7) {
        0 | 1 => Drawn::Edit(
            Edit {
                op: Op::Carve,
                shape: Shape::Sphere {
                    centre: [x, y, z],
                    radius,
                },
            },
            if r(seed, "heap", &[i], 2) == 0 {
                MatterTo::Carver
            } else {
                MatterTo::Heap
            },
        ),
        2 => Drawn::Edit(
            Edit {
                op: Op::Fill(2 + r(seed, "fill", &[i], 2) as u8),
                shape: Shape::Box {
                    min: [x, y + 1, z],
                    max: [x + 3, y + 1 + radius as i64, z + 2],
                },
            },
            MatterTo::Carver,
        ),
        3 => Drawn::Act(TableAct::Lift {
            shape: Shape::Box {
                min: [x, y - 1, z],
                max: [x + 2, y + 1, z + 3],
            },
        }),
        4 => Drawn::Act(TableAct::Spawn {
            content: prefab(seed, i),
            rotation: turn(seed, i),
            at: [x, y + 4, z],
        }),
        5 => match any {
            Some(h) => Drawn::Act(TableAct::Arrange {
                hunk: h.id,
                rotation: turn(seed, i),
                at: [x, y + 6, z],
            }),
            None => Drawn::Act(TableAct::Spawn {
                content: prefab(seed, i),
                rotation: turn(seed, i),
                at: [x, y + 4, z],
            }),
        },
        _ => match any {
            Some(h) if matches!(h.rest, Rest::Resting { .. }) && r(seed, "weld", &[i], 2) == 0 => {
                Drawn::Act(TableAct::Weld { hunk: h.id })
            },
            Some(h) => Drawn::Act(TableAct::Remove { hunk: h.id }),
            None => Drawn::Act(TableAct::Lift {
                shape: Shape::Sphere {
                    centre: [x, y, z],
                    radius,
                },
            }),
        },
    }
}

fn apply(board: &mut Board, grid: &Grid, d: &Drawn, settings: &Settings) -> Result<Receipt> {
    match d {
        Drawn::Edit(edit, to) => board.edit(grid, 0, edit, None, *to, settings, &weight, None),
        Drawn::Act(act) => board.act(grid, 0, act, settings, &weight, None),
    }
}

fn whole(board: &Board, grid: &Grid) -> Volume {
    board
        .volume(grid, 0, [0; 2], [SIDE as i64; 2], DEPTH)
        .unwrap()
}

#[test]
fn undo_of_any_drawn_act_restores_the_volume_it_found() {
    let settings = Settings::default();
    let (mut kept, mut refused) = (0, 0);
    for seed in 0..6 {
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut board = Board::default();
        for i in 0..24 {
            let d = drawn(seed, i, &grid, &board);
            let before = whole(&board, &grid);
            let was = board.clone();
            let receipt = match apply(&mut board, &grid, &d, &settings) {
                Ok(receipt) => receipt,
                Err(_) => {
                    refused += 1;
                    assert_eq!(
                        board, was,
                        "seed {seed} act {i}: a refusal changed the board"
                    );
                    continue;
                },
            };
            kept += 1;
            let after = whole(&board, &grid);
            let mut undone = board.clone();
            let back = undone.undo(&grid, &receipt, &settings).unwrap();
            assert!(
                whole(&undone, &grid).same_cells(&before),
                "seed {seed} act {i}: the undo did not restore the volume"
            );
            undone.undo(&grid, &back, &settings).unwrap();
            assert!(
                whole(&undone, &grid).same_cells(&after),
                "seed {seed} act {i}: undoing the undo did not restore the act"
            );
        }
    }
    assert!(
        kept >= 80,
        "only {kept} drawn acts were kept ({refused} refused)"
    );
}

#[test]
fn an_undo_is_stale_once_what_it_changed_changed() {
    let settings = Settings::default();
    for seed in 0..6 {
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let [x, z] = column(seed, 0);
        let y = top(&grid, x, z);
        let mut board = Board::default();
        let carve = Edit {
            op: Op::Carve,
            shape: Shape::Sphere {
                centre: [x, y, z],
                radius: 2,
            },
        };
        let receipt = board
            .edit(
                &grid,
                0,
                &carve,
                None,
                MatterTo::Carver,
                &settings,
                &weight,
                None,
            )
            .unwrap();
        // Control: a write elsewhere leaves the undo admissible.
        let fx = if x < 32 { x + 24 } else { x - 24 };
        let fy = top(&grid, fx, z);
        let far = Edit {
            op: Op::Fill(3),
            shape: Shape::Box {
                min: [fx, fy + 1, z],
                max: [fx + 1, fy + 2, z + 1],
            },
        };
        let mut other = board.clone();
        other
            .edit(
                &grid,
                0,
                &far,
                None,
                MatterTo::Carver,
                &settings,
                &weight,
                None,
            )
            .unwrap();
        other.undo(&grid, &receipt, &settings).unwrap();
        let fill = Edit {
            op: Op::Fill(2),
            shape: Shape::Sphere {
                centre: [x, y, z],
                radius: 1,
            },
        };
        board
            .edit(
                &grid,
                0,
                &fill,
                None,
                MatterTo::Carver,
                &settings,
                &weight,
                None,
            )
            .unwrap();
        let err = board.undo(&grid, &receipt, &settings).unwrap_err();
        assert!(err.starts_with("stale"), "seed {seed}: {err}");
    }
}

#[test]
fn of_two_commits_from_one_revision_the_later_is_stale_where_they_meet() {
    let settings = Settings::default();
    let (mut met, mut apart) = (0, 0);
    for seed in 0..8 {
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut board = Board::default();
        let spawn = TableAct::Spawn {
            content: prefab(seed, 0),
            rotation: turn(seed, 0),
            at: {
                let [x, z] = column(seed, 1);
                [x, high(&grid, x, z) + 5, z]
            },
        };
        board
            .act(&grid, 0, &spawn, &settings, &weight, None)
            .unwrap();
        let hunk = board.hunks(&grid, 0).unwrap()[0];
        let [x, z] = column(seed, 2);
        let y = top(&grid, x, z);
        let first = TableAct::Lift {
            shape: Shape::Box {
                min: [x, y - 1, z],
                max: [x + 3, y + 1, z + 3],
            },
        };
        let dx = r(seed, "apart", &[0], 2) as i64 * 20;
        let (sx, sz) = ((x + dx) % (SIDE as i64 - 8), z);
        let sy = top(&grid, sx, sz);
        let second = TableAct::Lift {
            shape: Shape::Box {
                min: [sx, sy - 1, sz],
                max: [sx + 3, sy + 1, sz + 3],
            },
        };
        let (_, seen_first) = board.preview(&grid, 0, &first, &settings, &weight).unwrap();
        let (_, seen_second) = board
            .preview(&grid, 0, &second, &settings, &weight)
            .unwrap();
        board
            .act(&grid, 0, &first, &settings, &weight, Some(&seen_first))
            .unwrap();
        let was = board.clone();
        match (
            dx,
            board.act(&grid, 0, &second, &settings, &weight, Some(&seen_second)),
        ) {
            (0, Err(e)) => {
                assert!(e.starts_with("stale"), "seed {seed}: {e}");
                assert_eq!(board, was);
                met += 1;
            },
            (0, Ok(_)) => panic!("seed {seed}: the same place admitted twice"),
            (_, Err(e)) => panic!("seed {seed}: apart yet refused: {e}"),
            (_, Ok(_)) => apart += 1,
        }
        // A hunk moved after a preview makes the preview's commit stale.
        let mut moved = board.clone();
        let remove = TableAct::Remove { hunk };
        let (_, seen) = moved
            .preview(&grid, 0, &remove, &settings, &weight)
            .unwrap();
        let [ax, az] = column(seed, 3);
        moved
            .act(
                &grid,
                0,
                &TableAct::Arrange {
                    hunk,
                    rotation: turn(seed, 3),
                    at: [ax, high(&grid, ax, az) + 5, az],
                },
                &settings,
                &weight,
                None,
            )
            .unwrap();
        let err = moved
            .act(&grid, 0, &remove, &settings, &weight, Some(&seen))
            .unwrap_err();
        assert!(err.starts_with("stale"), "seed {seed}: {err}");
    }
    assert!(met > 0 && apart > 0, "{met} met, {apart} apart");
}
