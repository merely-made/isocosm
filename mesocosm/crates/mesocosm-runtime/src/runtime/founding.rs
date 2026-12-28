use super::*;
use cosmograph_host::founding::Purpose;

use cosmograph::directing::readings::starts::{Home, homes, placed_at};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct LineageStart {
    pub lineage: String,
    pub homes: BTreeMap<Id, Home>,
    pub quick: Option<Id>,
    interim: Interim,
    start: Start,
}

impl LineageStart {
    pub fn prepare(session: Session, start: Start, mode: Mode, pace: Pace) -> Result<Self, String> {
        let (interim, lineage) = Interim::join_lineage(session, start, mode, pace)?;
        let homes = homes(&interim.session.sim, &lineage);
        let quick = interim.first_placed(&lineage)?;
        Ok(Self { lineage, homes, quick, interim, start })
    }

    pub fn projection(session: &Session) -> Result<Self, String> {
        Self::prepare(session.clone(), Start::default(), Mode::Creative, Pace { round: 1, scoring: 6 })
    }

    pub fn residents(&self, site: Id) -> Result<BTreeSet<Id>, String> {
        let home = self.homes.get(&site).ok_or_else(|| format!("{} has no residents at site {site}", self.lineage))?;
        let sim = &self.interim.session.sim;
        if sim.settled_places().contains(&site) {
            return placed_at(sim, &self.lineage, site);
        }
        Ok(home.placed.clone())
    }

    pub fn home_of(&self, member: Id) -> Option<Id> {
        let body = self.interim.session.sim.state().population.get(member)?;
        (body.lineage == self.lineage && body.alive).then(|| body.resident_site()).flatten()
    }

    pub fn quick_play(self, founded: Founded, ticks: u32) -> Result<Runtime, String> {
        let site = self.quick.and_then(|id| self.home_of(id))
            .or_else(|| self.homes.keys().next().copied())
            .or_else(|| self.interim.session.sim.state().sites.keys().next().copied())
            .ok_or("There is no site to follow.")?;
        let focus = self.quick;
        self.open(founded, ticks, site, focus.into_iter().collect(), focus)
    }

    pub fn at_home(self, founded: Founded, ticks: u32, site: Id, member: Option<Id>) -> Result<Runtime, String> {
        let available = self.residents(site)?;
        let focus = member.or_else(|| available.first().copied());
        self.open(founded, ticks, site, focus.into_iter().collect(), focus)
    }

    pub fn deploy(self, founded: Founded, ticks: u32, site: Id, members: BTreeSet<Id>, focus: Id)
        -> Result<Runtime, String> {
        if !members.contains(&focus) {
            return Err("Choose a camera focus from the selected residents.".into());
        }
        self.open(founded, ticks, site, members, Some(focus))
    }

    pub fn play(self, founded: Founded, ticks: u32) -> Result<Runtime, String> {
        let Some(site) = self.start.pick else { return self.quick_play(founded, ticks); };
        if self.homes.contains_key(&site) {
            return self.at_home(founded, ticks, site, None);
        }
        use cosmograph::directing::readings::{Means, sources};
        for from in sources(&self.interim.session.sim, &self.lineage, site)? {
            if from.hops == Some(1) && from.means.iter().any(|m| matches!(m, Means::Walk { .. }))
                && let Some(&id) = self.residents(from.site)?.first()
            {
                return self.deploy(founded, ticks, from.site, [id].into(), id);
            }
        }
        Err(format!("No placed resident can start a journey to site {site}."))
    }

    fn open(mut self, founded: Founded, ticks: u32, site: Id, members: BTreeSet<Id>, focus: Option<Id>)
        -> Result<Runtime, String> {
        if let Some(id) = focus {
            let placed = placed_at(&self.interim.session.sim, &self.lineage, site)?;
            if let Some(missing) = members.difference(&placed).next() {
                return Err(format!("Member {missing} has no stand at site {site}."));
            }
            self.interim.take(id)?;
            frame::deploy(&mut self.interim.session, self.interim.participant, members.iter().copied())?;
            if let Some(to) = self.start.pick.filter(|&to| to != site) {
                use cosmograph::directing::{Aim, Toward};
                self.interim.nudge(Aim::MoveToward, Toward::Site(to), None)?;
            }
            let sim = &self.interim.session.sim;
            for id in &members {
                if !sim.state().spatial_poses.get(id).is_some_and(|p| p.site == site) {
                    return Err(format!("Member {id} could not take its stand at site {site}."));
                }
            }
        }
        let mut runtime = Runtime::play_interim(self.interim, founded, ticks)?;
        if let Some(id) = members.iter().find(|id| !runtime.spatial().members.contains_key(*id)) {
            return Err(format!("Member {id} has no physical placement at site {site}."));
        }
        runtime.with_product(|product, _| {
            let saved = product.spatial.continuation.as_mut().unwrap();
            saved.managed = Some(self.lineage);
            if focus.is_none() {
                saved.phase = crate::continuation::LoopPhase::Watching;
                saved.founding_site = Some(site);
            }
        });
        Ok(runtime)
    }

    pub fn projected_world(&self) -> Founded {
        let mut founded = Founded::from_genesis(self.interim.session.sim.genesis().clone());
        founded.mode = self.interim.mode;
        founded.pace = self.interim.pace;
        founded.start = self.start;
        founded
    }
}

