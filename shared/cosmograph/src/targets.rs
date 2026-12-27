use crate::{meaning::mass, population::Population, rules::*, schema::*, simulation::Simulation};
use std::collections::{BTreeMap, BTreeSet};

mod edible;
pub(crate) mod weighted;

type Filing = (Option<Id>, Key, bool);

#[derive(Clone, Debug, Default)]
pub(crate) struct Targets {
    filed: BTreeMap<Filing, BTreeSet<Id>>,
    at: BTreeMap<Id, Filing>,
    partial: bool,
}

pub(crate) fn reads_prey(q: &Query) -> bool {
    match q {
        Query::Alive(who)
        | Query::Trait { who, .. }
        | Query::Account { who, .. }
        | Query::Below { who, .. }
        | Query::Part { who, .. }
        | Query::Holds { who, .. }
        | Query::HoldsBelow { who, .. }
        | Query::Wounded { who, .. }
        | Query::Pocket { who, .. }
        | Query::Trades { who, .. }
        | Query::Takes { who, .. }
        | Query::Routes { who, .. } => *who == Binding::Target,
        Query::Age { .. } | Query::Condition { .. } | Query::Mood { .. } | Query::MoodBelow { .. } | Query::MigrationMotive { .. }
        | Query::Expresses { .. } | Query::Members { .. } | Query::MembersBelow { .. } | Query::MembersPer { .. }
        | Query::MembersPerHead { .. }
        | Query::FoodPerHead { .. }
        | Query::EdiblePerHead { .. }
        | Query::EmptyBody
        | Query::FixingCanopy | Query::FixingShare { .. }
        | Query::Sensed { .. } => false,
        Query::Computed(x) => x.reads().iter().any(|u| u.body() == Binding::Target),
        Query::SoilContact(kind) => *kind == crate::ecology::soil::Contact::Root,
        Query::Supplies { from, to, .. } => [from, to].contains(&&Binding::Target),
        Query::PocketVacant | Query::Related { .. }
        | Query::Project { .. }
        | Query::ProjectDecision
        | Query::InstitutionDecision
        | Query::Institution { .. } => true,
    }
}

fn filing(entity: &Entity) -> Filing {
    (entity.journey.is_none().then_some(entity.place), entity.lineage.clone(), entity.alive)
}

impl Target {
    fn files(&self, place: Id, key: &Filing) -> bool {
        (!self.same_place || key.0 == Some(place))
            && self.lineage.as_ref().is_none_or(|lineage| *lineage == key.1)
            && (self.among.is_empty() || self.among.contains(&key.1))
            && self.alive.is_none_or(|alive| alive == key.2)
    }
}

impl Targets {
    pub(crate) fn keep(&mut self, first: Id, entity: &Entity) {
        let key = filing(entity);
        self.filed.entry(key.clone()).or_default().insert(first);
        self.at.insert(first, key);
    }

    pub(crate) fn new(population: &Population) -> Self {
        let mut t = Self::default();
        t.touch(
            population,
            population.groups.keys().copied().collect::<Vec<_>>(),
        );
        t
    }

    pub(crate) fn awake(population: &Population, settled: &BTreeSet<Id>) -> Self {
        if settled.is_empty() {
            return Self::new(population);
        }
        let mut t = Self { partial: true, ..Self::default() };
        for (first, g) in &population.groups {
            if g.entity.resident_site().is_none_or(|site| !settled.contains(&site)) {
                t.keep(*first, &g.entity);
            }
        }
        t
    }

    pub(crate) fn touch(&mut self, population: &Population, firsts: impl IntoIterator<Item = Id>) {
        for first in firsts {
            if let Some(key) = self.at.remove(&first)
                && let Some(set) = self.filed.get_mut(&key)
            {
                set.remove(&first);
                if set.is_empty() {
                    self.filed.remove(&key);
                }
            }
            if let Some(group) = population.groups.get(&first) {
                self.keep(first, &group.entity);
            }
        }
    }

