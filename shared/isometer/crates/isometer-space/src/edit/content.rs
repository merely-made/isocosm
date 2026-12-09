// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The cells of a content shape: a hunk's solid voxels at a cube rotation,
//! mirrored when read across a flipped border, one world cell per voxel.

use isometer_core::ground::AIR;
use isometer_core::hunk::{CubeRotation, HunkContent};

/// Content cell `v` at doubled centre, mirrored in `x` when `flipped`, then
/// turned: the doubled centre of the world cell it lands on, less `2 · at`.
fn place(rotation: CubeRotation, flipped: bool, v: [i64; 3]) -> [i64; 3] {
    let mut c = v.map(|c| 2 * c + 1);
    if flipped {
        c[0] = -c[0];
    }
    rotation.apply(c)
}

/// The world cell content cell `v` lands on.
pub(super) fn cell(at: [i64; 3], rotation: CubeRotation, flipped: bool, v: [i64; 3]) -> [i64; 3] {
    let c = place(rotation, flipped, v);
    [0, 1, 2].map(|k| at[k] + (c[k] - 1) / 2)
}

/// The content cell that lands on world cell `w`.
pub(super) fn source(at: [i64; 3], rotation: CubeRotation, flipped: bool, w: [i64; 3]) -> [i64; 3] {
    let mut c = rotation
        .inverse()
        .apply([0, 1, 2].map(|k| 2 * (w[k] - at[k]) + 1));
    if flipped {
        c[0] = -c[0];
    }
    c.map(|c| (c - 1) / 2)
}

/// The cells the content can touch, from `lo` up to but excluding `hi`.
pub(super) fn extent(
    content: &HunkContent,
    at: [i64; 3],
    rotation: CubeRotation,
    flipped: bool,
) -> [[i64; 3]; 2] {
    let far = content.size.map(|s| i64::from(s.max(1)) - 1);
    let (a, b) = (
        cell(at, rotation, flipped, [0; 3]),
        cell(at, rotation, flipped, far),
    );
    [
        [0, 1, 2].map(|k| a[k].min(b[k])),
        [0, 1, 2].map(|k| a[k].max(b[k]) + 1),
    ]
}

/// The solid cells of column `(x, z)`, each with its voxel's material, as
/// runs `[y0, y1)` of one material, ascending.
pub(super) fn runs(
    content: &HunkContent,
    at: [i64; 3],
    rotation: CubeRotation,
    flipped: bool,
    x: i64,
    z: i64,
) -> Vec<([i64; 2], u8)> {
    let [lo, hi] = extent(content, at, rotation, flipped);
    if !(lo[0]..hi[0]).contains(&x) || !(lo[2]..hi[2]).contains(&z) {
        return Vec::new();
    }
    let mut out: Vec<([i64; 2], u8)> = Vec::new();
    for y in lo[1]..hi[1] {
        let v = source(at, rotation, flipped, [x, y, z]);
        if (0..3).any(|k| v[k] < 0 || v[k] >= i64::from(content.size[k])) {
            continue;
        }
        let m = content.get(v.map(|c| c as u32));
        if m == AIR {
            continue;
        }
        match out.last_mut() {
            Some((run, held)) if run[1] == y && *held == m => run[1] = y + 1,
            _ => out.push(([y, y + 1], m)),
        }
    }
    out
}

/// Every solid cell of a content shape with its voxel's material, in house
/// order of the content's voxels.
pub(crate) fn cells(
    content: &HunkContent,
    at: [i64; 3],
    rotation: CubeRotation,
    flipped: bool,
) -> Vec<([i64; 3], u8)> {
    content
        .solid()
        .map(|(v, m)| (cell(at, rotation, flipped, v.map(i64::from)), m))
        .collect()
}
