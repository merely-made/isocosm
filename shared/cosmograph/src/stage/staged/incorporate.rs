use super::*;
use crate::growth;

impl Staged<'_> {
    pub(super) fn incorporate(&mut self, from: Binding, part: PartId) -> Result<bool> {
        let sim = self.sim;
        let Some(Holder::Entity(prey)) = self.holder(from) else {
            return Ok(false);
        };
        let actor = self.stage.actor;
        if prey == actor {
            return Ok(false);
        }
        let developed = |e: &Entity| {
            let l = sim.state.lineages.get(&e.lineage);
            l.and_then(|l| l.development.clone())
        };
        let bodies = &self.stage.bodies;
        let (eater, donor) = (&bodies[&actor], bodies.get(&prey).ok_or("prey missing")?);
        let (Some(mine), Some(theirs)) = (developed(eater), developed(donor)) else {
            return Ok(false);
        };
        let affinity = sim.genesis.rules.affinity.clone().unwrap_or_default();
        let Some(w) = growth::whole((eater, donor), part, (&mine, &theirs), &affinity) else {
            return Ok(false);
        };
        for (key,amount) in &donor.parts.get(&part).ok_or("bitten part missing")?.matter {
            self.guard_owned_debit(from,key,*amount)?;
        }
        let mut donor = self.stage.bodies.remove(&prey).expect("found above");
        let id = growth::take_whole(self.actor(), Arc::make_mut(&mut donor), part, &w);
        self.stage.bodies.insert(prey, donor);
        let id = id.ok_or("bitten part missing")?;
        if sim.flowing() {
            let moved = self.actor().parts[&id].matter.clone();
            for (key, n) in moved.into_iter().filter(|(_, n)| *n > 0) {
                self.stage.legs.push(Leg {
                    from: (Holder::Part(prey, part), key.clone()),
                    to: (Holder::Part(actor, id), key),
                    amount: n,
                });
            }
        }
        if let Some(kind) = w.kind {
            let eater = self.actor().lineage.clone();
            let donor = self.stage.bodies[&prey].lineage.clone();
            self.stage.lessons.push((eater, kind, donor));
        }
        Ok(true)
    }
}
