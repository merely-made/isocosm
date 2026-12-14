// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Breeding populations within one descent (1357, 1358, 1362, 1363, 1373,
//! 1374). A route or an administrative region is not a parent. Record the
//! last exchange only for homes that actually exchanged offspring; derive
//! the other pairs' windows at review time.

use crate::{
    Result, Simulation,
    lineage::continuity::{BoundaryInput, MemberRow},
    schema::{Ancestry, BirthEvent, DescentScope, Exchange, Id, Isolation, Tick},
};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

fn key(a: Id, b: Id) -> [Id; 2] {
    [a.min(b), a.max(b)]
}

/// Called only at accepted biological birth. The parent retains its home.
/// The site is the parent's breeding site *before* any newborn scatter;
/// a mid-journey birth inherits the parent's home without an exchange.
pub(crate) fn record(
    isolation: &mut Isolation,
    parent: &Ancestry,
    site: Option<Id>,
    at: BirthEvent,
    depth: u16,
) -> Ancestry {
    let home = site.unwrap_or(parent.home);
    isolation.established.entry(home).or_insert(at);
    if parent.home != home {
        let homes = key(parent.home, home);
        let pairs = &mut isolation.exchanges;
        match pairs.binary_search_by_key(&homes, |e| e.homes) {
            Ok(i) => pairs[i].last = at,
            Err(i) => pairs.insert(i, Exchange { homes, last: at }),
        }
    }
    let depth = usize::from(depth);
    let keep = parent.births.len().min(depth - 1);
    let mut births = Vec::with_capacity(keep + 1);
    births.extend_from_slice(&parent.births[parent.births.len() - keep..]);
    births.push(at);
    Ancestry { home, births }
}

/// The reader must choose a denominator; it is not a new world rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denominator {
    Living,
    BornSince,
}

/// Multiplicity, never reproductive weight: a child contributes one
/// member to its home even when its parent has many other children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    pub living: u64,
    pub born_since: u64,
    pub qualified: u64,
}

impl Count {
    pub fn majority(self, denominator: Denominator) -> bool {
        let n = match denominator {
            Denominator::Living => self.living,
            Denominator::BornSince => self.born_since,
        };
        n > 0 && self.qualified > n / 2
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    /// Homes and their counts, both in ascending home order.
    pub homes: [Id; 2],
    pub counts: [Count; 2],
    /// Neither the establishing birth nor the last exchange qualifies.
    pub after: BirthEvent,
}

impl Pair {
    pub fn separated(self, denominator: Denominator) -> bool {
        self.counts.into_iter().all(|c| c.majority(denominator))
    }
}

/// Sort birth cutoffs once and sum from the newest end. Each pair then
/// needs only binary searches, not rescans of every local family.
#[derive(Default)]
struct Suffix(Vec<(BirthEvent, u64)>);

impl Suffix {
    fn finish(&mut self) {
        self.0.sort_unstable_by_key(|entry| entry.0);
        let mut sum = 0;
        for (_, count) in self.0.iter_mut().rev() {
            // The population total bounds each distribution independently.
            sum += *count;
            *count = sum;
        }
    }

    fn after(&self, event: BirthEvent) -> u64 {
        let i = self.0.partition_point(|(cutoff, _)| *cutoff <= event);
        self.0.get(i).map_or(0, |(_, count)| *count)
    }
}

#[derive(Default)]
struct Population {
    living: u64,
    births: Suffix,
    thresholds: Suffix,
}

impl Population {
    fn add(&mut self, history: &Ancestry, count: u64, depth: usize) -> Result<()> {
        self.living = self
            .living
            .checked_add(count)
            .ok_or("home population overflow")?;
        if let Some(&birth) = history.births.last() {
            self.births.0.push((birth, count));
        }
        // A member meets D iff its Dth most recent ancestral event falls
        // strictly after the pair cutoff. Individuals retain at most D events.
        if let Some(i) = history.births.len().checked_sub(depth) {
            self.thresholds.0.push((history.births[i], count));
        }
        Ok(())
    }

