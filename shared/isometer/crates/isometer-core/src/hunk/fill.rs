// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A part's voxels in authority (destructible volumes brief §8; the hunks
//! plan's H8). A severed part's content is hashed into state, so its fill
//! runs here, integer and device-free, by case 1299's rule: within a blend
//! set each primitive at signed distance `d` from a voxel's centre adds
//! `clamp(k − d, 0, 2k)` and the voxel is solid where the sum reaches `k`;
//! between sets the union is hard. A sum commutes, so the bytes do not
//! depend on primitive order, and a lone primitive is solid exactly where
//! `d ≤ 0`. Distances are at 1/`MOTION_SCALE` of a voxel, with an integer
//! square root.
//!
//! A voxel's material is that of the primitive adding most to it in the
//! set that fills it, ties to the lower material; across sets, the set
//! whose sum exceeds `k` by most, ties to the earlier set.

use super::{HunkContent, MOTION_SCALE};
use crate::guarded::{div_round, isqrt_round};
use crate::{BodyDocument, PartId};
use serde::{Deserialize, Serialize};

/// One primitive of a part's form, in part-local voxels at
/// 1/`MOTION_SCALE`: voxel `v` spans `[v, v + 1)` on each axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Prim {
    /// Centre and radii along the axes.
    Ellipsoid { c: [i64; 3], r: [i64; 3] },
    /// A rounded cone from `a` to `b`, radius `ra` at `a` and `rb` at `b`.
    Cone {
        a: [i64; 3],
        b: [i64; 3],
        ra: i64,
        rb: i64,
    },
}

impl Prim {
    /// Signed distance from `p` to the surface, negative inside, at
    /// 1/`MOTION_SCALE`. Exact for a sphere and a cylinder-capped cone's
    /// axis; an ellipsoid's is its normalized radius scaled by its smallest
    /// radius, which is exact at the surface and keeps the sign everywhere.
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
                // t along the axis, at 1/MOTION_SCALE, clamped to the segment.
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
        }
    }
}

