// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H1's checks over seeded draws (hunks plan), each beside a control.

use super::*;
use crate::Yaw;
use crate::ground::AIR;

/// The sim's draw, byte for byte, so these tests draw as the lift does.
fn draw(seed: u64, domain: &str, values: &[u64]) -> u64 {
    let mut hash = Sha256::new();
    hash.update(seed.to_le_bytes());
    hash.update((domain.len() as u64).to_le_bytes());
    hash.update(domain.as_bytes());
    for value in values {
        hash.update(value.to_le_bytes());
    }
    u64::from_le_bytes(hash.finalize()[..8].try_into().unwrap())
}

fn signed(seed: u64, domain: &str, values: &[u64], span: i64) -> i64 {
    (draw(seed, domain, values) % (2 * span as u64 + 1)) as i64 - span
}

fn drawn_quat(seed: u64, i: u64) -> Quat {
    let c = [0, 1, 2, 3].map(|k| signed(seed, "quat", &[i, k], ONE));
    Quat::normalized(c).unwrap_or(Quat::IDENTITY)
}

fn drawn_vector(seed: u64, i: u64, span: i64) -> [i64; 3] {
    [0, 1, 2].map(|k| signed(seed, "vector", &[i, k], span))
}

fn drawn_content(seed: u64, i: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + (draw(seed, "size", &[i, k]) % 20) as u32);
    HunkContent::from_fn(size, |v| {
        let d = draw(
            seed,
            "cell",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
        );
        if d.is_multiple_of(3) {
            AIR
        } else {
            1 + (d % 5) as u8
        }
    })
}

#[test]
fn the_cube_rotations_close_and_invert() {
    let all: Vec<_> = CubeRotation::all().collect();
    assert_eq!(all.len(), 24);
    assert_eq!(all[0].matrix(), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a.matrix(), b.matrix(), "two indices, one rotation");
        }
    }
    for (n, &a) in all.iter().enumerate() {
        assert_eq!(a.compose(a.inverse()), CubeRotation::IDENTITY);
        assert_eq!(a.inverse().compose(a), CubeRotation::IDENTITY);
        for &b in &all {
            let ab = a.compose(b);
            for i in 0..4 {
                let v = drawn_vector(1301, (n as u64) * 100 + i, 1 << 40);
                assert_eq!(ab.apply(v), a.apply(b.apply(v)));
            }
        }
    }
    // Control: a reflection is not among them.
    assert!(CubeRotation::from_matrix([[-1, 0, 0], [0, 1, 0], [0, 0, 1]]).is_none());
}

#[test]
fn every_yaw_maps_onto_a_cube_rotation_without_loss() {
    let yaws = [Yaw::Zero, Yaw::Quarter, Yaw::Half, Yaw::ThreeQuarter];
    for (i, yaw) in yaws.into_iter().enumerate() {
        let r = CubeRotation::from_yaw(yaw);
        for j in 0..32 {
            let v = drawn_vector(1302, i as u64 * 64 + j, 1 << 20).map(|c| c as i32);
            assert_eq!(r.apply(v.map(i64::from)), yaw.rotate(v).map(i64::from));
        }
        for other in yaws {
            assert_eq!(
                r.compose(CubeRotation::from_yaw(other)),
                CubeRotation::from_yaw(yaw.compose(other))
            );
        }
    }
    assert_ne!(CubeRotation::from_yaw(Yaw::Quarter), CubeRotation::IDENTITY);
}

/// The error of `ours` against the exact `p / |p|` in Q30, in units, as
/// `(numerator, denominator)`: within `tol` units when `numerator <= tol *
/// denominator` plus the floor of the reference's square root.
fn within(ours: Quat, p: [i128; 4], tol: i128) -> bool {
    let sum: u128 = p.iter().map(|v| v.unsigned_abs().pow(2)).sum();
    let s = sum.isqrt() as i128;
    let mut best = false;
    for sign in [1, -1] {
        let ok = (0..4).all(|k| {
            let t = sign * (p[k] << 30);
            let o = i128::from(ours.parts()[k]);
            (o * s - t).abs() <= tol * s + t.abs() / s + 1
        });
        best |= ok;
    }
    best
}

