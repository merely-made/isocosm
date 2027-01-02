use crate::{
    Result,
    flows::{Holder, Leg, MadeBy},
    meaning::mass,
    reach::Reach,
    schedule::{Demands, Shares, fits, merge, merge_site},
    schema::*,
    simulation::Simulation,
};
use std::{collections::BTreeMap, sync::Arc};

mod staged;
mod continuity;
mod publication;
mod goals;
mod graft;
mod institutions;
mod ecology;
#[cfg(test)]
mod tests;

pub(crate) use staged::Staged;

pub(crate) struct Stage {
    pub(crate) process: Key,
    pub(crate) effect_at: Vec<usize>,
    pub(crate) action: Key,
    pub(crate) scheduled: bool,
    pub(crate) cohort_birth: bool,
    hazard_hit: bool,
    hazard_death: bool,
    ecology_credits: Vec<crate::ecology::Credit>,
    ecology_debits: BTreeMap<(Holder, Key), u128>,
    pub(crate) birth_places: Vec<crate::spatial::BirthMark>,
    pub(crate) severed: Vec<(Id, crate::hunks::Laid)>,
    pub(crate) terrain: Option<crate::operations::StagedTerrain>,
    pub(crate) step: Option<crate::spatial::StagedStep>,
    pub(crate) travel: Option<(Id, crate::spatial::foraging::Travel)>,
    pub(crate) direction: Option<crate::spread::Direction>,
    project_decision: Option<crate::projects::DecisionStamp>,
    institution_decision: Option<crate::institutions::DecisionStamp>,
    institution_producer: Option<crate::institutions::BodyWrite>,
    project_debit: Option<(crate::projects::StockSource, Key, u64)>,
    projects: crate::projects::Writes,
    actor: Id,
    target: Option<Id>,
    place: Id,
    part: Option<PartId>,
    pub(crate) intake: Option<PartId>,
    pub(crate) port_feeding: Option<crate::rules::PortFeeding>,
    graft: Option<crate::graft::Record>,
    count: u64,
    bodies: BTreeMap<Id, Arc<Entity>>,
    site: Option<Site>,
    births: Vec<Entity>,
    parents: Vec<Id>,
    made: bool,
    split: bool,
    felt: Vec<crate::genome::Felt>,
    family: Vec<continuity::Birth>,
    paid_base: Option<Arc<Entity>>,
    lessons: Vec<(Key, Key, Key)>,
    relations: Vec<(Relation, bool)>,
    notes: Vec<Note>,
    polities: Vec<(Id, Polity)>,
    marks: Vec<(Key, i64)>,
    highs: BTreeMap<Key, i64>,
    event: Option<(Event, Reach)>,
    legs: Vec<Leg>,
    harms: Vec<crate::flows::Harm>,
    pub(crate) routed: Vec<crate::flows::Routed>,
    act: u64,
    pub(crate) demands: Option<Demands>,
    pub(crate) shares: Option<Shares>,
    pub(crate) kept: BTreeMap<Key, i64>,
    pub(crate) caps: BTreeMap<Id, crate::anatomy::Caps>,
    pub(crate) bitten: Option<PartId>,
}

