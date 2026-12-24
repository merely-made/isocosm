mod kept;

use crate::{population::Population, rules::*, schema::*, simulation::State};
use std::{collections::{BTreeMap, BTreeSet}, sync::{Arc, Weak}};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Gates {
    traits: BTreeSet<Key>,
    alive: bool,
    at_least: Vec<(Key, u64)>,
    below: Vec<(Key, u64)>,
    holds: u64,
    matter: BTreeSet<Key>,
    empty_body: bool,
    expresses: BTreeSet<Key>,
    age: Tick,
    resides: Option<BTreeSet<Id>>,
    reads: Vec<Query>,
    healable: bool,
    chosen: bool,
    death: Option<crate::death::Drawn>,
    unless: Option<Key>,
}

pub(crate) struct World<'a> {
    pub(crate) tick: Tick,
    pub(crate) rules: &'a Rules,
    pub(crate) sites: &'a BTreeMap<Id, Site>,
    pub(crate) lineages: &'a BTreeMap<Key, Lineage>,
    pub(crate) settled: &'a BTreeSet<Id>,
}

impl<'a> World<'a> {
    pub(crate) fn of(state: &'a State, rules: &'a Rules) -> Self {
        Self::at(state, rules, state.tick)
    }
    pub(crate) fn at(state: &'a State, rules: &'a Rules, tick: Tick) -> Self {
        Self { tick, rules, sites: &state.sites, lineages: &state.lineages, settled: &state.settled }
    }
}

struct Reading<'a> {
    e: &'a Entity,
    world: &'a World<'a>,
    held: BTreeMap<&'a str, u64>,
    books: Option<Ledger>,
}

impl<'a> Reading<'a> {
    fn new(e: &'a Entity, world: &'a World<'a>) -> Self {
        Self { e, world, held: BTreeMap::new(), books: None }
    }
    fn held(&mut self, key: &'a str) -> u64 {
        let (e, rules) = (self.e, self.world.rules);
        *self.held.entry(key).or_insert_with(|| crate::anatomy::held(e, rules, key))
    }
    fn books(&mut self) -> &Ledger {
        let e = self.e;
        self.books.get_or_insert_with(|| crate::anatomy::books(e))
    }
    fn holds(&self, q: &Query) -> bool {
        let w = self.world;
        let related = |_: &Key| -> crate::Result<bool> { Err("no target".into()) };
        let scene = crate::meaning::Scene {
            actor: Some(self.e),
            target: crate::meaning::Named::Unnamed,
            part: None,
            site: self.e.resident_site().and_then(|s| w.sites.get(&s)),
            tick: w.tick,
            related: &related,
            rules: w.rules,
            lineages: Some(w.lineages),
        };
        crate::meaning::read(q, &scene).is_ok_and(|(yes, _)| yes)
    }
}

fn heals(q: &Query) -> bool {
    use crate::rules::Reading as R;
    match q {
        Query::Computed(Expr::AtLeast(read, at_least)) => {
            matches!(read.as_ref(), Expr::Read(R::Healing { who: Binding::Actor, .. }))
                && matches!(at_least.as_ref(), Expr::Const(k) if *k >= 1)
        },
        _ => false,
    }
}

fn healable(e: &Entity) -> bool {
    e.alive && e.parts.values().any(|p| p.lost.iter().any(|c| p.losses.contains_key(c)))
}

fn held(ledger: &Ledger, matter: &BTreeSet<Key>) -> u128 {
    let v = ledger.iter().filter(|(k, _)| matter.contains(*k));
    v.map(|(_, v)| u128::from(*v)).sum()
}

impl Gates {
    pub(crate) fn of(p: &Process, rules: &Rules) -> Self {
        let mut g = Self::default();
        for q in &p.requires {
            match q {
                Query::Alive(Binding::Actor) => g.alive = true,
                Query::Trait {
                    who: Binding::Actor,
                    key,
                } => {
                    g.traits.insert(key.clone());
                },
                Query::Account {
                    who: Binding::Actor,
                    key,
                    at_least,
                } => g.at_least.push((key.clone(), *at_least)),
                Query::Below {
                    who: Binding::Actor,
                    key,
                    amount,
                } => g.below.push((key.clone(), *amount)),
                Query::Age { at_least } => g.age = g.age.max(*at_least),
                Query::Holds {
                    who: Binding::Actor,
                    at_least,
                } => g.holds = g.holds.max(*at_least),
                Query::EmptyBody => g.empty_body = true,
                Query::Expresses { function } => {
                    g.expresses.insert(function.clone());
                },
                _ => {},
            }
        }
        if !g.none() {
            g.unless = rules.passes_dormant(p).cloned();
        }
        if g.holds > 0 || g.empty_body {
            let matter = rules.accounts.iter().filter_map(|(k, kind)| match kind {
                AccountKind::Matter { .. } => Some(k.clone()),
                _ => None,
            });
            g.matter = matter.collect();
        }
        g
    }

