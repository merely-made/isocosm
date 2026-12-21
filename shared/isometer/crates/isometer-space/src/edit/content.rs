use isometer_core::ground::AIR;
use isometer_core::hunk::{CubeRotation, HunkContent};

fn place(rotation: CubeRotation, flipped: bool, v: [i64; 3]) -> [i64; 3] {
    let mut c = v.map(|c| 2 * c + 1);
    if flipped {
        c[0] = -c[0];
    }
    rotation.apply(c)
}

pub(super) fn cell(at: [i64; 3], rotation: CubeRotation, flipped: bool, v: [i64; 3]) -> [i64; 3] {
    let c = place(rotation, flipped, v);
    [0, 1, 2].map(|k| at[k] + (c[k] - 1) / 2)
}

pub(super) fn source(at: [i64; 3], rotation: CubeRotation, flipped: bool, w: [i64; 3]) -> Option<[i64; 3]> {
    let m = rotation.inverse().matrix();
    let d = [0, 1, 2].map(|k| 2 * (i128::from(w[k]) - i128::from(at[k])) + 1);
    super::bounds::narrow([0, 1, 2].map(|i| {
        let v: i128 = (0..3).map(|j| i128::from(m[i][j]) * d[j]).sum();
        let v = if flipped && i == 0 { -v } else { v };
        (v - 1) / 2
    })).ok()
}

pub(super) fn extent(
    content: &HunkContent,
    at: [i64; 3],
    rotation: CubeRotation,
    flipped: bool,
) -> crate::Result<[[i64; 3]; 2]> {
    let far = content.size.map(|s| i64::from(s.max(1)) - 1);
    let a = cell([0; 3], rotation, flipped, [0; 3]);
    let b = cell([0; 3], rotation, flipped, far);
    super::bounds::bounds(
        [0, 1, 2].map(|k| i128::from(at[k]) + i128::from(a[k].min(b[k]))),
        [0, 1, 2].map(|k| i128::from(at[k]) + i128::from(a[k].max(b[k])) + 1),
    )
}

pub(super) fn runs(
    content: &HunkContent,
    at: [i64; 3],
    rotation: CubeRotation,
    flipped: bool,
    x: i64,
    z: i64,
) -> Vec<([i64; 2], u8)> {
    let Ok([lo, hi]) = extent(content, at, rotation, flipped) else { return Vec::new(); };
    if !(lo[0]..hi[0]).contains(&x) || !(lo[2]..hi[2]).contains(&z) {
        return Vec::new();
    }
    let mut out: Vec<([i64; 2], u8)> = Vec::new();
    for y in lo[1]..hi[1] {
        let Some(v) = source(at, rotation, flipped, [x, y, z]) else { continue; };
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
