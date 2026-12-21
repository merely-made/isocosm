use super::{Edit, Op, Shape, content, oriented};
use crate::lift::Materials;
use isometer_core::hunk::HunkContent;

pub(crate) fn written(
    edit: &Edit,
    held: Option<&HunkContent>,
    m: Materials,
    x: i64,
    z: i64,
) -> Vec<([i64; 2], u8)> {
    if let Shape::Content {
        at,
        rotation,
        flipped,
        ..
    } = &edit.shape
    {
        let Some(content) = held else {
            return Vec::new();
        };
        let cells = content::runs(content, *at, *rotation, *flipped, x, z);
        return match edit.op {
            Op::Stamp => cells,
            op => merge(cells.into_iter().map(|(run, _)| run).collect())
                .into_iter()
                .map(|run| (run, op.material(m).unwrap_or(m.air)))
                .collect(),
        };
    }
    match edit.op.material(m) {
        Some(material) => runs(&edit.shape, x, z)
            .into_iter()
            .map(|run| (run, material))
            .collect(),
        None => Vec::new(),
    }
}

fn merge(runs: Vec<[i64; 2]>) -> Vec<[i64; 2]> {
    let mut merged: Vec<[i64; 2]> = Vec::with_capacity(runs.len());
    for run in runs {
        match merged.last_mut() {
            Some(last) if run[0] <= last[1] => last[1] = last[1].max(run[1]),
            _ => merged.push(run),
        }
    }
    merged
}

pub(crate) fn runs(shape: &Shape, x: i64, z: i64) -> Vec<[i64; 2]> {
    match shape {
        Shape::Content { .. } => Vec::new(),
        Shape::OrientedBox {
            centre,
            half,
            orientation,
        } => oriented::boxed(*centre, *half, *orientation, x, z)
            .into_iter()
            .collect(),
        Shape::Wall {
            points,
            thickness,
            height,
        } => oriented::wall(points, *thickness, *height, x, z),
        Shape::Sphere { centre, radius } => sphere(*centre, *radius, x, z).into_iter().collect(),
        Shape::Box { min, max } => {
            let inside = min[0] <= x && x < max[0] && min[2] <= z && z < max[2];
            (inside && min[1] < max[1])
                .then_some([min[1], max[1]])
                .into_iter()
                .collect()
        },
        Shape::Route { points, radius } => {
            let mut runs: Vec<[i64; 2]> = match points.as_slice() {
                [] => vec![],
                [p] => sphere(*p, *radius, x, z).into_iter().collect(),
                _ => points
                    .windows(2)
                    .filter_map(|w| capsule(w[0], w[1], *radius, x, z))
                    .collect(),
            };
            runs.sort_unstable();
            merge(runs)
        },
    }
}

fn sphere(c: [i64; 3], r: u64, x: i64, z: i64) -> Option<[i64; 2]> {
    let (dx, dz) = (
        2 * (i128::from(x) - i128::from(c[0])) + 1,
        2 * (i128::from(z) - i128::from(c[2])) + 1,
    );
    let r2 = 2 * i128::from(r);
    let k = r2 * r2 - dx * dx - dz * dz;
    if k < 0 {
        return None;
    }
    let m = isqrt(k as u128) as i128;
    let y0 = i64::try_from((2 * i128::from(c[1]) - m).div_euclid(2)).ok()?;
    let y1 = i64::try_from((2 * i128::from(c[1]) + m - 1).div_euclid(2) + 1).ok()?;
    (y0 < y1).then_some([y0, y1])
}

fn capsule(a: [i64; 3], b: [i64; 3], r: u64, x: i64, z: i64) -> Option<[i64; 2]> {
    let d = [0, 1, 2].map(|k| 2 * (i128::from(b[k]) - i128::from(a[k])));
    let den: i128 = d.iter().map(|v| v * v).sum();
    if den == 0 {
        return sphere(a, r, x, z);
    }
    let r2 = 2 * i128::from(r);
    let limit = r2 * r2 * den;
    let g = |y: i64| -> i128 {
        let p = [x, y, z].map(|c| 2 * i128::from(c) + 1);
        let w = [0, 1, 2].map(|k| p[k] - 2 * i128::from(a[k]));
        let tn: i128 = (0..3).map(|k| w[k] * d[k]).sum();
        let ww: i128 = w.iter().map(|v| v * v).sum();
        if tn <= 0 {
            ww * den
        } else if tn >= den {
            let v = [0, 1, 2].map(|k| p[k] - 2 * i128::from(b[k]));
            v.iter().map(|v| v * v).sum::<i128>() * den
        } else {
            ww * den - tn * tn
        }
    };
    let r = r as i64;
    let lo = a[1].min(b[1]).checked_sub(r)?;
    let hi = a[1].max(b[1]).checked_add(r)?.checked_sub(1)?;
    if hi < lo { return None; }
    let (mut l, mut h) = (lo, hi);
    while l < h {
        let m = l + (h - l) / 2;
        if g(m + 1) >= g(m) { h = m } else { l = m + 1 }
    }
    let best = l;
    if g(best) > limit {
        return None;
    }
    let (mut l, mut h) = (lo, best);
    while l < h {
        let m = l + (h - l) / 2;
        if g(m) <= limit { h = m } else { l = m + 1 }
    }
    let first = l;
    let (mut l, mut h) = (best, hi);
    while l < h {
        let m = l + (h - l + 1) / 2;
        if g(m) <= limit { l = m } else { h = m - 1 }
    }
    Some([first, l + 1])
}

fn isqrt(n: u128) -> u128 {
    n.isqrt()
}