    pub(crate) fn residing(mut self, p: &Process, sites: &BTreeMap<Id, Site>, immediate: bool) -> Self {
        let to: Vec<(Id, Option<u8>)> = p.commitments.iter().chain(&p.effects).filter_map(|e| match e {
            Effect::Move { destination, via } | Effect::MovePaced { destination, via, .. } => Some((*destination, *via)),
            _ => None,
        }).collect();
        if !immediate && !to.is_empty() {
            let reaches = |s: &Site| to.iter().all(|(t, via)| s.routes.iter().any(|r| r.to == *t
                && via.is_none_or(|side| r.border.is_some_and(|b| b.side == side))));
            self.resides = Some(sites.iter().filter(|(_, s)| reaches(s)).map(|(id, _)| *id).collect());
            self.chosen = p.causation == Causation::Choice;
        }
        self
    }

    pub(crate) fn reading(mut self, p: &Process, rules: &Rules) -> Self {
        if p.target.is_some() {
            return self;
        }
        let effects = || p.commitments.iter().chain(&p.effects).chain(p.risk.iter().flat_map(|r| &r.effects));
        let shifts = effects().any(|e| {
            matches!(e, Effect::Condition { .. }) || e.branches().any(|b| matches!(b, Effect::Condition { .. }))
        });
        let conditions = !shifts && rules.spread_capacity.is_none() && rules.item_custody.is_none();
        let condition = |q: &&Query| conditions && matches!(q, Query::Condition { .. });
        self.reads = p.requires.iter().filter(condition).cloned().collect();
        self.healable = p.requires.iter().any(heals);
        if !self.reads.is_empty() || self.healable {
            self.chosen |= p.causation == Causation::Choice;
        }
        self
    }

    pub(crate) fn drawing(mut self, p: &Process, genesis: &crate::simulation::Genesis) -> Self {
        self.death = crate::death::Drawn::of(p, genesis);
        self
    }

    pub(crate) fn ripe(&self, first: Id, count: u64, e: &Entity) -> Option<Tick> {
        match &self.death {
            Some(d) => d.first_of(first, count, e.born),
            None => Some(e.born.saturating_add(self.age)),
        }
    }

    pub(crate) fn none(&self) -> bool {
        *self == Self::default()
    }

