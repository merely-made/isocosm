// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Sight (ruling 741): a ray through the volume's cells, with places
//! choosing which targets are worth casting at. Candidates are chosen by
//! where places lie, not by passages, because sight crosses a chasm a walk
//! has to go round.

use super::{Kind, Place, PlaceId, Places};
use crate::volume::Volume;
use std::collections::BTreeSet;

impl Places {
    /// Nearby places. Outdoor patches label open columns above their walking
    /// surface, so their height is bounded by the actual ray endpoints instead.
    pub fn candidates(&self, eye: [i64; 3], range: u64) -> BTreeSet<PlaceId> {
        self.places
            .values()
            .filter(|p| candidate(p, eye, range))
            .map(|p| p.id)
            .collect()
    }

    /// Whether `eye` sees `target` within `range`: the target's place is a
    /// candidate, and the ray between them is clear.
    pub fn sees(&self, volume: &Volume, eye: [i64; 3], target: [i64; 3], range: u64) -> bool {
        let near = (0..3).all(|k| eye[k].abs_diff(target[k]) <= range);
        // One target needs only its own candidate bounds, not a set rebuilt
        // from every place for every eye/part pair.
        let candidate = self.place_at(target).and_then(|id| self.places.get(&id))
            .is_some_and(|p| candidate(p, eye, range));
        near && candidate && ray(volume, eye, target)
    }
}

fn candidate(place: &Place, eye: [i64; 3], range: u64) -> bool {
    (0..3).all(|k| (k == 1 && place.kind == Kind::Patch)
        || (i128::from(place.bounds[0][k]) - i128::from(range) <= i128::from(eye[k])
            && i128::from(eye[k]) <= i128::from(place.bounds[1][k]) + i128::from(range)))
}

/// Whether no solid cell lies strictly between two cells' centres. Air and
/// water are clear; outside the window is not. Sampled at half-cell
/// strides in integers, so the walk is the same everywhere and never skips
/// a corner.
pub fn ray(volume: &Volume, from: [i64; 3], to: [i64; 3]) -> bool {
    let m = volume.materials;
    let clear = |at: [i64; 3]| volume.material(at).is_some_and(|x| x == m.air || x == m.water);
    let delta = [0, 1, 2].map(|k| to[k] - from[k]);
    let strides = 2 * delta.iter().map(|d| d.abs()).max().unwrap_or(0);
    let mut last = from;
    for stride in 1..strides {
        let at = [0, 1, 2].map(|k| from[k] + (delta[k] * stride).div_euclid(strides));
        if at == last || at == to {
            continue;
        }
        last = at;
        if !clear(at) {
            return false;
        }
    }
    true
}

/// Whether the open segment from `from` to `to`, points in units of
/// `1 / scale` base cells, passes nothing `blocks` stops. The segment is cut
/// where it crosses a cell boundary; each piece between cuts lies inside one
/// cell, or on a face, edge or corner shared by two, four or eight, and
/// `blocks` is asked about those cells together. A line that only grazes a
/// solid face therefore passes when the cell across the face is open, and
/// one running in the seam of a solid wall is stopped. Exact in integers,
/// so every peer cuts the same pieces.
pub fn segment(
    from: [i64; 3],
    to: [i64; 3],
    scale: i64,
    mut blocks: impl FnMut(&[[i64; 3]]) -> bool,
) -> bool {
    let scale = scale.max(1);
    let d = [0, 1, 2].map(|k| to[k] - from[k]);
    // Cuts as fractions n / m of the way along, m > 0.
    let mut cuts: Vec<(i128, i128)> = vec![(0, 1), (1, 1)];
    for k in 0..3 {
        if d[k] == 0 {
            continue;
        }
        let (lo, hi) = (from[k].min(to[k]), from[k].max(to[k]));
        let mut b = (lo.div_euclid(scale) + 1) * scale;
        while b < hi {
            let (n, m) = (i128::from(b - from[k]), i128::from(d[k]));
            cuts.push(if m < 0 { (-n, -m) } else { (n, m) });
            b += scale;
        }
    }
    cuts.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    cuts.dedup_by(|a, b| a.0 * b.1 == b.0 * a.1);
    let s = i128::from(scale);
    for w in cuts.windows(2) {
        let (n, m) = (w[0].0 * w[1].1 + w[1].0 * w[0].1, 2 * w[0].1 * w[1].1);
        let axis = |k: usize| -> ([i64; 2], usize) {
            if d[k] == 0 {
                let c = from[k].div_euclid(scale);
                return if from[k].rem_euclid(scale) == 0 { ([c - 1, c], 2) } else { ([c, c], 1) };
            }
            let at = (i128::from(from[k]) * m + i128::from(d[k]) * n).div_euclid(m * s);
            ([at as i64, at as i64], 1)
        };
        let [(xs, nx), (ys, ny), (zs, nz)] = [axis(0), axis(1), axis(2)];
        let mut cells = [[0i64; 3]; 8];
        let mut len = 0;
        for x in &xs[..nx] {
            for y in &ys[..ny] {
                for z in &zs[..nz] {
                    cells[len] = [*x, *y, *z];
                    len += 1;
                }
            }
        }
        if blocks(&cells[..len]) {
            return false;
        }
    }
    true
}
