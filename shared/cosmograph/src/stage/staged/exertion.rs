use super::Staged;
use crate::{
    climate::upkeep_of,
    rules::{Amount, Binding, Causation, Effect, Process},
};
use std::sync::Arc;

impl Staged<'_> {
    pub(crate) fn exert(&mut self, process: &Process, cause: &str) {
        let sim = self.sim;
        let rules = &sim.genesis().rules;
        let Some(exertion) = &rules.exertion else { return };
        if process.causation != Causation::Choice || upkeep_of(&process.id).is_some() {
            return;
        }
        let actor = self.stage.actor;
        let Some(live) = sim.state().population.get(actor) else { return };
        let span = sim.state().tick / exertion.span.max(1);
        let made = live.spent.filter(|(was, _)| *was == span).map_or(0, |(_, n)| n).saturating_add(1);
        let past = made > crate::exertion::easy(rules, live) && exertion.cost > 0;
        let Some(body) = self.stage.bodies.get_mut(&actor) else { return };
        Arc::make_mut(body).spent = Some((span, made));
        if !past {
            return;
        }
        let Some((from, into)) = crate::exertion::upkeep_for(rules, live) else { return };
        let spend = Effect::Spend {
            from,
            to: Binding::Place,
            amount: Amount::Fixed(exertion.cost),
            into: Some(into),
        };
        let kept = (Arc::clone(&self.stage.bodies[&actor]), self.stage.site.clone(), self.stage.legs.len());
        if self.effect(&spend, cause).is_err() {
            self.stage.bodies.insert(actor, kept.0);
            self.stage.site = kept.1;
            self.stage.legs.truncate(kept.2);
        }
    }

    pub(crate) fn exert_handback(
        &mut self,
        actor: crate::schema::Id,
        site: crate::schema::Id,
        spent: (crate::schema::Tick, u32),
        charge: u64,
        plan: Option<(Vec<crate::schema::Key>, crate::schema::Key, &str)>,
    ) -> u64 {
        if let Some(body) = self.stage.bodies.get_mut(&actor) {
            Arc::make_mut(body).spent = Some(spent);
        }
        let Some((from, into, cause)) = plan else {
            return 0;
        };
        if charge == 0 {
            return 0;
        }
        let before_site = self
            .sim
            .state()
            .sites
            .get(&site)
            .and_then(|s| s.accounts.get(&into))
            .copied()
            .unwrap_or(0);
        let spend = Effect::Spend {
            from,
            to: Binding::Place,
            amount: Amount::Fixed(charge),
            into: Some(into.clone()),
        };
        let kept = (
            Arc::clone(&self.stage.bodies[&actor]),
            self.stage.site.clone(),
            self.stage.legs.len(),
        );
        if self.effect(&spend, cause).is_ok() {
            let after_site = self
                .stage
                .site
                .as_ref()
                .and_then(|s| s.accounts.get(&into))
                .copied()
                .unwrap_or(before_site);
            after_site.saturating_sub(before_site)
        } else {
            self.stage.bodies.insert(actor, kept.0);
            self.stage.site = kept.1;
            self.stage.legs.truncate(kept.2);
            0
        }
    }
}