    pub(crate) fn lists<'a>(
        &'a self,
        selector: &'a Target,
        place: Id,
    ) -> Box<dyn Iterator<Item = &'a BTreeSet<Id>> + 'a> {
        if selector.same_place {
            let at = (Some(place), Key::new(), false)..;
            let here = self.filed.range(at).take_while(move |(k, _)| k.0 == Some(place));
            Box::new(here.filter(move |(k, _)| selector.files(place, k)).map(|(_, v)| v))
        } else {
            Box::new(
                self.filed
                    .iter()
                    .filter(move |(k, _)| selector.files(place, k))
                    .map(|(_, v)| v),
            )
        }
    }
}

impl Simulation {
    pub fn available_food(&self, actor: Id, feed: &str) -> crate::Result<u64> {
        let body = self.body_at_start(actor).ok_or("food actor is missing")?;
        let Some(site) = body.resident_site().filter(|_| body.alive) else { return Ok(0) };
        let p = self.genesis.rules.processes.get(feed).ok_or("food contract is missing")?;
        if p.port_feeding.as_ref().is_none_or(|f| f.meal.is_none()) { return Err("food count requires an actual-part meal contract".into()); }
        if p.requires.iter().any(|q| matches!(q, Query::Trait { who: Binding::Actor, key } if !body.traits.contains(key))) {
            return Err("food actor does not carry the feed's inherited identity".into());
        }
        let mut selector = p.target.clone().ok_or("food contract has no target selector")?;
        selector.same_place = true;
        let mut total = 0u64;
        for first in self.searched(&selector, site) {
            let Some((first, count)) = self.target_span(first) else { continue };
            let Some(prey) = self.body_at_start(first).filter(|e| e.resident_site() == Some(site) && !self.genesis.rules.dormant(e)) else { continue };
            if p.food_weight(body, prey, &self.genesis.rules, &self.state.lineages) > 0 {
                let own = u64::from(first <= actor && actor < first + count);
                total = total.saturating_add(count - own);
            }
        }
        Ok(total)
    }
    fn target_span(&self, id: Id) -> Option<(Id, u64)> {
        let population = &self.state.population;
        match &self.pass {
            Some(pass) => pass.target_span(population, id),
            None => {
                let (&first, group) = population.groups.range(..=id).next_back()?;
                (id < first + group.count).then_some((first, group.count))
            },
        }
    }

    pub(crate) fn members_at(&self, site: Id, among: &BTreeSet<Key>) -> u64 {
        if let (Some(_), Some(frame)) = (&self.pass, &self.frame) {
            return frame.members(site, among, || self.count_members_at(site, among));
        }
        self.count_members_at(site, among)
    }

    fn count_members_at(&self, site: Id, among: &BTreeSet<Key>) -> u64 {
        let _span = crate::profile::Span::new("population.members_scan");
        let selector = Target { same_place: true, alive: Some(true), lineage: None, among: among.clone(), weighted: false };
        let here = |first: &Id| self.body_at_start(*first)
            .is_some_and(|b| b.alive && among.contains(&b.lineage) && b.resident_site() == Some(site) && !self.genesis.rules.dormant(b));
        let firsts = self.searched(&selector, site).into_iter().filter(here);
        firsts.filter_map(|first| self.target_span(first).map(|(_, count)| count)).sum()
    }

    pub(crate) fn matter_at(&self, site: Id, lineage: &Key) -> u128 {
        let among = BTreeSet::from([lineage.clone()]);
        let selector = Target { same_place: true, alive: Some(true), lineage: None, among: among.clone(), weighted: false };
        let here = |first: &Id| self.body_at_start(*first)
            .is_some_and(|b| b.alive && &b.lineage == lineage && b.resident_site() == Some(site));
        self.searched(&selector, site).into_iter().filter(here).filter_map(|first| {
            let (_, count) = self.target_span(first)?;
            let each = crate::meaning::mass(self.books_at_start(first)?.as_ref(), &self.genesis.rules);
            Some(each.saturating_mul(u128::from(count)))
        }).fold(0u128, u128::saturating_add)
    }

    fn target_firsts(&self, firsts: impl Iterator<Item = Id>) -> Vec<Id> {
        let mut firsts: Vec<_> = firsts
            .filter_map(|id| self.target_span(id).map(|(first, _)| first))
            .collect();
        firsts.sort_unstable();
        firsts.dedup();
        firsts
    }

