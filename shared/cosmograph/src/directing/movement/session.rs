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
            .or_else(|| self.scoped_movement(&child.lineage, child.branch()));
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
        let parent = body
            .movement
            .as_ref()
            .map(|m| &m.rule)
            .or_else(|| self.sim.scoped_movement(&body.lineage, body.branch()));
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

fn movement_changes(
    before: &MovementRule,
    after: &MovementRule,
) -> BTreeSet<crate::schema::MovementWeight> {
    let mut out = BTreeSet::new();
    let width = before.direct.len().max(after.direct.len());
    for i in 0..width {
        let a = before.direct.get(i).copied().unwrap_or(0);
        let b = after.direct.get(i).copied().unwrap_or(0);
        if a != b {
            out.insert(crate::schema::MovementWeight::Direct(i));
        }
    }
    if before.hidden != after.hidden {
        out.insert(crate::schema::MovementWeight::Hidden);
    }
    out
}

fn apply_shared_movement_edit(
    registry: &mut crate::schema::SubcladeRegistry,
    before: &MovementRule,
    after: &MovementRule,
    settings: &Settings,
) -> Result<()> {
    let edits = movement_changes(before, after);
    for entry in &mut registry.locals {
        let Some(local_rule) = entry.behavior.movement.as_mut() else {
            continue;
        };
        if local_rule.direct.len() < after.direct.len() {
            local_rule.direct.resize(after.direct.len(), 0);
        }
        for edit in edits.difference(&entry.behavior.movement_specialized) {
            match *edit {
                crate::schema::MovementWeight::Direct(i) => {
                    local_rule.direct[i] = after.direct.get(i).copied().unwrap_or(0);
                }
                crate::schema::MovementWeight::Hidden => {
                    local_rule.hidden.clone_from(&after.hidden);
                }
            }
        }
        local_rule.validate(settings)?;
    }
    Ok(())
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
    let has_registry = line.registry.is_some();
    let mut shared = line.movement.clone();
    let mut scoped_absorb: Option<(Option<crate::schema::Subclade>, MovementRule, BTreeSet<crate::schema::MovementWeight>)> = None;
    let mut shared_edit_before: Option<MovementRule> = None;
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
            let subclade = body.branch().cloned();
            let played = session.movement_record(id)?;
            if played.plays.is_empty() || played.digest() != proof {
                return Err("movement demonstration record changed or already credited".into());
            }
            let mut credited = None;
            if let Some(learning) = directing
                .learning
                .filter(|l| l.absorb[0] != 0 && directing.drift)
            {
                if has_registry {
                    let before = session
                        .sim
                        .scoped_movement(lineage, subclade.as_ref())
                        .cloned()
                        .unwrap_or_else(|| MovementRule::founded(settings));
                    let mut next = before.clone();
                    absorb(&mut next, rule, learning.absorb);
                    next.validate(settings)?;
                    let diff = movement_changes(&before, &next);
                    scoped_absorb = Some((subclade, next, diff));
                } else {
                    let collective =
                        shared.get_or_insert_with(|| MovementRule::founded(settings));
                    absorb(collective, rule, learning.absorb);
                    collective.validate(settings)?;
                }
                credited = Some(digest.clone());
            }
            let member = session.sim.state.population.lift(id)?;
            member.movement = Some(Box::new(Inherited {
                rule: rule.clone(),
                credited,
            }));
        },
        (None, Source::Edited, None) if session.performance()?.is_none() => {
            shared_edit_before =
                Some(shared.clone().unwrap_or_else(|| MovementRule::founded(settings)));
            shared = Some(rule.clone());
        },
        _ => return Err("movement change is not a recorded lesson or a permitted edit".into()),
    }
    let line_mut = session
        .sim
        .state
        .lineages
        .get_mut(lineage)
        .unwrap();
    if let Some((subclade, next, diff)) = scoped_absorb
        && let Some(registry) = line_mut.registry.as_mut()
        && let Some(local) = registry.local_mut(subclade.as_ref())
    {
        local.behavior.movement_specialized.extend(diff);
        local.behavior.movement = Some(next);
    }
    if let Some(before) = shared_edit_before
        && let Some(registry) = line_mut.registry.as_mut()
    {
        apply_shared_movement_edit(registry, &before, rule, settings)?;
    }
    line_mut.movement = shared;
    session.sim.refresh_attention();
    session.sim.protect_attention();
    Ok("adopted".into())
}
