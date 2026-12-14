// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The individual runner's parties for the shared effect meanings: the
//! staged bodies and site, a body's own matter routed through its parts.

use super::*;

impl Staged<'_> {
    /// A take or give of a body's own matter, routed through its parts and
    /// logged for the flow record; `None` where the key lives elsewhere.
    fn routed(&mut self, who: Binding, key: &str, amount: u64, give: bool) -> Option<Result<()>> {
        let Some(Holder::Entity(id)) = self.holder(who) else {
            return None;
        };
        let rules = &self.sim.genesis.rules;
        let body = self.stage.bodies.get_mut(&id).map(Arc::make_mut)?;
        let caps = self.stage.caps.get_mut(&id);
        let split = match give {
            true => crate::anatomy::give_within(body, rules, key, amount, caps)?,
            false => crate::anatomy::take_within(body, rules, key, amount, caps)?,
        };
        Some(split.map(|parts| {
            let (body, key) = (id, key.into());
            self.stage.routed.push(flows::Routed {
                body,
                key,
                give,
                parts,
            });
        }))
    }
}

impl Parties for Staged<'_> {
    fn tick(&self) -> crate::schema::Tick {
        self.sim.state.tick
    }
    fn crowd(&self, lineage: &str) -> u32 {
        let place = self.stage.place;
        let groups = self.sim.state.population.groups.values();
        let here = groups.filter(|g| g.entity.alive && g.entity.lineage == lineage && g.entity.place == place);
        u32::try_from(here.map(|g| g.count).sum::<u64>()).unwrap_or(u32::MAX)
    }
    fn lineage_trait(&self, lineage: &str, key: &str) -> bool {
        self.sim
            .state
            .lineages
            .get(lineage)
            .is_some_and(|l| l.traits.contains(key))
    }
    fn kingdom(&self, lineage: &str) -> Key {
        let line = self.sim.state.lineages.get(lineage);
        line.map(|l| l.kingdom.clone()).unwrap_or_default()
    }
    fn effective(&self) -> Result<crate::lineage::continuity::EffectiveDevelopment> {
        let member = &self.stage.bodies[&self.stage.actor];
        let line = self.sim.state.lineages.get(&member.lineage).ok_or("unknown lineage")?;
        crate::lineage::continuity::EffectiveDevelopment::read(line, member)
    }
    fn development(&mut self, lineage: &str) -> Result<crate::rules::Development> {
        let l = self.sim.state.lineages.get(lineage);
        if l.is_some_and(|l| l.registry.is_some()) && self.stage.bodies[&self.stage.actor].lineage == lineage {
            return Ok(self.effective()?.development);
        }
        l.and_then(|l| l.development.clone())
            .ok_or_else(|| format!("{lineage} develops from no recipe"))
    }

    fn held(&mut self, who: Binding, key: &str) -> Result<u64> {
        let rules = &self.sim.genesis.rules;
        match who {
            Binding::Place => Ok(meaning::value(self.ledger(who)?, key)),
            Binding::Part => {
                let (body, id) = self.part()?;
                let part = body.parts.get(&id).ok_or("bound part missing")?;
                Ok(meaning::value(&part.matter, key))
            },
            other => Ok(crate::anatomy::held(self.body(other)?, rules, key)),
        }
    }
    fn reach(&mut self, who: Binding) -> Result<()> {
        if who == Binding::Place {
            let site = self.stage.bodies[&self.stage.actor].resident_site()
                .filter(|site| *site == self.stage.place).and_then(|site| self.sim.state.sites.get(&site));
            return site.map(|_| ()).ok_or_else(|| "site missing".into());
        }
        self.ledger(who).map(|_| ())
    }
    fn upkeep(&self) -> bool { crate::climate::upkeep_of(&self.stage.process).is_some() }
    fn take_parts(&mut self, key: &str, parts: Vec<(crate::schema::PartId, u64)>) -> Result<()> {
        let amount = parts.iter().map(|(_, n)| *n).sum::<u64>();
        self.guard_owned_debit(Binding::Actor, key, amount)?;
        let body = self.stage.actor;
        let e = self.stage.bodies.get_mut(&body).map(Arc::make_mut).ok_or("body missing")?;
        crate::anatomy::take_parts(e, key, &parts, self.stage.caps.get_mut(&body))?;
        self.stage.routed.push(flows::Routed { body, key: key.into(), give: false, parts });
        if self.stage.scheduled && self.sim.ecology_spec(&self.stage.process).is_some() {
            *self.stage.ecology_debits.entry((Holder::Entity(body), key.into())).or_default() += u128::from(amount);
        }
        Ok(())
    }
    fn take(&mut self, who: Binding, key: &str, amount: u64) -> Result<()> {
        self.guard_owned_debit(who,key,amount)?;
        match self.routed(who, key, amount, false) {
            Some(done) => done,
            None => debit(self.ledger(who)?, key, amount),
        }?;
        if self.stage.scheduled && self.sim.ecology_spec(&self.stage.process).is_some() {
            if let Some(holder) = self.holder(who) {
                *self.stage.ecology_debits.entry((holder, key.into())).or_default() += u128::from(amount);
            }
        }
        Ok(())
    }
    fn give(&mut self, who: Binding, key: &str, amount: u64) -> Result<()> {
        let holder = self.holder(who);
        let start = self.stage.routed.len();
        match self.routed(who, key, amount, true) {
            Some(done) => done,
            None => credit(self.ledger(who)?, key, amount),
        }?;
        if amount > 0 && self.stage.scheduled && self.sim.ecology_spec(&self.stage.process).is_some() {
            if let Some(holder) = holder {
                let debit = self.stage.ecology_debits.entry((holder, key.into())).or_default();
                let recycled = (*debit).min(u128::from(amount)) as u64;
                *debit -= u128::from(recycled);
                let parts = self.stage.routed[start..].iter().filter(|row| row.give && row.key == key)
                    .flat_map(|row| row.parts.iter().copied()).collect();
                self.stage.ecology_credits.push(crate::ecology::Credit {
                    holder, account: key.into(), amount, fresh: amount - recycled, parts,
                });
            }
        }
        Ok(())
    }
    fn body(&mut self, who: Binding) -> Result<&mut Entity> {
        let id = self.sim.bound(self.stage.actor, self.stage.target, who)?;
        Ok(self.stage.bodies.get_mut(&id).map(Arc::make_mut).ok_or("body missing")?)
    }
    fn part(&mut self) -> Result<(&mut Entity, PartId)> {
        let part = self.stage.part.ok_or("no part is bound")?;
        Ok((self.actor(), part))
    }
    fn shift(&mut self, key: &str, delta: i64) -> Result<()> {
        meaning::shift(&mut self.site()?.conditions, key, delta, 1)
    }
    fn bitten(&self) -> Option<PartId> {
        self.stage.bitten
    }
    fn bound(&mut self, who: Binding, caps: crate::anatomy::Caps) -> Result<()> {
        let Some(Holder::Entity(id)) = self.holder(who) else {
            return Err(format!("{who:?} has no parts to bound"));
        };
        self.stage.caps.insert(id, caps);
        Ok(())
    }
    fn room(&mut self, who: Binding, key: &str) -> Result<u64> {
        let Some(Holder::Entity(id)) = self.holder(who) else {
            return Err(format!("{who:?} has no parts"));
        };
        let rules = &self.sim.genesis.rules;
        let body = self.stage.bodies.get(&id).ok_or("body missing")?;
        let caps = self.stage.caps.get(&id);
        Ok(crate::anatomy::room_within(body, rules, key, caps))
    }
}
