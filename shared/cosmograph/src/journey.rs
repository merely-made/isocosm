use crate::{Result, population::Population, schema::*, simulation::{Simulation, Work}};
use std::collections::{BTreeMap, BTreeSet};

impl crate::rules::Process {
    pub(crate) fn departures(&self) -> impl Iterator<Item = &crate::rules::Effect> {
        self.commitments.iter().chain(&self.effects).filter(|e| e.travels())
            .chain(self.risk.iter().flat_map(|r| &r.effects)
                .filter(|e| matches!(e, crate::rules::Effect::Cross { .. })))
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Journeys {
    due: BTreeSet<(Tick, Id)>,
    at: BTreeMap<Id, Tick>,
}

impl Journeys {
    pub(crate) fn new(population: &Population) -> Self {
        let mut index = Self::default();
        index.touch(population, population.groups.iter().filter(|(_, g)| g.entity.journey.is_some()).map(|(first, _)| *first));
        index
    }

    pub(crate) fn touch(&mut self, population: &Population, firsts: impl IntoIterator<Item = Id>) {
        for first in firsts {
            if let Some(was) = self.at.remove(&first) {
                self.due.remove(&(was, first));
            }
            if let Some(group) = population.groups.get(&first)
                && let Some(journey) = &group.entity.journey
            {
                self.at.insert(first, journey.arrives);
                self.due.insert((journey.arrives, first));
            }
        }
    }

    fn pop(&mut self, until: Tick) -> Option<(Tick, Id)> {
        let &(tick, first) = self.due.first()?;
        if tick > until { return None; }
        self.due.pop_first();
        self.at.remove(&first);
        Some((tick, first))
    }

    pub(crate) fn next(&self) -> Option<Tick> { self.due.first().map(|(tick, _)| *tick) }
}

pub(crate) fn depart(entity: &mut Entity, site: &Site, to: Id, via: Option<u8>, tick: Tick, routed: bool) -> Result<()> {
    if entity.journey.is_some() { return Err("member is already travelling".into()); }
    let route = route_for(entity, site, to, via).ok_or("no route to destination")?;
    let journey = departure(entity, site, to, via, tick, route.travel, routed)?;
    if routed { crate::knowing::routes::Course::depart(entity, route); }
    leave(entity, journey);
    Ok(())
}

pub fn route(site: &Site, to: Id, via: Option<u8>) -> Option<&Route> {
    matching_route(site, to, via, None)
}

pub(crate) fn route_for<'a>(entity: &Entity, site: &'a Site, to: Id, via: Option<u8>) -> Option<&'a Route> {
    matching_route(site, to, via, crate::knowing::routes::Course::selected(entity, to))
}

fn matching_route<'a>(site: &'a Site, to: Id, via: Option<u8>, selection: Option<&crate::knowing::routes::Course>) -> Option<&'a Route> {
    let mut matching = site.routes.iter().filter(|r| r.to == to
        && via.is_none_or(|side| r.border.is_some_and(|b| b.side == side))
        && selection.is_none_or(|s| s.passage == crate::knowing::routes::Passage::of(r)));
    let selected = matching.next()?;
    matching.next().is_none().then_some(selected)
}

pub(crate) fn departure(entity: &Entity, site: &Site, to: Id, via: Option<u8>, tick: Tick, travel: Tick, routed: bool)
    -> Result<Journey> {
    if entity.journey.is_some() { return Err("member is already travelling".into()); }
    let route = route_for(entity, site, to, via).ok_or("no route to destination")?;
    if travel == 0 { return Err("route travel must be positive".into()); }
    let arrives = tick.checked_add(travel).ok_or("journey arrival tick overflows")?;
    Ok(Journey { from: entity.place, to, departed: tick, arrives, border: if routed { route.border } else { None } })
}

pub(crate) fn leave(entity: &mut Entity, journey: Journey) {
    if entity.arrived < journey.departed {
        entity.visits.push(Visit { place: entity.place, from: entity.arrived, until: journey.departed });
    }
    entity.journey = Some(journey);
    entity.patch = None;
}

