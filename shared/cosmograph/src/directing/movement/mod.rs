use crate::{
    Result,
    schema::{Id, Key, Tick},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod boards;
mod fit;
mod lessons;
mod pulse;
mod roads;
mod session;
pub use boards::{Board, Habit, Reading, Standards};
pub(crate) use roads::Roads;
pub(crate) use session::{admit, validate};
mod written;
pub use fit::{Demonstration, Identification, Match, Record};
pub use written::{Clause, Situation, Table};

pub const VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Inherited {
    pub rule: MovementRule,
    pub credited: Option<Key>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Input {
    Kin,
    Food,
    FoodSlope,
    Light,
    Soil,
    Rivals,
    RivalSlope,
    Ahead,
    Back,
    Left,
    Right,
    Up,
    Down,
    Need,
    Reserve,
    Crowding,
    Stay,
}

const LAST: usize = Input::Stay as usize;
const WIDTH: usize = LAST + 1;
const UNIT: i64 = super::policy::UNIT as i64;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub prior: u32,
    pub sample: u32,
    pub extensions: Vec<Key>,
    #[serde(default)]
    pub standards: Standards,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            prior: 32,
            sample: 64,
            extensions: Vec::new(),
            standards: Standards::default(),
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<()> {
        if self.sample == 0 || self.extensions.len() + WIDTH > u16::MAX as usize {
            return Err("movement needs a sample and an addressable list of inputs".into());
        }
        self.standards.validate()?;
        let names: BTreeSet<_> = self.extensions.iter().collect();
        if names.len() != self.extensions.len() || names.iter().any(|name| name.is_empty()) {
            return Err("movement inputs need distinct names".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum To {
    Stay,
    Road { process: Key, site: Id },
    Cell([i8; 3]),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Step {
    pub to: To,
    pub inputs: Vec<Option<i16>>,
}

impl Step {
    pub fn new(to: To) -> Self {
        let mut inputs = vec![None; WIDTH];
        inputs[LAST] = Some(i16::from(to == To::Stay));
        Self { to, inputs }
    }

    pub fn read(mut self, input: Input, value: i16) -> Self {
        self.inputs[input as usize] = Some(value);
        self
    }

    pub fn extension(&mut self, settings: &Settings, name: &str, value: Option<i16>) -> Result<()> {
        let at = settings
            .extensions
            .iter()
            .position(|key| key == name)
            .ok_or("undeclared movement input")?;
        self.inputs.resize(WIDTH + settings.extensions.len(), None);
        self.inputs[WIDTH + at] = value;
        Ok(())
    }

    fn feature(&self, i: usize) -> i64 {
        let read = self.inputs.get(i / 2).copied().flatten();
        match (i % 2, read) {
            (0, Some(n)) => i64::from(n),
            (1, None) => 1,
            _ => 0,
        }
    }

    fn key(&self) -> u64 {
        match &self.to {
            To::Stay => 0,
            To::Road { process, site } => crate::draw(*site, process, &[]),
            To::Cell(v) => crate::draw(0, "movement:cell", &v.map(|n| n as u64)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Source {
    Founded,
    Demonstrated { digest: Key },
    Edited,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    pub weights: Vec<i8>,
    pub when: Option<(Input, i16)>,
    pub bias: i16,
    pub out: i8,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovementRule {
    pub inputs: u16,
    pub direct: Vec<i8>,
    pub hidden: Vec<Unit>,
    pub source: Source,
}

fn sum(weights: &[i8], step: &Step) -> i64 {
    weights
        .iter()
        .enumerate()
        .map(|(i, &w)| step.feature(i) * i64::from(w))
        .sum()
}

impl MovementRule {
    pub fn founded(settings: &Settings) -> Self {
        Self {
            inputs: VERSION,
            direct: vec![0; 2 * (WIDTH + settings.extensions.len())],
            hidden: Vec::new(),
            source: Source::Founded,
        }
    }

    pub fn validate(&self, settings: &Settings) -> Result<()> {
        settings.validate()?;
        let size = self.direct.len();
        if self.inputs != VERSION
            || !size.is_multiple_of(2)
            || size < 2 * WIDTH
            || size > 2 * (WIDTH + settings.extensions.len())
            || self.hidden.len() > u16::MAX as usize
            || self.hidden.iter().any(|h| h.weights.len() != size)
        {
            return Err("movement rule disagrees with its input list".into());
        }
        Ok(())
    }

    pub fn score(&self, step: &Step) -> i64 {
        let mut value = sum(&self.direct, step);
        for h in &self.hidden {
            if let Some((index, floor)) = h.when
                && !step
                    .inputs
                    .get(index as usize)
                    .copied()
                    .flatten()
                    .is_some_and(|n| n >= floor)
            {
                continue;
            }
            let active = (sum(&h.weights, step) + i64::from(h.bias)).clamp(0, UNIT);
            value += active * i64::from(h.out);
        }
        value
    }

    pub fn choose<'a>(
        &self,
        seed: u64,
        member: Id,
        tick: Tick,
        steps: &'a [Step],
    ) -> Option<&'a Step> {
        steps.iter().max_by_key(|s| {
            let draw = crate::draw(seed, "movement:step", &[member, tick, s.key()]);
            (
                self.score(s) + (draw % UNIT as u64) as i64,
                draw,
                s.to.clone(),
            )
        })
    }

    pub fn varied(&self, seed: u64, size: i16) -> Self {
        let mut next = self.clone();
        if size == 0 {
            return next;
        }
        let radius = u64::from(size.unsigned_abs());
        let weights = next.direct.iter_mut().chain(
            next.hidden
                .iter_mut()
                .flat_map(|h| h.weights.iter_mut().chain(std::iter::once(&mut h.out))),
        );
        for (index, weight) in weights.enumerate() {
            if *weight == 0 {
                continue;
            }
            let draw = crate::draw(seed, "movement:variation", &[index as u64]) % (2 * radius + 1);
            *weight = (i64::from(*weight) + draw as i64 - radius as i64).clamp(-127, 127) as i8;
        }
        next
    }
}

#[cfg(test)]
mod tests;
