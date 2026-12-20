use crate::active_effects::Clock;
use crate::lattice::Edition;
use cosmograph::hunks::WorldEffect;
use isocosm_core::lattice::{Lattice, Spot};
use isometer_space::Shape;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod areas;
mod instantiate;
mod sections;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_catalog;

pub use instantiate::FIRE;
pub use sections::{Scale, SectionRules, SectionStats, Substance, Tier, read_strike};

pub const RECORDS: &str = "world";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Area {
    Target,
    Sphere { radius: u32 },
    Cylinder { radius: u32, height: u32 },
    Cube { side: u32 },
    Slab { side: u32, depth_in: u32 },
    Cone { length: u32 },
    Line { length: u32, width: u32 },
    Wall {
        length: u32,
        height: u32,
        thickness_in: u32,
    },
    Panels {
        count: u32,
        side: u32,
        thickness_in: u32,
    },
    Passage { width: u32, height: u32, depth: u32 },
    Shell { side: u32, floor: bool },
    Drawn { side: u32 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    #[default]
    Point,
    Caster,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Away,
    Toward,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matter {
    Carver,
    Heap,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    AirOnly,
    DisplaceLoose,
    ReplaceSoft,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "template", rename_all = "snake_case", deny_unknown_fields)]
pub enum Template {
    Strike {
        area: Area,
        kind: String,
        fixed: Option<u64>,
    },
    Ignite { area: Area },
    Carve { area: Area, matter: Matter },
    Fill {
        area: Area,
        material: String,
        #[serde(default)]
        mode: Mode,
        lasts_s: Option<u64>,
    },
    Open { area: Area, lasts_s: u64 },
    Shift { area: Area },
    Emit {
        area: Area,
        channel: String,
        rate: i64,
        lasts_s: Option<u64>,
    },
    Pour { material: String, gallons: u64 },
    Drain {
        area: Area,
        material: String,
        gallons: u64,
    },
    Push { area: Area, feet: u32, way: Way },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default)]
    pub at: At,
    #[serde(default = "one")]
    pub count: u32,
    #[serde(flatten)]
    pub template: Template,
}

fn one() -> u32 {
    1
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldFile {
    pub version: u32,
    pub none: Vec<String>,
    pub sections: SectionRules,
    #[serde(default)]
    pub records: Vec<Record>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emission {
    pub record: String,
    pub damage: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aim {
    pub from: Spot,
    pub to: Spot,
    pub points: Vec<Spot>,
    pub drawn: Option<Shape>,
    pub option: Option<String>,
}

pub struct Instancing<'a> {
    pub edition: Edition,
    pub lattice: Lattice,
    pub clock: Clock,
    pub materials: &'a BTreeMap<String, (String, u8)>,
    pub units_per_cell: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldRecords {
    pub pack: String,
    pub none: BTreeSet<String>,
    pub sections: SectionRules,
    pub records: BTreeMap<String, Record>,
}

impl Effect {
    fn applies(&self, option: Option<&str>) -> bool {
        self.option.is_none() || self.option.as_deref() == option
    }
}

impl WorldRecords {
    pub fn from_pack(pack: &isocosm_campaign::EditionPack) -> Result<Self, String> {
        let mut out: Option<Self> = None;
        for (path, text) in pack.record_files(RECORDS) {
            let file: WorldFile =
                toml::from_str(text).map_err(|e| format!("{}/{path}: {e}", pack.id()))?;
            if file.version != 1 {
                return Err(format!("{}/{path}: unsupported world records", pack.id()));
            }
            file.sections.validate()?;
            let mut into = Self {
                pack: pack.id().to_owned(),
                none: BTreeSet::new(),
                sections: file.sections,
                records: BTreeMap::new(),
            };
            for id in file.none {
                if !into.none.insert(id.clone()) {
                    return Err(format!("{id} listed twice"));
                }
            }
            for r in file.records {
                if r.effects.is_empty() || into.none.contains(&r.id) {
                    return Err(format!("{} has no effect, or is also listed as none", r.id));
                }
                if into.records.insert(r.id.clone(), r).is_some() {
                    return Err("a record classified twice".into());
                }
            }
            if out.replace(into).is_some() {
                return Err(format!("{}: more than one world file", pack.id()));
            }
        }
        out.ok_or_else(|| format!("{} declares no world records", pack.id()))
    }

    pub fn bundled(pack: &str) -> Result<Self, String> {
        Self::from_pack(isocosm_campaign::bundled_pack(pack)?)
    }

    pub fn classified(&self, id: &str) -> bool {
        self.none.contains(id) || self.records.contains_key(id)
    }

    pub fn emit(
        &self,
        emission: &Emission,
        aim: &Aim,
        ctx: &Instancing,
    ) -> Result<Vec<WorldEffect>, String> {
        Ok(self
            .emit_from(emission, aim, ctx)?
            .into_iter()
            .map(|(effect, _)| effect)
            .collect())
    }

    pub fn emit_from(
        &self,
        emission: &Emission,
        aim: &Aim,
        ctx: &Instancing,
    ) -> Result<Vec<(WorldEffect, Spot)>, String> {
        if self.none.contains(&emission.record) {
            return Ok(Vec::new());
        }
        let record = self
            .records
            .get(&emission.record)
            .ok_or_else(|| format!("{} is not classified", emission.record))?;
        let mut out = Vec::new();
        for effect in &record.effects {
            if !effect.applies(aim.option.as_deref()) {
                continue;
            }
            out.extend(instantiate::effect(effect, emission.damage, aim, ctx)?);
        }
        if out.is_empty() {
            return Err(format!(
                "{} has no effect under that option",
                emission.record
            ));
        }
        Ok(out)
    }

    pub fn rolls(&self, id: &str, option: Option<&str>) -> bool {
        self.records.get(id).is_some_and(|r| {
            r.effects
                .iter()
                .filter(|e| e.applies(option))
                .any(|e| matches!(e.template, Template::Strike { fixed: None, .. }))
        })
    }

    pub fn materials(&self, id: &str) -> BTreeSet<String> {
        self.records
            .get(id)
            .into_iter()
            .flat_map(|r| r.effects.iter())
            .filter_map(|e| match &e.template {
                Template::Fill { material, .. }
                | Template::Pour { material, .. }
                | Template::Drain { material, .. } => Some(material.clone()),
                _ => None,
            })
            .collect()
    }

    pub fn options(&self, id: &str) -> BTreeSet<String> {
        self.records
            .get(id)
            .into_iter()
            .flat_map(|r| r.effects.iter().filter_map(|e| e.option.clone()))
            .collect()
    }
}
