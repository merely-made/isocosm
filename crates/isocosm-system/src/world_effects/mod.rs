//! World effects (destructible volumes brief §11.2 to §11.4; hunks plan
//! H14): what an edition's spells, actions, items and feats do to matter.
//!
//! Each edition pack holds one `world` record file. It names every record
//! of the pack that edits no matter in `none`, and gives each one that does
//! its effects as templates in edition terms (feet, areas, durations). A
//! template is instantiated against a board's [`Lattice`] and an [`Aim`]
//! into `cosmograph` [`WorldEffect`]s, which the host admits through the
//! edit path GM tools use. A strike's sections are read by the pack's
//! [`SectionRules`] into section hits.
//!
//! Procedures emit by record id: an action's [`crate::TargetSpec`] names
//! one in `world_on_hit`, an effect procedure's definition in `world`, and
//! the resolution or receipt carries the [`Emission`] for the host.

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

/// The kind of record file a pack declares its world effects under.
pub const RECORDS: &str = "world";

/// An area in an edition's terms, in feet (inches where named).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Area {
    /// The target's square, one level high.
    Target,
    /// A sphere (5e) or burst (PF2e) from a grid corner.
    Sphere { radius: u32 },
    /// An upright cylinder standing on its point.
    Cylinder { radius: u32, height: u32 },
    /// A cube from its point, or from the caster's face toward the aim.
    Cube { side: u32 },
    /// A square slab hanging `depth_in` below its point (a frozen surface,
    /// a reshaped square of ground).
    Slab { side: u32, depth_in: u32 },
    /// A cone from the caster toward the aim, by the edition's spread.
    Cone { length: u32 },
    /// A line from the caster toward the aim.
    Line { length: u32, width: u32 },
    /// A wall along the aim's path, or across the aim from its point.
    Wall {
        length: u32,
        height: u32,
        thickness_in: u32,
    },
    /// `count` square panels of `side`, laid end to end as one wall.
    Panels {
        count: u32,
        side: u32,
        thickness_in: u32,
    },
    /// A passage cut from the aim's point away from the caster.
    Passage { width: u32, height: u32, depth: u32 },
    /// The faces of a cube one cell thick, the floor left out when `floor`
    /// is false (a dome stands as its bounding box's faces).
    Shell { side: u32, floor: bool },
    /// A shape the caster draws, no side longer than `side`.
    Drawn { side: u32 },
}

/// Where an area stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    /// At the aim's point (a target or chosen point).
    #[default]
    Point,
    /// On the caster.
    Caster,
}

/// Which way a push goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Away,
    Toward,
    Up,
}

/// Where a carve's matter goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matter {
    /// Into the carver's ledger (digging).
    Carver,
    /// Rubble and dust beside the cut (breaking, disintegrating).
    Heap,
}

/// Which cells a fill takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    AirOnly,
    DisplaceLoose,
    ReplaceSoft,
}

/// One effect template, in the edition's terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "template", rename_all = "snake_case", deny_unknown_fields)]
pub enum Template {
    /// Damage to the sections in the area: the use's rolled damage, or
    /// `fixed` when the record states it.
    Strike {
        area: Area,
        kind: String,
        fixed: Option<u64>,
    },
    /// Flammable matter in the area catches: the fire channel for a tick.
    Ignite { area: Area },
    /// Matter removed.
    Carve { area: Area, matter: Matter },
    /// Matter conjured from the effect's source account; gone at expiry.
    Fill {
        area: Area,
        material: String,
        #[serde(default)]
        mode: Mode,
        lasts_s: Option<u64>,
    },
    /// Matter opened to air, filled back at expiry where still open.
    Open { area: Area, lasts_s: u64 },
    /// Matter moved: the area's ground becomes the caster's drawn shape.
    Shift { area: Area },
    /// A field emitter over the area.
    Emit {
        area: Area,
        channel: String,
        rate: i64,
        lasts_s: Option<u64>,
    },
    /// Fluid poured at the point, in gallons.
    Pour { material: String, gallons: u64 },
    /// Fluid taken from the area, in gallons.
    Drain {
        area: Area,
        material: String,
        gallons: u64,
    },
    /// Loose hunks in the area set moving `feet` a second.
    Push { area: Area, feet: u32, way: Way },
}

