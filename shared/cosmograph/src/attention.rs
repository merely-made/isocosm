use crate::schema::{Id, Key, Tick};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod admission;
mod care;
mod stream;
pub mod spatial;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    Attach { participant: Id, window: WindowId, profile: Key, attention: WindowAttention },
    Replace { participant: Id, window: WindowId, profile: Key, attention: WindowAttention },
    Close { participant: Id, window: WindowId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct WindowId(u64);

impl WindowId {
    pub fn id(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Target {
    Entity(Id),
    Site(Id),
    Location(Id),
    Lineage(Key),
    Faction(Id),
    Event(Key),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Region {
    Site(Id),
    Location(Id),
    Frame { site: Id, min: [i64; 2], max: [i64; 2] },
}

impl Region {
    pub(crate) fn frames(&self, site: Id, at: [i64; 3]) -> bool {
        match self {
            Region::Frame { site: s, min, max } => *s == site
                && (0..2).all(|k| (min[k]..max[k]).contains(&at[2 * k])),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowAttention {
    pub pinned: BTreeSet<Target>,
    pub examined: Option<Region>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAttention {
    pub played: BTreeSet<Id>,
    pub pinned: BTreeSet<Target>,
    pub examined: BTreeSet<Region>,
    pub care: BTreeSet<Target>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Contribution {
    participant: Id,
    attention: WindowAttention,
    profile: Key,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Windows {
    next: u64,
    active: BTreeMap<WindowId, Contribution>,
    issued: BTreeSet<WindowId>,
    root_cache: BTreeSet<Id>,
    released: BTreeMap<Id, Tick>,
}

impl Windows {
    pub fn is_empty(&self) -> bool {
        self.next == 0 && self.active.is_empty() && self.issued.is_empty()
            && self.root_cache.is_empty() && self.released.is_empty()
    }

    pub(crate) fn attach(
        &mut self,
        participant: Id,
        profile: Key,
        attention: WindowAttention,
    ) -> Result<WindowId, String> {
        let next = self.next.checked_add(1).ok_or("attention window identity exhausted")?;
        let window = WindowId(self.next);
        self.attach_at(participant, window, profile, attention)?;
        self.next = next;
        Ok(window)
    }

    fn attach_at(&mut self, participant: Id, window: WindowId, profile: Key,
        attention: WindowAttention) -> Result<(), String> {
        if self.issued.contains(&window) { return Err("attention window identity already issued".into()); }
        self.issued.insert(window);
        self.active.insert(window, Contribution { participant, attention, profile });
        Ok(())
    }

    pub(crate) fn next_release(&self) -> Option<Tick> {
        self.released.values().copied().min()
    }

    pub fn buffered(&self, tick: Tick) -> BTreeSet<Id> {
        self.released.iter().filter(|(_, until)| **until > tick).map(|(id, _)| *id).collect()
    }

    /// The places some open window examines or pins.
    pub(crate) fn places(&self, locations: &BTreeMap<Id, crate::schema::Location>) -> BTreeSet<Id> {
        let within = |id: &Id| locations.get(id).into_iter().flat_map(|l| l.sites.iter().copied());
        let mut places = BTreeSet::new();
        for window in self.active.values().map(|c| &c.attention) {
            match &window.examined {
                Some(Region::Site(site) | Region::Frame { site, .. }) => drop(places.insert(*site)),
                Some(Region::Location(id)) => places.extend(within(id)),
                None => {},
            }
            for target in &window.pinned {
                match target {
                    Target::Site(site) => drop(places.insert(*site)),
                    Target::Location(id) => places.extend(within(id)),
                    _ => {},
                }
            }
        }
        places
    }

    pub(crate) fn frames(&self) -> Vec<Region> {
        self.active.values().filter_map(|c| c.attention.examined.clone())
            .filter(|r| matches!(r, Region::Frame { .. })).collect()
    }

    pub(crate) fn participants(&self) -> BTreeSet<Id> {
        self.active.values().map(|c| c.participant).collect()
    }

    pub(crate) fn frames_of(&self, participant: Id) -> Vec<Region> {
        self.active.values().filter(|c| c.participant == participant)
            .filter_map(|c| c.attention.examined.clone())
            .filter(|r| matches!(r, Region::Frame { .. })).collect()
    }

    pub(crate) fn foreground(&self, first: Id, count: u64) -> bool {
        self.root_cache.range(first..first + count).next().is_some()
    }

    pub(crate) fn replace(
        &mut self,
        participant: Id,
        window: WindowId,
        profile: Key,
        attention: WindowAttention,
    ) -> Result<bool, String> {
        let before = self.owned(participant, window)?;
        let next = Contribution { participant, attention, profile };
        if *before == next {
            return Ok(false);
        }
        self.active.insert(window, next);
        Ok(true)
    }

    pub(crate) fn close(&mut self, participant: Id, window: WindowId) -> Result<(), String> {
        self.owned(participant, window)?;
        self.active.remove(&window);
        Ok(())
    }

    pub(crate) fn resolve(&self, participant: Id, handle: u64) -> Result<WindowId, String> {
        let window = WindowId(handle);
        self.owned(participant, window)?;
        Ok(window)
    }

    fn owned(&self, participant: Id, window: WindowId) -> Result<&Contribution, String> {
        let contribution = self.active.get(&window).ok_or("unknown active attention window")?;
        if contribution.participant != participant {
            return Err("attention window belongs to another participant".into());
        }
        Ok(contribution)
    }

    pub(crate) fn for_player(
        &self,
        participant: Id,
        played: impl IntoIterator<Item = Id>,
        mut native_care: impl FnMut(&str) -> BTreeSet<Target>,
    ) -> PlayerAttention {
        let mut attention = PlayerAttention {
            played: played.into_iter().collect(),
            ..Default::default()
        };
        for contribution in self.active.values().filter(|c| c.participant == participant) {
            attention.pinned.extend(contribution.attention.pinned.iter().cloned());
            attention.examined.extend(contribution.attention.examined.iter().cloned());
            attention.care.extend(native_care(&contribution.profile));
        }
        attention
    }
}

#[cfg(test)]
#[path = "attention/windows_tests.rs"]
mod tests;