    pub(crate) fn choose_target(&self, actor: Id, p: &Process) -> Option<Id> {
        if let Some(target)=self.institution_target(actor,p) {return target.ok().flatten();}
        if let Some(target) = self.foraging_target(actor, p) { return target; }
        let selector = p.target.as_ref()?;
        if !selector.weighted && let Some(kind) = p.requires.iter().find_map(|q| match q {
            Query::Related { kind } => Some(kind),
            _ => None,
        }) {
            let place = self.body_at_start(actor)?.place;
            let part = self.bind_part(actor, p);
            let start = Relation { value: i64::MIN, ..Relation::new(actor, kind.clone(), 0) };
            return self.state.relations.range(start..)
                .take_while(|r| r.subject == actor && &r.kind == kind)
                .map(|r| r.object)
                .find(|&id| id != actor
                    && self.body_at_start(id).is_some_and(|e| !self.genesis.rules.dormant(e))
                    && self.target_matches(actor, Some(id), p)
                    && p.requires.iter().all(|q| self.process_query(actor, Some(id), place, part, p, q).is_ok()));
        }
        let (place, offered) = self.offering(actor, p)?;
        if let Some(index) = self.weighted_targets(actor, p, place) {
            let selected = index.pick(actor, self.target_draw(actor, p));
            debug_assert_eq!(selected, self.drawn(actor, p, self.searched(selector, place)
                .into_iter().filter(|first| offered(*first).is_some())));
            return selected;
        }
        let accepting = |first: &Id| offered(*first).is_some();
        let found = |firsts: Vec<Id>| {
            if selector.weighted {
                self.drawn(actor, p, firsts.into_iter().filter(accepting))
            } else {
                firsts.into_iter().find_map(&offered)
            }
        };
        let filed = found(self.searched(selector, place));
        debug_assert!(
            self.targets.is_none() || filed == found(self.target_firsts(self.state.population.groups.keys().copied())),
            "the filed search missed a group"
        );
        filed
    }

    pub(crate) fn works_at(&self, actor: Id, p: &Process, site: Id) -> bool {
        let (Some(body), Some(there)) = (self.body_at_start(actor), self.site_at_start(site)) else {
            return false;
        };
        let ground = p.requires.iter().all(|q| match q {
            Query::Account { who: Binding::Place, key, at_least } => {
                there.accounts.get(key).copied().unwrap_or(0) >= *at_least
            },
            Query::Condition { key, at_least } => there.conditions.get(key).copied().unwrap_or(0) >= *at_least,
            Query::Sensed { reading, at_least } => self.sensed_at(actor, site, reading).is_some_and(|v| v >= *at_least),
            _ => true,
        });
        let Some(selector) = p.target.as_ref().filter(|_| ground) else {
            return ground;
        };
        let part = self.bind_part(actor, p);
        self.searched(selector, site).into_iter().any(|first| {
            let (Some((_, count)), Some(other)) = (self.target_span(first), self.body_at_start(first)) else {
                return false;
            };
            let candidate = if first == actor { first + 1 } else { first };
            candidate < first + count
                && !self.genesis.rules.dormant(other)
                && !crate::directing::is_participant(other)
                && selector.alive.is_none_or(|alive| alive == other.alive)
                && selector.lineage.as_ref().is_none_or(|lineage| lineage == &other.lineage)
                && (selector.among.is_empty() || selector.among.contains(&other.lineage))
                && p.admits_meal_with(body, other, &self.genesis.rules, &self.state.lineages, || {
                    self.books_at_start(candidate).expect("target body exists")
                })
                && p.requires.iter().filter(|q| reads_prey(q)).all(|q| {
                    self.process_query(actor, Some(candidate), body.place, part, p, q).is_ok()
                })
        })
    }
    pub(crate) fn prey_matter(&self, actor: Id, p: &Process) -> u128 {
        let (Some(selector), Some((place, offered))) = (p.target.as_ref(), self.offering(actor, p)) else {
            return 0;
        };
        let accepted = self.searched(selector, place).into_iter().filter(|first| offered(*first).is_some());
        self.weighed(actor, p, accepted).1
    }

