use crate::{
    Simulation,
    rules::Effect,
    schema::{EventPlace, Id, Key},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SMELL: [u64; 2] = [4, 16];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Senses {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub smell: BTreeMap<Key, u64>,
}

pub const READINGS: [&str; 10] = [
    "sense:smell",
    "sense:light",
    "sense:soil",
    "sense:crowding",
    "sense:light-share",
    "sense:soil-share",
    "sense:here",
    "sense:downhill",
    "sense:births",
    "sense:deaths",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Animal,
    Plant,
    Territory,
    World,
}

pub fn form(kingdom: &str) -> Option<Form> {
    match kingdom {
        "kingdom:fauna" => Some(Form::Animal),
        "kingdom:flora" => Some(Form::Plant),
        "kingdom:myco" | "kingdom:micro" => Some(Form::Territory),
        "kingdom:world" => Some(Form::World),
        _ => None,
    }
}

const SUN: &str = "sim:energy";
const SOIL: &str = "world:soil";

impl Simulation {
    fn plant_readings(&self, site: Id) -> Option<[u64; 3]> {
        let plants = || -> BTreeSet<Key> {
            self.genesis.lineages.iter()
                .filter(|(_, l)| l.kingdom == "kingdom:flora").map(|(k, _)| k.clone()).collect()
        };
        match self.frame.as_ref() {
            Some(frame) => frame.plant_readings(site, || {
                self.plant_readings_direct(site, &frame.plant_lineages(plants))
            }),
            None => self.plant_readings_direct(site, &plants()),
        }
    }

    pub(crate) fn plant_readings_direct(&self, site: Id, plants: &BTreeSet<Key>) -> Option<[u64; 3]> {
        let place = self.site_at_start(site)?;
        let light = place.accounts.get(SUN).copied().unwrap_or(0);
        let soil = place.accounts.get(SOIL).copied().unwrap_or(0);
        Some([light, soil, self.members_at(site, plants).max(1)])
    }

    pub fn smell_radius(&self, actor: Id) -> u64 {
        let Some(senses) = &self.genesis.rules.senses else { return 0 };
        self.body_at_start(actor)
            .and_then(|b| senses.smell.get(&b.lineage).copied())
            .unwrap_or(0)
    }

    pub fn sensed(&self, actor: Id, reading: &str) -> Option<u64> {
        let site = self.body_at_start(actor)?.resident_site()?;
        self.sensed_at(actor, site, reading)
    }

    pub fn sense_reach(&self, actor: Id) -> u32 {
        let Some(body) = self.body_at_start(actor) else { return 0 };
        u32::from(body.living().any(|(_, p)| p.cells.get("function:sense").copied().unwrap_or(0) > 0))
    }

    pub fn sensed_at(&self, actor: Id, site: Id, reading: &str) -> Option<u64> {
        let senses = self.genesis.rules.senses.as_ref()?;
        let body = self.body_at_start(actor)?;
        if !body.alive {
            return None;
        }
        let form = form(&body.kingdom);
        let fixes = || body.parts.values().any(|p| p.cells.get("function:fix").copied().unwrap_or(0) > 0);
        match (form, reading) {
            (Some(Form::Animal), "sense:smell") => Some(self.smell_radius(actor)),
            (_, "sense:smell") => senses.smell.contains_key(&body.lineage).then(|| self.smell_radius(actor)),
            (_, "sense:light" | "sense:soil" | "sense:crowding" | "sense:light-share" | "sense:soil-share") => {
                if form != Some(Form::Plant) && !fixes() {
                    return None;
                }
                let [light, soil, crowding] = self.plant_readings(site)?;
                match reading {
                    "sense:light" => Some(light),
                    "sense:soil" => Some(soil),
                    "sense:crowding" => Some(crowding),
                    "sense:light-share" => Some(light / crowding),
                    _ => Some(soil / crowding),
                }
            }
            (_, "sense:here" | "sense:downhill") => {
                let here = self.matter_at(site, &body.lineage);
                if reading == "sense:here" {
                    return Some(u64::try_from(here).unwrap_or(u64::MAX));
                }
                let routes = &self.site_at_start(site)?.routes;
                let below: BTreeSet<Id> = routes.iter().map(|r| r.to)
                    .filter(|to| self.matter_at(*to, &body.lineage) < here).collect();
                Some(below.len() as u64)
            }
            (Some(Form::World), "sense:births" | "sense:deaths") => {
                let last = self.state.tick.checked_sub(1)?;
                let effect = |e: &Effect| match reading {
                    "sense:births" => matches!(e, Effect::Birth { .. }),
                    _ => matches!(e, Effect::Death),
                };
                let n = self.state.events.values()
                    .filter(|ev| ev.tick == last && ev.place == EventPlace::Site(site))
                    .filter(|ev| self.genesis.rules.processes.get(&ev.process)
                        .is_some_and(|p| p.commitments.iter().chain(&p.effects).any(effect)))
                    .count();
                Some(n as u64)
            }
            _ => None,
        }
    }
}
