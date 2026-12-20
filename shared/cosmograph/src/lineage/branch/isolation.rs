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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denominator {
    Living,
    BornSince,
}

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
    pub homes: [Id; 2],
    pub counts: [Count; 2],
    pub after: BirthEvent,
}

impl Pair {
    pub fn separated(self, denominator: Denominator) -> bool {
        self.counts.into_iter().all(|c| c.majority(denominator))
    }
}

#[derive(Default)]
struct Suffix(Vec<(BirthEvent, u64)>);

impl Suffix {
    fn finish(&mut self) {
        self.0.sort_unstable_by_key(|entry| entry.0);
        let mut sum = 0;
        for (_, count) in self.0.iter_mut().rev() {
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

pub struct Evidence<'a> {
    source: String,
    history: &'a Isolation,
    active: BTreeMap<Id, Population>,
}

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

    pub fn source(&self) -> &str {
        &self.source
    }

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
