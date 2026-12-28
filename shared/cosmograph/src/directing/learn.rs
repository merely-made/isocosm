use crate::{
    rules::{Learning, Rules},
    schema::*,
    simulation::Simulation,
};
use std::sync::Arc;

pub(crate) fn rule(rules: &Rules) -> Option<Learning> {
    rules.directing.as_ref()?.learning
}

pub(crate) fn inherited(parent: &Option<Learned>, rules: &Rules, tick: Tick) -> Option<Learned> {
    rule(rules).and_then(|l| l.handed(parent.as_ref()?, tick))
}

pub(crate) fn maturity(rules: &Rules, e: &Entity) -> Option<Tick> {
    use crate::rules::{Effect, Query};
    fn bears(e: &Effect) -> bool {
        matches!(e, Effect::Birth { .. } | Effect::Bud { .. }) || e.branches().any(bears)
    }
    rules
        .processes
        .values()
        .filter(|p| p.commitments.iter().chain(&p.effects).any(bears))
        .filter(|p| {
            p.requires.iter().all(|q| match q {
                Query::Trait { who: crate::rules::Binding::Actor, key } => e.traits.contains(key),
                _ => true,
            })
        })
        .filter_map(|p| {
            p.requires.iter().filter_map(|q| match q {
                Query::Age { at_least } => Some(*at_least),
                _ => None,
            }).max()
        })
        .min()
}

impl Simulation {
    pub(crate) fn learns(&self, actor: Id) -> bool {
        rule(&self.genesis.rules).is_some() && self.chosen.learns(actor)
    }

    pub(crate) fn bettered_by(&self, actor: Id, (mood, held): (i64, u128), accepted: bool) -> bool {
        let (now, has) = self.wellbeing(actor);
        accepted && (now > mood || (now == mood && has > held))
    }

    pub(crate) fn served_by(&self, actor: Id, (mood, held): (i64, u128), accepted: bool) -> bool {
        let (now, has) = self.wellbeing(actor);
        accepted && (now > mood || (now == mood && has >= held))
    }

    pub(crate) fn learned_of(&self, e: &Entity) -> Option<Learned> {
        let l = rule(&self.genesis.rules)?;
        Some(l.settled(e.learned.as_ref()?, self.biological_tick(), |at| self.young_at(e, at))).filter(|k| !k.is_empty())
    }

    fn young_at(&self, e: &Entity, tick: Tick) -> bool {
        maturity(&self.genesis.rules, e).is_some_and(|m| tick.saturating_sub(e.born) < m)
    }

    pub(super) fn act_bonuses(&self, actor: Id) -> std::collections::BTreeMap<Key, i64> {
        self.body_at_start(actor).map(|e| self.known_acts(e)).unwrap_or_default()
    }

    pub(crate) fn acts_known(&self, e: &Entity) -> std::collections::BTreeMap<Key, i64> {
        if rule(&self.genesis.rules).is_none() || self.member_policy(e).is_none() {
            return Default::default();
        }
        self.known_acts(e)
    }

    fn known_acts(&self, e: &Entity) -> std::collections::BTreeMap<Key, i64> {
        let rules = &self.genesis.rules;
        let mut acts = self.learned_of(e).map(|k| k.acts).unwrap_or_default();
        if let Some(policy) = self.member_policy(e) {
            for (key, &weight) in &policy.acts {
                *acts.entry(key.clone()).or_default() += i32::from(weight);
            }
        }
        if acts.is_empty() { return Default::default(); }
        let unit = crate::meaning::needs(rules).iter().map(|n| -n.weight.min(0)).max().unwrap_or(0).max(1) * 100;
        let one = i64::from(super::policy::UNIT);
        acts.into_iter().map(|(k, w)| (k, i64::from(w) * unit / one)).collect()
    }

    pub(crate) fn learn_from(&mut self, actor: Id, stands: u64, act: &str, served: bool, bettered: bool) {
        let pressed = self.chosen.pressing(actor);
        self.learn_act(actor, &pressed, stands, Some((act, bettered)), served);
    }

    #[cfg(test)]
    pub(crate) fn learn_step(&mut self, actor: Id, pressed: &[usize], stands: u64, served: bool) {
        self.learn_act(actor, pressed, stands, None, served);
    }

    fn learn_act(&mut self, actor: Id, pressed: &[usize], stands: u64, act: Option<(&str, bool)>, served: bool) {
        let Some(l) = rule(&self.genesis.rules) else { return };
        let tick = self.state.tick;
        let Some(e) = self.state.population.get(actor).filter(|e| e.alive) else { return };
        let was = e.learned.clone();
        let mut now = match &was {
            Some(k) => l.settled(k, tick, |at| self.young_at(e, at)),
            None => Learned { settled: tick, ..Default::default() },
        };
        let by = l.moved(self.young_at(e, tick));
        for &k in pressed {
            l.practice(&mut now.weights, &mut now.fresh_weights, k as u32, if served { by } else { -by });
        }
        if let Some((act, bettered)) = act {
            let up = |now: &mut Learned, k: &str| {
                if l.absorb[0] == 0 {
                    let w = now.acts.entry(k.into()).or_insert(0);
                    *w = (*w + by).clamp(-l.bound, l.bound);
                } else {
                    l.practice(&mut now.acts, &mut now.fresh_acts, k.into(), by);
                }
            };
            match (bettered, l.horizon) {
                (true, _) => {
                    up(&mut now, act);
                    if let Some(p) = now.pending.take().filter(|p| p.act != act) {
                        up(&mut now, &p.act);
                    }
                },
                (false, 0) => {},
                (false, _) if now.pending.is_none() => {
                    now.pending = Some(Pending { act: act.into(), since: tick });
                },
                (false, _) => {},
            }
        }
        let new = Some(now).filter(|k| !k.is_empty());
        if new != was {
            self.settle_learned(actor, stands, new);
        }
    }

    fn settle_learned(&mut self, actor: Id, stands: u64, learned: Option<Learned>) {
        let pop = &self.state.population;
        let Some((&base, group)) = pop.groups.range(..=actor).next_back() else { return };
        let (span, last, kept) = (group.count, base + group.count, Arc::clone(&group.entity));
        let alone = stands <= 1;
        let reached: Vec<Id> = match alone {
            true => vec![base, actor, if actor + 1 < last { actor + 1 } else { base }],
            false => vec![base],
        };
        if let (true, Some(pass)) = (alone, &mut self.pass) {
            pass.lifting(&self.state.population, actor);
        }
        if let Some(j) = &mut self.journal {
            j.groups(&self.state.population, &reached);
        }
        if let Some(frame) = &mut self.frame {
            match alone {
                true => frame.keep_body(actor, 1, kept),
                false => frame.keep_body(base, span, kept),
            }
        }
        let e = match alone {
            true => self.state.population.lift(actor),
            false => self.state.population.groups.get_mut(&base).map(|g| Ok(g.entity_mut())).unwrap_or(Err("unknown entity".into())),
        };
        match e {
            Ok(e) => e.learned = learned,
            Err(_) => return,
        }
        if let Some(t) = &mut self.targets {
            t.touch(&self.state.population, reached.iter().copied());
        }
        if let Some(j) = &mut self.journeys {
            j.touch(&self.state.population, reached.iter().copied());
        }
        if let Some(f) = &mut self.filed {
            let world = crate::schedule::World::of(&self.state, &self.genesis.rules);
            f.touch(&self.state.population, reached, &world);
        }
    }
}
