// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What an advance changed, kept so a refused advance can put the world back
//! as it was (ruling 237). An advance used to run on a copy of the whole
//! simulation and keep the copy only on success; now it runs on the world
//! itself and notes, before each first change, what stood there.

use crate::{
    population::{Cohort, Population},
    schema::*,
    simulation::State,
};
use std::collections::{BTreeMap, BTreeSet};

/// The volume as the sim holds it: stores, hunk tables, books and the
/// conjurations that expire.
type Space = (
    BTreeMap<Id, isometer_space::store::SiteStore<u8>>,
    BTreeMap<Id, isometer_space::hunks::HunkTable>,
    crate::hunks::Books,
    Vec<crate::hunks::Conjured>,
    crate::hunks::Parts,
);

#[derive(Clone, Debug)]
pub(crate) struct Journal {
    tick: Tick,
    next_action: u64,
    conserved: u128,
    edits: usize,
    next_id: Id,
    notes: usize,
    /// Each stored group as it stood before its first change, by first
    /// identity; `None` where no group started.
    groups: BTreeMap<Id, Option<Cohort>>,
    sites: BTreeMap<Id, Site>,
    /// Whether each relation held before its first change.
    relations: BTreeMap<Relation, bool>,
    polities: BTreeSet<Id>,
    changed_polities: BTreeMap<Id, Polity>,
    record: Option<hagiograph::Record<Key, Id>>,
    events: BTreeSet<Key>,
    /// The nudges as they stood before an answer was written.
    nudges: Option<Vec<crate::directing::Nudge>>,
    attention: crate::attention::Windows,
    spreads: crate::spread::Spreads,
    projects: crate::projects::Projects,
    institutions: crate::institutions::Records,
    spatial_poses: BTreeMap<Id, crate::spatial::foraging::Resident>,
    /// The site stores, hunk tables and books as they stood before the
    /// advance's first edit.
    space: Option<Space>,
    /// Debug builds keep the whole world too, to check each rollback.
    #[cfg(debug_assertions)]
    before: Box<State>,
}

impl Journal {
    pub(crate) fn new(state: &State, conserved: u128) -> Self {
        Self {
            tick: state.tick,
            next_action: state.next_action,
            conserved,
            edits: state.edits.len(),
            next_id: state.population.next_id,
            notes: state.notes.len(),
            groups: BTreeMap::new(),
            sites: BTreeMap::new(),
            relations: BTreeMap::new(),
            polities: BTreeSet::new(),
            changed_polities: BTreeMap::new(),
            record: None,
            events: BTreeSet::new(),
            nudges: None,
            attention: state.attention.clone(),
            spreads: state.spreads.clone(),
            projects: state.projects.snapshot(),
            institutions: state.institutions.clone(),
            spatial_poses: state.spatial_poses.clone(),
            space: None,
            #[cfg(debug_assertions)]
            before: Box::new(state.clone()),
        }
    }

    pub(crate) fn group(&mut self, first: Id, was: Option<&Cohort>) {
        self.groups.entry(first).or_insert_with(|| was.cloned());
    }

    pub(crate) fn conserved(&self) -> u128 { self.conserved }
    pub(crate) fn groups(&mut self, population: &Population, firsts: &[Id]) {
        for &first in firsts {
            self.group(first, population.groups.get(&first));
        }
    }
    pub(crate) fn site(&mut self, id: Id, was: &Site) {
        self.sites.entry(id).or_insert_with(|| was.clone());
    }
    pub(crate) fn relation(&mut self, relation: &Relation, held: bool) {
        self.relations.entry(relation.clone()).or_insert(held);
    }
    pub(crate) fn polity(&mut self, id: Id) {
        self.polities.insert(id);
    }
    pub(crate) fn polity_before(&mut self, id: Id, was: &Polity) {
        if !self.polities.contains(&id) {
            self.changed_polities.entry(id).or_insert_with(|| was.clone());
        }
    }
    pub(crate) fn record(&mut self, was: &hagiograph::Record<Key, Id>) {
        self.record.get_or_insert_with(|| was.clone());
    }
    pub(crate) fn nudges(&mut self, was: &[crate::directing::Nudge]) {
        self.nudges.get_or_insert_with(|| was.to_vec());
    }
    pub(crate) fn space(&mut self, state: &State) {
        self.space
            .get_or_insert_with(|| (state.stores.clone(), state.hunks.clone(), state.books.clone(), state.conjured.clone(), state.parts.clone()));
    }
    pub(crate) fn event(&mut self, id: &Key) {
        self.events.insert(id.clone());
    }

    /// Puts back everything the advance changed.
    pub(crate) fn rollback(self, s: &mut State) {
        s.tick = self.tick;
        s.spatial_poses = self.spatial_poses;
        s.attention = self.attention;
        s.spreads = self.spreads;
        s.projects = self.projects;
        s.institutions = self.institutions;
        s.next_action = self.next_action;
        s.edits.truncate(self.edits);
        if let Some((stores, hunks, books, conjured, parts)) = self.space {
            (s.stores, s.hunks, s.books, s.conjured, s.parts) = (stores, hunks, books, conjured, parts);
        }
        s.population.next_id = self.next_id;
        for (first, was) in self.groups {
            match was {
                Some(group) => s.population.groups.insert(first, group),
                None => s.population.groups.remove(&first),
            };
        }
        s.sites.extend(self.sites);
        for (relation, held) in self.relations {
            if held {
                s.relations.insert(relation);
            } else {
                s.relations.remove(&relation);
            }
        }
        for id in self.polities {
            s.polities.remove(&id);
        }
        s.polities.extend(self.changed_polities);
        if let Some(record) = self.record {
            s.record = record;
        }
        s.notes.truncate(self.notes);
        if let Some(nudges) = self.nudges {
            s.nudges = nudges;
        }
        for id in self.events {
            s.events.remove(&id);
            s.reach.arrivals.remove(&id);
        }
        #[cfg(debug_assertions)]
        assert!(*s == *self.before, "a refused advance was not put back");
    }
}
