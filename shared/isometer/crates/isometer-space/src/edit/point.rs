// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Whether a point lies in a shape, at any scale: the cell test generalized
//! from cell centres to points, so a moving hunk's voxel centres at
//! 1/`MOTION_SCALE` meet the rule a resting hunk's cells meet (destructible
//! volumes brief §7.1). A point is doubled in units of `1/s`: a cell's
//! centre is `2x + 1` at `s = 1` and `(2x + 1) · s` at any `s`, and there
//! the answer is the column runs' own. Arithmetic that would overflow
//! answers outside: a shape that far from the point does not hold it.

use super::Shape;
use super::content::source;
use isometer_core::hunk::{HunkContent, ONE};

/// Whether doubled point `p`, in units of `1/s`, lies in `shape`. A content
/// shape needs its content; without it nothing is inside.
pub(crate) fn inside(shape: &Shape, content: Option<&HunkContent>, p: [i128; 3], s: i128) -> bool {
    held(shape, content, p, s).unwrap_or(false)
}

fn held(shape: &Shape, content: Option<&HunkContent>, p: [i128; 3], s: i128) -> Option<bool> {
    match shape {
        Shape::Sphere { centre, radius } => sphere(*centre, *radius, p, s),
        Shape::Box { min, max } => Some(
            (0..3).all(|k| 2 * i128::from(min[k]) * s <= p[k] && p[k] < 2 * i128::from(max[k]) * s),
        ),
        Shape::Route { points, radius } => match points.as_slice() {
            [] => Some(false),
            [a] => sphere(*a, *radius, p, s),
            _ => {
                for w in points.windows(2) {
                    if capsule(w[0], w[1], *radius, p, s)? {
                        return Some(true);
                    }
                }
                Some(false)
            },
        },
        Shape::Content {
            at,
            rotation,
            flipped,
            ..
        } => {
            let content = content?;
            let cell = p.map(|c| c.div_euclid(2 * s));
            let cell = [0, 1, 2].map(|k| i64::try_from(cell[k]).ok());
            let cell = [cell[0]?, cell[1]?, cell[2]?];
            let v = source(*at, *rotation, *flipped, cell);
            let within = (0..3).all(|k| (0..i64::from(content.size[k])).contains(&v[k]));
            Some(within && content.get(v.map(|c| c as u32)) != isometer_core::ground::AIR)
        },
        Shape::OrientedBox {
            centre,
            half,
            orientation,
        } => {
            let m = orientation.matrix();
            let d = [0, 1, 2].map(|i| p[i] - i128::from(centre[i]) * s);
            for k in 0..3 {
                let mut sum: i128 = 0;
                for i in 0..3 {
                    sum = sum.checked_add(i128::from(m[i][k]).checked_mul(d[i])?)?;
                }
                let h = i128::from(half[k])
                    .checked_mul(i128::from(ONE))?
                    .checked_mul(s)?;
                if sum.abs() > h {
                    return Some(false);
                }
            }
            Some(true)
        },
        Shape::Wall {
            points,
            thickness,
            height,
        } => {
            let pairs: Vec<([i64; 3], [i64; 3])> = match points.as_slice() {
                [] => vec![],
                [a] => vec![(*a, *a)],
                _ => points.windows(2).map(|w| (w[0], w[1])).collect(),
            };
            for (a, b) in pairs {
                if wall(a, b, *thickness, *height, p, s)? {
                    return Some(true);
                }
            }
            Some(false)
        },
    }
}

fn sphere(c: [i64; 3], r: u64, p: [i128; 3], s: i128) -> Option<bool> {
    let mut sum: i128 = 0;
    for k in 0..3 {
        let d = p[k].checked_sub(2 * i128::from(c[k]).checked_mul(s)?)?;
        sum = sum.checked_add(d.checked_mul(d)?)?;
    }
    let r = 2 * i128::from(r).checked_mul(s)?;
    Some(sum <= r.checked_mul(r)?)
}

/// Within `r` of the segment `a`–`b`: the offset from the nearest point,
/// times the segment's squared length, against `r` times it.
fn capsule(a: [i64; 3], b: [i64; 3], r: u64, p: [i128; 3], s: i128) -> Option<bool> {
    let d = [0, 1, 2].map(|k| 2 * i128::from(b[k] - a[k]));
    let den: i128 = d.iter().map(|v| v * v).sum();
    if den == 0 {
        return sphere(a, r, p, s);
    }
    let w = [0, 1, 2].map(|k| p[k] - 2 * i128::from(a[k]) * s);
    let mut tn: i128 = 0;
    for k in 0..3 {
        tn = tn.checked_add(w[k].checked_mul(d[k])?)?;
    }
    let tn = tn.clamp(0, den.checked_mul(s)?);
    let mut off: i128 = 0;
    for k in 0..3 {
        let o = w[k].checked_mul(den)?.checked_sub(tn.checked_mul(d[k])?)?;
        off = off.checked_add(o.checked_mul(o)?)?;
    }
    let r = 2 * i128::from(r).checked_mul(s)?;
    Some(off <= r.checked_mul(r)?.checked_mul(den)?.checked_mul(den)?)
}

/// Within `thickness / 2` of the segment across the ground, and from its
/// height at the nearest point up by `height`.
fn wall(
    a: [i64; 3],
    b: [i64; 3],
    thickness: u64,
    height: u64,
    p: [i128; 3],
    s: i128,
) -> Option<bool> {
    let d = [2 * i128::from(b[0] - a[0]), 2 * i128::from(b[2] - a[2])];
    let w = [
        p[0] - 2 * i128::from(a[0]) * s,
        p[2] - 2 * i128::from(a[2]) * s,
    ];
    let mut den = d[0] * d[0] + d[1] * d[1];
    let tn = if den == 0 {
        den = 1;
        0
    } else {
        w[0].checked_mul(d[0])?
            .checked_add(w[1].checked_mul(d[1])?)?
            .clamp(0, den.checked_mul(s)?)
    };
    let off = [0, 1].map(|k| Some(w[k].checked_mul(den)?.checked_sub(tn.checked_mul(d[k])?)?));
    let (o0, o1) = (off[0]?, off[1]?);
    let t = i128::from(thickness).checked_mul(s)?;
    if o0.checked_mul(o0)?.checked_add(o1.checked_mul(o1)?)?
        > t.checked_mul(t)?.checked_mul(den)?.checked_mul(den)?
    {
        return Some(false);
    }
    let base = (2 * i128::from(a[1]))
        .checked_mul(s)?
        .checked_mul(den)?
        .checked_add(2 * tn.checked_mul(i128::from(b[1] - a[1]))?)?;
    let top = base.checked_add((2 * i128::from(height)).checked_mul(s)?.checked_mul(den)?)?;
    let y = p[1].checked_mul(den)?;
    Some(base <= y && y < top)
}

impl Shape {
    /// Whether `cell`'s centre lies in the shape. A content shape needs
    /// `held`, its content; without it nothing is inside.
    pub fn holds(&self, held: Option<&HunkContent>, cell: [i64; 3]) -> bool {
        inside(self, held, cell.map(|c| 2 * i128::from(c) + 1), 1)
    }
}
