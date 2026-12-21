use super::*;
use crate::schema::Provenance;

pub fn living_members(sim: &Simulation) -> Result<u64> {
    sim.state()
        .population
        .groups
        .values()
        .filter(|g| {
            g.entity.alive
                && matches!(
                    g.entity.provenance,
                    Provenance::Born(_) | Provenance::Branched { .. }
                )
        })
        .try_fold(0u64, |n, g| {
            n.checked_add(g.count)
                .ok_or_else(|| "living population overflow".into())
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tempo {
    pub measure_us: u64,
    pub tolerance_us: u64,
    pub samples_per_second: u32,
}

impl Tempo {
    pub(super) fn check(self, pulses: u32) -> Result<()> {
        if self.samples_per_second == 0
            || pulses == 0
            || u128::from(self.measure_us) / u128::from(pulses) <= 2 * u128::from(self.tolerance_us)
            || self.measure_us < u64::from(pulses)
        {
            return Err("a pulse needs distinct timing and non-overlapping hit windows".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Timing {
    Hit,
    Miss,
    Silent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Beat {
    pub actor: Id,
    pub pulse: u64,
    pub tick: u64,
    pub at_us: u64,
    pub sample: u64,
    pub timing: Timing,
    pub changes: Vec<Change>,
    pub due: BTreeSet<Key>,
}

impl Beat {
    pub fn sounded(&self) -> impl Iterator<Item = &Key> {
        self.due.iter().filter(|_| self.timing == Timing::Hit)
    }

    pub fn after_movement(&self, sim: &Simulation, target: Id) -> Result<Option<[u64; 3]>> {
        if sim.state().tick != self.tick {
            return Err("the pulse belongs to a different simulation tick".into());
        }
        let placed = |id| {
            let body = sim.state().population.get(id)?;
            let position = sim.state().spatial_poses.get(&id)?;
            (body.alive
                && body.resident_site() == Some(position.site)
                && position.arrived == body.arrived
                && position.travel.is_none())
            .then_some(position)
        };
        let (Some(a), Some(b)) = (placed(self.actor), placed(target)) else {
            return Ok(None);
        };
        if a.site != b.site {
            return Ok(None);
        }
        Ok(Some([0, 1, 2].map(|i| a.pose.at[i].abs_diff(b.pose.at[i]))))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Performance {
    phrase: Phrase,
    pub(super) cursor: Cursor,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Cursor {
    participant: Id,
    actor: Id,
    active: BTreeSet<Key>,
    pulse: u64,
    segment: u64,
    origin_us: u64,
    tempo: Tempo,
    next: Option<(u64, Tempo)>,
}

impl Performance {
    pub fn begin(
        sim: &Simulation,
        participant: Id,
        actor: Id,
        phrase: Phrase,
        tempo: Tempo,
        origin_us: u64,
    ) -> Result<Self> {
        sim.observer(participant, Some(actor))?;
        functions(sim, actor)?;
        phrase.check()?;
        tempo.check(phrase.meter.pulses_per_measure)?;
        Ok(Self {
            phrase,
            cursor: Cursor {
                participant,
                actor,
                active: BTreeSet::new(),
                pulse: 0,
                segment: 0,
                origin_us,
                tempo,
                next: None,
            },
        })
    }

    pub(super) fn resume(phrase: &Phrase, cursor: Cursor) -> Self {
        Self {
            phrase: phrase.clone(),
            cursor,
        }
    }

    pub(super) fn enabled(&self) -> &BTreeSet<Key> {
        &self.cursor.active
    }

    pub fn pulse(&self) -> u64 {
        self.cursor.pulse
    }

    fn at(&self, pulse: u64) -> Result<u64> {
        let count = pulse
            .checked_sub(self.cursor.segment)
            .ok_or("pulse precedes its tempo segment")?;
        self.cursor
            .tempo
            .check(self.phrase.meter.pulses_per_measure)?;
        let offset = u128::from(count) * u128::from(self.cursor.tempo.measure_us)
            / u128::from(self.phrase.meter.pulses_per_measure);
        u64::try_from(u128::from(self.cursor.origin_us) + offset)
            .map_err(|_| "performance clock overflow".into())
    }

    pub fn next_measure(&mut self, tempo: Tempo) -> Result<u64> {
        let step = self.phrase.meter.pulses_per_measure;
        tempo.check(step)?;
        if self.cursor.tempo.samples_per_second != tempo.samples_per_second {
            return Err("changing tempo does not change the output sample rate".into());
        }
        let width = u64::from(step);
        if self
            .cursor
            .next
            .is_some_and(|(at, _)| at == self.cursor.pulse)
        {
            return Err("the current pulse window has already been published".into());
        }
        if u128::from(self.cursor.tempo.tolerance_us) + u128::from(tempo.tolerance_us)
            >= u128::from(self.cursor.tempo.measure_us.div_ceil(width))
        {
            return Err("new and old pulse windows overlap".into());
        }
        let at = self
            .cursor
            .pulse
            .checked_add(width - self.cursor.pulse % width)
            .ok_or("measure overflow")?;
        self.at(at)?;
        self.cursor.next = Some((at, tempo));
        Ok(at)
    }

    pub fn admit(
        &mut self,
        sim: &Simulation,
        participant: Id,
        pulse: u64,
        tap: &Input,
    ) -> Result<Beat> {
        if participant != self.cursor.participant || self.cursor.pulse != pulse {
            return Err("wrong player or pulse".into());
        }
        sim.observer(participant, Some(self.cursor.actor))?;
        let intervals = self.phrase.check()?;
        let count = self.phrase.meter.pulses_per_measure;
        let width = u64::from(count);
        if !self.cursor.segment.is_multiple_of(width)
            || self
                .cursor
                .active
                .iter()
                .any(|f| !intervals.contains_key(f.as_str()))
        {
            return Err("performance cursor or active voices disagree with its phrase".into());
        }
        let at_us = self.at(pulse)?;
        let mut tempo = self.cursor.tempo;
        if let Some((boundary, next)) = self.cursor.next {
            next.check(count)?;
            if u128::from(self.cursor.tempo.tolerance_us) + u128::from(next.tolerance_us)
                >= u128::from(self.cursor.tempo.measure_us.div_ceil(width))
                || !boundary.is_multiple_of(width)
                || boundary < pulse
                || boundary - pulse > width
                || next.samples_per_second != tempo.samples_per_second
            {
                return Err("invalid pending tempo change".into());
            }
            if boundary == pulse {
                tempo = next;
            }
        }
        let sample =
            u64::try_from(u128::from(at_us) * u128::from(tempo.samples_per_second) / 1_000_000)
                .map_err(|_| "audio sample position overflow")?;
        let timing = match tap.input_us {
            Some(t)
                if (i128::from(t) - i128::from(tap.latency_us)).abs_diff(i128::from(at_us))
                    <= u128::from(tempo.tolerance_us) =>
            {
                Timing::Hit
            },
            Some(_) => Timing::Miss,
            None => Timing::Silent,
        };
        let available = functions(sim, self.cursor.actor)?;
        let mut changes = self.phrase.changes(
            sim,
            self.cursor.actor,
            pulse,
            &self.cursor.active,
            &available,
            &intervals,
        )?;
        changes.retain(|change| !tap.toggles.contains_key(&change.function));
        for (function, &on) in &tap.toggles {
            let interval = intervals
                .get(function.as_str())
                .ok_or("voice outside the phrase")?;
            if !pulse.is_multiple_of(*interval) || !available.contains(function) {
                return Err("toggle needs a present function at its own opportunity".into());
            }
            if self.cursor.active.contains(function) != on {
                changes.push(Change {
                    function: function.clone(),
                    on,
                });
            }
        }
        let next_pulse = pulse.checked_add(1).ok_or("pulse overflow")?;
        for change in &changes {
            if change.on {
                self.cursor.active.insert(change.function.clone());
            } else {
                self.cursor.active.remove(&change.function);
            }
        }
        let due = self
            .cursor
            .active
            .intersection(&available)
            .filter(|key| pulse.is_multiple_of(intervals[key.as_str()]))
            .cloned()
            .collect();
        if self.cursor.next.is_some_and(|(at, _)| at == pulse) {
            self.cursor.tempo = tempo;
            self.cursor.segment = pulse;
            self.cursor.origin_us = at_us;
            self.cursor.next = None;
        }
        self.cursor.pulse = next_pulse;
        Ok(Beat {
            actor: self.cursor.actor,
            pulse,
            tick: sim.state().tick,
            at_us,
            sample,
            timing,
            changes,
            due,
        })
    }
}
