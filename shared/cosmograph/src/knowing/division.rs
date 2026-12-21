use super::{CLAIM, CORRECT, NOTE_KINDS, OBSERVE, REPORT, statements, terrain};
use crate::{Result, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

pub const SHARED_MIND: &str = "mind:shared";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Experience {
    pub observer: Id,
    pub until: Tick,
    pub visits: Vec<Visit>,
}

impl Entity {
    pub(crate) fn continue_mind(&mut self, parent: &Self, observer: Id, tick: Tick) {
        self.skills.clone_from(&parent.skills);
        self.learned.clone_from(&parent.learned);
        if let Some(learning) = &mut self.learned {
            learning.pending = None;
        }
        self.places.clone_from(&parent.places);
        let past = Arc::make_mut(self.places.get_or_insert_with(Default::default));
        past.course = None;
        let mut visits = parent.visits.clone();
        if let Some(place) = parent.resident_site() {
            visits.push(Visit {
                place,
                from: parent.arrived,
                until: tick.saturating_add(1),
            });
        }
        past.experience.push(Experience {
            observer,
            until: tick,
            visits,
        });
    }
}

impl Simulation {
    pub(crate) fn divide_mind(
        &self,
        parent: Id,
        body: &Entity,
        id: Id,
        child: &mut Entity,
        pending: &[Note],
    ) -> Result<Vec<Note>> {
        if !child.alive
            || !self
                .state
                .lineages
                .get(&body.lineage)
                .is_some_and(|line| line.traits.contains(SHARED_MIND))
        {
            child.learned = None;
            return Ok(Vec::new());
        }
        child.continue_mind(body, parent, self.state.tick);
        let source = format!("entity:{parent}");
        let held = self.state.notes.iter().chain(pending).filter(|n| {
            n.core.subject == source
                && n.expires.is_none_or(|expiry| expiry > self.state.tick)
                && matches!(
                    n.core.kind.as_str(),
                    "sim:discover"
                        | crate::rules::PLACE_NOTE
                        | statements::HELD
                        | terrain::HELD
                        | OBSERVE
                        | REPORT
                        | CLAIM
                        | CORRECT
                )
        });
        let mut notes = Vec::new();
        let mut refs = BTreeMap::new();
        for n in held {
            self.room(self.state.notes.len() + pending.len() + notes.len())?;
            let cause = format!("memory:{id}:{}", notes.len());
            if NOTE_KINDS.contains(&n.core.kind.as_str()) {
                refs.insert(n.core.cause.clone(), cause.clone());
            }
            let mut next = n.clone();
            next.core.subject = format!("entity:{id}");
            next.core.cause = cause;
            next.extra
                .insert("remembered_from".into(), n.core.cause.clone());
            match n.core.kind.as_str() {
                statements::HELD => {
                    let text = next.extra.get_mut("statement").ok_or("missing statement")?;
                    let mut r: statements::Held =
                        serde_json::from_str(text).map_err(|e| e.to_string())?;
                    r.validate()?;
                    if r.id != n.core.cause || r.holder != parent || r.source.hash != n.core.object
                    {
                        return Err("statement identity changed before division".into());
                    }
                    r.holder = id;
                    r.id = next.core.cause.clone();
                    *text = serde_json::to_string(&r).map_err(|e| e.to_string())?;
                },
                terrain::HELD => {
                    let text = next
                        .extra
                        .get_mut("terrain")
                        .ok_or("missing terrain account")?;
                    let mut r: terrain::Held =
                        serde_json::from_str(text).map_err(|e| e.to_string())?;
                    if r.id != n.core.cause
                        || r.holder != parent
                        || r.hash != n.core.object
                        || r.hash != crate::digest(&r.source)
                    {
                        return Err("terrain identity changed before division".into());
                    }
                    r.holder = id;
                    r.id = next.core.cause.clone();
                    *text = serde_json::to_string(&r).map_err(|e| e.to_string())?;
                },
                _ => {},
            }
            notes.push(next);
        }
        for n in &mut notes {
            if matches!(n.core.kind.as_str(), CLAIM | CORRECT | REPORT) {
                for field in ["claim", "supports"] {
                    if let Some(cited) = n.extra.get_mut(field) {
                        *cited = cited
                            .split(',')
                            .map(|k| refs.get(k).map_or(k, String::as_str))
                            .collect::<Vec<_>>()
                            .join(",");
                    }
                }
            }
        }
        Ok(notes)
    }
}