    fn met<'a>(&'a self, r: &mut Reading<'a>) -> bool {
        let e = r.e;
        let chooses = self.chosen && e.method == Method::Deliberative;
        let resident = |sites: &BTreeSet<Id>| e.resident_site().is_some_and(|s| sites.contains(&s));
        let settled = r.world.settled;
        (settled.is_empty() || !resident(settled))
            && (!self.alive || e.alive)
            && self.traits.iter().all(|t| e.traits.contains(t))
            && self.unless.as_ref().is_none_or(|t| !e.traits.contains(t))
            && (chooses || self.resides.as_ref().is_none_or(resident))
            && self.at_least.iter().all(|(k, v)| r.held(k) >= *v)
            && self.below.iter().all(|(k, v)| r.held(k) < *v)
            && (self.holds == 0 || held(r.books(), &self.matter) >= u128::from(self.holds))
            && (!self.empty_body || r.holds(&Query::EmptyBody))
            && self.expresses.iter().all(|f| expressing(e, f).is_some())
            && (chooses || !self.healable || healable(e))
            && (chooses || self.reads.iter().all(|q| r.holds(q)))
    }

    fn moved_by(&self, c: &Changed) -> bool {
        c.whole
            || (c.residence && (self.resides.is_some() || !self.reads.is_empty()))
            || self.at_least.iter().chain(&self.below).any(|(k, _)| c.keys.contains(k))
            || ((self.holds > 0 || self.empty_body) && c.keys.iter().any(|k| self.matter.contains(k)))
    }

    pub(crate) fn open(&self, e: &Entity, world: &World) -> bool {
        self.met(&mut Reading::new(e, world)) && world.tick.saturating_sub(e.born) >= self.age
    }

    pub(crate) fn due(&self, first: Id, count: u64, e: &Entity, world: &World) -> bool {
        self.open(e, world) && self.ripe(first, count, e).is_some_and(|ripe| ripe <= world.tick)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Bits(Vec<u64>);

impl Bits {
    fn with(n: usize) -> Self {
        Self(vec![0; n.div_ceil(64)])
    }
    fn insert(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }
    fn remove(&mut self, i: usize) {
        self.0[i / 64] &= !(1 << (i % 64));
    }
    fn contains(&self, i: usize) -> bool {
        self.0[i / 64] & (1 << (i % 64)) != 0
    }
    fn union(&mut self, other: &Self) {
        for (a, b) in self.0.iter_mut().zip(&other.0) {
            *a |= b;
        }
    }
    fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().enumerate().flat_map(|(w, bits)| {
            let mut left = *bits;
            std::iter::from_fn(move || {
                if left == 0 {
                    return None;
                }
                let at = left.trailing_zeros() as usize;
                left &= left - 1;
                Some(w * 64 + at)
            })
        })
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Filed {
    names: BTreeMap<Key, usize>,
    gates: Vec<Gates>,
    by_trait: BTreeMap<Key, Bits>,
    untraited: Bits,
    ready: Vec<BTreeSet<Id>>,
    at: BTreeMap<Id, Bits>,
    timers: BTreeSet<(Tick, usize, Id)>,
    residents: BTreeMap<Id, BTreeSet<Id>>,
    resides_at: BTreeMap<Id, Id>,
    filings: BTreeMap<Id, Filing>,
    basis: kept::Basis,
}

#[derive(Clone, Debug)]
struct Filing {
    body: Weak<Entity>,
    passed: Bits,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Changed {
    keys: BTreeSet<Key>,
    residence: bool,
    whole: bool,
}

impl Changed {
    pub(crate) fn between(was: &Entity, now: &Entity) -> Self {
        let mut keys = BTreeSet::new();
        let mut ledger = |a: &Ledger, b: &Ledger| {
            for k in a.keys().chain(b.keys()) {
                if a.get(k) != b.get(k) {
                    keys.insert(k.clone());
                }
            }
        };
        ledger(&was.accounts, &now.accounts);
        let mut whole = was.parts.len() != now.parts.len();
        for (id, part) in &now.parts {
            match was.parts.get(id) {
                Some(old) if Arc::ptr_eq(old, part) => {},
                Some(old) => {
                    ledger(&old.matter, &part.matter);
                    let mut shape = Part::clone(old);
                    shape.matter = part.matter.clone();
                    whole |= shape != **part;
                },
                None => whole = true,
            }
        }
        whole |= was.traits != now.traits
            || was.alive != now.alive
            || was.method != now.method
            || was.lineage != now.lineage
            || was.born != now.born
            || was.body != now.body;
        Self { keys, residence: was.resident_site() != now.resident_site(), whole }
    }
}

fn passing<'a>(gates: &'a [Gates], candidates: &Bits, read: &mut Reading<'a>) -> Bits {
    let mut passed = Bits::with(gates.len());
    for i in candidates.iter() {
        if gates[i].met(read) {
            passed.insert(i);
        }
    }
    passed
}

impl Filed {
    pub(crate) fn new(
        population: &Population,
        gates: BTreeMap<Key, Gates>,
        world: &World,
    ) -> Self {
        let n = gates.len();
        let mut filed = Self { untraited: Bits::with(n), ..Self::default() };
        for (i, (id, g)) in gates.into_iter().enumerate() {
            if g.traits.is_empty() {
                filed.untraited.insert(i);
            }
            for t in &g.traits {
                filed.by_trait.entry(t.clone()).or_insert_with(|| Bits::with(n)).insert(i);
            }
            filed.names.insert(id, i);
            filed.gates.push(g);
        }
        filed.ready = vec![BTreeSet::new(); n];
        let firsts: Vec<Id> = population.groups.keys().copied().collect();
        filed.touch(population, firsts, world);
        filed
    }

    pub(crate) fn reads_shift(&self, was: &BTreeMap<Key, i64>, now: &BTreeMap<Key, i64>) -> bool {
        self.gates.iter().flat_map(|g| &g.reads).any(|q| {
            matches!(q, Query::Condition { key, .. } if was.get(key) != now.get(key))
        })
    }

    pub(crate) fn touch_site(&mut self, population: &Population, site: Id, world: &World) {
        let firsts: Vec<Id> = self.residents.get(&site).into_iter().flatten().copied().collect();
        self.refile(population, firsts, &BTreeMap::new(), world, true);
    }

    pub(crate) fn touch(&mut self, population: &Population, firsts: impl IntoIterator<Item = Id>, world: &World) {
        self.refile(population, firsts, &BTreeMap::new(), world, false);
    }

    pub(crate) fn touch_changed(
        &mut self,
        population: &Population,
        firsts: impl IntoIterator<Item = Id>,
        changes: &BTreeMap<Id, Changed>,
        world: &World,
    ) {
        self.refile(population, firsts, changes, world, false);
    }

    pub(crate) fn gates(&self, process: &str) -> Option<&Gates> {
        self.names.get(process).map(|&i| &self.gates[i])
    }

    fn refile(
        &mut self,
        population: &Population,
        firsts: impl IntoIterator<Item = Id>,
        changes: &BTreeMap<Id, Changed>,
        world: &World,
        afresh: bool,
    ) {
        let (tick, n) = (world.tick, self.gates.len());
        let mut firsts: Vec<Id> = firsts.into_iter().collect();
        firsts.sort_unstable();
        firsts.dedup();
        let was: Vec<(Id, Filing)> = firsts.iter().filter_map(|f| Some((*f, self.filings.get(f)?.clone()))).collect();
        for first in firsts {
            let filed = self.at.remove(&first).unwrap_or_else(|| Bits::with(n));
            if let Some(site) = self.resides_at.remove(&first)
                && let Some(set) = self.residents.get_mut(&site)
            {
                set.remove(&first);
            }
            let Some(group) = population.groups.get(&first) else {
                for i in filed.iter() {
                    self.ready[i].remove(&first);
                }
                self.filings.remove(&first);
                continue;
            };
            let e = &group.entity;
            if let Some(site) = e.resident_site() {
                self.residents.entry(site).or_default().insert(first);
                self.resides_at.insert(first, site);
            }
            let mut candidates = self.untraited.clone();
            for t in &e.traits {
                if let Some(bits) = self.by_trait.get(t) {
                    candidates.union(bits);
                }
            }
            let gates = &self.gates;
            let mut read = Reading::new(e, world);
            let began = was.iter().rev().find(|(f, _)| *f <= first).map(|(_, filing)| filing);
            let same = |b: &Filing| std::ptr::eq(b.body.as_ptr(), Arc::as_ptr(e));
            let passed = match (began, changes.get(&first)) {
                (Some(b), _) if !afresh && same(b) => b.passed.clone(),
                (Some(b), Some(c)) if !afresh && !c.whole => {
                    let mut passed = b.passed.clone();
                    for i in candidates.iter().filter(|i| gates[*i].moved_by(c)) {
                        if gates[i].met(&mut read) {
                            passed.insert(i);
                        } else {
                            passed.remove(i);
                        }
                    }
                    passed
                },
                _ => passing(gates, &candidates, &mut read),
            };
            #[cfg(debug_assertions)]
            debug_assert_eq!(passed, passing(gates, &candidates, &mut Reading::new(e, world)), "group {first}'s filing differs from a whole reading");
            let mut due = Bits::with(n);
            for i in passed.iter() {
                match gates[i].ripe(first, group.count, e) {
                    Some(ripe) if ripe <= tick => due.insert(i),
                    Some(ripe) => {
                        self.timers.insert((ripe, i, first));
                    },
                    None => {},
                }
            }
            if due != filed {
                for i in filed.iter().filter(|i| !due.contains(*i)) {
                    self.ready[i].remove(&first);
                }
                for i in due.iter().filter(|i| !filed.contains(*i)) {
                    self.ready[i].insert(first);
                }
            }
            self.at.insert(first, due);
            self.filings.insert(first, Filing { body: Arc::downgrade(e), passed });
        }
    }

    pub(crate) fn ripen(&mut self, population: &Population, world: &World) {
        let n = self.gates.len();
        while self
            .timers
            .first()
            .is_some_and(|(when, _, _)| *when <= world.tick)
        {
            let (_, i, first) = self.timers.pop_first().expect("a timer is due");
            let Some(group) = population.groups.get(&first) else {
                continue;
            };
            if self.gates[i].due(first, group.count, &group.entity, world) {
                self.ready[i].insert(first);
                self.at.entry(first).or_insert_with(|| Bits::with(n)).insert(i);
            }
        }
    }

    pub(crate) fn next(&self, process: &str, from: Id) -> Option<Id> {
        let i = *self.names.get(process)?;
        self.ready[i].range(from..).next().copied()
    }
}
