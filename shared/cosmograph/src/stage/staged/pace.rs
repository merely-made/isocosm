use super::*;

impl Staged<'_> {
    pub(super) fn paced_move(&mut self, to: Id, via: Option<u8>, name: &str, cause: &str) -> Result<()> {
        let sim = self.sim;
        if sim.state.movement.immediate() { return Err("paced travel requires native journeys".into()); }
        let actor = &self.stage.bodies[&self.stage.actor];
        if actor.resident_site() != Some(self.stage.place) {
            return Err("movement actor has no resident site".into());
        }
        let site = sim.site_at_start(self.stage.place).ok_or("departure site absent")?;
        let route = crate::journey::route_for(actor, site, to, via).ok_or("no route to destination")?;
        let profile = sim.genesis.rules.pace_profiles.get(name).ok_or("unknown pace profile")?;
        let journey = crate::journey::departure(actor, site, to, via, sim.state.tick,
            profile.duration(route.travel)?, sim.state.movement.routed())?;
        for cost in &profile.costs {
            let mut held = 0u128;
            for key in &cost.from {
                held = held.checked_add(u128::from(Parties::held(self, Binding::Actor, key)?))
                    .ok_or("pace source balances overflow")?;
            }
            if held < u128::from(cost.amount) { return Err("insufficient stocks for authored pace".into()); }
            self.effect(&cost.effect(), cause)?;
        }
        if sim.state.movement.routed() { crate::knowing::routes::Course::depart(self.actor(), route); }
        crate::journey::leave(self.actor(), journey);
        Ok(())
    }
}
