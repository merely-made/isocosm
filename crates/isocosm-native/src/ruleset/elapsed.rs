// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The table clock is native ticks plus the elapsed part of the next tick.

use cosmograph::Session;
use isocosm_core::MapDocument;

use super::{State, clock, effects};

const SECONDS_PER_ROUND: u64 = 6;
const MICROSECONDS_PER_SECOND: u128 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElapsedClock {
    pub tick: u64,
    pub tick_microseconds: u64,
    pub remainder_microseconds: u64,
}

impl ElapsedClock {
    pub fn elapsed_microseconds(self) -> u128 {
        u128::from(self.tick) * u128::from(self.tick_microseconds)
            + u128::from(self.remainder_microseconds)
    }

    /// Return the future native tick and its elapsed microseconds.
    pub fn after_seconds(self, seconds: u64) -> Result<(u64, u64), String> {
        if self.remainder_microseconds >= self.tick_microseconds {
            return Err("invalid table clock unit or sub-tick remainder".into());
        }
        let total =
            u128::from(self.remainder_microseconds) + u128::from(seconds) * MICROSECONDS_PER_SECOND;
        let unit = u128::from(self.tick_microseconds);
        let ticks = u64::try_from(total / unit).map_err(|_| "clock overflow")?;
        let end = self.tick.checked_add(ticks).ok_or("clock overflow")?;
        Ok((end, (total % unit) as u64))
    }

    /// Return the time until the given tick and offset, or zero if already due.
    pub fn remaining_microseconds(self, tick: u64, offset: u64) -> u128 {
        let target = u128::from(tick) * u128::from(self.tick_microseconds) + u128::from(offset);
        target.saturating_sub(self.elapsed_microseconds())
    }
}

/// Read the exact elapsed shared clock. Older saves have no sub-tick carry.
pub fn elapsed_clock(session: &Session, state: Option<&State>) -> Result<ElapsedClock, String> {
    let tick_microseconds = session.sim.genesis().rules.tick_microseconds();
    let remainder_microseconds = state.map_or(0, |state| state.elapsed_remainder_microseconds);
    if remainder_microseconds >= tick_microseconds {
        return Err("invalid table clock unit or sub-tick remainder".into());
    }
    if state.is_some_and(|state| {
        state.activities.iter().any(|a| a.until_microseconds >= tick_microseconds)
            || state.immunities.iter().any(|i| i.until_microseconds >= tick_microseconds)
    }) {
        return Err("activity or immunity deadline is outside its native tick".into());
    }
    Ok(ElapsedClock {
        tick: session.sim.state().tick,
        tick_microseconds,
        remainder_microseconds,
    })
}

/// Accept exactly one round's time in the same candidate transaction as the
/// next turn. When native time crosses a tick, settle the candidate's effects
/// before the next turn reads them.
pub(super) fn advance_round(
    session: &mut Session,
    state: &mut State,
    map: &mut MapDocument,
) -> Result<(), String> {
    let reading = elapsed_clock(session, Some(state))?;
    let (end, carry) = reading.after_seconds(SECONDS_PER_ROUND)?;
    let ticks = end - reading.tick;
    if ticks != 0 {
        crate::native::hunks::advance(session, ticks)?;
        effects::advance(map, clock(session))?;
    }
    state.elapsed_remainder_microseconds = carry;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_is_exact_for_integral_fractional_and_very_large_tick_units() {
        for unit in [1, 2_400_000, 4_000_000, 7_000_000, 60_000_000, u64::MAX] {
            let mut clock = ElapsedClock {
                tick: 3,
                tick_microseconds: unit,
                remainder_microseconds: unit - 1,
            };
            for _ in 0..20 {
                let before = clock.elapsed_microseconds();
                let (tick, carry) = clock.after_seconds(SECONDS_PER_ROUND).unwrap();
                assert_eq!(clock.remaining_microseconds(tick, carry), 6_000_000);
                clock.tick = tick;
                clock.remainder_microseconds = carry;
                assert_eq!(clock.elapsed_microseconds(), before + 6_000_000);
                assert_eq!(clock.remaining_microseconds(tick, carry), 0);
                assert!(carry < unit);
            }
        }
    }

    #[test]
    fn older_state_reads_as_zero_carry_and_nonzero_carry_round_trips() {
        let mut state = State::new(1);
        let older = serde_json::to_value(&state).unwrap();
        assert!(older.get("elapsed_remainder_microseconds").is_none());
        assert_eq!(
            serde_json::from_value::<State>(older)
                .unwrap()
                .elapsed_remainder_microseconds,
            0
        );
        state.elapsed_remainder_microseconds = 6_000_000;
        let with_carry = serde_json::to_value(&state).unwrap();
        assert_eq!(serde_json::from_value::<State>(with_carry).unwrap(), state);
    }

    #[test]
    fn deadline_overflow_is_refused_and_past_deadlines_read_zero() {
        let clock = ElapsedClock {
            tick: u64::MAX,
            tick_microseconds: 7_000_000,
            remainder_microseconds: 1_000_000,
        };
        assert!(clock.after_seconds(6).is_err());
        assert_eq!(clock.remaining_microseconds(u64::MAX, 999_999), 0);
    }
}