/// Fills a content of `size` voxels from `sets` of primitives, each with
/// its voxel material, by case 1299's additive rule at blend `k` (at
/// 1/`MOTION_SCALE`, at least one unit).
pub fn fill(size: [u32; 3], sets: &[Vec<(Prim, u8)>], k: i64) -> HunkContent {
    let k = k.max(1);
    let half = MOTION_SCALE / 2;
    HunkContent::from_fn(size, |v| {
        let p = v.map(|c| i64::from(c) * MOTION_SCALE + half);
        let mut best: Option<(i64, u8)> = None;
        for set in sets {
            let mut sum = 0i64;
            let mut lead: Option<(i64, u8)> = None;
            for (prim, material) in set {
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

/// The form a part fills from while no form grammar gives it primitives:
/// the ellipsoid inscribed in its half-extent box, the implicit rung's own
/// reading of the part's three declared radii (case 1299). `None` for a
/// part the document lacks or one with no extent.
pub fn inscribed(doc: &BodyDocument, part: PartId) -> Option<([u32; 3], Prim)> {
    let p = doc.part(part)?;
    if p.half_extent.iter().any(|h| *h <= 0) {
        return None;
    }
    let size = p.half_extent.map(|h| (2 * h) as u32);
    Some((size, boxed(size)))
}

/// The ellipsoid inscribed in a box of `size` cells from the content's
/// origin, each radius held to half a voxel's diagonal so a thin part stays
/// 6-connected.
pub fn boxed(size: [u32; 3]) -> Prim {
    let c = size.map(|n| i64::from(n) * MOTION_SCALE / 2);
    // √3 / 2 of a voxel, rounded up: 56 756 at 1/65 536.
    let floor = (MOTION_SCALE * 866_026 + 999_999) / 1_000_000;
    Prim::Ellipsoid {
        c,
        r: c.map(|v| v.max(floor)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::AIR;

    /// The digest the drawn fills hash to, pinned 2026-12-09.
    const PINNED: &str = "44c5eee3446e2ab383c8f06b01e3f157cab4b39b1ea8a682b7e1c19f425342cf";

    fn draw(seed: u64, k: u64, n: u64) -> u64 {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(seed.to_le_bytes());
        h.update(k.to_le_bytes());
        u64::from_le_bytes(h.finalize()[..8].try_into().unwrap()) % n
    }

    fn prim(seed: u64, i: u64, size: [u32; 3]) -> Prim {
        let s = MOTION_SCALE as u64;
        let at = |k: u64| {
            (0..3)
                .map(|a| draw(seed, k * 3 + a, u64::from(size[a as usize]) * s) as i64)
                .collect::<Vec<_>>()
        };
        if draw(seed, 100 + i, 2) == 0 {
            let c = at(10 + i);
            let r = [0, 1, 2].map(|a| (s + draw(seed, 20 + i * 3 + a, 3 * s)) as i64);
            Prim::Ellipsoid {
                c: [c[0], c[1], c[2]],
                r,
            }
        } else {
            let (a, b) = (at(30 + i), at(40 + i));
            Prim::Cone {
                a: [a[0], a[1], a[2]],
                b: [b[0], b[1], b[2]],
                ra: (s + draw(seed, 50 + i, 2 * s)) as i64,
                rb: (s + draw(seed, 60 + i, 2 * s)) as i64,
            }
        }
    }

    #[test]
    fn a_fill_is_the_same_in_any_primitive_order_and_a_lone_primitive_is_its_inside() {
        for seed in 0..12 {
            let size = [0, 1, 2].map(|a| 4 + draw(seed, 900 + a, 10) as u32);
            let set: Vec<(Prim, u8)> = (0..4)
                .map(|i| (prim(seed, i, size), 2 + (i % 2) as u8))
                .collect();
            let k = MOTION_SCALE / 2 + draw(seed, 7, MOTION_SCALE as u64) as i64;
            let forward = fill(size, &[set.clone()], k);
            let mut reversed = set.clone();
            reversed.reverse();
            assert_eq!(fill(size, &[reversed], k), forward, "seed {seed}");
            // A lone primitive fills exactly the voxel centres inside it.
            let (one, m) = set[0];
            let lone = fill(size, &[vec![(one, m)]], k);
            let half = MOTION_SCALE / 2;
            for (v, got) in (0..size[1])
                .flat_map(|y| (0..size[2]).flat_map(move |z| (0..size[0]).map(move |x| [x, y, z])))
                .map(|v| (v, lone.get(v)))
            {
                let inside = one.distance(v.map(|c| i64::from(c) * MOTION_SCALE + half)) <= 0;
                assert_eq!(got != AIR, inside, "seed {seed} at {v:?}");
            }
            // Control: blending only adds; the sum covers each lone fill.
            for (p, m) in &set {
                let single = fill(size, &[vec![(*p, *m)]], k);
                for (v, _) in single.solid() {
                    assert_ne!(forward.get(v), AIR, "seed {seed}");
                }
            }
        }
    }

    /// Every target computes the same fill: the drawn boxes' contents hash
    /// to one pinned digest, and one voxel's change moves it.
    #[test]
    fn drawn_fills_hash_to_the_pinned_digest_on_every_target() {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        let mut last = None;
        for seed in 0..24 {
            let size = [0, 1, 2].map(|a| 1 + draw(seed, 300 + a, 12) as u32);
            let set: Vec<(Prim, u8)> = (0..3).map(|i| (prim(seed, i, size), 1 + i as u8)).collect();
            let filled = fill(size, &[vec![(boxed(size), 4)], set], MOTION_SCALE);
            h.update(filled.volume_ref().0);
            last = Some(filled);
        }
        let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(digest, PINNED, "the integer fill moved");
        // Control: one voxel changed changes the address the digest reads.
        let last = last.unwrap();
        let flip = if last.get([0, 0, 0]) == 9 { 8 } else { 9 };
        let changed =
            HunkContent::from_fn(
                last.size,
                |v| if v == [0, 0, 0] { flip } else { last.get(v) },
            );
        assert_ne!(changed.volume_ref(), last.volume_ref());
    }

    #[test]
    fn an_inscribed_part_is_one_connected_solid_inside_its_box() {
        for seed in 0..16 {
            let half = [0, 1, 2].map(|a| 1 + draw(seed, a, 6) as i32);
            let doc = BodyDocument::new(crate::VolumeRef([0; 32]), half);
            let (size, p) = inscribed(&doc, doc.root).unwrap();
            let content = fill(size, &[vec![(p, 3)]], MOTION_SCALE);
            assert_eq!(content.size, half.map(|h| (2 * h) as u32));
            assert!(
                content.check(64).is_ok(),
                "seed {seed}: one 6-connected component"
            );
            // The centre voxel is solid and every corner voxel of a box
            // wider than two in each axis is not.
            let mid = half.map(|h| h as u32);
            assert_ne!(content.get(mid), AIR);
            if half.iter().all(|h| *h >= 2) {
                assert_eq!(content.get([0, 0, 0]), AIR, "seed {seed}");
            }
        }
    }
}
