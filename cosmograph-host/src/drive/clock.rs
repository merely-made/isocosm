use serde::{Deserialize, Serialize};

const ONE_SECOND_US: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    ticks_per_second: u64,
    scaled_remainder: u64,
    steps: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Advance {
    pub steps: u64,
    pub deferred: u64,
}

impl Clock {
    pub fn new(ticks_per_second: u32) -> Self {
        assert!(ticks_per_second > 0, "tick rate must be non-zero");
        Self {
            ticks_per_second: ticks_per_second as u64,
            scaled_remainder: 0,
            steps: 0,
        }
    }

    pub fn ticks_per_second(&self) -> u64 {
        self.ticks_per_second
    }

    pub fn nominal_interval_us(&self) -> u64 {
        ONE_SECOND_US / self.ticks_per_second
    }

    pub fn steps_taken(&self) -> u64 {
        self.steps
    }

    pub fn advance(&mut self, elapsed_us: u64, max_steps: u64) -> Advance {
        let scaled =
            (elapsed_us as u128 * self.ticks_per_second as u128).min(u64::MAX as u128) as u64;
        self.scaled_remainder = self.scaled_remainder.saturating_add(scaled);

        let due = self.scaled_remainder / ONE_SECOND_US;
        let steps = due.min(max_steps);
        self.scaled_remainder -= steps * ONE_SECOND_US;
        self.steps += steps;
        Advance {
            steps,
            deferred: due - steps,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNCAPPED: u64 = u64::MAX;

    #[test]
    fn even_and_uneven_delivery_authorise_the_same_steps() {
        let mut even = Clock::new(60);
        let mut uneven = Clock::new(60);

        let mut even_total = 0;
        for _ in 0..60 {
            even_total += even.advance(16_666, UNCAPPED).steps;
        }

        let ragged = [1_000u64, 400_000, 33, 250_000, 99_567, 249_360];
        let mut uneven_total = 0;
        for chunk in ragged {
            uneven_total += uneven.advance(chunk, UNCAPPED).steps;
        }

        assert_eq!(ragged.iter().sum::<u64>(), 16_666 * 60);
        assert_eq!(even_total, uneven_total);
        assert_eq!(even.steps_taken(), uneven.steps_taken());
    }

    #[test]
    fn sixty_hertz_does_not_drift() {
        let mut clock = Clock::new(60);
        for _ in 0..60 {
            clock.advance(ONE_SECOND_US, UNCAPPED);
        }
        assert_eq!(clock.steps_taken(), 60 * 60, "exactly 60 steps per second");
    }

    #[test]
    fn awkward_tick_rates_are_exact_too() {
        let mut clock = Clock::new(7);
        for _ in 0..10 {
            clock.advance(ONE_SECOND_US, UNCAPPED);
        }
        assert_eq!(clock.steps_taken(), 70);
    }

    #[test]
    fn remainder_is_never_lost() {
        let mut clock = Clock::new(100);
        let mut total = 0;
        for _ in 0..10 {
            total += clock.advance(9_000, UNCAPPED).steps;
        }
        assert_eq!(total, 9);
    }

    #[test]
    fn a_cap_defers_rather_than_drops() {
        let mut clock = Clock::new(60);
        let first = clock.advance(ONE_SECOND_US, 4);
        assert_eq!(first.steps, 4);
        assert_eq!(first.deferred, 56);

        let mut recovered = first.steps;
        for _ in 0..14 {
            recovered += clock.advance(0, 4).steps;
        }
        assert_eq!(recovered, 60, "no step may be dropped by the cap");
    }

    #[test]
    fn zero_elapsed_authorises_nothing() {
        let mut clock = Clock::new(60);
        assert_eq!(clock.advance(0, UNCAPPED).steps, 0);
    }
}
