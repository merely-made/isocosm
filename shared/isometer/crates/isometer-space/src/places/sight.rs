use super::{Kind, Place, PlaceId, Places};
use crate::volume::Volume;
use std::collections::BTreeSet;

impl Places {
    pub fn candidates(&self, eye: [i64; 3], range: u64) -> BTreeSet<PlaceId> {
        self.places
            .values()
            .filter(|p| candidate(p, eye, range))
            .map(|p| p.id)
            .collect()
    }

    pub fn sees(&self, volume: &Volume, eye: [i64; 3], target: [i64; 3], range: u64) -> bool {
        let near = (0..3).all(|k| eye[k].abs_diff(target[k]) <= range);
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

pub fn segment(
    from: [i64; 3],
    to: [i64; 3],
    scale: i64,
    mut blocks: impl FnMut(&[[i64; 3]]) -> bool,
) -> bool {
    let scale = scale.max(1);
    let d = [0, 1, 2].map(|k| to[k] - from[k]);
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
