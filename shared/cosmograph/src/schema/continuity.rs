// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Durable biological evidence. No derived population or network caches here.
//! An absent record retains both the old wire and the old reducer.
use super::*;
use crate::directing::policy::LineagePolicy;
pub use crate::lineage::branch::Branch as Subclade;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Continuity {
    pub version: u16,
    pub development: bool,
    pub isolation_depth: Option<u16>,
    pub work: bool,
}

impl Continuity {
    pub fn natural() -> Self {
        Self {
            version: 1,
            development: true,
            isolation_depth: Some(3),
            work: false,
        }
    }

    pub(crate) fn validate(&self) -> crate::Result<()> {
        if self.version != 1 || (!self.development && !self.work) {
            return Err("unknown or empty continuity rule".into());
        }
        if self.isolation_depth == Some(0) || (!self.development && self.isolation_depth.is_some())
        {
            return Err("isolation needs development and a positive generation depth".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DescentScope {
    pub lineage: Key,
    /// None identifies unassigned members, never the union of scopes.
    pub subclade: Option<Subclade>,
}

impl Entity {
    pub fn scope(&self) -> DescentScope {
        DescentScope {
            lineage: self.lineage.clone(),
            subclade: self.branch().cloned(),
        }
    }
}

/// Birth orders are accepted child identities, not counts of siblings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BirthEvent {
    pub tick: Tick,
    pub order: Id,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Ancestry {
    pub home: Id,
    pub births: Vec<BirthEvent>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Isolation {
    pub established: BTreeMap<Id, BirthEvent>,
    /// Only breeding exchanges, sorted by the unordered pair of homes.
    pub exchanges: Vec<Exchange>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exchange {
    pub homes: [Id; 2],
    pub last: BirthEvent,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PolicyWeight {
    Drive(usize),
    Priority,
    Hidden(usize, usize),
    Out(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopedPolicy {
    pub policy: Option<LineagePolicy>,
    pub specialized: BTreeSet<PolicyWeight>,
}

/// A stable address names a rule or recipe node, not an unfolded ordinal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Parameter {
    Segments,
    Repeat,
    Interval,
    Depth,
    Taper,
    Position,
    Arms,
    Allocation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Override {
    pub node: Key,
    pub field: Parameter,
    pub revision: u64,
    pub value: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Local {
    pub subclade: Option<Subclade>,
    pub parent: Option<DescentScope>,
    pub founded: BirthEvent,
    pub revision: u64,
    pub overrides: Vec<Override>,
    pub behavior: ScopedPolicy,
    pub isolation: Isolation,
}

/// Lineage.policy is the authored baseline. Unassigned members have their
/// own Local, even when they are the only population at founding.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubcladeRegistry {
    pub locals: Vec<Local>,
}

impl SubcladeRegistry {
    pub fn local(&self, key: Option<&Subclade>) -> Option<&Local> {
        self.locals
            .iter()
            .find(|entry| entry.subclade.as_ref() == key)
    }

    pub fn local_mut(&mut self, key: Option<&Subclade>) -> Option<&mut Local> {
        self.locals
            .iter_mut()
            .find(|entry| entry.subclade.as_ref() == key)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct WorkState {
    pub jobs: Vec<JobClaim>,
    pub routes: Vec<RouteUse>,
    pub last_rest: Option<Tick>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RouteUse {
    pub tick: Tick,
    pub part: PartId,
    pub amount: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WorkTarget {
    Grow {
        site: PartId,
        development: Key,
        situs: [u8; 3],
    },
    Repair {
        site: PartId,
        part: PartId,
        cell: crate::mosaic::CellId,
        loss: Option<Key>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct JobClaim {
    pub target: WorkTarget,
    pub quote: u64,
    pub rest: bool,
    pub account: Key,
    pub into: Key,
    pub sources: Vec<Contribution>,
    pub returning: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Contribution {
    pub part: PartId,
    pub account: Key,
    pub amount: u64,
}
