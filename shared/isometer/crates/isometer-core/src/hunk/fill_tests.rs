// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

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
    let changed = HunkContent::from_fn(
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

/// A fill skips a primitive outside its reach, so nothing there may add:
/// over drawn primitives and points, a point outside the box is at least
/// the blend away, and the box is no wider than its slack allows.
#[test]
fn a_primitive_adds_nothing_outside_its_reach() {
    let s = MOTION_SCALE as u64;
    let (mut outside, mut inside) = (0, 0);
    for seed in 0..400 {
        let size = [0, 1, 2].map(|a| 2 + draw(seed, 700 + a, 14) as u32);
        let k = 1 + draw(seed, 7, 2 * s) as i64;
        let at = |n: u64| {
            let v: Vec<i64> = (0..3)
                .map(|a| draw(seed, n * 3 + a, 3 * u64::from(size[a as usize]) * s) as i64)
                .collect();
            // Drawn across three boxes, so most points fall outside.
            [0, 1, 2].map(|a| v[a] - i64::from(size[a]) * MOTION_SCALE)
        };
        let prims = [
            prim(seed, 0, size),
            prim(seed, 1, size),
            Prim::Plate {
                p: [at(20), at(21), at(22)],
                thick: draw(seed, 60, 3 * s) as i64,
            },
            // A needle of an ellipsoid, where the scaled radius reaches far.
            Prim::Ellipsoid {
                c: at(23),
                r: [
                    1 + draw(seed, 61, 200) as i64,
                    4 * MOTION_SCALE,
                    MOTION_SCALE,
                ],
            },
        ];
        for (i, one) in prims.iter().enumerate() {
            let bounds = one.reach(k);
            for n in 0..40 {
                let p = at(100 + n + 50 * i as u64);
                if Prim::reaches(&bounds, p) {
                    inside += 1;
                } else {
                    outside += 1;
                    assert!(
                        one.distance(p) >= k,
                        "seed {seed} prim {i}: {one:?} at {p:?}"
                    );
                }
            }
        }
    }
    // Control: the draws fall both ways, so the claim was put to the test.
    assert!(
        outside > 5_000 && inside > 5_000,
        "{outside} outside, {inside} inside"
    );
}
