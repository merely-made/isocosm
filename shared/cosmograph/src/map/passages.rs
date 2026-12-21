use crate::{
    rules::{Effect, Query},
    schema::{Key, Tick},
    simulation::Genesis,
};

pub(crate) struct Passage {
    pub name: Key,
    pub origin: Option<Query>,
    pub step: Effect,
    pub period: Tick,
}

impl Genesis {
    pub(crate) fn passages(&mut self) -> Vec<Passage> {
        if self.grid().is_some() {
            return (0..4)
                .map(|side| Passage {
                    name: format!("move:side-{side}"),
                    origin: None,
                    step: Effect::Cross { side },
                    period: 1,
                })
                .collect();
        }
        let mut paths = Vec::new();
        for (&id, site) in &mut self.sites {
            let here = format!("site:{id}");
            site.conditions.insert(here.clone(), 1);
            self.rules.conditions.insert(here.clone());
            for route in &site.routes {
                let parallel = site
                    .routes
                    .iter()
                    .filter(|r| r.to == route.to)
                    .nth(1)
                    .is_some();
                let via = route.border.map(|b| b.side).filter(|_| parallel);
                paths.push(Passage {
                    name: match via {
                        Some(side) => format!("move:{id}-{}-{side}", route.to),
                        None => format!("move:{id}-{}", route.to),
                    },
                    origin: Some(Query::Condition {
                        key: here.clone(),
                        at_least: 1,
                    }),
                    step: Effect::Move {
                        destination: route.to,
                        via,
                    },
                    period: route.travel.max(1),
                });
            }
        }
        paths
    }
}
