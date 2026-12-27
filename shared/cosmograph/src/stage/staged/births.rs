use super::*;
use crate::{
    development,
    meaning::births::{self, Lineal},
};

impl Staged<'_> {
    fn spatial_birth(&mut self, child: Id) {
        let mark = crate::spatial::BirthMark {
            action: self.stage.action.clone(), process: self.stage.process.clone(), parent: self.stage.actor,
            child, ordinal: self.stage.birth_places.len() as u64,
            parent_alive: self.sim.body_at_start(self.stage.actor).is_some_and(|p| p.alive),
        };
        self.stage.birth_places.push(mark);
    }
    pub(super) fn fragment_birth(&mut self, parent: Id, child: Id) {
        let mark = crate::spatial::BirthMark {
            action: self.stage.action.clone(), process: crate::harm::FRAGMENT.into(), parent,
            child, ordinal: self.stage.birth_places.len() as u64,
            parent_alive: self.sim.body_at_start(parent).is_some_and(|p| p.alive),
        };
        self.stage.birth_places.push(mark);
    }
    pub(super) fn next_child(&mut self) -> Result<Id> {
        let (sim, born) = (self.sim, self.stage.births.len() as u64);
        let population = sim.pass.as_ref().and_then(|pass| pass.births.as_ref())
            .map_or_else(|| sim.state.population.count(), |pass| pass.population);
        if population.saturating_add(born) >= sim.genesis.rules.limits.entities {
            return Err("population limit".into());
        }
        let id = sim.state.population.next_id.checked_add(born).ok_or("identity exhausted")?;
        id.checked_add(1).ok_or("identity exhausted")?;
        Ok(id)
    }

    pub(super) fn relate(&mut self, id: Id) {
        let actor = self.stage.actor;
        let parent = Relation {
            subject: id,
            object: actor,
            kind: "sim:parent".into(),
            value: 0,
        };
        let young = Relation {
            subject: actor,
            object: id,
            kind: "sim:child".into(),
            value: 0,
        };
        self.stage.relations.extend([(parent, true), (young, true)]);
    }

    pub(super) fn brood(&self, provision: &Ledger, limit: u32) -> u64 {
        if limit <= 1 { return u64::from(limit); }
        let rules = &self.sim.genesis.rules;
        let parent = &self.stage.bodies[&self.stage.actor];
        let requires = rules.processes.get(&self.stage.process).map_or(&[][..], |p| p.requires.as_slice());
        let room = rules.limits.entities.saturating_sub(self.sim.state.population.count())
            .saturating_sub(self.stage.births.len() as u64);
        let mut count = u64::from(limit).min(room);
        for (key, &amount) in provision.iter().filter(|(_, n)| **n > 0) {
            let held = crate::anatomy::held(parent, rules, key);
            let gate = requires.iter().filter_map(|q| match q {
                Query::Account { who: Binding::Actor, key: own, at_least } if key == own => Some(*at_least),
                _ => None,
            }).max().unwrap_or(0).max(amount);
            if held < gate { return 0; }
            count = count.min(1 + (held - gate) / amount);
        }
        for q in requires {
            if let Query::MembersBelow { among, amount } = q {
                let here = |e: &Entity| e.alive && e.resident_site() == Some(self.stage.place)
                    && among.contains(&e.lineage) && !rules.dormant(e);
                let standing: u64 = self.sim.state.population.groups.values().filter(|g| here(&g.entity)).map(|g| g.count).sum();
                let born = self.stage.births.iter().filter(|e| here(e)).count() as u64;
                count = count.min(amount.saturating_sub(standing + born));
            }
        }
        count
    }

    pub(super) fn provisioned_birth(&mut self, provision: &Ledger, scatter: Option<&Key>) -> Result<()> {
        let id = self.next_child()?;
        let tick = self.sim.state.tick;
        let rules = &self.sim.genesis.rules;
        let mut child = self.actor().clone();
        child.accounts.clear();
        if !crate::inherit::rebody_child(self.sim, id, &mut child)? {
            for part in child.parts.values_mut().filter(|p| !p.matter.is_empty() || p.nourishment.is_some()) {
                let part = std::sync::Arc::make_mut(part);
                part.matter.clear();
                part.nourishment = None;
            }
        }
        child.born = tick;
        child.arrived = tick;
        child.places = None;
        child.visits.clear();
        child.skills.clear();
        child.inherit_birth();
        self.sim.inherit_movement(&mut child, id);
        child.authored = None;
        child.learned = crate::directing::inherited(&child.learned, rules, tick);
        let seed = rules.dormancy.as_ref().filter(|d| d.seeds.contains_key(&self.stage.process));
        if let Some(d) = seed {
            child.traits.insert(d.key.clone());
        }
        for (key, value) in provision {
            self.take(Binding::Actor, key, *value)?;
            let given = if crate::anatomy::root_store::allocation(&child, rules, key).is_some() {
                match seed {
                    Some(_) => crate::anatomy::root_store::bank(&mut child, rules, key, *value),
                    None => crate::anatomy::root_store::initialize(&mut child, rules, key, *value),
                }
            } else { crate::anatomy::give(&mut child, rules, key, *value) };
            if let Some(given) = given {
                for (part, amount) in given? {
                    if self.sim.flowing() {
                        self.stage.legs.push(Leg {
                            from: (Holder::Entity(self.stage.actor), key.clone()),
                            to: (Holder::Part(id, part), key.clone()),
                            amount,
                        });
                    }
                }
            } else {
                credit(&mut child.accounts, key, *value)?;
                if self.sim.flowing() && meaning::matter(rules, key) {
                    self.stage.legs.push(Leg {
                        from: (Holder::Entity(self.stage.actor), key.clone()),
                        to: (Holder::Entity(id), key.clone()),
                        amount: *value,
                    });
                }
            }
        }
        if let Some(to) = scatter.and_then(|medium| self.scattered(id, medium)) {
            child.place = to;
            child.patch = None;
        }
        if !self.stage.cohort_birth {
            self.relate(id);
            self.spatial_birth(id);
        }
        self.stage.born(self.stage.actor, child);
        Ok(())
    }

    fn scattered(&self, id: Id, medium: &Key) -> Option<Id> {
        let sim = self.sim;
        let site = sim.body_at_start(self.stage.actor)?.resident_site()?;
        let s = sim.site_at_start(site)?;
        let chance = s.conditions.get(medium).map_or(0, |v| (*v).clamp(0, 100) as u64);
        let seed = sim.genesis.dynamics_seed();
        if s.routes.is_empty() || crate::draw(seed, "scatter", &[id]) % 100 >= chance {
            return None;
        }
        let k = crate::draw(seed, "scatter-route", &[id]) % s.routes.len() as u64;
        Some(s.routes[k as usize].to)
    }

    fn soma(&self, l: &Lineal, id: Id) -> development::Soma {
        let seed = crate::draw(self.sim.genesis.dynamics_seed(), "soma", &[id]);
        development::lineage_soma(&self.sim.genesis.rules, &l.d, seed)
    }

    pub(super) fn bear(&mut self, clutch: bool, young: Option<&Key>) -> Result<()> {
        let rules = &self.sim.genesis.rules;
        let (l, shares) = births::bear(self, rules, clutch)?;
        let tick = self.sim.state.tick;
        for share in shares {
            let id = self.next_child()?;
            let soma = self.soma(&l, id);
            let parent = &*self.actor();
            let (child, given) =
                births::hatch((parent, &l), rules, soma, (clutch, share), (tick, young))?;
            self.relate(id);
            if self.sim.flowing() {
                for (part, n) in given {
                    self.stage.legs.push(Leg {
                        from: (Holder::Entity(self.stage.actor), l.provision.clone()),
                        to: (Holder::Part(id, part), l.tissue.clone()),
                        amount: n,
                    });
                }
            }
            self.spatial_birth(id);
            self.stage.born(self.stage.actor, child);
        }
        Ok(())
    }

    pub(super) fn bud(&mut self, mark: &Key) -> Result<bool> {
        let rules = &self.sim.genesis.rules;
        let b = births::bud(self, rules, mark)?;
        let actor = Holder::Entity(self.stage.actor);
        if b.pour > 0 && self.sim.flowing() {
            let poured = [(b.lineal.tissue.clone(), b.pour)];
            self.stage
                .legs
                .extend(flows::poured(actor, b.taken, poured));
        }
        let Some((bud, (frame, part))) = b.severed else {
            return Ok(false);
        };
        self.guard_owned_severed(&part.matter)?;
        let id = self.next_child()?;
        if self.sim.flowing() {
            for (key, n) in part.matter.iter().filter(|(_, n)| **n > 0) {
                self.stage.legs.push(Leg {
                    from: (Holder::Part(self.stage.actor, bud), key.clone()),
                    to: (Holder::Part(id, PartId(0)), key.clone()),
                    amount: *n,
                });
            }
        }
        let soma = self.soma(&b.lineal, id);
        let tick = self.sim.state.tick;
        let child = births::seedling(
            (self.actor(), &b.lineal),
            rules,
            ((frame, part), mark),
            soma,
            tick,
        );
        self.relate(id);
        self.spatial_birth(id);
        self.stage.born(self.stage.actor, child);
        Ok(true)
    }
}
