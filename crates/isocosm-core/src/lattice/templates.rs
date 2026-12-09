//! Area templates on the lattice, measured by the edition's diagonals. Each
//! is a set of squares and nothing else: what stands in them, and whether a
//! wall shields a square, is the rules layer's question.

use super::{Diagonals, Lattice, Square};
use serde::{Deserialize, Serialize};

/// The eight directions a cone faces, along the lattice's x (`col`) and z
/// (`row`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Facing8 {
    PlusX,
    PlusXPlusZ,
    PlusZ,
    MinusXPlusZ,
    MinusX,
    MinusXMinusZ,
    MinusZ,
    PlusXMinusZ,
}

impl Facing8 {
    fn unit(self) -> [i64; 2] {
        match self {
            Facing8::PlusX => [1, 0],
            Facing8::PlusXPlusZ => [1, 1],
            Facing8::PlusZ => [0, 1],
            Facing8::MinusXPlusZ => [-1, 1],
            Facing8::MinusX => [-1, 0],
            Facing8::MinusXMinusZ => [-1, -1],
            Facing8::MinusZ => [0, -1],
            Facing8::PlusXMinusZ => [1, -1],
        }
    }
}

/// Squares counted from a grid corner to a square: the four squares around
/// the corner are one away.
fn from_corner(corner: [i32; 2], s: Square, d: Diagonals) -> u64 {
    let off = |c: i32, v: i32| {
        let (c, v) = (i64::from(c), i64::from(v));
        if v >= c {
            (v - c + 1) as u64
        } else {
            (c - v) as u64
        }
    };
    d.plane(off(corner[0], s.col), off(corner[1], s.row))
}

fn around(corner: [i32; 2], radius: u64) -> impl Iterator<Item = Square> {
    let r = i32::try_from(radius).unwrap_or(i32::MAX / 4);
    let (cols, rows) = (
        corner[0].saturating_sub(r)..corner[0].saturating_add(r),
        corner[1].saturating_sub(r)..corner[1].saturating_add(r),
    );
    cols.flat_map(move |col| rows.clone().map(move |row| Square { col, row }))
}

/// A burst (PF2e) or sphere (5e) from the grid corner at the low corner of
/// square `corner`: every square within `radius` squares of it.
pub fn burst(corner: [i32; 2], radius: u64, d: Diagonals) -> Vec<Square> {
    around(corner, radius)
        .filter(|s| from_corner(corner, *s, d) <= radius)
        .collect()
}

/// An emanation from a space: every square within `radius` of one of its
/// squares, the space included.
pub fn emanation(space: &[Square], radius: u64, d: Diagonals) -> Vec<Square> {
    let r = i32::try_from(radius).unwrap_or(i32::MAX / 4);
    let Some(min_col) = space.iter().map(|s| s.col).min() else {
        return Vec::new();
    };
    let max_col = space.iter().map(|s| s.col).max().unwrap_or(min_col);
    let min_row = space.iter().map(|s| s.row).min().unwrap_or(0);
    let max_row = space.iter().map(|s| s.row).max().unwrap_or(min_row);
    let mut out = Vec::new();
    for col in min_col.saturating_sub(r)..=max_col.saturating_add(r) {
        for row in min_row.saturating_sub(r)..=max_row.saturating_add(r) {
            let s = Square { col, row };
            if space.iter().any(|t| Lattice::distance(*t, s, d) <= radius) {
                out.push(s);
            }
        }
    }
    out
}

/// A cone from the grid corner at the low corner of square `corner`,
/// facing `facing`, `length` squares long. A square is inside when its
/// centre lies ahead of the corner with its sideways offset at most
/// `spread.0 / spread.1` of its forward offset (5e's cone is as wide as it
/// is long, a spread of 1/2; PF2e's is a quarter circle, 1/1), and it is
/// within `length` by the corner count.
pub fn cone(
    corner: [i32; 2],
    facing: Facing8,
    length: u64,
    spread: (u32, u32),
    d: Diagonals,
) -> Vec<Square> {
    let [ux, uz] = facing.unit();
    around(corner, length)
        .filter(|s| {
            // Centre offsets from the corner, doubled to stay integral.
            let cx = 2 * (i64::from(s.col) - i64::from(corner[0])) + 1;
            let cz = 2 * (i64::from(s.row) - i64::from(corner[1])) + 1;
            let ahead = cx * ux + cz * uz;
            let side = (cx * uz - cz * ux).abs();
            ahead > 0
                && i128::from(side) * i128::from(spread.1)
                    <= i128::from(ahead) * i128::from(spread.0)
                && from_corner(corner, *s, d) <= length
        })
        .collect()
}

/// A line from the centre of `from` toward the centre of `toward`: the
/// squares whose interiors it passes, `from` left out, out to `length`
/// squares from `from`. Through a corner it passes none of the squares that
/// only touch it.
pub fn line(from: Square, toward: Square, length: u64, d: Diagonals) -> Vec<Square> {
    let delta = [
        i64::from(toward.col) - i64::from(from.col),
        i64::from(toward.row) - i64::from(from.row),
    ];
    let reach = delta[0].abs().max(delta[1].abs());
    if reach == 0 {
        return Vec::new();
    }
    // Extend the segment past `toward` far enough to cover `length`.
    let scale = (length as i64).div_euclid(reach) + 1;
    let end = [delta[0] * scale, delta[1] * scale];
    // Doubled coordinates: the start centre is (1, 1) in its own square.
    let p = [2 * i64::from(from.col) + 1, 2 * i64::from(from.row) + 1];
    let q = [p[0] + 2 * end[0], p[1] + 2 * end[1]];
    let mut out: Vec<Square> = Vec::new();
    for s in squares_on(p, q) {
        if s == from || out.last() == Some(&s) {
            continue;
        }
        if Lattice::distance(from, s, d) > length {
            break;
        }
        out.push(s);
    }
    out
}

/// The squares whose interiors the open segment `p`..`q` (doubled square
/// coordinates) passes, in order.
fn squares_on(p: [i64; 2], q: [i64; 2]) -> Vec<Square> {
    let d = [q[0] - p[0], q[1] - p[1]];
    // Parameters where the segment crosses a square boundary (even doubled
    // coordinate), as fractions n / m with m = |d|.
    let mut cuts: Vec<(i128, i128)> = vec![(0, 1), (1, 1)];
    for k in 0..2 {
        if d[k] == 0 {
            continue;
        }
        let (lo, hi) = (p[k].min(q[k]), p[k].max(q[k]));
        let first = lo + 1 + (lo + 1).rem_euclid(2);
        let mut b = first;
        while b < hi {
            cuts.push((i128::from(b - p[k]), i128::from(d[k])));
            b += 2;
        }
    }
    let norm = |(n, m): (i128, i128)| if m < 0 { (-n, -m) } else { (n, m) };
    let mut cuts: Vec<(i128, i128)> = cuts.into_iter().map(norm).collect();
    cuts.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    cuts.dedup_by(|a, b| a.0 * b.1 == b.0 * a.1);
    cuts.windows(2)
        .map(|w| {
            let (n, m) = (w[0].0 * w[1].1 + w[1].0 * w[0].1, 2 * w[0].1 * w[1].1);
            let at = |k: usize| {
                let v = (i128::from(p[k]) * m + i128::from(d[k]) * n).div_euclid(m);
                v.div_euclid(2) as i64
            };
            Square {
                col: at(0) as i32,
                row: at(1) as i32,
            }
        })
        .collect()
}
