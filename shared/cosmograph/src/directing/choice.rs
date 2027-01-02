use super::offers::{Elsewhere, served};
use super::{Aim, Answer, Nudge, Toward};
use crate::{
    meaning::{Named, Scene},
    rules::*,
    schema::*,
    simulation::Simulation,
};
use std::collections::BTreeMap;

#[cfg(test)]
#[path = "choice/trace.rs"]
pub(crate) mod trace;

#[derive(Clone, Debug, Default)]
pub(crate) struct Chosen {
    tick: Tick,
    by: BTreeMap<Id, Choice>,
    pub(crate) tally: BTreeMap<Key, super::policy::Tally>,
    pub(crate) scoped_tally: BTreeMap<DescentScope, super::policy::Tally>,
}

impl Chosen {
    pub(crate) fn decisions_at(&self, tick: Tick) -> u64 {
        if self.tick == tick { self.by.len() as u64 } else { 0 }
    }

    pub(crate) fn pending(&self, actor: Id, tick: Tick) -> bool {
        self.tick != tick || !self.by.contains_key(&actor)
    }

    pub(crate) fn clear(&mut self) {
        self.tick = 0;
        self.by.clear();
    }

    pub(crate) fn learns(&self, actor: Id) -> bool {
        self.by.get(&actor).is_some_and(|c| c.learns)
    }

    pub(crate) fn pressing(&self, actor: Id) -> Vec<usize> {
        self.by.get(&actor).map(|c| c.pressed.clone()).unwrap_or_default()
    }

    pub(crate) fn begin_pass(&mut self) {
        self.by.retain(|_, choice| choice.process.is_some());
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Choice {
    pub process: Option<Key>,
    pub target: Option<Id>,
    explicit_target: bool,
    prey_resolved: bool,
    pub answers: Vec<usize>,
    pub options: BTreeMap<Key, (i64, Option<Id>)>,
    pub otherwise: Option<bool>,
    pub pressed: Vec<usize>,
    pub learns: bool,
    pub led: bool,
}

pub(crate) enum Deliberated {
    Free,
    Foregone,
    Chosen {
        target: Option<Id>,
        answers: Vec<usize>,
    },
}

impl Deliberated {
    pub(crate) fn target(&self) -> Option<Id> {
        match self {
            Self::Chosen { target, .. } => *target,
            _ => None,
        }
    }
}

enum Serves<'a> {
    Account(&'a Key),
    Healing,
    Matter,
}

fn serves(q: &Query) -> Serves<'_> {
    if let Some(key) = crate::needs::account(q) {
        return Serves::Account(key);
    }
    match q {
        Query::Wounded { .. } => Serves::Healing,
        _ => Serves::Matter,
    }
}

fn feeds(e: &Effect, need: &Serves, passed: &dyn Fn(&Key) -> bool) -> bool {
    let key = match need {
        Serves::Account(key) => Some(*key),
        Serves::Healing => {
            return match e {
                Effect::Heal { .. } => true,
                Effect::When { .. } => e.branches().any(|b| feeds(b, need, passed)),
                _ => false,
            };
        },
        Serves::Matter => None,
    };
    let is = |k: &Key| key.map_or_else(|| !passed(k), |key| key == k);
    match e {
        Effect::Transform {
            who: Binding::Actor,
            give,
            ..
        } => give.keys().any(is),
        Effect::Transfer {
            to: Binding::Actor,
            account,
            ..
        } => is(account),
        Effect::Eat { into, .. } => is(into),
        Effect::Convert {
            who: Binding::Actor,
            to,
            ..
        } => is(to),
        Effect::When { .. } => e.branches().any(|b| feeds(b, need, passed)),
        _ => false,
    }
}

pub(super) fn serves_need(process: &Process, n: &Need) -> bool {
    let effects = || process.commitments.iter().chain(&process.effects);
    let passed = |k: &Key| {
        effects().any(|e| matches!(e, Effect::Transfer { from: Binding::Actor, account, .. } if account == k))
    };
    effects().any(|e| feeds(e, &serves(&n.query), &passed))
}

fn need_score(served: &[usize], mood: i64, pressing: &[&Need]) -> i64 {
    let needs: i64 = served.iter().map(|&k| -pressing[k].weight.min(0)).sum();
    needs * 100 * (100 + (-mood).max(0)) / 100
}

pub(super) fn terms(rules: &Rules, served: &[usize], process: &Process, mood: i64, pressing: &[&Need],
    target: Option<Id>) -> super::policy::Terms {
    let all = crate::meaning::needs(rules);
    let lift = 100 + (-mood).max(0);
    let needs = served.iter().map(|&k| pressing[k]).filter_map(|n| {
        let k = all.iter().position(|m| std::ptr::eq(m, n))?;
        Some((k, -n.weight.min(0) * lift))
    }).collect();
    super::policy::Terms {
        needs,
        mood,
        priority: i64::from(process.priority),
        shape: [moves(process), hunts(process), binds_place(process), target.is_some()],
    }
}

fn binds_place(p: &Process) -> bool {
    fn at(e: &Effect) -> bool {
        let place = |b: &Binding| *b == Binding::Place;
        match e {
            Effect::Transfer { from, to, .. } => place(from) || place(to),
            Effect::Transform { who, .. } | Effect::Convert { who, .. } => place(who),
            Effect::Eat { from, .. } => place(from),
            Effect::Condition { .. }
            | Effect::Spend { .. }
            | Effect::Grow { .. }
            | Effect::Heal { .. } => true,
            Effect::When { .. } => e.branches().any(at),
            _ => false,
        }
    }
    p.commitments.iter().chain(&p.effects).any(at)
}

pub(crate) fn hunts(p: &Process) -> bool {
    fn meal(e: &Effect) -> bool {
        matches!(
            e,
            Effect::Eat {
                from: Binding::Target,
                ..
            }
        ) || e.branches().any(meal)
    }
    p.commitments.iter().chain(&p.effects).any(meal)
}

pub(crate) fn moves(p: &Process) -> bool {
    p.commitments.iter().chain(&p.effects).any(Effect::travels)
}

pub(crate) fn destinations(p: &Process, site: &Site) -> Vec<Id> {
    p.commitments.iter().chain(&p.effects).filter_map(|e| e.passage(site).map(|r| r.0)).collect()
}

pub(super) fn movement_only(p: &Process) -> bool {
    fn movement(effect: &Effect) -> bool {
        match effect {
            effect if effect.travels() => true,
            Effect::When { .. } => {
                let branches: Vec<_> = effect.branches().collect();
                !branches.is_empty() && branches.into_iter().all(movement)
            }
            _ => false,
        }
    }
    let effects: Vec<_> = p.commitments.iter().chain(&p.effects).collect();
    !effects.is_empty() && effects.into_iter().all(movement)
}

impl Simulation {
    #[cfg(test)]
    pub(crate) fn recorded_choices(&self) -> (Tick, BTreeMap<Id, Choice>) {
        (self.chosen.tick, self.chosen.by.clone())
    }

