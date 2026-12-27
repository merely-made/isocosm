mod developed;

use crate::{Result, meaning::credit, rules::AccountKind, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const NAME: &str = "sim:name";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arrival {
    pub lineage: Key,
    pub site: Id,
    pub method: Method,
    #[serde(default)]
    pub accounts: Ledger,
    #[serde(default)]
    pub traits: BTreeSet<Key>,
    #[serde(default)]
    pub skills: BTreeMap<Key, u64>,
    #[serde(default)]
    pub disposition: [i16; 5],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<Key>,
}

impl Simulation {
    pub(crate) fn arrive(&mut self, a: &Arrival) -> Result<Id> {
        let lineage = self.state.lineages.get(&a.lineage).ok_or("an arrival of no lineage")?;
        if !self.genesis.contains_site(a.site) && !self.state.sites.contains_key(&a.site) {
            return Err("an arrival at no site".into());
        }
        let required = u64::from(a.character.is_none()) + u64::from(!self.state.sites.contains_key(&a.site));
        if self.state.population.count().checked_add(required)
            .is_none_or(|n| n > self.genesis.rules.limits.entities) {
            return Err("entity limit".into());
        }
        let mut issued = 0u128;
        for (key, amount) in &a.accounts {
            if let Some(AccountKind::Matter { .. }) = self.genesis.rules.accounts.get(key) {
                issued += u128::from(*amount);
            } else if !self.genesis.rules.accounts.contains_key(key) {
                return Err(format!("{key} is no account"));
            }
        }
        let mut accounts = Ledger::new();
        for (key, amount) in &a.accounts {
            credit(&mut accounts, key, *amount)?;
        }
        let tick = self.state.tick;
        let founder = self.genesis.rules.continuity.as_ref()
            .is_some_and(|r| r.isolation_depth.is_some()) && a.method != Method::Inert;
        let entity = Entity {
            drawn: None,
            lineage: a.lineage.clone(),
            kingdom: lineage.kingdom.clone(),
            scale: "scale:meso".into(),
            provenance: Provenance::Born(a.lineage.clone()),
            method: a.method,
            place: a.site,
            arrived: tick,
            visits: vec![], movement: None,
            journey: None,
            born: tick,
            alive: true,
            body_revision: 1,
            body: None,
            parts: Default::default(),
            traits: a.traits.clone(),
            accounts,
            skills: a.skills.clone(),
            tenets: Default::default(),
            disposition: a.disposition,
            soma: vec![],
            absent: vec![],
            systems: Default::default(),
            varied: vec![],
            patch: None,
            authored: None,
            settled: None,
            spent: None,
            learned: None,
            died: None,
            places: None,
            switched: Vec::new(),
            ancestry: founder.then(|| Ancestry { home: a.site, births: vec![] }),
            work: None,
        };
        let conserved = self.conserved.checked_add(issued).ok_or("matter overflow")?;
        let total = self.issued.checked_add(issued).ok_or("matter overflow")?;
        let id = match &a.character {
            None => {
                self.state.population.next_id.checked_add(1).ok_or("identity exhausted")?;
                self.retain_sites([a.site], conserved)?;
                self.state.population.insert(entity, 1)?
            }
            Some(key) => {
                let (id, held) = self.authored_entity(key).ok_or("no character asserted under that key")?;
                if held.place != crate::directing::PLACELESS || !held.alive {
                    return Err("a character that has already arrived".into());
                }
                let authored = held.authored.clone();
                self.retain_sites([a.site], conserved)?;
                *self.state.population.lift(id)? = Entity { authored, ..entity };
                id
            },
        };
        if founder {
            let local = self.state.lineages.get_mut(&a.lineage)
                .and_then(|line| line.registry.as_mut())
                .and_then(|r| r.local_mut(None)).expect("every lineage has an unassigned scope");
            local.isolation.established.entry(a.site).or_insert(BirthEvent { tick, order: id });
        }
        self.state.roots.insert(id);
        self.issued = total;
        Ok(id)
    }

    pub(crate) fn embody(&mut self, entity: Id, body: isometer_core::BodyDocument) -> Result<()> {
        let e = self.state.population.lift(entity)?;
        if !e.alive {
            return Err("a body for the dead".into());
        }
        let mut parts = BTreeMap::new();
        for part in body.living() {
            let mut p = e.parts.get(&part.id).cloned().unwrap_or_default();
            crate::mosaic::sync(std::sync::Arc::make_mut(&mut p), part.half_extent);
            parts.insert(part.id, p);
        }
        e.body = Some(body);
        e.parts = parts;
        e.body_revision = e.body_revision.saturating_add(1);
        crate::mosaic::ports::seed(e);
        Ok(())
    }

    pub(crate) fn name(&mut self, by: Id, of: Id, name: &str) -> Result<()> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 {
            return Err("a name empty or past 64 characters".into());
        }
        if self.state.population.get(of).is_none() {
            return Err("naming nobody".into());
        }
        self.add_note(by, format!("entity:{of}"), NAME, name.into(), None, format!("name:{of}"))
    }

    pub fn name_of(&self, of: Id) -> Option<&str> {
        let about = format!("entity:{of}");
        let mut named = self.state.notes.iter().rev();
        let given = named.find(|n| n.core.kind == NAME && n.core.object == about);
        let authored = || self.state.population.get(of)?.authored.as_ref().map(|c| c.name.as_str());
        given.map(|n| n.djot.as_str()).or_else(authored)
    }
}