/// One effect of a record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    /// The record's mode this belongs to (control water's flood); effects
    /// with none apply under every mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default)]
    pub at: At,
    /// Areas the use may place: the aim's point, then its further points.
    #[serde(default = "one")]
    pub count: u32,
    #[serde(flatten)]
    pub template: Template,
}

fn one() -> u32 {
    1
}

/// A record that edits matter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub effects: Vec<Effect>,
}

/// A pack's world record file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldFile {
    pub version: u32,
    /// Every record that edits no matter.
    pub none: Vec<String>,
    pub sections: SectionRules,
    #[serde(default)]
    pub records: Vec<Record>,
}

/// What an edition procedure emits: the record, and the damage its use
/// rolled for a strike. The host aims and instantiates it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emission {
    pub record: String,
    pub damage: u64,
}

/// Where a use is aimed, on the board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aim {
    /// The caster's or actor's spot.
    pub from: Spot,
    /// The target or chosen point.
    pub to: Spot,
    /// Further points: more areas, more targets, a wall's path.
    pub points: Vec<Spot>,
    /// A shape the caster draws, in site cells.
    pub drawn: Option<Shape>,
    /// The record's mode chosen.
    pub option: Option<String>,
}

/// What instantiation reads besides the aim.
pub struct Instancing<'a> {
    pub edition: Edition,
    pub lattice: Lattice,
    pub clock: Clock,
    /// A pack material name to the world's key and voxel id.
    pub materials: &'a BTreeMap<String, (String, u8)>,
    /// The fluid rule's ledger units in one cell.
    pub units_per_cell: u64,
}

/// One pack's world records.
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
    /// Parses one pack's world files.
    ///
    /// # Errors
    ///
    /// A file that does not parse, a record listed twice or both ways, a
    /// record with no effect, section rules out of order, or a pack with no
    /// world file or more than one.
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

    /// The bundled pack's world records.
    ///
    /// # Errors
    ///
    /// No such bundled pack, or [`Self::from_pack`]'s.
    pub fn bundled(pack: &str) -> Result<Self, String> {
        Self::from_pack(isocosm_campaign::bundled_pack(pack)?)
    }

    /// Whether `id` is classified, either way.
    pub fn classified(&self, id: &str) -> bool {
        self.none.contains(id) || self.records.contains_key(id)
    }

    /// The world effects `emission` makes when aimed at `aim`.
    ///
    /// # Errors
    ///
    /// A record not classified, an option with no effect, a material the
    /// world does not map, a drawn shape missing or too large, or a duration
    /// the world clock cannot hold.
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

    /// [`Self::emit`], each effect with the spot its line of effect runs
    /// from: the caster for a cone, a line or an area standing on the
    /// caster, else the area's own point. A strike's sections are seen
    /// from there.
    ///
    /// # Errors
    ///
    /// As [`Self::emit`].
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

    /// Only a strike emitted under the chosen option can require dice.
    pub fn rolls(&self, id: &str, option: Option<&str>) -> bool {
        self.records.get(id).is_some_and(|r| {
            r.effects
                .iter()
                .filter(|e| e.applies(option))
                .any(|e| matches!(e.template, Template::Strike { fixed: None, .. }))
        })
    }

    /// Every material name `id`'s fills, pours and drains use.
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

    /// Every option a record names.
    pub fn options(&self, id: &str) -> BTreeSet<String> {
        self.records
            .get(id)
            .into_iter()
            .flat_map(|r| r.effects.iter().filter_map(|e| e.option.clone()))
            .collect()
    }
}
