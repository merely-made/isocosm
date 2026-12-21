use super::Suggestion;
use crate::{schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Survival,
    Creative,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub sites: BTreeSet<Id>,
    pub things: BTreeMap<Id, u64>,
    pub events: BTreeSet<Key>,
}

pub fn view(sim: &Simulation, critter: Id, mode: Mode) -> View {
    let s = sim.state();
    let bodies = s
        .population
        .groups
        .iter()
        .filter(|(_, g)| !crate::directing::is_participant(&g.entity)
            && (g.entity.alive || g.entity.resident_site().is_some()));
    if mode == Mode::Creative {
        return View {
            sites: s.sites.keys().copied().collect(),
            things: bodies.map(|(f, g)| (*f, g.count)).collect(),
            events: s.events.keys().cloned().collect(),
        };
    }
    let Some(e) = s.population.get(critter) else {
        return View::default();
    };
    let mut v = View::default();
    v.sites.extend(e.resident_site());
    v.sites.extend(e.visits.iter().map(|visit| visit.place));
    if let Some(places) = &e.places {
        v.sites.extend(places.experience.iter().flat_map(|life| &life.visits).map(|v| v.place));
    }
    let subject = format!("entity:{critter}");
    let (mut discovered, mut acted) = (BTreeSet::new(), BTreeSet::new());
    for n in s.notes.iter().filter(|n| n.core.subject == subject) {
        match n.core.kind.as_str() {
            "sim:discover" => { discovered.insert(n.core.object.as_str()); },
            "sim:act" => { acted.insert(n.core.object.as_str()); },
            crate::rules::PLACE_NOTE => { v.sites.extend(n.core.object.strip_prefix("site:").and_then(|id| id.parse::<Id>().ok())); },
            _ => {},
        }
    }
    let mut subjects = BTreeSet::new();
    for (key, event) in &s.events {
        let id = event.id.as_str();
        let noted = discovered.contains(id) || (event.place.site().is_none() && acted.contains(id));
        if noted || sim.exposed(critter, e, event) {
            v.events.insert(key.clone());
            v.sites.extend(event.place.site());
            subjects.insert(event.subject);
        }
    }
    for (first, g) in bodies {
        let here = g.entity.colocated(e);
        let told = subjects.range(*first..*first + g.count).next().is_some();
        if here || told {
            v.things.insert(*first, g.count);
        }
    }
    v
}

impl View {
    pub fn shows(&self, id: Id) -> bool {
        let group = self.things.range(..=id).next_back();
        group.is_some_and(|(first, count)| id < first + count)
    }
    pub fn filter(&self, suggestions: Vec<Suggestion>) -> Vec<Suggestion> {
        let shown = |s: &Suggestion| s.target.is_none_or(|t| self.shows(t));
        suggestions.into_iter().filter(shown).collect()
    }
}