    fn offering<'a>(&'a self, actor: Id, p: &'a Process) -> Option<(Id, impl Fn(Id) -> Option<Id> + 'a)> {
        let selector = p.target.as_ref()?;
        let entity = self.body_at_start(actor)?;
        if selector.same_place && !self.state.movement.immediate() && entity.resident_site().is_none() {
            return None;
        }
        let place = entity.place;
        let part = self.bind_part(actor, p);
        let (of_prey, of_actor): (Vec<&Query>, Vec<&Query>) = p.requires.iter().partition(|q| reads_prey(q));
        if !of_actor.iter().all(|q| self.process_query(actor, None, place, part, p, q).is_ok()) {
            return None;
        }
        let offered = move |first: Id| -> Option<Id> {
            let (_, count) = self.target_span(first)?;
            let candidate = if first == actor { first + 1 } else { first };
            let accepted = candidate < first + count
                && !self.body_at_start(first).is_some_and(|b| self.genesis.rules.dormant(b))
                && self.target_matches(actor, Some(candidate), p)
                && of_prey
                    .iter()
                    .all(|q| self.process_query(actor, Some(candidate), place, part, p, q).is_ok());
            accepted.then_some(candidate)
        };
        Some((place, offered))
    }

    fn searched(&self, selector: &Target, place: Id) -> Vec<Id> {
        match &self.targets {
            Some(t) => {
                let kept = self
                    .frame
                    .iter()
                    .flat_map(|f| f.targets.lists(selector, place).flatten().copied());
                if t.partial && (!selector.same_place || self.state.settled.contains(&place)) {
                    let whole = self.state.population.groups.iter()
                        .filter(|(_, g)| selector.files(place, &filing(&g.entity)))
                        .map(|(first, _)| *first);
                    return self.target_firsts(whole.chain(kept));
                }
                self.target_firsts(t.lists(selector, place).flatten().copied().chain(kept))
            },
            None => self.target_firsts(self.state.population.groups.keys().copied()),
        }
    }

    fn weighed(&self, actor: Id, p: &Process, firsts: impl Iterator<Item = Id>) -> (Vec<(Id, bool, u128, u128)>, u128) {
        let body = self.body_at_start(actor).expect("actor exists");
        let mut eligible = Vec::new();
        let mut total = 0u128;
        for first in firsts {
            let (_, count) = self.target_span(first).expect("original candidate span");
            let within = first <= actor && actor < first + count;
            let members = u128::from(count - u64::from(within));
            let held = self.prey_weight(body, first, p);
            if members > 0 && held > 0 {
                total += members * held;
                eligible.push((first, within, members, held));
            }
        }
        (eligible, total)
    }

    fn prey_weight(&self, body: &Entity, first: Id, p: &Process) -> u128 {
        let rules = &self.genesis.rules;
        if p.port_feeding.as_ref().is_some_and(|feeding| feeding.meal.is_some()) {
            let prey = self.body_at_start(first).expect("prey exists");
            p.food_weight(body, prey, rules, &self.state.lineages)
        } else {
            mass(&self.books_at_start(first).expect("filed groups exist"), rules)
        }
    }

    fn drawn(&self, actor: Id, p: &Process, firsts: impl Iterator<Item = Id>) -> Option<Id> {
        let (eligible, total) = self.weighed(actor, p, firsts);
        if total == 0 {
            return None;
        }
        let mut pick = (u128::from(self.target_draw(actor, p)) * total) >> 64;
        for (first, within, members, held) in eligible {
            let weight = members * held;
            if pick < weight {
                let mut id = first + (pick / held) as u64;
                if within && id >= actor {
                    id += 1;
                }
                return Some(id);
            }
            pick -= weight;
        }
        unreachable!("the draw falls within the total weight")
    }

    fn target_draw(&self, actor: Id, p: &Process) -> u64 {
        let key = if self.genesis.rules.site_hazards.is_some() && p.id == crate::harm::hazard::ID {
            self.body_at_start(actor).map_or(actor, |e| e.place)
        } else { actor };
        crate::draw(self.genesis.dynamics_seed(), &format!("target:{}", p.id),
            &[self.state.tick, key])
    }
}

#[cfg(test)]
mod edible_tests;
#[cfg(test)]
mod tests;
