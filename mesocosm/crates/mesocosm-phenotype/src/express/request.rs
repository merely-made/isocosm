use cosmograph::mosaic::{dims, path};
use cosmograph::process::{Registry, RulesetDigest};
use cosmograph::schema::Entity;
use isometer_core::{Role, classify};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Discovery,
}

impl Trigger {
    pub fn word(self) -> &'static str {
        match self {
            Trigger::Discovery => "discovery",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
    pub id: String,
    pub expressed_by: Vec<String>,
    pub seeding: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TractView {
    pub process: String,
    pub cells: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartView {
    pub part: u32,
    pub role: String,
    pub cells: u32,
    pub free: u32,
    pub cell_mg: u64,
    #[serde(alias = "sites")]
    pub tracts: Vec<TractView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ambient {
    pub name: String,
    pub value: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub trigger: Trigger,
    pub ruleset: RulesetDigest,
    pub revision: u32,
    pub expect: u64,
    pub definitions: Vec<Definition>,
    pub parts: Vec<PartView>,
    pub candidates: Vec<String>,
    pub material_mg: u64,
    pub conditions: Vec<Ambient>,
}

impl Request {
    pub fn frozen(
        registry: &Registry,
        entity: &Entity,
        mut candidates: Vec<String>,
        material_mg: u64,
        mut conditions: Vec<Ambient>,
    ) -> Self {
        candidates.sort();
        conditions.sort_by(|a, b| a.name.cmp(&b.name));
        Self {
            trigger: Trigger::Discovery,
            ruleset: registry.digest(),
            revision: u32::try_from(entity.body_revision).unwrap_or(u32::MAX),
            expect: cosmograph::draw(entity.body_revision, "express", &[]),
            definitions: definitions_of(registry),
            parts: parts_of(entity),
            candidates,
            material_mg,
            conditions,
        }
    }
}

fn definitions_of(registry: &Registry) -> Vec<Definition> {
    registry
        .all()
        .map(|def| Definition {
            id: def.id.qualified(),
            expressed_by: def
                .expressed_by
                .iter()
                .map(|role| role_word(*role))
                .collect(),
            seeding: if def.seeded() { "geometry" } else { "acquired" }.to_owned(),
        })
        .collect()
}

pub(crate) fn qualified(function: &str) -> String {
    format!("mesocosm:{}", function.trim_start_matches("function:"))
}

fn parts_of(entity: &Entity) -> Vec<PartView> {
    let Some(body) = entity.body.as_ref() else {
        return Vec::new();
    };
    entity
        .living()
        .filter_map(|(id, part)| {
            let half = body.part(id)?.half_extent;
            let total = path(dims(half)).len() as u32;
            let held: u32 = part.tracts.iter().map(|t| t.cells.len() as u32).sum();
            let lost = part.lost.len() as u32;
            let tissue: u64 = part.matter.values().sum();
            Some(PartView {
                part: id.0,
                role: role_word(classify(half)),
                cells: total.saturating_sub(lost),
                free: total.saturating_sub(lost).saturating_sub(held),
                cell_mg: tissue / u64::from(total.max(1)),
                tracts: part
                    .tracts
                    .iter()
                    .map(|t| TractView {
                        process: qualified(&t.function),
                        cells: t.cells.len() as u32,
                    })
                    .collect(),
            })
        })
        .collect()
}

pub(crate) fn role_word(role: Role) -> String {
    match role {
        Role::Mass => "mass",
        Role::Limb => "limb",
        Role::Plate => "plate",
        Role::Sensor => "sensor",
    }
    .to_owned()
}