impl Simulation {
    pub(crate) fn stage(
        &self,
        (actor, target): (Id, Option<Id>),
        place: Id,
        part: Option<PartId>,
        count: u64,
        act: u64,
    ) -> Result<Stage> {
        debug_assert!(count == 1 || target.is_none());
        let mut bodies = BTreeMap::new();
        let body = self.body_shared_at_start(actor).ok_or("unknown entity")?;
        let paid_base = self.genesis.rules.continuity.as_ref().filter(|r| r.work)
            .map(|_| {
                let live = self.state.population.get_shared(actor).expect("the actor is live");
                Arc::clone(if live.work != body.work { live } else { body })
            });
        bodies.insert(actor, Arc::clone(paid_base.as_ref().unwrap_or(body)));
        if let Some(target) = target {
            let body = self.body_shared_at_start(target).ok_or("unknown entity")?;
            bodies.entry(target).or_insert_with(|| Arc::clone(body));
        }
        Ok(Stage {
            process: String::new(),
            effect_at: Vec::new(),
            action: String::new(),
            scheduled: false,
            cohort_birth: false,
            hazard_hit: false,
            hazard_death: false,
            ecology_credits: Vec::new(),
            ecology_debits: BTreeMap::new(),
            birth_places: Vec::new(),
            severed: Vec::new(),
            terrain: None,
            step: None,
            travel: None,
            direction: None,
            project_decision: None,
            institution_decision: None,
            institution_producer: None,
            project_debit: None,
            projects: crate::projects::Writes::default(),
            actor,
            target,
            place,
            part,
            intake: None,
            port_feeding: None,
            graft: None,
            count,
            bodies,
            site: None,
            births: vec![],
            parents: vec![],
            made: false,
            split: false,
            felt: vec![],
            family: vec![],
            paid_base,
            lessons: vec![],
            relations: vec![],
            notes: vec![],
            polities: vec![],
            marks: vec![],
            highs: BTreeMap::new(),
            event: None,
            legs: vec![],
            harms: vec![],
            routed: vec![],
            act,
            demands: None,
            shares: None,
            kept: BTreeMap::new(),
            caps: BTreeMap::new(),
            bitten: None,
        })
    }

    pub(crate) fn fits(&self, stage: &Stage) -> bool {
        if stage.institution_producer.as_ref().is_some_and(|input|!input.fits(self)) {return false;}
        if !stage.projects.fits(&self.state.projects) { return false; }
        if stage.project_decision.as_ref().is_some_and(|stamp|
            self.project_decision_ready(stamp.decision.actor,Some(stamp.decision.worker)).is_err()) { return false; }
        if stage.institution_decision.as_ref().is_some_and(|stamp|
            self.institution_decision_ready(stamp.decision.actor,stamp.decision.target).is_err()) { return false; }
        if self.genesis.rules.continuity.as_ref().is_some_and(|r| r.work)
            && !self.work_fits(stage) { return false; }
        let Some(frame) = &self.frame else {
            return true;
        };
        let bodies = stage.bodies.iter().all(|(id, body)| {
            if !frame.changed(Holder::Entity(*id)) {
                return true;
            }
            let base = stage.paid_before(*id).map(Arc::as_ref)
                .unwrap_or_else(|| frame.body(*id).expect("a changed body was kept"));
            let live = self.state.population.get(*id).expect("staged bodies exist");
            let part = |id: &PartId| {
                if base.parts.contains_key(id) && !live.parts.contains_key(id) {
                    return body.parts.get(id) == base.parts.get(id);
                }
                let matter = |e: &Entity| {
                    e.parts
                        .get(id)
                        .map(|p| p.matter.clone())
                        .unwrap_or_default()
                };
                fits(&matter(live), &matter(base), &matter(body))
            };
            let same = |a: &Ledger, b: &Ledger| {
                let held = |l: &Ledger| l.values().filter(|v| **v > 0).count();
                held(a) == held(b) && a.iter().all(|(k, v)| b.get(k).copied().unwrap_or(0) == *v)
            };
            let removed = base
                .parts
                .iter()
                .filter(|(id, _)| !body.parts.contains_key(*id))
                .all(|(id, was)| {
                    live.parts
                        .get(id)
                        .is_some_and(|now| same(&now.matter, &was.matter))
                });
            let doc = live.body == base.body || body.body == base.body;
            fits(&live.accounts, &base.accounts, &body.accounts)
                && body.parts.keys().all(part)
                && removed
                && doc
        });
        let site = stage.site.as_ref().is_none_or(|site| {
            let Some(base) = frame.site(stage.place) else {
                return true;
            };
            let live = &self.state.sites[&stage.place];
            fits(&live.accounts, &base.accounts, &site.accounts)
        });
        bodies && site
    }