    pub(crate) fn institution_chosen(&self,actor:Id,process:&str) -> bool {
        if self.pass.is_none() {return false;}
        match self.body_at_start(actor).map(|body|body.method) {
            Some(Method::Deliberative)=>self.chosen.tick==self.state.tick
                && self.chosen.by.get(&actor).is_some_and(|choice|choice.process.as_deref()==Some(process)),
            Some(Method::Inert)|None=>false,
            _=>true,
        }
    }
    pub(crate) fn deliberate(&mut self, actor: Id, process: &Process) -> Deliberated {
        let deliberative = self
            .body_at_start(actor)
            .is_some_and(|e| e.method == Method::Deliberative);
        if !deliberative || process.causation != Causation::Choice {
            return Deliberated::Free;
        }
        let tick = self.state.tick;
        if self.chosen.tick != tick {
            self.chosen.clear();
            self.chosen.tick = tick;
        }
        if !self.chosen.by.contains_key(&actor) {
            let choice = self.choose(actor);
            if self.genesis.rules.directing_ref().travel_through_decision && !self.state.nudges.is_empty() {
                for i in self.live_nudges(actor, tick) {
                    let n = &self.state.nudges[i];
                    if n.travel_request() && n.considered.is_none() {
                        if let Some(j) = &mut self.journal {
                            j.nudges(&self.state.nudges);
                        }
                        self.state.nudges[i].considered = Some(tick);
                    }
                }
            }
            #[cfg(test)]
            self.record_choice_attempt(actor, &process.id, &choice);
            if let Some(otherwise) = choice.otherwise {
                self.tally_choice(actor, otherwise, choice.led);
            }
            self.chosen.by.insert(actor, choice);
        }
        let c = &self.chosen.by[&actor];
        if c.process.as_deref() != Some(process.id.as_str()) {
            return Deliberated::Foregone;
        }
        if hunts(process) && !c.prey_resolved {
            let target = if c.explicit_target {
                c.target
            } else {
                self.choose_target(actor, process)
            };
            if !c.explicit_target && self.turns_away(actor, target, process) {
                return Deliberated::Foregone;
            }
            let place = self
                .body_at_start(actor)
                .map_or(super::PLACELESS, |e| e.place);
            let live = self.live_nudges(actor, tick);
            let mut answers = live.iter().copied()
                .filter(|&i| self.answers(&self.state.nudges[i], process, place, target))
                .collect::<Vec<_>>();
            super::Guidance::new(self, &live).score(self, process, place, &mut answers);
            let c = self
                .chosen
                .by
                .get_mut(&actor)
                .expect("choice kept for the tick");
            c.target = target;
            c.answers = answers;
            c.prey_resolved = true;
        }
        let c = &self.chosen.by[&actor];
        Deliberated::Chosen {
            target: c.target,
            answers: c.answers.clone(),
        }
    }

