// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Conditional imitation (case 1341). The host supplies the musical position,
//! not a wall-clock timestamp or a second simulation clock. A phrase contains
//! observable conditions, never target IDs or a copy of the demonstrator's
//! perceptions. The game admits the resulting requests like any other input.

use super::readings;
use crate::{
    Result, Simulation,
    schema::{Id, Key},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The world's pulse grid and the length of a recorded phrase.
/// An exact grid can express e.g. both two and three against one measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meter {
    pub pulses_per_measure: u32,
    pub measures: u32,
}

/// A trait has `subdivisions` opportunities per `cycle` measures. Subdivisions
/// within a cycle are equally spaced. Timing is a property of the trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rhythm {
    pub cycle: u32,
    pub subdivisions: u32,
}

impl Meter {
    fn length(self) -> Result<u64> {
        let length = u64::from(self.pulses_per_measure) * u64::from(self.measures);
        if length == 0 {
            return Err("a phrase needs measures and pulses".into());
        }
        Ok(length)
    }

    fn interval(self, rhythm: Rhythm) -> Result<u64> {
        let span = u64::from(self.pulses_per_measure) * u64::from(rhythm.cycle);
        let count = u64::from(rhythm.subdivisions);
        if count == 0 || span == 0 || !span.is_multiple_of(count) {
            return Err("trait meter does not fit the pulse grid".into());
        }
        Ok(span / count)
    }
}

/// Inclusive bounds in a native sensory reading's own units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub reading: Key,
    pub min: u64,
    pub max: u64,
}

impl Condition {
    fn matches(&self, sim: &Simulation, actor: Id) -> bool {
        sim.sensed(actor, &self.reading)
            .is_some_and(|value| (self.min..=self.max).contains(&value))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Toggle {
    pub function: Key,
    pub rhythm: Rhythm,
    pub on: bool,
    pub when: Vec<Condition>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cue {
    at: u64,
    toggle: Toggle,
}

/// Copy a phrase, not the performer's on/off state. In particular an
/// offspring starts with nothing switched on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phrase {
    meter: Meter,
    cues: Vec<Cue>,
}

fn functions(sim: &Simulation, actor: Id) -> Result<BTreeSet<Key>> {
    if !sim
        .state()
        .population
        .get(actor)
        .is_some_and(|body| body.alive)
    {
        return Err("only a living body can perform a phrase".into());
    }
    Ok(readings::abilities(sim, actor)
        .into_iter()
        .map(|ability| ability.function)
        .collect())
}

impl Phrase {
    /// # Errors
    /// Rejects an empty grid.
    pub fn new(meter: Meter) -> Result<Self> {
        meter.length()?;
        Ok(Self {
            meter,
            cues: Vec::new(),
        })
    }

    fn check(&self) -> Result<BTreeMap<&str, u64>> {
        let length = self.meter.length()?;
        let mut intervals = BTreeMap::new();
        let mut previous = None;
        for Cue { at, toggle } in &self.cues {
            let key = (*at, toggle.function.as_str());
            if previous.is_some_and(|prev| prev >= key) {
                return Err("repeated or unordered trait at a phrase position".into());
            }
            previous = Some(key);
            let interval = self.meter.interval(toggle.rhythm)?;
            if *at >= length || !at.is_multiple_of(interval) || toggle.function.is_empty() {
                return Err("trait toggle outside its meter".into());
            }
            if intervals
                .insert(toggle.function.as_str(), interval)
                .is_some_and(|old| old != interval)
            {
                return Err("a trait changed meter within a phrase".into());
            }
            let mut seen = BTreeSet::new();
            for condition in &toggle.when {
                if condition.min > condition.max
                    || !seen.insert(&condition.reading)
                    || !crate::senses::READINGS.contains(&condition.reading.as_str())
                {
                    return Err("unknown, duplicate or impossible sensory condition".into());
                }
            }
        }
        Ok(intervals)
    }

    /// Add a demonstrated transition at its position within one phrase.
    /// The caller selects which sensed conditions matter, not their values.
    ///
    /// # Errors
    /// Rejects impossible, unobserved, off-grid or conflicting demonstrations
    /// without changing the previous phrase.
    pub fn record(&mut self, sim: &Simulation, actor: Id, at: u64, toggle: Toggle) -> Result<()> {
        if !functions(sim, actor)?.contains(&toggle.function)
            || !toggle.when.iter().all(|c| c.matches(sim, actor))
        {
            return Err("the demonstrator cannot perform or observe this toggle".into());
        }
        let mut updated = self.clone();
        let index = updated
            .cues
            .partition_point(|c| (c.at, &c.toggle.function) < (at, &toggle.function));
        updated.cues.insert(index, Cue { at, toggle });
        updated.check()?;
        *self = updated;
        Ok(())
    }

    /// Read a single pulse against the descendant and its *accepted* active
    /// traits. Refusal of a previous request never advances a shadow state.
    /// A cycle that spans the phrase boundary continues in absolute pulses:
    /// it is not restarted by an unrelated trait's repeat.
    ///
    /// # Errors
    /// Refuses invalid saved phrases and absent or dead subjects.
    pub fn requests(
        &self,
        sim: &Simulation,
        actor: Id,
        pulse: u64,
        active: &BTreeSet<Key>,
    ) -> Result<Vec<Change>> {
        let intervals = self.check()?;
        let available = functions(sim, actor)?;
        let at = pulse % self.meter.length()?;
        let mut changes = Vec::new();
        for cue in self.cues.iter().filter(|cue| cue.at == at) {
            let t = &cue.toggle;
            if pulse.is_multiple_of(intervals[t.function.as_str()])
                && available.contains(&t.function)
                && active.contains(&t.function) != t.on
                && t.when.iter().all(|c| c.matches(sim, actor))
            {
                changes.push(Change {
                    function: t.function.clone(),
                    on: t.on,
                });
            }
        }
        Ok(changes)
    }
}

/// A desired state, never a blind inversion. Does not pay upkeep or settle
/// an action; those belong to admission in the receiving game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub function: Key,
    pub on: bool,
}

#[cfg(test)]
mod tests;