    pub(crate) fn extend_exchange(&self, stage: &mut Stage) -> Result<()> {
        let Some(site) = &mut stage.site else { return Ok(()) };
        let base = self.site_at_start(stage.place).ok_or("missing shared exchange site")?;
        let extend = |was: i128, next: i128| (next - was).checked_mul(i128::from(stage.count))
            .and_then(|amount| was.checked_add(amount)).ok_or("shared exchange overflow");
        for (key, value) in &mut site.accounts {
            let was = base.accounts.get(key).copied().unwrap_or(0);
            *value = u64::try_from(extend(was.into(), (*value).into())?).map_err(|_| "shared exchange exceeds stock")?;
        }
        if base.accounts.iter().any(|(key, &value)| value != 0 && !site.accounts.contains_key(key)) {
            return Err("shared exchange exhausted stock".into());
        }
        for (key, value) in &mut site.conditions {
            let was = base.conditions.get(key).copied().unwrap_or(0);
            *value = i64::try_from(extend(was.into(), (*value).into())?).map_err(|_| "shared condition overflow")?;
        }
        Ok(())
    }

    pub(crate) fn moves_matter(&self, stage: &Stage) -> bool {
        let weigh = |e: &Entity| mass(&crate::anatomy::books(e), &self.genesis.rules);
        let (mut before, mut after) = (0u128, 0u128);
        for (id, body) in &stage.bodies {
            let weight = u128::from(if *id == stage.actor { stage.count } else { 1 });
            let was = stage.paid_before(*id).map(Arc::as_ref)
                .or_else(|| self.body_at_start(*id)).expect("staged bodies exist");
            before += weigh(was) * weight;
            after += weigh(body) * weight;
        }
        if let Some(site) = &stage.site {
            let was = self.site_at_start(stage.place).expect("staged sites exist");
            before += mass(&was.accounts, &self.genesis.rules);
            after += mass(&site.accounts, &self.genesis.rules);
        }
        after += stage.births.iter().map(weigh).sum::<u128>();
        let held = |p: &crate::projects::Project| mass(&p.reserved, &self.genesis.rules)
            + mass(&p.construction, &self.genesis.rules);
        before += stage.projects.before.values().filter_map(|p| p.as_ref()).map(held).sum::<u128>();
        after += stage.projects.records.values().map(held).sum::<u128>();
        !crate::operations::balanced(&stage.terrain, before, after)
    }

    pub(crate) fn stage_event(&self, stage: &mut Stage, event: Event) -> Result<()> {
        let mut reach = Reach::default();
        reach.seed(&event, self)?;
        let (actor, id) = (stage.actor, event.id.clone());
        let mut staged = Staged { sim: self, stage };
        staged.add_note(actor, id.clone(), "sim:act", String::new(), None, id)?;
        stage.event = Some((event, reach));
        Ok(())
    }

    fn reaches(&self, stage: &Stage) -> Vec<Id> {
        let groups = &self.state.population.groups;
        let mut firsts = vec![stage.actor];
        let mut lifted = |id: Id| {
            if let Some((&first, group)) = groups.range(..=id).next_back() {
                firsts.push(first);
                firsts.push(id);
                if id + 1 < first + group.count {
                    firsts.push(id + 1);
                }
            }
        };
        if stage.count == 1 {
            lifted(stage.actor);
        }
        if let Some(target) = stage.target {
            lifted(target);
        }
        let next = self.state.population.next_id;
        firsts.extend((0..stage.births.len() as u64).map(|k| next + k));
        firsts.sort_unstable();
        firsts.dedup();
        firsts
    }

