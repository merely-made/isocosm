// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The exact segment walk over drawn solids, against a dense sampling and
//! against itself reversed and mirrored.

use super::segment;
use crate::draw;
use std::collections::BTreeSet;

fn solid_set(seed: u64) -> BTreeSet<[i64; 3]> {
    (0..512u64)
        .filter(|i| draw(seed, "segment-solid", &[*i]).is_multiple_of(5))
        .map(|i| [(i % 8) as i64, ((i / 8) % 8) as i64, (i / 64) as i64])
        .collect()
}

fn walk(solid: &BTreeSet<[i64; 3]>, a: [i64; 3], b: [i64; 3], scale: i64) -> bool {
    segment(a, b, scale, |cells| cells.iter().all(|c| solid.contains(c)))
}

/// Blocked at any of `n` evenly spaced points strictly inside the segment,
/// a point blocked when every cell whose closed box holds it is solid.
fn sampled(solid: &BTreeSet<[i64; 3]>, a: [i64; 3], b: [i64; 3], scale: i64, n: i64) -> bool {
    for i in 1..n {
        let p = [0, 1, 2].map(|k| (a[k] * (n - i) + b[k] * i, n * scale));
        let axis = |(v, m): (i64, i64)| {
            let c = v.div_euclid(m);
            if v.rem_euclid(m) == 0 {
                vec![c - 1, c]
            } else {
                vec![c]
            }
        };
        let (xs, ys, zs) = (axis(p[0]), axis(p[1]), axis(p[2]));
        let all = xs.iter().all(|x| {
            ys.iter()
                .all(|y| zs.iter().all(|z| solid.contains(&[*x, *y, *z])))
        });
        if all {
            return true;
        }
    }
    false
}

#[test]
fn a_blocked_sample_is_never_missed_and_reversal_and_mirroring_agree() {
    let mut blocked = 0;
    for seed in 0..48u64 {
        let solid = solid_set(seed);
        let mirrored: BTreeSet<[i64; 3]> = solid.iter().map(|c| [7 - c[0], c[1], c[2]]).collect();
        for j in 0..24u64 {
            let scale = 1 + (draw(seed, "segment-scale", &[j]) % 4) as i64;
            let point = |tag: &str| {
                [0u64, 1, 2].map(|k| (draw(seed, tag, &[j, k]) % (8 * scale as u64 + 1)) as i64)
            };
            let (a, b) = (point("segment-a"), point("segment-b"));
            let clear = walk(&solid, a, b, scale);
            assert_eq!(
                clear,
                walk(&solid, b, a, scale),
                "reversed, seed {seed} draw {j}"
            );
            let m = |p: [i64; 3]| [8 * scale - p[0], p[1], p[2]];
            assert_eq!(
                clear,
                walk(&mirrored, m(a), m(b), scale),
                "mirrored, seed {seed} draw {j}"
            );
            if sampled(&solid, a, b, scale, 997) {
                assert!(
                    !clear,
                    "sampling found a block the walk passed: seed {seed} draw {j}"
                );
            }
            blocked += usize::from(!clear);
        }
    }
    // Control: the draws are not all clear or all blocked.
    assert!(
        blocked > 100 && blocked < 48 * 24 - 100,
        "{blocked} blocked"
    );
}

#[test]
fn grazing_a_face_passes_and_running_in_a_seam_stops() {
    // One solid cell beside a line along the x axis's edge between four
    // cells: the others are open, so it passes.
    let one: BTreeSet<_> = [[5, 0, 0]].into_iter().collect();
    assert!(walk(&one, [0, 0, 0], [10, 0, 0], 1));
    // All four around the edge solid: the line runs in the wall's seam.
    let four: BTreeSet<_> = [[5, -1, -1], [5, -1, 0], [5, 0, -1], [5, 0, 0]]
        .into_iter()
        .collect();
    assert!(!walk(&four, [0, 0, 0], [10, 0, 0], 1));
    // Through a cell's interior, one solid cell stops it.
    assert!(!walk(&one, [1, 1, 1], [21, 1, 1], 2));
    // A diagonal through two solid cells meeting only at an edge slips by.
    let pair: BTreeSet<_> = [[1, 0, 0], [0, 0, 1]].into_iter().collect();
    assert!(walk(&pair, [0, 1, 0], [4, 1, 4], 2));
    // The endpoints' own cells are not read when the segment only touches
    // them: from a floor's top face along it.
    let floor: BTreeSet<_> = (0..8).map(|x| [x, -1, 0]).collect();
    assert!(walk(&floor, [0, 0, 1], [16, 0, 1], 2));
    assert!(!walk(&floor, [0, -1, 1], [16, -1, 1], 2));
}
