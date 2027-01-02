use super::*;
use crate::harm;

impl Staged<'_> {
    pub(super) fn wound(&mut self, who: Binding, cells: u64, slot: u8) -> Result<()> {
        let sim = self.sim;
        if self.body(who)?.resident_site().is_none() { return Err("a wound outside any site".into()); }
        let total = harm::cells(self.body(who)?);
        if total == 0 {
            return Err("a body with no cells to wound".into());
        }
        if self.stage.process == harm::hazard::ID
            && let Some(exposure) = sim.genesis.rules.site_hazards
            && let Some(target) = sim.genesis.rules.processes[harm::hazard::ID].target.as_ref()
        {
            let site = self.stage.place;
            let present = sim.members_at(site, &target.among);
            if !exposure.lands(present, sim.genesis.dynamics_seed(), site, sim.state.tick) {
                return Ok(());
            }
        }
        let at = self.compute(|_, draw, _| draw(total, slot))?;
        let wounded = sim.bound(self.stage.actor, self.stage.target, who)?;
        let sheds = self.stage.process == crate::genome::SHED;
        let e = self.body(who)?;
        let shed = if sheds { harm::least_limb(e) } else { None };
        let part = shed.or_else(|| harm::part_at(e, at)).ok_or("a wound outside the body")?;
        let regrows = sim
            .state
            .lineages
            .get(&e.lineage)
            .is_some_and(|l| l.traits.contains(harm::FRAGMENT));
        let cells = match shed {
            Some(limb) => harm::part_cells(e, limb),
            None => cells,
        };
        let cells = u32::try_from(cells).map_err(|_| "wound exceeds cell range")?;
        let before = crate::anatomy::books(e);
        let laid = sim.laid(wounded, e, part);
        let hit = harm::hurt(&sim.genesis.rules, e, part, cells, sim.state.tick, regrows)?;
        self.stage.hazard_hit = true;
        self.stage.hazard_death |= hit.wounded.died;
        self.guard_owned_body_change(who,&before)?;
        let parent = sim.bound(self.stage.actor, self.stage.target, who)?;
        if !self.stage.process.starts_with("genome:") {
            self.stage.felt.push(crate::genome::Felt {
                first: parent,
                count: 1,
                feeling: crate::genome::Feeling::Event(crate::genome::Event::Wounded),
            });
        }
        self.stage.split |= hit.fragment.is_some();
        for (key, n) in &hit.wounded.spilled {
            credit(&mut self.site()?.accounts, key, *n)?;
        }
        if sim.flowing() {
            self.stage
                .legs
                .extend(harm::spilled_legs(parent, self.stage.place, &hit.wounded));
        }
        if let Some(mut fragment) = hit.fragment {
            let id = self.next_child()?;
            if fragment.child.alive && sim.state.lineages.get(&fragment.child.lineage)
                .is_some_and(|l| l.traits.contains(crate::knowing::SHARED_MIND)) {
                let body = self.body(who)?.clone();
                let memory = sim.divide_mind(parent, &body, id, &mut fragment.child, &self.stage.notes)?;
                self.stage.notes.extend(memory);
            }
            if fragment.child.alive {
                self.stage
                    .relations
                    .extend(harm::parentage(parent, id).map(|r| (r, true)));
            }
            if sim.flowing() {
                self.stage.legs.extend(fragment.legs(parent, id));
            }
            let living = fragment.child.alive;
            self.stage.born(parent, fragment.child);
            if let Some(laid) = laid {
                self.stage.severed.push((id, laid));
            }
            if living && sim.fragments_arrive() {
                self.fragment_birth(parent, id);
            }
        }
        Ok(())
    }

    pub(super) fn rot(&mut self, who: Binding, amount: u64, into: Option<&Key>) -> Result<()> {
        let sim = self.sim;
        if self.body(who)?.resident_site().is_none() { return Err("a corpse outside any site".into()); }
        let before = crate::anatomy::books(self.body(who)?);
        let moved = harm::rot::rot(self.body(who)?, &sim.genesis.rules, amount, sim.state.tick)?;
        self.guard_owned_body_change(who,&before)?;
        harm::rot::deposit(&mut self.site()?.accounts, &moved, into)?;
        if sim.flowing() {
            let entity = sim.bound(self.stage.actor, self.stage.target, who)?;
            self.stage
                .legs
                .extend(harm::rot::legs(entity, self.stage.place, &moved, into));
        }
        Ok(())
    }
}