    pub(crate) fn commit(&mut self, mut stage: Stage, next_action: u64, process: &str) {
        if stage.hazard_hit && process == crate::harm::hazard::ID {
            self.watch.hazard_hits += 1;
            self.watch.hazard_deaths += u64::from(stage.hazard_death);
        }
        self.publish_births(&mut stage);
        let legs = std::mem::take(&mut stage.legs);
        let legs = crate::flows::split(legs, std::mem::take(&mut stage.routed));
        let count = stage.count;
        if let Some(pass) = self.pass.as_mut().and_then(|pass| pass.births.as_mut()) {
            pass.population += stage.births.len() as u64;
            pass.counted |= stage.cohort_birth;
        }
        let place = stage.place;
        let shifted = self.filed.as_ref().is_some_and(|f| stage.site.as_ref().is_some_and(|site| {
            self.site_at_start(place).is_none_or(|was| f.reads_shift(&was.conditions, &site.conditions))
        }));
        let changes: BTreeMap<Id, crate::schedule::Changed> = match &self.filed {
            Some(_) => stage.bodies.iter().filter_map(|(id, body)| {
                let base = self.body_shared_at_start(*id)?;
                (!Arc::ptr_eq(body, base)).then(|| (*id, crate::schedule::Changed::between(base, body)))
            }).collect(),
            None => BTreeMap::new(),
        };
        let reached = if self.targets.is_some() || self.filed.is_some() || self.journal.is_some() || self.journeys.is_some() {
            self.reaches(&stage)
        } else {
            vec![]
        };
        if let Some(pass) = &mut self.pass {
            let population = &self.state.population;
            if stage.count == 1 {
                pass.lifting(population, stage.actor);
            }
            if let Some(target) = stage.target {
                pass.lifting(population, target);
            }
        }
        if let Some(j) = &mut self.journal {
            let s = &self.state;
            j.groups(&s.population, &reached);
            for (lineage, _, _) in &stage.lessons {
                if let Some(line) = s.lineages.get(lineage) { j.lineage(lineage, line); }
            }
            if stage.site.is_some() {
                j.site(stage.place, &s.sites[&stage.place]);
            }
            for (relation, _) in &stage.relations {
                let r = relation;
                if let Some(held) = related(&s.relations, r.subject, &r.kind, r.object) {
                    j.relation(held, true);
                }
                j.relation(relation, s.relations.contains(relation));
            }
            for (id, _) in &stage.polities {
                j.polity(*id);
            }
            if !stage.marks.is_empty() {
                j.record(&s.record);
            }
            if let Some((event, _)) = &stage.event {
                j.event(&event.id);
            }
        }
        let harms = std::mem::take(&mut stage.harms);
        self.write(stage, next_action);
        self.flowed(MadeBy::Process(process.into()), legs, count);
        self.harmed(harms);
        if let Some(t) = &mut self.targets {
            t.touch(&self.state.population, reached.iter().copied());
        }
        if let Some(j) = &mut self.journeys {
            j.touch(&self.state.population, reached.iter().copied());
        }
        if let Some(f) = &mut self.filed {
            let world = crate::schedule::World::of(&self.state, &self.genesis.rules);
            f.touch_changed(&self.state.population, reached, &changes, &world);
            if shifted {
                f.touch_site(&self.state.population, place, &world);
            }
        }
    }