    pub fn seeks_food(&self, actor: Id) -> bool {
        self.minded(actor).1.iter().any(|n| n.weight < 0 && crate::needs::hunger(&self.genesis.rules, &n.query))
    }

    pub fn following_request(&self, participant: Id, actor: Id) -> bool {
        self.genesis.rules.directing.is_some()
            && self.live_nudges(actor, self.state.tick).into_iter().any(|i| {
                let n = &self.state.nudges[i];
                if self.genesis.rules.directing_ref().travel_through_decision && n.travel_request() {
                    return n.participant == participant && n.answer.as_ref().is_some_and(|a| a.served);
                }
                n.participant == participant && n.answer.as_ref().is_none_or(|a| a.served)
            })
    }

    pub fn mood(&self, actor: Id) -> Option<i64> {
        self.genesis.rules.mind.as_ref()?;
        self.state.population.get(actor)?;
        Some(self.minded(actor).0)
    }

    pub(crate) fn minded(&self, actor: Id) -> (i64, Vec<&Need>) {
        let e = self.state.population.get(actor);
        self.minded_in(e, e.and_then(|e| e.resident_site().and_then(|site| self.state.sites.get(&site))))
    }

    pub(super) fn choice_minded(&self, actor: Id) -> (i64, Vec<&Need>) {
        let e = self.body_at_start(actor);
        self.minded_in(e, e.and_then(|e| e.resident_site().and_then(|site| self.site_at_start(site))))
    }

    fn minded_in(&self, entity: Option<&Entity>, site: Option<&Site>) -> (i64, Vec<&Need>) {
        let Some(e) = entity else {
            return (0, vec![]);
        };
        let related = |_: &Key| -> crate::Result<bool> { Err("no target".into()) };
        let scene = Scene {
            actor: Some(e),
            target: Named::Unnamed,
            part: None,
            site,
            tick: self.state.tick,
            related: &related,
            rules: &self.genesis.rules,
            lineages: Some(&self.state.lineages),
        };
        let pressing: Vec<&Need> = crate::meaning::needs(&self.genesis.rules)
            .iter()
            .filter(|n| n.traits.iter().all(|t| e.traits.contains(t)))
            .filter(|n| crate::meaning::read(&n.query, &scene).is_ok_and(|r| r.0))
            .collect();
        (pressing.iter().map(|n| n.weight).sum(), pressing)
    }

    pub(crate) fn wellbeing(&self, actor: Id) -> (i64, u128) {
        let held = self.state.population.get(actor).map_or(0, |e| {
            crate::meaning::mass(&crate::anatomy::books(e), &self.genesis.rules)
        });
        (self.minded(actor).0, held)
    }