#[test]
fn quat_compose_and_rotate_match_an_exact_reference() {
    let mut nontrivial = 0;
    for i in 0..400 {
        let (a, b) = (drawn_quat(1303, 2 * i), drawn_quat(1303, 2 * i + 1));
        assert!(a.is_canonical() && b.is_canonical());
        let [aw, ax, ay, az] = a.parts().map(i128::from);
        let [bw, bx, by, bz] = b.parts().map(i128::from);
        let exact = [
            aw * bw - ax * bx - ay * by - az * bz,
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
        ];
        // Two roundings: the shift, then the renormalization.
        assert!(within(a.compose(b), exact, 2), "{a:?} {b:?}");
        // Control: the inner quat alone is not the product.
        nontrivial += u32::from(!within(b, exact, 2));

        // Rotation: the exact rational R(q) v / |q|², R in homogeneous form.
        let v = drawn_vector(1303, i, 1 << 22);
        let n: i128 = a.parts().iter().map(|c| i128::from(*c).pow(2)).sum();
        let (w, x, y, z) = (aw, ax, ay, az);
        let m = [
            [
                w * w + x * x - y * y - z * z,
                2 * (x * y - w * z),
                2 * (x * z + w * y),
            ],
            [
                2 * (x * y + w * z),
                w * w - x * x + y * y - z * z,
                2 * (y * z - w * x),
            ],
            [
                2 * (x * z - w * y),
                2 * (y * z + w * x),
                w * w - x * x - y * y + z * z,
            ],
        ];
        let ours = a.rotate(v).unwrap();
        for k in 0..3 {
            let exact: i128 = (0..3).map(|j| m[k][j] * i128::from(v[j])).sum();
            assert!(
                (i128::from(ours[k]) * n - exact).abs() <= n,
                "rotate {a:?} {v:?}"
            );
        }
    }
    assert!(nontrivial > 300, "the draws composed nothing");
}

#[test]
fn the_canonical_sign_is_stable_under_a_round_trip() {
    for i in 0..200 {
        let q = drawn_quat(1304, i);
        let negated = Quat {
            w: -q.w,
            x: -q.x,
            y: -q.y,
            z: -q.z,
        };
        assert_eq!(negated.canonical(), q);
        assert_eq!(q.canonical(), q);
        assert_eq!(q.conjugate().conjugate(), q);
        let bytes = postcard::to_allocvec(&q).unwrap();
        assert_eq!(postcard::from_bytes::<Quat>(&bytes).unwrap(), q);
        // Control: a negated quat is not itself canonical.
        assert!(!negated.is_canonical() || negated == q);
    }
    let half_turn = Quat {
        w: 0,
        x: 0,
        y: -(ONE as i32),
        z: 0,
    };
    assert_eq!(
        half_turn.canonical(),
        Quat {
            w: 0,
            x: 0,
            y: ONE as i32,
            z: 0
        }
    );
}

#[test]
fn each_cube_rotation_is_its_own_quats_nearest_and_ties_go_low() {
    for r in CubeRotation::all() {
        let q = r.quat();
        assert!(q.is_canonical());
        assert_eq!(CubeRotation::nearest(q), r);
        // The quat rotates as the permutation does, within a unit.
        let v = [1 << 20, -(3 << 18), 5 << 17];
        let (exact, near) = (r.apply(v), q.rotate(v).unwrap());
        assert!((0..3).all(|k| exact[k].abs_diff(near[k]) <= 1), "{r:?}");
    }
    // Zero meets every rotation equally: the lowest index.
    assert_eq!(
        CubeRotation::nearest(Quat {
            w: 0,
            x: 0,
            y: 0,
            z: 0
        }),
        CubeRotation::IDENTITY
    );
    // (1, 1, 1, 0) is exactly as near the two thirds-turns (½, ½, ½, ±½).
    let h = (ONE / 2) as i32;
    let pair: Vec<_> = CubeRotation::all()
        .filter(|r| {
            let q = r.quat();
            q.w == h && q.x == h && q.y == h && q.z.abs() == h
        })
        .collect();
    assert_eq!(pair.len(), 2);
    let tie = Quat {
        w: h,
        x: h,
        y: h,
        z: 0,
    };
    assert_eq!(CubeRotation::nearest(tie), pair[0]);
    assert!(pair[0] < pair[1]);
    // Over draws, nearest is the brute-force first maximum.
    for i in 0..200 {
        let q = drawn_quat(1305, i);
        let best = CubeRotation::all()
            .map(|r| r.quat().dot(q).unsigned_abs())
            .max()
            .unwrap();
        let first = CubeRotation::all()
            .find(|r| r.quat().dot(q).unsigned_abs() == best)
            .unwrap();
        assert_eq!(CubeRotation::nearest(q), first);
    }
}