impl Simulation {
    pub fn relocate(&mut self, id: Id, to: Id) -> Result<()> {
        let member = self.state.population.get(id).ok_or("unknown entity")?;
        let from = member.resident_site().ok_or("only a body standing in a region can go to another")?;
        if from == to { return Err("that body is already in that region".into()); }
        if self.item_carrier(id)?.is_some() { return Err("a carried item goes where its carrier goes".into()); }
        let mut next = self.clone();
        next.retain_site(to)?;
        let tick = next.state.tick;
        let body = next.state.population.lift(id)?;
        if body.arrived < tick {
            body.visits.push(Visit { place: from, from: body.arrived, until: tick });
        }
        body.place = to;
        body.arrived = tick;
        body.patch = None;
        next.state.spatial_poses.remove(&id);
        next.overflow_resolved(&self.state)?;
        *self = next;
        Ok(())
    }

    pub fn paced_journey(&self, actor: Id, process: &str, to: Id) -> Result<Journey> {
        self.paced_passage(actor, process, to).map(|(journey, _)| journey)
    }

    pub fn paced_passage(&self, actor: Id, process: &str, to: Id) -> Result<(Journey, crate::knowing::routes::Passage)> {
        if self.state.movement.immediate() { return Err("paced travel requires native journeys".into()); }
        let entity = self.state.population.get(actor).ok_or("movement actor is absent")?;
        let from = entity.resident_site().ok_or("movement actor has no resident site")?;
        let site = self.state.sites.get(&from).ok_or("departure site absent")?;
        let (_, profile, via) = self.genesis.rules.paced_route(process, to)?;
        let route = route_for(entity, site, to, via).ok_or("no route to destination")?;
        let journey = departure(entity, site, to, via, self.state.tick, profile.duration(route.travel)?, self.state.movement.routed())?;
        Ok((journey, crate::knowing::routes::Passage::of(route)))
    }

    pub(crate) fn arrive_until(&mut self, until: Tick, work: &mut Work) -> Result<()> {
        while let Some((tick, first)) = self.journeys.as_mut().and_then(|j| j.pop(until)) {
            if self.item_carrier(first)?.is_some() { continue; }
            let before = (self.genesis.rules.spread_capacity.is_some()
                || self.genesis.rules.item_custody.is_some()).then(|| self.state.clone());
            let group = self.state.population.groups.get(&first).ok_or("journey cohort vanished")?;
            let count = group.count;
            let journey = group.entity.journey.clone().ok_or("journey index lost its authority")?;
            if journey.arrives != tick || tick < self.state.tick {
                return Err("journey clock differs from saved authority".into());
            }
            let arrivals = work.arrivals.checked_add(count).ok_or("arrival work overflow")?;
            if let Some(j) = &mut self.journal { j.group(first, Some(group)); }
            self.retain_site(journey.to)?;
            self.state.tick = tick;
            let entity = self.state.population.groups.get_mut(&first).unwrap().entity_mut();
            if self.state.movement.routed() {
                crate::knowing::routes::arrive(entity, journey)?;
            }
            entity.place = journey.to;
            entity.arrived = tick;
            entity.journey = None;
            entity.patch = None;
            self.place_arrivals(first, count, &journey)?;
            if let Some(before) = &before { self.overflow_resolved(before)?; }
            work.arrivals = arrivals;
            if let Some(t) = &mut self.targets { t.touch(&self.state.population, [first]); }
            if let Some(f) = &mut self.filed {
                let world = crate::schedule::World::at(&self.state, &self.genesis.rules, tick);
                f.touch(&self.state.population, [first], &world);
            }
        }
        Ok(())
    }

    pub(crate) fn passage_due(&self, p: &crate::rules::Process, standing: Option<&Site>, born: Tick) -> bool {
        let [effect @ crate::rules::Effect::Cross { .. }] = p.effects.as_slice() else { return true };
        if p.period != Some(1) { return true; }
        let Some(site) = standing else { return false };
        let Some(route) = effect.passage(site).and_then(|(to, via)| route(site, to, via)) else { return false };
        let tick = self.state.tick;
        route.travel <= 1 || (tick > born && (tick - born).is_multiple_of(route.travel))
    }

    pub(crate) fn route_ready(&self, actor: Id, p: &crate::rules::Process) -> bool {
        if self.state.movement.immediate() { return true; }
        let mut moves = p.departures().peekable();
        if moves.peek().is_none() { return true; }
        let Some(body) = self.body_at_start(actor) else { return false; };
        let Some(site) = body.resident_site().and_then(|id| self.site_at_start(id)) else { return false; };
        moves.all(|e| e.passage(site).is_some_and(|(to, via)| route_for(body, site, to, via).is_some()))
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod location_tests;
