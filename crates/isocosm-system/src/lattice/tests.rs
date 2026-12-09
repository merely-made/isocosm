//! Readings over fixture windows, and the dirty re-read against a whole one
//! over drawn edits.

use super::*;
use isocosm_core::lattice::{Spot, Square, Terrain};
use isometer_space::fixture::Grid;
use isometer_space::{Edit, Op, Shape, SiteId};

pub(super) const SIDE: i64 = 32;
pub(super) const CPS: u32 = 4;
pub(super) const ROCK: u8 = 3;
pub(super) const WATER: u8 = 1;

/// A flat site at height 20, its water ten below.
pub(super) fn flat() -> Grid {
    let mut grid = Grid::drawn(1, 1, 1, 64, false);
    grid.skeleton = vec![[20, 0, 10]];
    grid
}

pub(super) fn window(grid: &Grid, edits: &[(SiteId, Edit)]) -> Volume {
    Volume::lift(grid, 0, [0, 0], [SIDE, SIDE], 12, edits).unwrap()
}

pub(super) fn boxed(op: Op, min: [i64; 3], max: [i64; 3]) -> (SiteId, Edit) {
    (
        0,
        Edit {
            op,
            shape: Shape::Box { min, max },
        },
    )
}

/// The first open height over column (0, 0) of a flat window.
pub(super) fn ground(v: &Volume) -> i64 {
    (v.datum..)
        .find(|y| v.cell([0, *y, 0]) != Cell::Solid)
        .unwrap()
}

pub(super) fn lattice(g: i64) -> Lattice {
    Lattice {
        origin: [0, g, 0],
        cells_per_square: CPS,
    }
}

pub(super) const AREA: [Square; 2] = [Square { col: 0, row: 0 }, Square { col: 7, row: 7 }];

fn read(v: &Volume) -> Readings {
    let g = ground(&window(&flat(), &[]));
    Readings::read(
        v,
        lattice(g),
        Edition::Pf2e.rule(Size::Medium, CPS, &isometer_core::hunk::Settings::default()),
        AREA,
    )
}

fn at(r: &Readings, col: i32, row: i32) -> &isocosm_core::lattice::SquareReading {
    &r.squares[&Square { col, row }]
}

#[test]
fn a_flat_board_reads_one_open_spot_a_square() {
    let v = window(&flat(), &[]);
    let g = ground(&v);
    let r = read(&v);
    assert_eq!(r.squares.len(), 64);
    for reading in r.squares.values() {
        assert_eq!(reading.spots.len(), 1);
        let s = &reading.spots[0];
        assert_eq!(
            (s.floor, s.headroom, &s.terrain),
            (g, u32::MAX, &Terrain::Open)
        );
    }
}

#[test]
fn squares_read_bridges_walls_rubble_and_water_by_the_rule() {
    let g = ground(&window(&flat(), &[]));
    let c = |s: i64| s * i64::from(CPS);
    let edits = [
        // A slab six cells over square (2, 2): a spot under it, one on it.
        boxed(Op::Fill(ROCK), [c(2), g + 6, c(2)], [c(3), g + 7, c(3)]),
        // A wall over half of square (3, 3)'s columns: blocked.
        boxed(Op::Fill(ROCK), [c(3), g, c(3)], [c(3) + 2, g + 10, c(4)]),
        // A post over a quarter of square (4, 3): difficult, not blocked.
        boxed(Op::Fill(ROCK), [c(4), g, c(3)], [c(4) + 1, g + 10, c(4)]),
        // Three posts: neither.
        boxed(
            Op::Fill(ROCK),
            [c(5), g, c(3)],
            [c(5) + 1, g + 10, c(3) + 3],
        ),
        // Rubble a cell high over a quarter of square (4, 4): difficult.
        boxed(Op::Fill(ROCK), [c(4), g, c(4)], [c(4) + 2, g + 1, c(4) + 2]),
        // A pit three deep in square (5, 5), flooded.
        boxed(Op::Carve, [c(5), g - 3, c(5)], [c(6), g, c(6)]),
        boxed(Op::Fill(WATER), [c(5), g - 3, c(5)], [c(6), g, c(6)]),
    ];
    let v = window(&flat(), &edits);
    let r = read(&v);
    let bridge = at(&r, 2, 2);
    assert_eq!(
        bridge.spots.iter().map(|s| s.floor).collect::<Vec<_>>(),
        vec![g, g + 7]
    );
    assert_eq!(bridge.spots[0].headroom, 6);
    assert_eq!(bridge.below(g + 7).map(|s| s.floor), Some(g));
    assert_eq!(at(&r, 3, 3).spots[0].terrain, Terrain::Blocked);
    // Its top half is a spot of its own over the hole beside it.
    assert_eq!(at(&r, 3, 3).spots[1].floor, g + 10);
    assert_eq!(at(&r, 4, 3).spots[0].terrain, Terrain::Difficult);
    assert_eq!(at(&r, 5, 3).spots[0].terrain, Terrain::Open);
    assert_eq!(at(&r, 4, 4).spots.len(), 1);
    assert_eq!(at(&r, 4, 4).spots[0].floor, g);
    assert_eq!(at(&r, 4, 4).spots[0].terrain, Terrain::Difficult);
    assert_eq!(at(&r, 5, 5).spots[0].floor, g - 3);
    assert_eq!(at(&r, 5, 5).spots[0].terrain, Terrain::Water { depth: 3 });
    // Control: a square nothing touched.
    assert_eq!(at(&r, 0, 0).spots[0].terrain, Terrain::Open);
}