#[test]
fn a_content_address_is_one_digest_on_every_target() {
    let content = drawn_content(1306, 0);
    content.check(64).unwrap();
    let hex: String = content
        .volume_ref()
        .0
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hex, RECORDED);
    // Control: one cell changed is other content.
    let first = content.solid().next().unwrap().0;
    let changed = HunkContent::from_fn(
        content.size,
        |v| if v == first { AIR } else { content.get(v) },
    );
    assert_ne!(changed.volume_ref(), content.volume_ref());
    let bytes = postcard::to_allocvec(&content).unwrap();
    let back: HunkContent = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(back.volume_ref(), content.volume_ref());
}

const RECORDED: &str = "3a3fb58be5d6f744e9d91227c2d07a3965479a3c06e8a6bf1ecfa743e17a4ae8";

#[test]
fn content_past_the_cap_or_with_solid_padding_is_refused() {
    let content = drawn_content(1307, 1);
    assert_eq!(
        content.check(content.size.into_iter().max().unwrap() - 1),
        Err(ContentError::Size)
    );
    let mut padded = HunkContent::from_fn([3, 3, 3], |_| 2);
    padded.check(64).unwrap();
    padded.bricks[0] = HunkContent::from_fn([8, 8, 8], |_| 2).bricks[0].clone();
    assert_eq!(padded.check(64), Err(ContentError::Padding));
}

#[test]
fn a_resting_footprint_is_its_voxels_mapped_cell_for_cell() {
    let mut controls = 0;
    for i in 0..60 {
        let content = drawn_content(1308, i);
        let r = CubeRotation::new((draw(1308, "turn", &[i]) % 24) as u8).unwrap();
        let origin = drawn_vector(1308, i, 1 << 20);
        let pivot = drawn_vector(1308, 1000 + i, 20 * MOTION_SCALE);
        let turned = r.apply(pivot);
        let at = [0, 1, 2].map(|k| origin[k] * MOTION_SCALE + turned[k]);
        let mut hunk = Hunk {
            id: HunkId::allocated(i).unwrap(),
            content: content.volume_ref(),
            pivot,
            placement: Placement {
                at,
                orientation: Orientation::Cube(r),
            },
            rest: Rest::Resting {
                on: Support::Ground,
            },
            cause: None,
            origin: None,
            revision: 0,
        };
        assert!(hunk.keeps_rest());
        let cells = hunk.footprint(&content).unwrap();
        assert_eq!(cells.len(), content.solid().count());
        let mut seen = std::collections::BTreeSet::new();
        for (cell, m) in &cells {
            assert!(seen.insert(*cell), "two voxels on one cell");
            let local = r.inverse().cell([0, 1, 2].map(|k| cell[k] - origin[k]));
            let v = local.map(|c| u32::try_from(c).unwrap());
            assert_eq!(content.get(v), *m);
        }
        // Controls: a sub-cell origin breaks the resting rule, and a moving
        // hunk has no footprint.
        hunk.placement.at[i as usize % 3] += 1;
        assert!(!hunk.keeps_rest() && hunk.footprint(&content).is_none());
        hunk.rest = Rest::Moving;
        assert!(hunk.keeps_rest() && hunk.footprint(&content).is_none());
        controls += 1;
    }
    assert_eq!(controls, 60);
}

#[test]
fn ids_keep_their_ranges() {
    for i in 0..64 {
        let id = HunkId::derived(1309, i % 4, i);
        assert!(id.is_derived());
        assert_eq!(id, HunkId::derived(1309, i % 4, i));
        assert_ne!(id, HunkId::derived(1310, i % 4, i));
        assert!(!HunkId::allocated(i).unwrap().is_derived());
    }
    assert!(HunkId::allocated(HunkId::DERIVED).is_none());
}
