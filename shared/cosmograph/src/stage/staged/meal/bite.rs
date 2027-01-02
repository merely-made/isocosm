use super::*;
use crate::{
    ecology::Flesh,
    mosaic::ports::admission::{Cause, Eaten, Source},
};

pub(super) type Harmed = (Flesh, Key, Cause);

#[derive(Default)]
pub(super) struct Harms {
    pub eater: Option<Harmed>,
    pub wards: Vec<super::guard::Warded>,
    pub ate: bool,
}

const WOUND_SLOT: u8 = 250;

impl Staged<'_> {
    pub(super) fn remember_bite(&mut self, from: Binding) -> Result<()> {
        use crate::directing::Encounter;
        let rules = &self.sim.genesis.rules;
        if rules.directing_ref().place_memory.is_some() && self.stage.demands.is_none() {
            let place = self.stage.place;
            let tick = self.sim.state.tick;
            self.body(Binding::Actor)?.remember(rules, place, tick, Encounter::Meal);
            self.body(from)?.remember(rules, place, tick, Encounter::Hurt);
        }
        Ok(())
    }

    pub(in crate::stage::staged) fn meal(
        &mut self,
        from: Binding,
        amount: &Amount,
        into: &Key,
        of: &[Key],
        whole: bool,
    ) -> Result<()> {
        if self.slips(from)? {
            return Err("the prey slipped the bite".into());
        }
        let harms = self.eat(from, amount, into, of, whole)?;
        self.savour(from, &harms)?;
        if let Some(harmed) = harms.eater {
            self.hurt_eater(from, harmed)?;
        }
        for warded in harms.wards {
            self.hurt_by_ward(from, warded)?;
        }
        Ok(())
    }

    pub(super) fn untolerated<'k>(
        &mut self,
        from: Binding,
        keys: impl IntoIterator<Item = &'k Key>,
    ) -> Result<Option<Harmed>> {
        let sim = self.sim;
        let rules = &sim.genesis.rules;
        let (true, Some(feeding), Some(id)) = (
            rules.spoilage.is_some() || rules.categories.is_some(),
            self.stage.port_feeding.as_ref(),
            self.stage.intake,
        ) else {
            return Ok(None);
        };
        let intake = feeding.intake(&self.stage.bodies[&self.stage.actor], id)?;
        let Some(port) = crate::mosaic::ports::active(intake) else { return Ok(None) };
        let port = port.with_tolerance_bits(crate::mosaic::ports::ports(&self.stage.bodies[&self.stage.actor]).tolerance_bits());
        let bitten = self.stage.bitten;
        let prey = self.body(from)?;
        let flesh = rules.spoilage.map_or(Flesh::Fresh, |rule| rule.of(prey, sim.state.tick));
        let eaten = Eaten::part(prey, bitten, rules);
        for key in keys {
            let source = Source::of(key, eaten, rules, &sim.state.lineages)?;
            if let Some(cause) = source.harms(port, flesh) {
                return Ok(Some((flesh, source.lineage().to_owned(), cause)));
            }
        }
        Ok(None)
    }

    fn hurt_eater(&mut self, from: Binding, (flesh, lineage, cause): Harmed) -> Result<()> {
        let sim = self.sim;
        let rules = &sim.genesis.rules;
        let cells = match cause {
            _ if rules.genome.is_some() => Some(0),
            Cause::Flesh => rules.spoilage.map(|rule| rule.harm),
            Cause::Tough => rules.categories.map(|rule| rule.harm),
        };
        let Some(cells) = cells.filter(|_| self.stage.demands.is_none()) else {
            return Ok(());
        };
        if crate::harm::cells(self.body(Binding::Actor)?) == 0 {
            return Ok(());
        }
        if cells > 0 {
            self.wound(Binding::Actor, u64::from(cells), WOUND_SLOT)?;
        }
        let prey = sim.bound(self.stage.actor, self.stage.target, from)?;
        self.stage.harms.push(crate::flows::Harm {
            tick: sim.state.tick,
            made_by: self.stage.process.clone(),
            eater: self.stage.actor,
            prey,
            flesh,
            lineage,
            cells,
            tough: cause == Cause::Tough,
            ward: None,
            withheld: 0,
            place: self.stage.place,
        });
        Ok(())
    }

    fn hurt_by_ward(&mut self, from: Binding, warded: super::guard::Warded) -> Result<()> {
        if self.stage.demands.is_some() {
            return Ok(());
        }
        if warded.cells > 0 {
            if crate::harm::cells(self.body(Binding::Actor)?) == 0 {
                return Ok(());
            }
            self.wound(Binding::Actor, u64::from(warded.cells), WOUND_SLOT + warded.ward as u8)?;
        }
        let sim = self.sim;
        let prey = sim.bound(self.stage.actor, self.stage.target, from)?;
        let lineage = self.body(from)?.lineage.clone();
        self.stage.harms.push(crate::flows::Harm {
            tick: sim.state.tick,
            made_by: self.stage.process.clone(),
            eater: self.stage.actor,
            prey,
            flesh: Flesh::Fresh,
            lineage,
            cells: warded.cells,
            tough: false,
            ward: Some(warded.ward),
            withheld: warded.withheld,
            place: self.stage.place,
        });
        Ok(())
    }
}