    fn finish(&mut self) {
        self.births.finish();
        self.thresholds.finish();
    }

    fn count(&self, after: BirthEvent) -> Count {
        Count {
            living: self.living,
            born_since: self.births.after(after),
            qualified: self.thresholds.after(after),
        }
    }
}

/// An immutable, source-bound reading. Never publish these scratch indices.
pub struct Evidence<'a> {
    source: String,
    history: &'a Isolation,
    active: BTreeMap<Id, Population>,
}

/// Read one scope on the current predecessor. The review interval binds
/// the source, but does not truncate an isolation spanning several reviews.
///
/// # Errors
/// Refuses worlds without natural isolation, unknown scopes, invalid
/// intervals and inconsistent local evidence.
pub fn read(sim: &Simulation, scope: DescentScope, since: Tick) -> Result<Evidence<'_>> {
    let depth = sim
        .genesis()
        .rules
        .continuity
        .as_ref()
        .and_then(|rule| rule.isolation_depth)
        .ok_or("natural isolation is off")?;
    let input = BoundaryInput::read(sim, scope, since)?;
    let local = sim.state().lineages[&input.scope.lineage]
        .registry
        .as_ref()
        .and_then(|locals| locals.local(input.scope.subclade.as_ref()))
        .ok_or("missing subclade history")?;
    Evidence::new(&local.isolation, input.source, &input.members, depth)
}

impl<'a> Evidence<'a> {
    fn new(
        history: &'a Isolation,
        source: String,
        members: &[MemberRow],
        depth: u16,
    ) -> Result<Self> {
        let mut active = BTreeMap::<Id, Population>::new();
        for row in members {
            // Inert project outputs carry no biological history. The
            // scope projection already excluded the dead. No residency
            // filter: living travellers remain members of their home.
            let Some(a) = &row.ancestry else { continue };
            if !history.established.contains_key(&a.home) {
                return Err("missing breeding site establishment".into());
            }
            active
                .entry(a.home)
                .or_default()
                .add(a, row.count, usize::from(depth))?;
        }
        for pop in active.values_mut() {
            pop.finish();
        }
        Ok(Self {
            source,
            history,
            active,
        })
    }

    /// Identifies the accepted predecessor and its scope projection.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Compare distinct living homes. Neither extinct homes nor missing
    /// homes create an edge; neither has a vertex to connect.
    pub fn pair(&self, a: Id, b: Id) -> Option<Pair> {
        if a == b {
            return None;
        }
        let homes = key(a, b);
        let [left, right] = homes;
        let l = self.active.get(&left)?;
        let r = self.active.get(&right)?;
        let sites = &self.history.established;
        let mut after = sites[&left].max(sites[&right]);
        let exchanges = &self.history.exchanges;
        if let Ok(i) = exchanges.binary_search_by_key(&homes, |e| e.homes) {
            after = after.max(exchanges[i].last);
        }
        Some(Pair {
            homes,
            after,
            counts: [l.count(after), r.count(after)],
        })
    }

    /// Each unseparated pair connects its homes. Stream the comparisons
    /// through a disjoint set; never materialize a square matrix. Results
    /// are sorted both within and across components. A3 decides founding.
    pub fn components(&self, denominator: Denominator) -> Vec<Vec<Id>> {
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let homes: Vec<_> = self.active.keys().copied().collect();
        let mut parent: Vec<_> = (0..homes.len()).collect();
        for (i, &a) in homes.iter().enumerate() {
            for (j, &b) in homes.iter().enumerate().skip(i + 1) {
                let x = root(&mut parent, i);
                let y = root(&mut parent, j);
                if x != y
                    && !self
                        .pair(a, b)
                        .expect("distinct active homes")
                        .separated(denominator)
                {
                    parent[x.max(y)] = x.min(y);
                }
            }
        }
        let mut components = BTreeMap::<usize, Vec<Id>>::new();
        for (i, home) in homes.into_iter().enumerate() {
            components
                .entry(root(&mut parent, i))
                .or_default()
                .push(home);
        }
        components.into_values().collect()
    }
}
