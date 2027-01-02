use super::{ChemId, Genetics, Program, chemical::{LEVELS, SHARED}};
use crate::{Result, schema::Key};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chem {
    Shared(u8),
    Own(u8),
    World(u8),
    Any(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Fed,
    Eating,
    Biting,
    Touched,
    Wounded,
    Bitten,
    Released,
    Relieved,
    Housed,
    Light,
    Dark,
    Cold,
    Dry,
    Ripe,
}

impl Event {
    pub(crate) const fn bit(self) -> u16 {
        1 << self as u16
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    Always,
    On(Event),
    Taste(Chem),
    Smell(Chem),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Into {
    Body,
    Gut,
    Flesh,
    Skin,
    Bite,
    Air,
    Ground,
    Host,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    Body,
    Gut,
    Bitten,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Over(Chem, u8),
    Under(Chem, u8),
    On(Event),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    Wound,
    Shun,
    Seek,
    Mark,
    Breed,
    Stock,
    Mend,
    Sleep,
    Shut,
    Still,
    Dash,
    Shed,
    Turn,
    Tend,
    Feed,
}

impl Act {
    pub const ALL: [Act; 15] = [
        Act::Wound, Act::Shun, Act::Seek, Act::Mark, Act::Breed, Act::Stock, Act::Mend, Act::Sleep,
        Act::Shut, Act::Still, Act::Dash, Act::Shed, Act::Turn, Act::Tend, Act::Feed,
    ];

    pub(crate) const fn bit(self) -> u16 {
        1 << self as u16
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cue {
    Level(Chem),
    Lack(Chem),
    Smell(Chem),
    Near,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Urge {
    Eat,
    Rest,
    Flee,
    Approach,
    Hide,
    Strike,
    Wait,
    Tend,
}

impl Urge {
    pub const ALL: [Urge; 8] = [
        Urge::Eat, Urge::Rest, Urge::Flee, Urge::Approach, Urge::Hide, Urge::Strike, Urge::Wait, Urge::Tend,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Gene {
    Produce { what: Chem, when: When, into: Into, amount: u8, costs: bool, daily: bool },
    React { take: [Option<Chem>; 2], give: Option<Chem>, rate: u8, at: At },
    Respond { cause: Cause, act: Act },
    Wire { from: Cue, to: Urge, weight: i8 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[default]
    Always,
    Early,
    Late,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub from: Key,
    pub at: u16,
    #[serde(default, skip_serializing_if = "first")]
    pub copy: u16,
    #[serde(default, skip_serializing_if = "always")]
    pub stage: Stage,
    pub gene: Gene,
}

fn first(n: &u16) -> bool {
    *n == 0
}

fn always(stage: &Stage) -> bool {
    *stage == Stage::Always
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub name: Key,
    pub id: ChemId,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Genome {
    pub drawn: Vec<Named>,
    pub rows: Vec<Row>,
    #[serde(skip)]
    program: OnceLock<Arc<Program>>,
}

impl PartialEq for Genome {
    fn eq(&self, other: &Self) -> bool {
        self.drawn == other.drawn && self.rows == other.rows
    }
}

impl Eq for Genome {}

impl Gene {
    pub(crate) fn chems(&self) -> impl Iterator<Item = Chem> {
        let all = match *self {
            Self::Produce { what, when, .. } => [Some(what), when.chem(), None],
            Self::React { take, give, .. } => [take[0], take[1], give],
            Self::Respond { cause, .. } => [cause.chem(), None, None],
            Self::Wire { from, .. } => [from.chem(), None, None],
        };
        all.into_iter().flatten()
    }

    fn held(&self) -> impl Iterator<Item = Chem> {
        let all = match *self {
            Self::Produce { what, into: Into::Body, .. } => [Some(what), None, None],
            Self::Produce { .. } | Self::React { at: At::Gut | At::Bitten, .. } => [None; 3],
            Self::React { take, give, .. } => [take[0], take[1], give],
            Self::Respond { cause, .. } => [cause.chem(), None, None],
            Self::Wire { from: Cue::Smell(_), .. } => [None; 3],
            Self::Wire { from, .. } => [from.chem(), None, None],
        };
        all.into_iter().flatten()
    }
}

impl When {
    fn chem(self) -> Option<Chem> {
        match self {
            Self::Taste(c) | Self::Smell(c) => Some(c),
            _ => None,
        }
    }
}

impl Cause {
    fn chem(self) -> Option<Chem> {
        match self {
            Self::Over(c, _) | Self::Under(c, _) => Some(c),
            Self::On(_) => None,
        }
    }
}

impl Cue {
    fn chem(self) -> Option<Chem> {
        match self {
            Self::Level(c) | Self::Lack(c) | Self::Smell(c) => Some(c),
            Self::Near => None,
        }
    }
}

impl Genome {
    #[must_use]
    pub fn new(drawn: Vec<Named>, rows: Vec<Row>) -> Self {
        Self { drawn, rows, program: OnceLock::new() }
    }

    pub(crate) fn program(&self, g: &Genetics) -> &Arc<Program> {
        self.program.get_or_init(|| Arc::new(Program::of(self, g)))
    }

    pub(crate) fn slots(&self) -> Vec<Option<u8>> {
        let mut slots = vec![None; self.drawn.len()];
        let mut next = SHARED as u8;
        for chem in self.rows.iter().flat_map(|r| r.gene.held()) {
            if let Chem::Own(i) = chem
                && let Some(slot) = slots.get_mut(usize::from(i))
                && slot.is_none()
            {
                *slot = Some(next);
                next = next.saturating_add(1);
            }
        }
        slots
    }

    pub fn validate(&self, g: &Genetics) -> Result<()> {
        if self.rows.len() > usize::from(g.rows) {
            return Err(format!("a genome of {} rows is over the limit of {}", self.rows.len(), g.rows));
        }
        for named in &self.drawn {
            if usize::from(named.id.kind()) >= g.kinds.len() {
                return Err(format!("the drawn chemical {} has no kind", named.name));
            }
        }
        for row in &self.rows {
            for chem in row.gene.chems() {
                let known = match chem {
                    Chem::Shared(i) => usize::from(i) < SHARED,
                    Chem::Own(i) => usize::from(i) < self.drawn.len(),
                    Chem::World(i) => usize::from(i) < g.world.len(),
                    Chem::Any(i) => usize::from(i) < g.kinds.len(),
                };
                if !known {
                    return Err(format!("the row {} {} names a chemical the world lacks", row.from, row.at));
                }
            }
            let writes = |c: Chem| matches!(c, Chem::Shared(i) if g.shared[usize::from(i)].reads.is_some());
            match row.gene {
                Gene::Produce { what, into, .. } => {
                    if writes(what) || matches!(what, Chem::Any(_)) {
                        return Err(format!("the row {} {} makes matter from nothing", row.from, row.at));
                    }
                    if into != Into::Body && into != Into::Host && matches!(what, Chem::Shared(_)) {
                        return Err(format!("the row {} {} puts a body level outside the body", row.from, row.at));
                    }
                },
                Gene::React { take, give, .. } => {
                    if take == [None, None] || give.is_some_and(|c| writes(c) || matches!(c, Chem::Any(_))) {
                        return Err(format!("the row {} {} makes something from nothing", row.from, row.at));
                    }
                },
                _ => {},
            }
        }
        let held = self.slots().iter().flatten().count();
        if held > LEVELS - SHARED {
            return Err(format!("a body holds {} drawn levels, and this genome needs {held}", LEVELS - SHARED));
        }
        Ok(())
    }
}
