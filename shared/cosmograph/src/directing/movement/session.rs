use super::*;
use crate::{
    Command, Session,
    schema::Entity,
    simulation::{Genesis, Simulation},
};

impl Genesis {
    pub(crate) fn found_movement(&mut self, settings: Settings) -> Result<()> {
        settings.validate()?;
        let thinking: BTreeSet<_> = self.population.groups.values()
            .filter(|group| group.entity.method == crate::schema::Method::Deliberative)
            .map(|group| group.entity.lineage.as_str())
            .collect();
        for (name, line) in &mut self.lineages {
            if line.decides.is_some() || thinking.contains(name.as_str()) {
                line.movement.get_or_insert_with(|| MovementRule::founded(&settings));
            }
        }
        let directing = self.rules.directing.get_or_insert_with(Default::default);
        directing.movement = Some(settings);
        directing.movement_ties = crate::rules::MovementTies::Seeded;
        Ok(())
    }
}

pub(crate) fn validate(g: &Genesis) -> Result<()> {
    let settings = g.rules.directing.as_ref().and_then(|d| d.movement.as_ref());
    if let Some(s) = settings { s.validate()?; }
    for rule in g.lineages.values().filter_map(|l| l.movement.as_ref()) {
        rule.validate(settings.ok_or("movement needs the world's input list")?)?;
    }
    if g.population
        .groups
        .values()
        .any(|g| g.entity.movement.is_some())
    {
        return Err("a founding cannot claim a member's movement history".into());
    }
    Ok(())
}

impl Simulation {
    pub(crate) fn inherit_movement(&self, child: &mut Entity, id: Id) {
        let Some(d) = self
            .genesis
            .rules
            .directing
            .as_ref()
            .filter(|d| d.movement.is_some())
        else {
            return;
        };
        let inherited = child
            .movement
            .as_ref()
            .map(|m| &m.rule)
            .or_else(|| self.state.lineages.get(&child.lineage)?.movement.as_ref());
        if let Some(rule) = inherited {
            let seed = crate::draw(
                self.genesis.dynamics_seed(),
                "movement:birth",
                &[id, self.state.tick],
            );
            child.movement = Some(Box::new(Inherited {
                rule: rule.varied(seed, d.policy.expression),
                credited: None,
            }));
        }
    }
}

impl Session {
    pub fn movement_record(&self, actor: Id) -> Result<Record> {
        let mut plays = Vec::new();
        for entry in self.entries.iter().rev() {
            match &entry.command {
                Command::Movement {
                    member: Some(id), ..
                } if *id == actor => break,
                Command::AdvanceBirthSpatial { handbacks, .. } if !handbacks.is_empty() => {
                    for demo in Self::driven_steps(&entry.outcome)? {
                        if demo.member == actor {
                            plays.push(demo);
                        }
                    }
                }
                Command::Rhythm(_) => {
                    let report: crate::directing::rhythm::Report =
                        serde_json::from_str(&entry.outcome).map_err(|e| e.to_string())?;
                    if let Some(demo) = report.movement.get(&actor) {
                        plays.push(demo.clone());
                    }
                },
                _ => {},
            }
        }
        plays.reverse();
        Ok(Record { plays })
    }

    pub(crate) fn lesson(&self, actor: Id) -> Result<Option<MovementRule>> {
        let Some(settings) = self
            .sim
            .genesis
            .rules
            .directing
            .as_ref()
            .and_then(|d| d.movement.as_ref())
        else {
            return Ok(None);
        };
        let record = self.movement_record(actor)?;
        if record.plays.is_empty() {
            return Ok(None);
        }
        let body = self
            .sim
            .state
            .population
            .get(actor)
            .ok_or("movement teacher absent")?;
        let parent = body.movement.as_ref().map(|m| &m.rule).or_else(|| {
            self.sim
                .state
                .lineages
                .get(&body.lineage)?
                .movement
                .as_ref()
        });
        let initial = MovementRule::founded(settings);
        record.fit(parent.unwrap_or(&initial), settings).map(Some)
    }

    pub fn fit_movement(&mut self, actor: Id) -> Result<Option<MovementRule>> {
        let Some(rule) = self.lesson(actor)? else {
            return Ok(None);
        };
        let body = self
            .sim
            .state
            .population
            .get(actor)
            .ok_or("missing teacher")?;
        let Source::Demonstrated { digest } = &rule.source else {
            unreachable!()
        };
        self.command(Command::Movement {
            lineage: body.lineage.clone(),
            member: Some(actor),
            rule: rule.clone(),
            record: Some(digest.clone()),
        })?;
        Ok(Some(rule))
    }
}

fn absorb(line: &mut MovementRule, member: &MovementRule, [n, d]: [u32; 2]) {
    let share = |was: i8, now: i8| {
        let delta = (i64::from(now) - i64::from(was)) * i64::from(n) / i64::from(d);
        (i64::from(was) + delta).clamp(-127, 127) as i8
    };
    line.direct.resize(member.direct.len(), 0);
    for (weight, &learned) in line.direct.iter_mut().zip(&member.direct) {
        *weight = share(*weight, learned);
    }
    for unit in &mut line.hidden {
        unit.weights.resize(member.direct.len(), 0);
    }
    for learned in &member.hidden {
        if let Some(unit) = line.hidden.iter_mut().find(|u| {
            u.weights == learned.weights && u.when == learned.when && u.bias == learned.bias
        }) {
            unit.out = share(unit.out, learned.out);
        } else {
            let mut unit = learned.clone();
            unit.out = share(0, unit.out);
            if unit.out != 0 {
                line.hidden.push(unit);
            }
        }
    }
}

pub(crate) fn admit(
    session: &mut Session,
    lineage: &str,
    member: Option<Id>,
    rule: &MovementRule,
    record: Option<&str>,
) -> Result<String> {
    let directing = session
        .sim
        .genesis
        .rules
        .directing
        .as_ref()
        .ok_or("world has no directing")?;
    let settings = directing
        .movement
        .as_ref()
        .ok_or("world has no movement rules")?;
    rule.validate(settings)?;
    let line = session
        .sim
        .state
        .lineages
        .get(lineage)
        .ok_or("unknown lineage")?;
    let mut shared = line.movement.clone();
    match (member, &rule.source, record) {
        (Some(id), Source::Demonstrated { digest }, Some(proof)) => {
            let body = session
                .sim
                .state
                .population
                .get(id)
                .ok_or("missing movement teacher")?;
            if body.lineage != lineage || !body.alive || digest != proof {
                return Err("movement teacher or source disagrees".into());
            }
            let played = session.movement_record(id)?;
            if played.plays.is_empty() || played.digest() != proof {
                return Err("movement demonstration record changed or already credited".into());
            }
            let mut credited = None;
            if let Some(learning) = directing
                .learning
                .filter(|l| l.absorb[0] != 0 && directing.drift)
            {
                let collective = shared.get_or_insert_with(|| MovementRule::founded(settings));
                absorb(collective, rule, learning.absorb);
                collective.validate(settings)?;
                credited = Some(digest.clone());
            }
            let member = session.sim.state.population.lift(id)?;
            member.movement = Some(Box::new(Inherited {
                rule: rule.clone(),
                credited,
            }));
        },
        (None, Source::Edited, None) if session.performance()?.is_none() => {
            shared = Some(rule.clone())
        },
        _ => return Err("movement change is not a recorded lesson or a permitted edit".into()),
    }
    session
        .sim
        .state
        .lineages
        .get_mut(lineage)
        .unwrap()
        .movement = shared;
    session.sim.refresh_attention();
    session.sim.protect_attention();
    Ok("adopted".into())
}
