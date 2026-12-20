use cosmograph::mosaic::{CellId, dims, path, propose};
use cosmograph::process::{ProcessId, Registry};
use cosmograph::schema::{Entity, Key, PartId};
use serde::{Deserialize, Serialize};

use super::Refused;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expression {
    pub part: u32,
    pub process: String,
    pub cells: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    #[serde(alias = "sites")]
    pub tracts: Vec<Expression>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub parts: Vec<(PartId, Vec<(Key, Vec<CellId>)>)>,
}

impl Allocation {
    pub fn commit(&self, entity: &mut Entity) -> Result<u32, Refused> {
        let body = entity.body.clone().ok_or(Refused::Validator("no body".into()))?;
        let mut parts = entity.parts.clone();
        let mut changed = 0;
        for (id, tracts) in &self.parts {
            let half = body.part(*id).ok_or(Refused::UnknownPart { part: *id })?.half_extent;
            let part = parts.get_mut(id).ok_or(Refused::UnknownPart { part: *id })?;
            changed += propose(std::sync::Arc::make_mut(part), half, tracts).map_err(Refused::Validator)?;
        }
        entity.parts = parts;
        Ok(changed)
    }
}

pub fn lower(
    registry: &Registry,
    entity: &Entity,
    proposal: &Proposal,
) -> Result<Allocation, Refused> {
    let body = entity.body.as_ref().ok_or(Refused::Validator("no body".into()))?;
    let mut named: Vec<PartId> = proposal.tracts.iter().map(|t| PartId(t.part)).collect();
    named.sort_unstable();
    named.dedup();
    let mut parts = Vec::new();
    for id in named {
        let (Some(part), Some(geometry)) = (entity.parts.get(&id), body.part(id)) else {
            return Err(Refused::UnknownPart { part: id });
        };
        let lost = &part.lost;
        let living: Vec<CellId> = path(dims(geometry.half_extent))
            .into_iter()
            .filter(|c| !lost.contains(c))
            .collect();
        let mine = proposal.tracts.iter().filter(|t| t.part == id.0);
        let asked = mine.clone().map(|t| t.cells).fold(0u32, u32::saturating_add);
        if asked as usize > living.len() {
            return Err(Refused::TooMuchTissue {
                part: id,
                asked,
                living: living.len() as u32,
            });
        }
        let mut taken: Vec<CellId> = Vec::new();
        let mut requested: Vec<(Key, Vec<CellId>)> = Vec::new();
        for tract in mine {
            let function = resolve(registry, &tract.process)?;
            let remaining = &living[..living.len() - taken.len()];
            let run = remaining[remaining.len() - tract.cells as usize..].to_vec();
            taken.extend(run.iter().copied());
            match requested.iter_mut().find(|(held, _)| *held == function) {
                Some((_, cells)) => cells.extend(run),
                None => requested.push((function, run)),
            }
        }
        let mut claimed: Vec<(Key, Vec<CellId>)> = part
            .tracts
            .iter()
            .filter_map(|t| {
                let kept: Vec<CellId> =
                    t.cells.iter().copied().filter(|c| !taken.contains(c)).collect();
                (!kept.is_empty()).then(|| (t.function.clone(), kept))
            })
            .collect();
        for (function, run) in requested {
            match claimed.iter_mut().find(|(held, _)| *held == function) {
                Some((_, cells)) => cells.extend(run),
                None => claimed.push((function, run)),
            }
        }
        for (_, cells) in &mut claimed {
            cells.sort_unstable();
            cells.dedup();
        }
        parts.push((id, claimed));
    }
    Ok(Allocation { parts })
}

fn resolve(registry: &Registry, qualified: &str) -> Result<Key, Refused> {
    let unknown = || Refused::UnknownProcess {
        id: qualified.to_owned(),
    };
    let (namespace, name) = qualified.split_once(':').ok_or_else(unknown)?;
    registry
        .get(&ProcessId::new(namespace, name))
        .map(|def| format!("function:{}", def.id.name))
        .ok_or_else(unknown)
}
