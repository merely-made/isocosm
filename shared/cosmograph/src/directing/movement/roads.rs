use super::*;
use crate::{anatomy, rules::Effect, simulation::Simulation};

#[derive(Debug, Clone)]
pub(crate) struct Roads {
    pub rule: MovementRule,
    pub choices: Vec<Step>,
}

impl Roads {
    pub fn open<'a>(&self, names: impl Iterator<Item = &'a str>) -> Vec<Step> {
        let names: BTreeSet<_> = names.collect();
        self.choices
            .iter()
            .filter(|s| match &s.to {
                To::Stay => true,
                To::Road { process, .. } => names.contains(process.as_str()),
                To::Cell(_) => false,
            })
            .cloned()
            .collect()
    }

    pub fn sample(
        &self,
        steps: &[Step],
        settings: &Settings,
        seed: u64,
        start: Id,
        pace: u64,
        count: u64,
        tick: Tick,
        key: u64,
    ) -> BTreeMap<To, u64> {
        let mut by_step = BTreeMap::new();
        let taken = u64::from(settings.sample).min(count);
        for k in 0..taken {
            let index = ((u128::from(k) * u128::from(count) / u128::from(taken)) + u128::from(key))
                % u128::from(count);
            let id = start + index as u64 * pace;
            if let Some(chosen) = self.rule.choose(seed, id, tick, steps) {
                *by_step.entry(chosen.to.clone()).or_default() += 1;
            }
        }
        let mut carry = key % taken.max(1);
        for n in by_step.values_mut() {
            let share = u128::from(*n) * u128::from(count) + u128::from(carry);
            *n = (share / u128::from(taken)) as u64;
            carry = (share % u128::from(taken)) as u64;
        }
        by_step
    }
}

fn level(value: u64) -> i16 {
    value.min(UNIT as u64) as i16
}

fn difference(a: u64, b: u64) -> i16 {
    (i128::from(a) - i128::from(b)).clamp(-i128::from(UNIT), i128::from(UNIT)) as i16
}

impl Simulation {
    pub fn scoped_movement(
        &self,
        lineage: &str,
        subclade: Option<&crate::schema::Subclade>,
    ) -> Option<&MovementRule> {
        let line = self.state.lineages.get(lineage)?;
        line.registry
            .as_deref()
            .and_then(|r| r.local(subclade))
            .and_then(|l| l.behavior.movement.as_ref())
            .or(line.movement.as_ref())
    }

    pub fn movement_rule(&self, actor: Id) -> Option<MovementRule> {
        let body = self.body_at_start(actor)?;
        let rule = body
            .movement
            .as_ref()
            .map(|m| &m.rule)
            .or_else(|| self.scoped_movement(&body.lineage, body.branch()))?;
        let size = self.genesis.rules.directing_ref().policy.expression;
        Some(match body.drawn {
            Some(seed) => rule.varied(seed, size),
            None => rule.clone(),
        })
    }

    pub(crate) fn movement_roads(&self, actor: Id) -> Option<Roads> {
        self.genesis.rules.directing.as_ref()?.movement.as_ref()?;
        let rule = self.movement_rule(actor)?;
        let body = self.body_at_start(actor)?;
        let here = body.resident_site()?;
        let site = self.site_at_start(here)?;
        let rules = &self.genesis.rules;
        let mut destinations = vec![To::Stay];
        for p in rules
            .processes
            .values()
            .filter(|p| super::super::choice::movement_only(p))
        {
            for end in super::super::choice::destinations(p, site) {
                if self.site_at_start(end).is_some() {
                    destinations.push(To::Road {
                        process: p.id.clone(),
                        site: end,
                    });
                }
            }
        }
        destinations.sort();
        destinations.dedup();
        if rule.hidden.is_empty() && rule.direct.iter().all(|&weight| weight == 0) {
            return Some(Roads { rule, choices: destinations.into_iter().map(Step::new).collect() });
        }
        let (_, pressing) = self.choice_minded(actor);
        let offered = self.elsewhere(actor, here, &pressing);
        let sees = self.sense_reach(actor) > 0;
        let smells = self.smell_radius(actor) > 0;
        let fixes = body
            .living()
            .any(|(_, p)| p.cells.get("function:fix").copied().unwrap_or(0) != 0);
        let own = anatomy::own(rules, &body.lineage);
        let reserves = own
            .reserve
            .as_ref()
            .or(own.tissue.as_ref())
            .map(|k| anatomy::held(body, rules, k));
        let previous = body.visits.last().map(|v| v.place);
        let kin = BTreeSet::from([body.lineage.clone()]);
        let rivals: BTreeSet<Key> = self
            .state
            .lineages
            .iter()
            .filter(|(key, l)| {
                **key != body.lineage
                    && l.kingdom != "kingdom:world"
                    && l.kingdom != "kingdom:participant"
            })
            .map(|(key, _)| key.clone())
            .collect();
        let here_kin = self.members_at(here, &kin).saturating_sub(1);
        let here_rivals = self.members_at(here, &rivals);
        let food = |at| {
            rules
                .processes
                .values()
                .filter(|p| p.effects.iter().any(|e| matches!(e, Effect::Eat { .. })))
                .filter_map(|p| {
                    p.feeding_part(body)
                        .ok()
                        .and_then(|_| self.edible_at(actor, &p.id, at).ok())
                })
                .max()
        };
        let here_food = food(here);
        let mut choices = Vec::with_capacity(destinations.len());
        for to in destinations {
            let end = match to {
                To::Stay => here,
                To::Road { site, .. } => site,
                To::Cell(_) => continue,
            };
            let contact = end == here;
            let mut step = Step::new(to).read(Input::Crowding, level(here_kin + here_rivals));
            if let Some(n) = reserves {
                step = step.read(Input::Reserve, level(n));
            }
            if let Some(last) = previous {
                step = step
                    .read(Input::Back, i16::from(last == end && !contact))
                    .read(Input::Ahead, i16::from(last != end && !contact));
            }
            if sees || contact {
                let count = if contact {
                    here_kin
                } else {
                    self.members_at(end, &kin)
                };
                let other = if contact {
                    here_rivals
                } else {
                    self.members_at(end, &rivals)
                };
                step = step
                    .read(Input::Kin, difference(count, here_kin))
                    .read(Input::Rivals, level(other))
                    .read(Input::RivalSlope, difference(other, here_rivals));
            }
            if sees {
                step = step.read(
                    Input::Need,
                    level(offered.get(&end).map_or(0, |v| v.len() as u64)),
                );
            }
            if (fixes || sees)
                && let Some(dst) = self.site_at_start(end)
            {
                for (key, input) in [("sim:energy", Input::Light), ("world:soil", Input::Soil)] {
                    let at = |s: &crate::schema::Site| s.accounts.get(key).copied().unwrap_or(0);
                    step = step.read(input, difference(at(dst), at(site)));
                }
            }
            if let Some(local) = here_food
                && (contact || smells || sees)
                && let Some(there) = if contact { Some(local) } else { food(end) }
            {
                step = step.read(Input::Food, level(there));
                if smells {
                    step = step.read(Input::FoodSlope, difference(there, local));
                }
            }
            choices.push(step);
        }
        Some(Roads { rule, choices })
    }
}
