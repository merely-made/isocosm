use super::{Act, ChemId, Event, Genetics, Genome, Memory, Program, Role, Taste, chemical::LEVELS};
use crate::schema::Lineage;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Dose {
    pub id: ChemId,
    pub level: u8,
}

fn nought(n: &u16) -> bool {
    *n == 0
}

fn unowed(n: &u32) -> bool {
    *n == 0
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vitals {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<Arc<Genome>>,
    pub levels: [u8; LEVELS],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gut: Vec<Dose>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<Dose>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<Taste>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub memories: Vec<Memory>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<ChemId>,
    #[serde(default, skip_serializing_if = "nought")]
    pub(super) acts: u16,
    #[serde(default, skip_serializing_if = "nought")]
    pub(super) events: u16,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub late: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub near: bool,
    #[serde(default, skip_serializing_if = "unowed")]
    pub(super) owed: u32,
}

pub(super) fn put(doses: &mut Vec<Dose>, id: ChemId, level: u8, most: u8) {
    if level == 0 {
        return;
    }
    match doses.binary_search_by_key(&id, |d| d.id) {
        Ok(i) => doses[i].level = doses[i].level.saturating_add(level),
        Err(i) => {
            doses.insert(i, Dose { id, level });
            if doses.len() > usize::from(most) {
                let least = (0..doses.len()).min_by_key(|&i| (doses[i].level, doses[i].id)).unwrap_or(0);
                doses.remove(least);
            }
        },
    }
}

impl Vitals {
    #[must_use]
    pub fn genome<'a>(&'a self, line: &'a Lineage) -> Option<&'a Arc<Genome>> {
        self.own.as_ref().or(line.genome.as_ref())
    }

    #[must_use]
    pub fn acting(&self, act: Act) -> bool {
        self.acts & act.bit() != 0
    }

    pub(crate) fn feel(&mut self, event: Event) {
        self.events |= event.bit();
    }

    pub(crate) fn swallow(&mut self, g: &Genetics, id: ChemId, level: u8) {
        put(&mut self.gut, id, level, g.gut);
    }

    pub(crate) fn absorb(&mut self, g: &Genetics, p: &Program, id: ChemId, level: u8) {
        if p.proof.contains(&id) {
            return;
        }
        match p.slot(id) {
            Some(slot) => self.levels[slot] = self.levels[slot].saturating_add(level),
            None => put(&mut self.carried, id, level, g.carried),
        }
    }

    pub(crate) fn raise(&mut self, level: u8, amount: u8) {
        let held = &mut self.levels[usize::from(level)];
        *held = held.saturating_add(amount);
    }

    pub(crate) fn spend(&mut self, g: &Genetics) {
        self.levels[g.role(Role::Growth)] = 0;
        self.acts &= !Act::Breed.bit();
        self.feel(Event::Released);
    }

    pub(crate) fn newborn(&self, g: &Genetics, line: &Genome, own: Option<Arc<Genome>>) -> Self {
        let owed = own.as_deref().unwrap_or(line).copied(g);
        let mut young = Self { own, owed, ..Self::default() };
        let [n, d] = g.passes;
        young.memories = self
            .memories
            .iter()
            .map(|m| Memory { smell: m.smell, worth: m.worth / i16::from(d) * i16::from(n) })
            .filter(|m| m.worth != 0)
            .collect();
        young
    }

    pub(crate) fn divided(&self, shares: bool) -> Self {
        Self {
            own: self.own.clone(),
            levels: self.levels,
            carried: self.carried.clone(),
            memories: if shares { self.memories.clone() } else { Vec::new() },
            recent: if shares { self.recent.clone() } else { Vec::new() },
            marks: self.marks.clone(),
            late: self.late,
            ..Self::default()
        }
    }

    pub(super) fn copy(&mut self, from: &Self) {
        self.own.clone_from(&from.own);
        self.levels = from.levels;
        self.gut.clone_from(&from.gut);
        self.carried.clone_from(&from.carried);
        self.recent.clone_from(&from.recent);
        self.memories.clone_from(&from.memories);
        self.marks.clone_from(&from.marks);
        (self.acts, self.events) = (from.acts, from.events);
        (self.late, self.near, self.owed) = (from.late, from.near, from.owed);
    }

    pub(super) fn steady(&self, was: &Self) -> bool {
        self.levels == was.levels
            && (self.acts, self.events, self.late) == (was.acts, was.events, was.late)
            && self.gut == was.gut
            && self.carried == was.carried
            && self.recent == was.recent
            && self.memories == was.memories
            && self.marks == was.marks
    }

    pub(super) fn owing(&self) -> u32 {
        self.owed
    }

    pub(super) fn owes(&mut self, before: u32, times: u64) {
        let each = u64::from(self.owed.saturating_sub(before));
        self.owed = u32::try_from(u64::from(self.owed) + each * times).unwrap_or(u32::MAX);
    }

    pub(crate) fn distance(&self, other: &Self) -> u64 {
        let levels: u64 = self.levels.iter().zip(&other.levels).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
        let doses = |a: &[Dose], b: &[Dose]| -> u64 {
            let of = |all: &[Dose], id| all.iter().find(|d| d.id == id).map_or(0, |d| d.level);
            a.iter().map(|d| u64::from(d.level.abs_diff(of(b, d.id)))).sum::<u64>()
                + b.iter().filter(|d| of(a, d.id) == 0).map(|d| u64::from(d.level)).sum::<u64>()
        };
        let worth = |v: &Self| v.memories.iter().map(|m| i64::from(m.worth)).sum::<i64>();
        levels
            + doses(&self.gut, &other.gut)
            + doses(&self.carried, &other.carried)
            + worth(self).abs_diff(worth(other)) / 16
            + if self.own == other.own { 0 } else { 2048 }
            + if self.late == other.late { 0 } else { 256 }
            + 64 * self.marks.len().abs_diff(other.marks.len()) as u64
    }
}
