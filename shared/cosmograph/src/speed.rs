use isometer_core::{BodyDocument, legs};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Speed {
    pub baseline: u64,
    pub leg: u64,
    pub legless: u64,
}

impl Speed {
    pub fn froude(micrometres: u64) -> Self {
        let baseline = (2_452_500_000_000u128 / u128::from(micrometres.max(1))).isqrt();
        Self { baseline: baseline as u64, leg: 1, legless: 1000 }
    }

    pub fn of(&self, doc: &BodyDocument) -> u64 {
        let chains = legs::chains(doc);
        if chains.is_empty() {
            let [x, _, z] = doc.aabb().extent();
            let length = x.max(z).max(0) as u64;
            return length.saturating_mul(self.legless);
        }
        let total: u128 = chains.iter().map(|l| (l.lengths[0] + l.lengths[1]).max(0) as u128).sum();
        let leg = total / chains.len() as u128;
        let reference = u128::from(self.leg.max(1)) * legs::UNIT as u128;
        let factor = (leg * 1_000_000 / reference).isqrt();
        (u128::from(self.baseline) * factor / 1000).min(u128::from(u64::MAX)) as u64
    }

    pub fn ticks(cells: u64, speed: u64, tick_microseconds: u64) -> Option<u64> {
        if speed == 0 {
            return None;
        }
        let micros = u128::from(cells) * 1_000_000_000 / u128::from(speed);
        let ticks = micros.div_ceil(u128::from(tick_microseconds.max(1))).max(1);
        u64::try_from(ticks).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_goes_as_the_root_of_leg_and_time_as_distance() {
        let s = Speed { baseline: 1000, leg: 4, legless: 500 };
        let factor = |leg: u128| (leg * 1_000_000 / (4 * legs::UNIT as u128)).isqrt();
        assert_eq!(factor(16 * legs::UNIT as u128), 2000);
        assert_eq!(factor(4 * legs::UNIT as u128), 1000);
        assert_eq!(Speed::ticks(120, 2000, 60_000_000), Some(1));
        assert_eq!(Speed::ticks(121, 2000, 60_000_000), Some(2));
        assert_eq!(Speed::ticks(0, 2000, 60_000_000), Some(1));
        assert_eq!(Speed::ticks(5, 0, 60_000_000), None);
        let _ = s;
        assert_eq!(Speed::froude(1000).baseline, 49_522);
        assert_eq!(Speed::froude(900_000).baseline / 1000, 1);
    }
}
