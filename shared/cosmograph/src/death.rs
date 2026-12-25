use crate::{rules::*, schema::*, simulation::Genesis};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Drawn {
    process: Key,
    aging: Aging,
    from_age: Tick,
    first: Tick,
    seed: u64,
}

impl Drawn {
    pub(crate) fn of(p: &Process, genesis: &Genesis) -> Option<Self> {
        let risk = p.risk.as_ref()?;
        let aging = risk.aging?;
        let only_death = risk.effects == [Effect::Death];
        let fixed_gates = p.requires.iter().all(|q| {
            matches!(q, Query::Alive(Binding::Actor) | Query::Trait { who: Binding::Actor, .. } | Query::Age { .. })
        });
        let gate_age = p.requires.iter().filter_map(|q| match q {
            Query::Age { at_least } => Some(*at_least),
            _ => None,
        }).max().unwrap_or(0);
        let ok = only_death
            && fixed_gates
            && p.effects.is_empty()
            && p.commitments.is_empty()
            && p.target.is_none()
            && p.period == Some(1)
            && p.causation == Causation::Transition
            && p.goal_directives.is_empty()
            && genesis.rules.banding.is_none()
            && genesis.rules.daily.is_none()
            && !sets_trait(p, &genesis.rules);
        ok.then(|| Self {
            process: p.id.clone(),
            aging,
            from_age: gate_age.max(aging.maturity),
            first: genesis.started.saturating_add(1),
            seed: genesis.dynamics_seed(),
        })
    }

    pub(crate) fn tick(&self, actor: Id, born: Tick) -> Option<Tick> {
        let from = born.saturating_add(self.from_age).max(self.first);
        let u = crate::draw(self.seed, &self.process, &[actor, from]);
        let after = self.aging.falls_after(from.saturating_sub(born), u)?;
        from.checked_add(after)
    }

    pub(crate) fn first_of(&self, first: Id, count: u64, born: Tick) -> Option<Tick> {
        (first..first.saturating_add(count)).filter_map(|actor| self.tick(actor, born)).min()
    }
}

fn sets_trait(p: &Process, rules: &Rules) -> bool {
    let gated: Vec<&Key> = p.requires.iter().filter_map(|q| match q {
        Query::Trait { key, .. } => Some(key),
        _ => None,
    }).collect();
    fn sets(e: &Effect, gated: &[&Key]) -> bool {
        match e {
            Effect::Trait { key, .. } => gated.contains(&key),
            _ => e.branches().any(|b| sets(b, gated)),
        }
    }
    rules.processes.values().any(|q| {
        let risky = q.risk.iter().flat_map(|r| &r.effects);
        q.commitments.iter().chain(&q.effects).chain(risky).any(|e| sets(e, &gated))
    })
}
