use crate::{
    Session,
    history::Command,
    rules::Development,
    schema::{Key, Tick},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub lineage: Key,
    pub tick: Tick,
    pub development: Development,
    pub digest: String,
}

pub fn program(session: &Session, lineage: &str) -> Vec<Revision> {
    let mut line = super::tree::ancestry(&session.sim.state().lineages, lineage);
    line.reverse();
    let mut at = 0;
    let mut out = vec![];
    for entry in &session.entries {
        match &entry.command {
            Command::Speciate { name, .. } => {
                let made = super::speciate::key(name);
                if let Some(j) = line.iter().position(|k| *k == made) {
                    at = at.max(j);
                }
            },
            Command::Revise {
                lineage: by,
                development,
            } if line.get(at) == Some(by) => out.push(Revision {
                lineage: by.clone(),
                tick: entry.tick,
                development: development.clone(),
                digest: crate::digest(&(by, development)),
            }),
            _ => {},
        }
    }
    out
}

pub fn digest(revisions: &[Revision]) -> Option<String> {
    let all: Vec<&str> = revisions.iter().map(|r| r.digest.as_str()).collect();
    (!all.is_empty()).then(|| crate::digest(&all))
}
