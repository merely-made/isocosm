// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The two shapes the destructible board adds beside the sphere, box and
//! route (destructible volumes brief §6.2): a box at any orientation and a
//! wall along a polyline, each tested at cell centres in doubled integers;
//! and turning a shape's orientation through the frame relation.

use isometer_core::hunk::{CubeRotation, ONE, Quat};

/// The mirror in `x`, which with a cube rotation makes any signed
/// permutation.
const MIRROR: [[i8; 3]; 3] = [[-1, 0, 0], [0, 1, 0], [0, 0, 1]];

fn product(a: [[i8; 3]; 3], b: [[i8; 3]; 3]) -> [[i8; 3]; 3] {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn det(m: [[i8; 3]; 3]) -> i8 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// A signed permutation applied to a vector.
pub(super) fn apply(l: [[i8; 3]; 3], v: [i64; 3]) -> [i64; 3] {
    [0, 1, 2].map(|i| (0..3).map(|j| i64::from(l[i][j]) * v[j]).sum())
}

/// The rotation and mirror of content read through the frame map `l`:
/// `l` after (`rotation` after the mirror when `flipped`), split again into
/// a cube rotation after an optional mirror.
pub(super) fn turn(l: [[i8; 3]; 3], rotation: CubeRotation, flipped: bool) -> (CubeRotation, bool) {
    let inner = if flipped {
        product(rotation.matrix(), MIRROR)
    } else {
        rotation.matrix()
    };
    let m = product(l, inner);
    let (m, flipped) = if det(m) == 1 {
        (m, false)
    } else {
        (product(m, MIRROR), true)
    };
    (
        CubeRotation::from_matrix(m).expect("a proper signed permutation is a cube rotation"),
        flipped,
    )
}

/// A box's quat read through the frame map `l`. A mirror is absorbed by the
/// box's own symmetry, as `l' · (M R M)`, and conjugating by the mirror in
/// `x` is exact: `(w, x, −y, −z)`. A half or no turn is exact too; a
/// quarter turn takes the rounded product.
pub(super) fn turn_quat(l: [[i8; 3]; 3], q: Quat) -> Quat {
    let (l, q) = if det(l) == 1 {
        (l, q)
    } else {
        let mirrored = Quat {
            w: q.w,
            x: q.x,
            y: q.y.saturating_neg(),
            z: q.z.saturating_neg(),
        };
        (product(l, MIRROR), mirrored.canonical())
    };
    let r = CubeRotation::from_matrix(l).expect("a proper signed permutation is a cube rotation");
    let p = r.quat();
    if p.parts().iter().all(|c| *c == 0 || c.abs() == ONE) {
        // A signed permutation of `q`'s components: the product, exactly.
        let [aw, ax, ay, az] = p.parts().map(|c| c / ONE);
        let [bw, bx, by, bz] = q.parts();
        let c = [
            aw * bw - ax * bx - ay * by - az * bz,
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
        ];
        Quat {
            w: c[0] as i32,
            x: c[1] as i32,
            y: c[2] as i32,
            z: c[3] as i32,
        }
        .canonical()
    } else {
        p.compose(q)
    }
}

/// Whether `q` is a canonical unit within the rounding a normalized quat
/// keeps.
pub(super) fn unit(q: Quat) -> bool {
    let n: i128 = q.parts().iter().map(|c| i128::from(*c).pow(2)).sum();
    q.is_canonical() && (n - (1i128 << 60)).abs() <= 1i128 << 36
}

fn floor_div(n: i128, d: i128) -> i128 {
    if d < 0 {
        (-n).div_euclid(-d)
    } else {
        n.div_euclid(d)
    }
}

fn ceil_div(n: i128, d: i128) -> i128 {
    -floor_div(-n, d)
}

/// The cells an oriented box can touch, from `lo` up to but excluding `hi`.
pub(super) fn extent(centre: [i64; 3], half: [u64; 3], q: Quat) -> [[i64; 3]; 2] {
    let m = q.matrix();
    let reach = [0, 1, 2].map(|i| {
        let e: i128 = (0..3)
            .map(|j| i128::from(m[i][j].unsigned_abs()) * i128::from(half[j]))
            .sum();
        i64::try_from(ceil_div(e, i128::from(ONE))).unwrap_or(i64::MAX / 4) + 1
    });
    [
        [0, 1, 2].map(|k| (centre[k] - reach[k]).div_euclid(2) - 1),
        [0, 1, 2].map(|k| (centre[k] + reach[k]).div_euclid(2) + 1),
    ]
}

/// The run of column `(x, z)` inside an oriented box: the cells whose
/// centre `p` keeps `|Σᵢ m[i][k] (p − centre)ᵢ| ≤ half[k] · 2³⁰` on each
/// local axis `k`, `m` the quat's Q30 matrix and all in doubled units.
pub(super) fn boxed(centre: [i64; 3], half: [u64; 3], q: Quat, x: i64, z: i64) -> Option<[i64; 2]> {
    let m = q.matrix().map(|row| row.map(i128::from));
    let (dx, dz) = (
        i128::from(2 * x + 1 - centre[0]),
        i128::from(2 * z + 1 - centre[2]),
    );
    let (mut lo, mut hi) = (i128::MIN, i128::MAX);
    for k in 0..3 {
        let a = m[0][k] * dx + m[2][k] * dz;
        let b = m[1][k];
        let h = i128::from(half[k]) * i128::from(ONE);
        if b == 0 {
            if a.abs() > h {
                return None;
            }
            continue;
        }
        let (l, u) = if b > 0 {
            (ceil_div(-h - a, b), floor_div(h - a, b))
        } else {
            (ceil_div(h - a, b), floor_div(-h - a, b))
        };
        lo = lo.max(l);
        hi = hi.min(u);
    }
    if lo == i128::MIN || hi == i128::MAX {
        return None;
    }
    // Doubled centres `Y = centre.y + t` are odd: `Y = 2y + 1`.
    let (ylo, yhi) = (i128::from(centre[1]) + lo, i128::from(centre[1]) + hi);
    let y0 = ceil_div(ylo - 1, 2);
    let y1 = floor_div(yhi - 1, 2) + 1;
    (y0 < y1).then_some([y0 as i64, y1 as i64])
}

/// The runs of column `(x, z)` inside a wall: within `thickness / 2` of a
/// segment across the ground, and from the segment's height at the nearest
/// point up to `height` cells above it, merged over the segments.
pub(super) fn wall(
    points: &[[i64; 3]],
    thickness: u64,
    height: u64,
    x: i64,
    z: i64,
) -> Vec<[i64; 2]> {
    let p = [2 * x + 1, 2 * z + 1].map(i128::from);
    let t = i128::from(thickness);
    let pairs: Vec<([i64; 3], [i64; 3])> = match points {
        [] => vec![],
        [a] => vec![(*a, *a)],
        _ => points.windows(2).map(|w| (w[0], w[1])).collect(),
    };
    let mut runs = Vec::new();
    for (a, b) in pairs {
        let pa = [2 * a[0], 2 * a[2]].map(i128::from);
        let d = [2 * (b[0] - a[0]), 2 * (b[2] - a[2])].map(i128::from);
        let (mut den, w) = (d[0] * d[0] + d[1] * d[1], [p[0] - pa[0], p[1] - pa[1]]);
        let tn = if den == 0 {
            den = 1;
            0
        } else {
            (w[0] * d[0] + w[1] * d[1]).clamp(0, den)
        };
        // The offset from the nearest point, times `den`.
        let off = [w[0] * den - tn * d[0], w[1] * den - tn * d[1]];
        if off[0] * off[0] + off[1] * off[1] > t * t * den * den {
            continue;
        }
        // The base, doubled and times `den`: 2 (a.y + tn (b.y − a.y) / den).
        let base = 2 * i128::from(a[1]) * den + 2 * tn * i128::from(b[1] - a[1]);
        let top = base + 2 * i128::from(height) * den;
        // Cells whose doubled centre (2y + 1) · den lies in [base, top).
        let y0 = ceil_div(base - den, 2 * den);
        let y1 = ceil_div(top - den, 2 * den);
        if y0 < y1 {
            runs.push([y0 as i64, y1 as i64]);
        }
    }
    runs.sort_unstable();
    let mut merged: Vec<[i64; 2]> = Vec::with_capacity(runs.len());
    for run in runs {
        match merged.last_mut() {
            Some(last) if run[0] <= last[1] => last[1] = last[1].max(run[1]),
            _ => merged.push(run),
        }
    }
    merged
}