    fn write(&mut self, stage: Stage, next_action: u64) {
        let (bases, site_base) = match &self.frame {
            Some(_) => {
                let bases: Vec<std::sync::Arc<Entity>> = stage
                    .bodies
                    .keys()
                    .map(|id| {
                        stage.paid_before(*id).or_else(|| self.body_shared_at_start(*id))
                            .expect("staged bodies exist")
                            .clone()
                    })
                    .collect();
                let site_base = stage.site.as_ref().map(|_| {
                    let site = self.site_at_start(stage.place);
                    site.expect("staged sites exist").clone()
                });
                (Some(bases), site_base)
            },
            None => (None, None),
        };
        if let (Some(frame), Some(bases)) = (&mut self.frame, &bases) {
            for (id,_) in &stage.polities {frame.keep_polity(*id,self.state.polities.get(id));}
            for (id, base) in stage.bodies.keys().zip(bases) {
                let span = if *id == stage.actor { stage.count } else { 1 };
                frame.keep_body(*id, span, std::sync::Arc::clone(base));
            }
            if let Some(base) = &site_base {
                frame.keep_site(stage.place, base);
            }
            for (id, was) in &stage.projects.before { frame.keep_project(*id, was.as_ref()); }
            for (actor, was) in &stage.projects.binding_before { frame.keep_project_binding(*actor, *was); }
            for (key, was) in &stage.projects.ownership_before { frame.keep_stock_lot(key, was.as_ref()); }
            for (key, was) in &stage.projects.produced_before { frame.keep_produced(key, was.as_ref()); }
        }
        self.project_decision_stamp = stage.project_decision;
        self.institution_decision_stamp = stage.institution_decision;
        let genesis = Arc::clone(&self.genesis);
        let s = &mut self.state;
        if stage.count == 1 {
            s.population.lift_shared(stage.actor).expect("the actor exists");
        }
        if let Some(target) = stage.target {
            s.population.lift_shared(target).expect("the target exists");
        }
        for (k, (id, body)) in stage.bodies.into_iter().enumerate() {
            let group = s.population.groups.get_mut(&id);
            let live = group.expect("staged bodies were lifted");
            if Arc::ptr_eq(&body, &live.entity) {
                continue;
            }
            let gained = crate::strain::gained(&live.entity, &genesis.rules, s.tick);
            let carry = |e: &mut Entity| {
                if let Some(gained) = gained {
                    crate::strain::carry(e, &genesis.rules, gained, s.tick);
                }
            };
            match &bases {
                Some(bases) if Arc::ptr_eq(&body, &bases[k]) => {},
                Some(bases) if live.entity != bases[k] => {
                    merge(live.entity_mut(), &bases[k], Arc::unwrap_or_clone(body));
                    carry(live.entity_mut());
                },
                _ => {
                    let mut body = body;
                    carry(Arc::make_mut(&mut body));
                    live.entity = body;
                },
            }
        }
        if stage.cohort_birth {
            let parent = s.population.groups.get_mut(&stage.actor).expect("staged parent exists");
            crate::lineage::offspring::record(&mut parent.offspring, s.tick);
        }
        let mut felt = stage.felt;
        for (child, parent) in stage.births.into_iter().zip(stage.parents) {
            let first = s.population
                .insert(child, 1)
                .expect("staging reserved the identity");
            let feeling = if stage.split { crate::genome::Feeling::Split(parent) } else { crate::genome::Feeling::Born(parent) };
            felt.push(crate::genome::Felt { first, count: 1, feeling });
            if !stage.made && !stage.split {
                felt.push(crate::genome::Felt { first: parent, count: 1, feeling: crate::genome::Feeling::Spend });
            }
        }
        if let Some(site) = stage.site {
            let live = s.sites.get_mut(&stage.place).expect("staged sites exist");
            match &site_base {
                Some(base) => merge_site(live, base, site),
                None => *live = site,
            }
        }
        for (relation, present) in stage.relations {
            crate::directing::hold(&mut s.relations, relation, present);
        }
        for (lineage, kind, donor) in stage.lessons {
            crate::lineage::draft::learn(
                &mut s.lineages,
                &genesis.rules,
                &lineage,
                &donor,
                &kind,
                s.tick,
            );
        }
        s.polities.extend(stage.polities);
        s.projects.records.extend(stage.projects.records);
        s.projects.bindings.extend(stage.projects.bindings);
        s.projects.ownership.extend(stage.projects.ownership);
        s.projects.produced.extend(stage.projects.produced);
        for (axis, value) in stage.marks {
            s.record.reckon(&[hagiograph::Entry {
                axis,
                value,
                holder: stage.actor,
            }]);
        }
        s.notes.extend(stage.notes);
        if let Some((mut event, reach)) = stage.event {
            event.tick += self.calendar_offset;
            s.reach.arrivals.extend(reach.arrivals);
            s.events.insert(event.id.clone(), event);
        }
        s.next_action = next_action;
        if genesis.rules.genome.is_some() {
            self.felt.extend(felt);
            if self.pass.is_none() {
                self.feel_all();
            }
        }
    }
}