/// Boxes carved and filled about the surface at drawn places.
fn drawn_edits(seed: u64, g: i64, n: u64) -> Vec<(SiteId, Edit)> {
    let d =
        |i: u64, k: u64, m: u64| (isometer_space::draw(seed, "board-edits", &[i, k]) % m) as i64;
    (0..n)
        .map(|i| {
            let min = [d(i, 0, 28), g - 3 + d(i, 1, 6), d(i, 2, 28)];
            let max = [
                min[0] + 1 + d(i, 3, 6),
                min[1] + 1 + d(i, 4, 6),
                min[2] + 1 + d(i, 5, 6),
            ];
            let op = match d(i, 6, 3) {
                0 => Op::Carve,
                1 => Op::Fill(ROCK),
                _ => Op::Fill(WATER),
            };
            boxed(op, min, max)
        })
        .collect()
}

#[test]
fn only_squares_over_dirty_bricks_are_read_again_and_they_equal_a_whole_read() {
    let grid = flat();
    let mut changed = 0;
    for seed in 0..12u64 {
        let mut v = window(&grid, &[]);
        let g = ground(&v);
        let rule =
            Edition::Srd5e.rule(Size::Medium, CPS, &isometer_core::hunk::Settings::default());
        let mut kept = Readings::read(&v, lattice(g), rule, AREA);
        let pairs: Vec<(Square, Square)> = (0..16u64)
            .map(|i| {
                let d = |k: u64| (isometer_space::draw(seed, "board-pairs", &[i, k]) % 8) as i32;
                (
                    Square {
                        col: d(0),
                        row: d(1),
                    },
                    Square {
                        col: d(2),
                        row: d(3),
                    },
                )
            })
            .collect();
        let before: Vec<u64> = pairs
            .iter()
            .map(|(a, b)| Lattice::distance(*a, *b, Diagonals::Alternating))
            .collect();
        for (k, (_, edit)) in drawn_edits(seed, g, 6).into_iter().enumerate() {
            v.apply(&grid, 0, &edit).unwrap();
            let dirty = v.drain_dirty();
            let old = kept.clone();
            kept.update(&v, &dirty);
            let whole = Readings::read(&v, lattice(g), rule, AREA);
            assert_eq!(kept.squares, whole.squares, "seed {seed} edit {k}");
            let meeting: std::collections::BTreeSet<Square> = dirty
                .iter()
                .flat_map(|[lo, hi]| lattice(g).squares_meeting(*lo, hi.map(|v| v - 1)))
                .filter(|s| kept.holds(*s))
                .collect();
            assert_eq!(kept.reread, meeting.len());
            assert!(
                kept.reread < whole.reread,
                "seed {seed} edit {k}: read {} of {}",
                kept.reread,
                whole.reread
            );
            changed += old
                .squares
                .iter()
                .filter(|(s, r)| whole.squares[*s].spots != r.spots)
                .count();
        }
        // Distances between squares are lattice arithmetic: no edit moves them.
        let after: Vec<u64> = pairs
            .iter()
            .map(|(a, b)| Lattice::distance(*a, *b, Diagonals::Alternating))
            .collect();
        assert_eq!(before, after);
    }
    // Control: the edits changed what squares read.
    assert!(changed > 20, "{changed} squares changed");
}

#[test]
fn a_spot_reads_at_the_views_revision() {
    let grid = flat();
    let mut v = window(&grid, &[]);
    let g = ground(&v);
    let mut r = read(&v);
    let first = r.revision();
    let (_, e) = boxed(Op::Fill(ROCK), [1, g, 1], [3, g + 2, 3]);
    v.apply(&grid, 0, &e).unwrap();
    let dirty = v.drain_dirty();
    r.update(&v, &dirty);
    assert_ne!(r.revision(), first);
    assert!(r.squares.values().all(|s| s.revision == r.revision()));
    let _ = Spot {
        square: Square { col: 0, row: 0 },
        floor: g,
    };
}