    fn answers(&self, n: &Nudge, p: &Process, place: Id, target: Option<Id>) -> bool {
        if n.aim.is_direction() || n.act.as_ref().is_some_and(|act| *act != p.id) {
            return false;
        }
        if n.aim == Aim::ActHere {
            return p.target.is_none() && n.toward == Toward::Site(place)
                && self.body_at_start(n.critter).and_then(Entity::resident_site) == Some(place);
        }
        let site = match n.toward {
            Toward::Thing(t) if n.aim == Aim::Act => return target == Some(t),
            Toward::Thing(t) => match self.body_at_start(t) {
                Some(e) => match e.resident_site() { Some(site) => site, None => return false },
                None => return false,
            },
            Toward::Site(s) => s,
        };
        let goes = self.site_at_start(place).map(|s| destinations(p, s)).unwrap_or_default();
        if crate::spread::directions(p).iter().any(|(_, destinations)| destinations.contains(&site)) {
            return true;
        }
        if self.body_at_start(n.critter).and_then(Entity::resident_site).is_none() { return false; }
        if place != site {
            let hops = |from| super::tier::hops(&self.state.sites, from, site);
            let here = hops(place);
            return goes
                .iter()
                .any(|d| hops(*d).is_some_and(|h| here.is_none_or(|x| h < x)));
        }
        goes.is_empty() && (n.aim == Aim::Attend || binds_place(p))
    }

    pub(crate) fn choose(&self, actor: Id) -> Choice {
        self.consider(actor, true)
    }