impl Runtime {
    pub fn deployment(&self) -> BTreeSet<Id> {
        self.sim().deployment(self.product().lp.participant)
    }

    pub fn travel_status(&self) -> Option<&'static str> {
        let actor = self.critter()?;
        let sim = self.sim();
        let participant = self.product().lp.participant;
        let n = sim.state().nudges.iter().rev().find(|n| n.participant == participant && n.critter == actor)?;
        if !n.travel_request() || !sim.genesis().rules.directing.as_ref()?.travel_through_decision { return None; }
        Some(match (&n.answer, n.considered) {
            (Some(_), _) => "Travel request acted on",
            (_, Some(_)) => "Travel considered; not taken",
            _ => "Travel awaiting a decision",
        })
    }

    pub fn managed_lineage(&self) -> Option<&str> {
        self.product().spatial.continuation.as_ref()?.managed.as_deref()
    }

    pub fn local_observations(&self) -> String {
        let Some(line) = self.managed_lineage() else { return String::new() };
        let sim = self.sim();
        let counts = |site| {
            let mut known = self.view();
            for (&id, g) in &sim.state().population.groups {
                if g.entity.resident_site() == Some(site) && g.entity.lineage == line {
                    let end = id.saturating_add(g.count);
                    known.things.retain(|&key, _| key < id || key >= end);
                    known.things.insert(id, g.count);
                }
            }
            let n = sim.residents_at(site, &known);
            format!("{} known · {} placed · {} unplaced", n.placed + n.unplaced, n.placed, n.unplaced)
        };
        if let Some(id) = self.critter() {
            let Some(site) = sim.state().population.get(id).and_then(Entity::resident_site) else { return format!("Member {id} traveling"); };
            let danger = if passing::targeted(&self.session(), id) { " · under pursuit" } else { "" };
            return format!("Member {id} · {} food detected{danger} · {}", self.local_food().len(), counts(site));
        }
        if let Some(site) = self.founding_site() {
            return format!("{line} · site {site} · {} · watch or choose another home", counts(site));
        }
        String::new()
    }

    pub fn local_food(&self) -> Vec<Id> {
        let Some(actor) = self.critter() else { return Vec::new() };
        let sim = self.sim();
        let Some(site) = sim.state().population.get(actor).and_then(Entity::resident_site) else {
            return Vec::new();
        };
        sim.placement_food(actor, site).into_keys()
            .filter(|&target| sim.detects_body(actor, target))
            .collect()
    }

    pub fn play_projection(interim: Interim, ticks_per_second: u32) -> Result<Self, String> {
        let mut founded = Founded::from_genesis(interim.session.sim.genesis().clone());
        founded.mode = interim.mode;
        founded.pace = interim.pace;
        Self::play_interim(interim, founded, ticks_per_second)
    }

    pub fn play_interim(mut interim: Interim, founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        let mut game = crate::spatial::Game::default();
        if !game.found_generated(&mut interim.session)? && interim.critter().is_some() {
            return Err("Play needs physical stands for the inhabitants.".into());
        }
        interim.on_collapse = founded.on_collapse;
        let mut runtime = Self::over(interim, founded, ticks_per_second);
        runtime.with_product(|product, world| {
            product.spatial = game;
            product.retain_origin(world);
        });
        Ok(runtime)
    }

    pub fn bench(founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        Self::found_in_core(founded, ticks_per_second, Purpose::Bench, false)
    }

    pub fn bench_placed(mut founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        cosmograph::spatial::embodiment::declare(&mut founded.genesis)?;
        Self::found_in_core(founded, ticks_per_second, Purpose::Bench, true)
    }

    pub fn new(founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        ecology::fresh_offer(&founded)?;
        Self::found_in_core(founded, ticks_per_second, Purpose::Head, false)
    }

    fn found_in_core(
        founded: Founded,
        ticks_per_second: u32,
        purpose: Purpose,
        placed: bool,
    ) -> Result<Self, String> {
        let world = cosmograph_host::founding::found(
            founded.genesis.clone(),
            Execution::Grouped,
            purpose,
            None,
        )?;
        let (mut session, sections) = world.into_parts()?;
        let mut game = crate::spatial::Game::default();
        if placed && !game.found_generated(&mut session)? {
            return Err("placed play needs generator-declared physical templates".into());
        }
        let mut advance = |session: &mut Session| game.advance_clock(session).map(|_| ());
        let mut interim = if placed {
            Interim::begin_using(
                session,
                founded.start,
                founded.mode,
                founded.pace,
                &mut advance,
            )?
        } else {
            Interim::found_session(session, founded.start, founded.mode, founded.pace)?
        };
        interim.on_collapse = founded.on_collapse;
        let mut runtime = Self::over(interim, founded, ticks_per_second);
        for (mode, bytes) in sections {
            runtime.world().put_section(&mode, bytes)?;
        }
        runtime.with_product(|product, world| {
            if placed {
                product.spatial = game;
                product.sync_loop(world);
            } else {
                product.place_members(world);
            }
            product.retain_origin(world);
        });
        Ok(runtime)
    }
}
