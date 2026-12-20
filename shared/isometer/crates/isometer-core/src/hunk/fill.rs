use super::{HunkContent, MOTION_SCALE};
use crate::guarded::{div_round, isqrt_round};
use crate::{BodyDocument, PartId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Prim {
    Ellipsoid { c: [i64; 3], r: [i64; 3] },
    Cone {
        a: [i64; 3],
        b: [i64; 3],
        ra: i64,
        rb: i64,
    },
    Plate { p: [[i64; 3]; 3], thick: i64 },
}

pub const THIN: i64 = (MOTION_SCALE * 866_026 + 999_999) / 1_000_000;

const REACH: i64 = 256 * MOTION_SCALE;

fn nearest_on(t: [[i128; 3]; 3], p: [i128; 3]) -> [i128; 3] {
    let s = i128::from(MOTION_SCALE);
    let sub = |a: [i128; 3], b: [i128; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [i128; 3], b: [i128; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let along = |from: [i128; 3], dir: [i128; 3], n: i128, d: i128| {
        let w = if d == 0 {
            0
        } else {
            div_round(n * s, d).clamp(0, s)
        };
        [0, 1, 2].map(|k| from[k] + div_round(dir[k] * w, s))
    };
    let [a, b, c] = t;
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0 && d2 <= 0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0 && d1 >= 0 && d3 <= 0 {
        return along(a, ab, d1, d1 - d3);
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0 && d2 >= 0 && d6 <= 0 {
        return along(a, ac, d2, d2 - d6);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0 {
        return along(b, sub(c, b), d4 - d3, (d4 - d3) + (d5 - d6));
    }
    let denom = va + vb + vc;
    if denom == 0 {
        return a;
    }
    let (v, w) = (div_round(vb * s, denom), div_round(vc * s, denom));
    [0, 1, 2].map(|k| a[k] + div_round(ab[k] * v + ac[k] * w, s))
}

const SLACK: i64 = 512;

impl Prim {
    pub fn reach(&self, k: i64) -> [[i64; 3]; 2] {
        let k = k.max(0);
        let around = |lo: [i64; 3], hi: [i64; 3], by: [i64; 3]| {
            [
                [0, 1, 2].map(|a| lo[a].saturating_sub(by[a])),
                [0, 1, 2].map(|a| hi[a].saturating_add(by[a])),
            ]
        };
        match *self {
            Prim::Ellipsoid { c, r } => {
                let r = r.map(|v| v.max(1));
                let least = i128::from(r.iter().copied().min().unwrap_or(1));
                let by = r.map(|ri| {
                    let grown = (i128::from(ri) * i128::from(k + 1) + least - 1) / least;
                    let all = i128::from(ri) + grown + i128::from(SLACK);
                    i64::try_from(all).unwrap_or(i64::MAX)
                });
                around(c, c, by)
            },
            Prim::Cone { a, b, ra, rb } => {
                let by = ra.max(rb).max(0).saturating_add(k).saturating_add(SLACK);
                around(
                    [0, 1, 2].map(|i| a[i].min(b[i])),
                    [0, 1, 2].map(|i| a[i].max(b[i])),
                    [by; 3],
                )
            },
            Prim::Plate { p, thick } => {
                let p = p.map(|v| v.map(|c| c.clamp(-REACH, REACH)));
                let by = (thick.max(0) / 2).saturating_add(k).saturating_add(SLACK);
                around(
                    [0, 1, 2].map(|i| p[0][i].min(p[1][i]).min(p[2][i])),
                    [0, 1, 2].map(|i| p[0][i].max(p[1][i]).max(p[2][i])),
                    [by; 3],
                )
            },
        }
    }

    pub fn reaches(bounds: &[[i64; 3]; 2], p: [i64; 3]) -> bool {
        (0..3).all(|a| bounds[0][a] <= p[a] && p[a] <= bounds[1][a])
    }

    pub fn distance(&self, p: [i64; 3]) -> i64 {
        let s = i128::from(MOTION_SCALE);
        match *self {
            Prim::Ellipsoid { c, r } => {
                let r = r.map(|v| i128::from(v.max(1)));
                let q2: u128 = (0..3)
                    .map(|k| {
                        let n = div_round((i128::from(p[k]) - i128::from(c[k])) * s, r[k]);
                        (n * n) as u128
                    })
                    .sum();
                let q = isqrt_round(q2) as i128;
                let least = r.iter().copied().min().unwrap_or(1);
                div_round((q - s) * least, s) as i64
            },
            Prim::Cone { a, b, ra, rb } => {
                let ab = [0, 1, 2].map(|k| i128::from(b[k]) - i128::from(a[k]));
                let ap = [0, 1, 2].map(|k| i128::from(p[k]) - i128::from(a[k]));
                let len2: i128 = ab.iter().map(|v| v * v).sum();
                let t = if len2 == 0 {
                    0
                } else {
                    div_round((0..3).map(|k| ap[k] * ab[k]).sum::<i128>() * s, len2).clamp(0, s)
                };
                let on = [0, 1, 2].map(|k| i128::from(a[k]) + div_round(ab[k] * t, s));
                let d2: u128 = (0..3)
                    .map(|k| (i128::from(p[k]) - on[k]).pow(2) as u128)
                    .sum();
                let radius = i128::from(ra) + div_round((i128::from(rb) - i128::from(ra)) * t, s);
                (isqrt_round(d2) as i128 - radius) as i64
            },
            Prim::Plate { p: t, thick } => {
                let wide = |v: [i64; 3]| v.map(|c| i128::from(c.clamp(-REACH, REACH)));
                let q = wide(p);
                let near = nearest_on(t.map(wide), q);
                let d2: u128 = (0..3).map(|k| (q[k] - near[k]).pow(2) as u128).sum();
                (isqrt_round(d2) as i128 - i128::from(thick.max(0)) / 2) as i64
            },
        }
    }
}

pub fn fill(size: [u32; 3], sets: &[Vec<(Prim, u8)>], k: i64) -> HunkContent {
    let k = k.max(1);
    let half = MOTION_SCALE / 2;
    let reach: Vec<Vec<[[i64; 3]; 2]>> = sets
        .iter()
        .map(|set| set.iter().map(|(prim, _)| prim.reach(k)).collect())
        .collect();
    HunkContent::from_fn(size, |v| {
        let p = v.map(|c| i64::from(c) * MOTION_SCALE + half);
        let mut best: Option<(i64, u8)> = None;
        for (set, reach) in sets.iter().zip(&reach) {
            let mut sum = 0i64;
            let mut lead: Option<(i64, u8)> = None;
            for ((prim, material), bounds) in set.iter().zip(reach) {
                if !Prim::reaches(bounds, p) {
                    continue;
                }
                let add = (k - prim.distance(p)).clamp(0, 2 * k);
                sum = sum.saturating_add(add);
                if add > 0 && lead.is_none_or(|(a, m)| add > a || (add == a && *material < m)) {
                    lead = Some((add, *material));
                }
            }
            if let Some((_, material)) = lead
                && sum >= k
                && best.is_none_or(|(over, _)| sum - k > over)
            {
                best = Some((sum - k, material));
            }
        }
        best.map_or(crate::ground::AIR, |(_, m)| m)
    })
}

pub fn inscribed(doc: &BodyDocument, part: PartId) -> Option<([u32; 3], Prim)> {
    let p = doc.part(part)?;
    if p.half_extent.iter().any(|h| *h <= 0) {
        return None;
    }
    let size = p.half_extent.map(|h| (2 * h) as u32);
    Some((size, boxed(size)))
}

pub fn boxed(size: [u32; 3]) -> Prim {
    let c = size.map(|n| i64::from(n) * MOTION_SCALE / 2);
    Prim::Ellipsoid {
        c,
        r: c.map(|v| v.max(THIN)),
    }
}

#[cfg(test)]
#[path = "fill_tests.rs"]
mod tests;
