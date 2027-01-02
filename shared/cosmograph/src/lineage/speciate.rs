use crate::{Result, Session, history::Command, schema::*, simulation::Simulation};

pub fn key(name: &str) -> Key {
    format!("lineage:{name}")
}

pub fn speciated_at(session: &Session, lineage: &str) -> Option<Tick> {
    session.entries.iter().find_map(|e| match &e.command {
        Command::Speciate { name, .. } if key(name) == lineage => Some(e.tick),
        _ => None,
    })
}

impl Simulation {
    pub(crate) fn speciate(&mut self, founder: Id, name: &str) -> Result<Key> {
        let made = key(name);
        if name.is_empty() || self.state.lineages.contains_key(&made) {
            return Err(format!("{made} cannot be founded"));
        }
        let e = self
            .state
            .population
            .get(founder)
            .ok_or("unknown founder")?;
        if !e.alive {
            return Err("only a living founder splits a line".into());
        }
        let parent = e.lineage.clone();
        let line = self
            .state
            .lineages
            .get(&parent)
            .filter(|l| l.kingdom != "kingdom:world")
            .ok_or("the founder's line cannot split")?;
        let own = self.vitals_of(founder).and_then(|v| v.own.clone());
        let mut fork = Lineage {
            parent: Some(parent),
            genome: own.or_else(|| line.genome.clone()),
            ..line.clone()
        };
        match self.genesis.rules.directing().regard {
            Some(r) => fork.regard.values_mut().for_each(|v| *v = *v * i64::from(r.heritable) / 1000),
            None => {
                fork.regard.clear();
                fork.ate.clear();
            },
        }
        if self.genesis.rules.inherited_variation != 0
            && let Some(development) = &mut fork.development
            && development.recipe.tagmata.len() == e.soma.len()
            && development.grammar.as_ref().is_some_and(|grammar| {
                grammar.rules.iter().all(|rule| matches!(rule, crate::rules::Rule::Repeat { .. }))
            })
        {
            for (region, &segments) in development.recipe.tagmata.iter_mut().zip(&e.soma) {
                region.segments = segments;
            }
            development.grammar = Some(crate::inherit::grammar(&development.recipe));
            crate::validation::development(
                &self.genesis.rules,
                &std::collections::BTreeMap::from([(made.clone(), fork.clone())]),
            )?;
        }
        let cohort = self.state.population.lift_shared(founder)?;
        cohort.entity_mut().lineage = made.clone();
        if let Some(vitals) = &mut cohort.vitals {
            vitals.own = None;
        }
        self.state.lineages.insert(made.clone(), fork);
        Ok(made)
    }
}
