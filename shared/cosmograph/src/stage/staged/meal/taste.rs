use super::*;
use crate::{
    genome::{Act, Event, Feeling, Felt, odour, sized},
    mosaic::ports::admission::Cause,
};

fn size(e: &Entity) -> u64 {
    crate::harm::cells(e)
}

impl Staged<'_> {
    pub(super) fn slips(&self, from: Binding) -> Result<bool> {
        let sim = self.sim;
        let Some(g) = &sim.genesis.rules.genome else { return Ok(false) };
        if self.stage.demands.is_some() || from == Binding::Place {
            return Ok(false);
        }
        let prey = sim.bound(self.stage.actor, self.stage.target, from)?;
        let hides = self.stage.bodies.get(&prey).is_some_and(|e| e.alive)
            && sim.vitals_of(prey).is_some_and(|v| v.acting(Act::Still) || v.acting(Act::Dash));
        Ok(hides && crate::draw(sim.genesis.seed, "slip", &[self.stage.act]) % 256 < u64::from(g.slips))
    }

    pub(super) fn savour(&mut self, from: Binding, harms: &bite::Harms) -> Result<()> {
        let sim = self.sim;
        let Some(g) = &sim.genesis.rules.genome else { return Ok(()) };
        if self.stage.demands.is_some() {
            return Ok(());
        }
        let (actor, count) = (self.stage.actor, self.stage.count);
        let mut felt = Vec::new();
        let mut eater = |feeling| felt.push(Felt { first: actor, count, feeling });
        if harms.ate {
            eater(Feeling::Event(Event::Eating));
        }
        for (cause, name, level) in [(Cause::Tough, "fibre", g.tough), (Cause::Flesh, "aged", g.spoiled)] {
            if let (true, Some(id)) = (harms.eater.as_ref().is_some_and(|h| h.2 == cause), g.world_id(name)) {
                eater(Feeling::Gut(id, level));
            }
        }
        if from != Binding::Place {
            let prey = sim.bound(actor, self.stage.target, from)?;
            let body = self.stage.bodies.get(&prey).ok_or("body missing")?;
            let mouth = &self.stage.bodies[&actor];
            let (theirs, mine) = (size(body), size(mouth));
            if let Some(program) = sim.genome_of(prey, body).map(|genome| genome.program(g)) {
                if harms.ate {
                    eater(Feeling::Taste(odour(program.smell, &body.lineage)));
                    program.flesh.iter().for_each(|d| eater(Feeling::Gut(d.id, sized(d.level, theirs, mine))));
                }
                program.skin.iter().for_each(|d| eater(Feeling::Body(d.id, sized(d.level, theirs, mine))));
            }
            if body.alive {
                let mut bitten = |feeling| felt.push(Felt { first: prey, count: 1, feeling });
                [Event::Wounded, Event::Touched, Event::Bitten].into_iter().for_each(|e| bitten(Feeling::Event(e)));
                if let Some(program) = sim.genome_of(actor, mouth).map(|genome| genome.program(g)) {
                    program.bite.iter().for_each(|d| bitten(Feeling::Body(d.id, sized(d.level, mine, theirs))));
                }
            }
        }
        self.stage.felt.extend(felt);
        Ok(())
    }
}