    pub(crate) fn food_need_score(&self, actor: Id, process: &Process) -> i64 {
        let (mood, pressing) = self.choice_minded(actor);
        need_score(&served(process, &pressing, &Elsewhere::new(), None), mood, &pressing)
    }
    pub(crate) fn consider(&self, actor: Id, due_only: bool) -> Choice {
        let tick = self.state.tick;
        let rules = &self.genesis.rules;
        let directing = rules.directing_ref();
        let Some(place) = self.body_at_start(actor).map(|e| e.place) else {
            return Choice::default();
        };
        let live = self.live_nudges(actor, tick);
        let (mood, pressing) = self.choice_minded(actor);
        let elsewhere = self.elsewhere(actor, place, &pressing);
        let (traits, standing) = (self.body_at_start(actor).map(|e| &e.traits), self.site_at_start(place));
        let guidance = super::Guidance::for_actor(self, actor, &live, Some(&pressing));
        let waiting = self.foraging_wait_score(actor);
        let policy = self.expressed(actor, directing.policy.expression);
        let learnt = if policy.is_some() && directing.learning.is_some() { self.act_bonuses(actor) } else { Default::default() };
        let urges = self.urges(actor);
        let mut written = BTreeMap::new();
        let mut best = Choice::default();
        let mut best_served = Vec::new();
        let mut top = i64::MIN;
        let mut candidates = Vec::new();
        let born = self.body_at_start(actor).map_or(0, |e| e.born);
        let due = |p: &&Process| p.period.is_some() && self.due_for(p, born) && self.passage_due(p, standing, born);
        let choices = rules
            .processes
            .values()
            .filter(|p| p.causation == Causation::Choice);
        let open = |p: &&Process| {
            p.requires.iter().all(|q| match q {
                Query::Trait { who: Binding::Actor, key } => traits.is_none_or(|t| t.contains(key)),
                Query::Condition { key, at_least } if key.starts_with("site:") => {
                    standing.is_none_or(|s| s.conditions.get(key).copied().unwrap_or(0) >= *at_least)
                },
                _ => true,
            })
        };
        for p in choices.filter(open).filter(|p| !due_only || due(p)) {
            if self.satisfied(actor, p) {
                continue;
            }
            let (nudged, target) = self.aim(actor, p, &live, place);
            if self.infeasible_guided(actor, target, p, place, Some(&guidance)).is_some() {
                continue;
            }
            let serves = self.foraging_policy(&p.id).and_then(|f| rules.processes.get(&f.feed)).unwrap_or(p);
            let offered = served(serves, &pressing, &elsewhere, standing);
            let needs = need_score(&offered, mood, &pressing);
            let mut answers: Vec<usize> = live
                .iter()
                .copied()
                .filter(|&i| self.answers(&self.state.nudges[i], p, place, target))
                .collect();
            let ordinary_sway: i64 = answers
                .iter()
                .map(|&i| {
                    let n = &self.state.nudges[i];
                    let bond = self.bond(n.participant, actor).unwrap_or(0);
                    directing.sway * bond / directing.most
                })
                .sum();
            let direction = guidance.score(self, p, place, &mut answers);
            let sway = ordinary_sway + direction;
            let urged = urges.as_ref().map_or(0, |urges| self.urged(actor, p, urges, place, standing));
            let hand = needs + sway + urged + i64::from(p.priority);
            let score = match &policy {
                Some(policy) => policy.score(&terms(rules, &offered, p, mood, &pressing, target)) + sway + urged + learnt.get(&p.id).copied().unwrap_or(0),
                None => hand,
            };
            if policy.is_some() && !(waiting > 0 && movement_only(p) && hand < waiting) {
                written.insert(p.id.clone(), hand);
            }
            if waiting > 0 && movement_only(p) && score < waiting {
                continue;
            }
            best.options.insert(p.id.clone(), (score, target));
            if direction < 0 && score < 0 { continue; }
            candidates.push((score, p.id.clone(), target, nudged.is_some(), answers.clone()));
            if score > top {
                top = score;
                best.process = Some(p.id.clone());
                best.target = target;
                best.explicit_target = nudged.is_some();
                best.answers = answers;
                best_served = offered;
            }
        }
        let ties: Vec<_> = candidates.iter().filter(|(score, _, _, _, _)| *score == top).collect();
        if due_only
            && directing.movement_ties == MovementTies::Seeded
            && !ties.is_empty() && (ties.len() >= 2 || self.movement_rule(actor).is_some())
            && ties.iter().all(|(_, id, _, _, _)| {
                rules.processes.get(id).is_some_and(movement_only)
            })
        {
            let tied_ids: Vec<_> = ties.iter().map(|(_, id, _, _, _)| id.clone()).collect();
            let set_fingerprint = crate::digest(&tied_ids);
            let set_key = u64::from_str_radix(&set_fingerprint[..16], 16)
                .expect("digest begins with hexadecimal digits");
            let draw = crate::draw(self.genesis.dynamics_seed(), "directing:movement-tie", &[actor, tick, set_key]);
            let mut index = (draw % ties.len() as u64) as usize;
            if let Some(roads) = self.movement_roads(actor) {
                let open = roads.open(tied_ids.iter().map(String::as_str));
                let step = roads.rule.choose(self.genesis.dynamics_seed(), actor, tick, &open);
                let Some(super::movement::To::Road { process, .. }) = step.map(|s| &s.to) else {
                    best.process = None;
                    best.target = None;
                    best.explicit_target = false;
                    best.answers.clear();
                    return best;
                };
                index = tied_ids.iter().position(|p| p == process).expect("an open road");
            }
            let (_, process, target, explicit_target, answers) = ties[index];
            if best.process.as_ref() != Some(process) {
                best_served = rules.processes.get(process).map(|p| served(p, &pressing, &elsewhere, standing)).unwrap_or_default();
            }
            best.process = Some(process.clone());
            best.target = *target;
            best.explicit_target = *explicit_target;
            best.answers = answers.clone();
        }
        if policy.is_some() && directing.learning.is_some() {
            let all = crate::meaning::needs(rules);
            best.pressed = best_served.iter().filter_map(|&k| all.iter().position(|m| std::ptr::eq(m, pressing[k]))).collect();
            best.learns = true;
        }
        if policy.is_some() {
            let most = written.values().copied().max();
            let chosen = best.process.as_ref().and_then(|p| written.get(p).copied());
            best.otherwise = Some(chosen.is_some_and(|c| most.is_some_and(|m| c < m)));
        }
        let gone = best.process.as_ref().and_then(|p| rules.processes.get(p))
            .zip(standing).map(|(p, site)| destinations(p, site)).unwrap_or_default();
        best.led = gone.iter().any(|to| elsewhere.contains_key(to));
        best
    }

    pub(crate) fn answered(
        &mut self,
        actor: Id,
        process: &str,
        answers: &[usize],
        (mood, held): (i64, u128),
        accepted: bool,
    ) {
        let served = self.served_by(actor, (mood, held), accepted);
        let d = self.genesis.rules.directing();
        let site = self
            .state
            .population
            .get(actor)
            .and_then(Entity::resident_site).unwrap_or(super::PLACELESS);
        if let Some(j) = &mut self.journal {
            j.nudges(&self.state.nudges);
        }
        for &i in answers {
            if self.state.nudges[i].answer.is_some() { continue; }
            let participant = self.state.nudges[i].participant;
            let bond = self.bond(participant, actor).unwrap_or(0);
            let step = if served { d.step } else { -d.step };
            self.set_bond(participant, actor, (bond + step).clamp(0, d.most));
            self.state.nudges[i].answer = Some(Answer {
                tick: self.state.tick,
                process: process.into(),
                site,
                served,
            });
        }
    }
}
