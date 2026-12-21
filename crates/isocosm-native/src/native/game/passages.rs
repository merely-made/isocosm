use super::GameBindings;
#[cfg(feature = "endpoint")]
use super::PASSAGE_VERSION;
#[cfg(feature = "endpoint")]
use cosmograph::Session;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passage {
    pub site: u64,
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl Passage {
    pub(crate) fn valid(&self) -> bool {
        (0..3).all(|i| self.min[i] <= self.max[i])
    }

    #[cfg(feature = "endpoint")]
    fn contains(&self, point: [i64; 3]) -> bool {
        (0..3).all(|i| (i64::from(self.min[i])..=i64::from(self.max[i])).contains(&point[i]))
    }

    fn crosses(&self, start: [i64; 3], end: [i64; 3]) -> bool {
        let (mut lower, mut upper) = ((0i128, 1i128), (1i128, 1i128));
        for axis in 0..3 {
            let a = i128::from(start[axis]) * 2;
            let b = i128::from(end[axis]) * 2;
            let lo = i128::from(self.min[axis]) * 2 - 1;
            let hi = i128::from(self.max[axis]) * 2 + 1;
            if a.min(b) > hi || a.max(b) < lo {
                return false;
            }
            if a == b {
                continue;
            }
            let (enter, exit, span) = if b > a {
                (lo - a, hi - a, b - a)
            } else {
                (a - hi, a - lo, a - b)
            };
            if span > i128::from(i64::MAX) {
                return true;
            }
            if enter > 0 && enter * lower.1 > lower.0 * span {
                lower = (enter, span);
            }
            if exit < span && exit * upper.1 < upper.0 * span {
                upper = (exit, span);
            }
            if lower.0 * upper.1 > upper.0 * lower.1 {
                return false;
            }
        }
        true
    }
}

impl GameBindings {
    pub fn blocked(&self, site: u64, from: [i64; 3], to: [i64; 3]) -> bool {
        self.closed_passages
            .values()
            .any(|gate| gate.site == site && gate.crosses(from, to))
    }

    #[cfg(feature = "endpoint")]
    pub(crate) fn closed_passages(&self) -> &std::collections::BTreeMap<String, Passage> {
        &self.closed_passages
    }

    #[cfg(feature = "endpoint")]
    pub(crate) fn passage_fits(&self, session: &Session, gate: &Passage) -> bool {
        gate.valid()
            && self
                .positions
                .values()
                .filter(|p| p.placement.site == gate.site)
                .any(|p| {
                    let Ok(geometry) = p.placement.geometry(session) else {
                        return false;
                    };
                    let v = &geometry.volume;
                    let [x, y, z] = gate.min.map(i64::from);
                    let [x2, y2, z2] = gate.max.map(i64::from);
                    v.holds(x, z)
                        && v.holds(x2, z2)
                        && y >= v.datum
                        && y2 < v.ceiling()
                        && (x..=x2).all(|x| {
                            (z..=z2).all(|z| {
                                (y..=y2).all(|y| {
                                    v.material([x, y, z]).is_some_and(|m| {
                                        m == v.materials.air || m == v.materials.water
                                    })
                                })
                            })
                        })
                })
    }

    #[cfg(feature = "endpoint")]
    pub(crate) fn close_passage(&mut self, session: &Session, cause: &str, gate: &Passage) -> bool {
        if !self.passage_fits(session, gate)
            || self.positions.values().any(|p| {
                p.placement.site == gate.site
                    && gate.contains(p.placement.at)
                    && p.current(session).is_ok()
            })
            || session
                .sim
                .state()
                .spatial_poses
                .iter()
                .any(|(&entity, p)| {
                    p.site == gate.site
                        && gate.contains(p.pose.at)
                        && session.sim.state().population.get(entity).is_some_and(|b| {
                            b.resident_site() == Some(p.site)
                                && b.arrived == p.arrived
                                && b.patch.is_some()
                        })
                })
            || self.closed_passages.values().any(|p| {
                p.site == gate.site
                    && (0..3).all(|i| p.min[i] <= gate.max[i] && gate.min[i] <= p.max[i])
            })
        {
            return false;
        }
        self.version = self.version.max(PASSAGE_VERSION);
        self.closed_passages.insert(cause.to_owned(), gate.clone());
        true
    }

    #[cfg(feature = "endpoint")]
    pub(crate) fn reopen_passage(&mut self, cause: &str) -> bool {
        self.closed_passages.remove(cause).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crossing_is_not_a_landing() {
        let gate = Passage {
            site: 1,
            min: [2, 0, 0],
            max: [2, 4, 1],
        };
        assert!(gate.crosses([0, 0, 0], [5, 0, 0]));
        assert!(gate.crosses([6, 3, 1], [-6, 3, 1]));
        assert!(gate.crosses([2, 1, 1], [2, 1, 1]));
        assert!(!gate.crosses([0, 5, 0], [5, 5, 0]));
        assert!(!gate.crosses([0, 0, 0], [5, 0, 7]));
    }
}
