use super::{SPANS, canonical};
use crate::{Atlas, Result, SiteId};
use serde::{Deserialize, Serialize};

pub const CLIFF: i64 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cliff {
    pub side: u8,
    pub span: u32,
    pub drop: i64,
}

pub fn cliff_spans<A: Atlas + ?Sized>(a: &A, site: SiteId, side: u8) -> Result<Vec<(Cliff, bool)>> {
    let Some((to, b)) = a.border(site, side) else {
        return Ok(Vec::new());
    };
    let (cs, ck) = canonical(a, site, side)?;
    let forward = b.flipped || (cs, ck) == (site, side);
    let length = a.footprint().side as i64;
    let (ea, eb) = (a.elevation(site)?, a.elevation(to)?);
    let reliefs = a.relief(site)? + a.relief(to)?;
    let chance = ((reliefs + ea.abs_diff(eb) as i64) * 1024 / length).clamp(0, 512) as u64;
    let lower = if ea != eb {
        if ea < eb { site } else { to }
    } else if cs == site {
        to
    } else {
        site
    };
    let mut out = Vec::new();
    for k in 1..SPANS - 1 {
        let r = crate::draw(a.seed(), "terrain:cliff", &[cs, ck.into(), k.into()]);
        if r % 1024 < chance {
            let reliefs = reliefs.max(0);
            let drop = CLIFF + reliefs + 2 + ((r >> 10) % (reliefs as u64 + 1)) as i64;
            let span = if forward { k } else { SPANS - 1 - k };
            out.push((Cliff { side, span, drop }, lower == site));
        }
    }
    Ok(out)
}

pub(crate) fn drops<A: Atlas + ?Sized>(a: &A, site: SiteId) -> Result<Vec<Cliff>> {
    let mut out = Vec::new();
    for side in 0..a.footprint().sides {
        out.extend(
            cliff_spans(a, site, side)?
                .into_iter()
                .filter(|c| c.1)
                .map(|c| c.0),
        );
    }
    Ok(out)
}

pub(crate) fn depth(length: i64) -> i64 {
    (length / 8).max(4)
}

impl Cliff {
    pub fn at(&self, x: i64, z: i64, length: i64) -> i64 {
        let (c, d, n) = crate::edit::frame(self.side, length);
        let rel = [x - c[0], z - c[1]];
        let t = rel[0] * d[0] + rel[1] * d[1];
        let inward = rel[0] * n[0] + rel[1] * n[1];
        let (len, deep) = (length / i64::from(SPANS), depth(length));
        let span = i64::from(self.span);
        if t <= span * len || t >= (span + 1) * len || !(0..deep).contains(&inward) {
            return 0;
        }
        if inward <= 1 {
            self.drop
        } else {
            self.drop * (deep - inward) / (deep - 1)
        }
    }

    pub(crate) fn total(&self, length: i64) -> i128 {
        let width = length / i64::from(SPANS) - 1;
        if width <= 0 || self.span >= SPANS {
            return 0;
        }
        let height = i128::from(self.drop).abs();
        let run = i128::from(depth(length) - 1);
        let (mut common, mut remainder) = (height, run);
        while remainder != 0 {
            (common, remainder) = (remainder, common % remainder);
        }
        let slope = ((height - 1) * (run - 1) + common - 1) / 2;
        let lip_rows = if matches!(self.side % 4, 0 | 3) { 2 } else { 1 };
        (height * lip_rows + slope) * i128::from(width) * i128::from(self.drop.signum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slope_sum_matches_every_ground_column_in_all_orientations() {
        for length in [16, 32, 64, 80, 128] {
            for side in 0..4 {
                for span in [0, 3, SPANS - 1] {
                    for drop in [-13, 0, 1, 2, 3, 7, 32, 97] {
                        let cliff = Cliff { side, span, drop };
                        let expected: i128 = (0..length)
                            .flat_map(|x| (0..length).map(move |z| cliff.at(x, z, length)))
                            .map(i128::from)
                            .sum();
                        assert_eq!(cliff.total(length), expected, "{cliff:?} at {length}");
                    }
                }
            }
        }
    }

    #[test]
    fn full_size_cliffs_repeat_the_exact_edge_profile() {
        let length = 65536;
        let len = length / i64::from(SPANS);
        for side in 0..4 {
            let cliff = Cliff {
                side,
                span: 3,
                drop: 731,
            };
            let (c, d, n) = crate::edit::frame(side, length);
            let profile: i128 = (0..depth(length))
                .map(|inward| {
                    let [x, z] = [0, 1].map(|k| c[k] + (3 * len + 1) * d[k] + inward * n[k]);
                    if (0..length).contains(&x) && (0..length).contains(&z) {
                        i128::from(cliff.at(x, z, length))
                    } else {
                        0
                    }
                })
                .sum();
            assert_eq!(cliff.total(length), profile * i128::from(len - 1));
        }
    }
}
