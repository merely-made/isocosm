use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use isocosm_campaign::EditionPack;

mod entries;
pub use entries::*;
use crate::active_effects::{Definitions, Edition};
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct Catalog {
    pub records: Records,
    pub effects: Definitions,
    pub books: BTreeMap<String, super::references::Book>,
}

impl Catalog {
    pub fn from_packs(packs: &[&EditionPack]) -> Result<Self, String> {
        if packs.first().and_then(|p| p.edition().system.as_deref()) != Some(PACK) {
            return Err("Ars catalog requires the Ars primary pack".into());
        }
        let records = Records::from_packs(packs)?;
        let effects = Definitions::from_packs(packs.iter().copied())?;
        for spell in &records.spells {
            if let Some(id) = &spell.procedure {
                let effect = effects.get(id).map_err(|error| format!("spell {}: {error}", spell.id))?;
                if effect.edition != Edition::Ars5 || u32::from(effect.level) != spell.level
                    || effect.technique.as_ref() != Some(&spell.technique)
                    || effect.form.as_ref() != Some(&spell.form) {
                    return Err(format!("spell {} disagrees with procedure {id}", spell.id));
                }
            }
        }
        let books = super::references::load(packs)?;
        Ok(Self { records, effects, books })
    }

    pub fn configured(
        packs: &[&EditionPack],
        enabled: &BTreeSet<String>,
        resolutions: &BTreeMap<String, String>,
    ) -> Result<Self, String> {
        let mut catalog = Self::from_packs(packs)?;
        super::policy::Options::from_packs(packs)?.apply(&mut catalog.records, enabled, resolutions)?;
        catalog.records.check()?;
        Ok(catalog)
    }
}

pub const PACK: &str = "ars5";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub characteristic_points: i64,
    pub characteristic_costs: BTreeMap<String, i64>,
    pub native_language_xp: u32,
    pub childhood_xp: u32,
    pub childhood_years: u32,
    pub later_life_xp_per_year: u32,
    pub apprenticeship_years: u32,
    pub apprenticeship_xp: u32,
    pub apprenticeship_spell_levels: u32,
    pub virtue_points_max: u32,
    pub grog_minor_max: u32,
    pub magus_minimums: BTreeMap<String, u32>,
    pub ability_caps: Vec<[u32; 2]>,
    pub magus_ages: Vec<u32>,
    pub grog_ages: Vec<u32>,
    pub affinity_cap_bonus: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Art {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct House {
    pub id: String,
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub benefit: String,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default)]
    pub picks: Vec<Pick>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub title: String,
    pub weight: String,
    pub kind: String,
    #[serde(default)]
    pub flaw: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    pub xp: u32,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub abilities: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trait {
    pub id: String,
    pub name: String,
    pub weight: String,
    pub kind: String,
    pub summary: String,
    #[serde(rename = "for")]
    pub types: Vec<String>,
    #[serde(default)]
    pub automatic: bool,
    #[serde(default)]
    pub opens: Option<String>,
    #[serde(default)]
    pub pool: Option<Pool>,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub repeatable: bool,
    #[serde(default)]
    pub max: Option<usize>,
    #[serde(default)]
    pub refused: Option<String>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub grants: Vec<String>,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub soak: i64,
    #[serde(default)]
    pub confidence: Option<u32>,
    #[serde(default)]
    pub confidence_points: Option<u32>,
    #[serde(default)]
    pub later_life: Option<u32>,
    #[serde(default)]
    pub characteristic_points: i64,
    #[serde(default)]
    pub characteristic_bonus: BTreeMap<String, i64>,
    #[serde(default)]
    pub apprenticeship_xp: i64,
    #[serde(default)]
    pub spell_levels: i64,
    #[serde(default)]
    pub penalty_relief: i64,
    #[serde(default)]
    pub book_bonus: u32,
    #[serde(default)]
    pub teaching_bonus: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ability {
    pub id: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub childhood: bool,
    #[serde(default)]
    pub gift: bool,
    #[serde(default)]
    pub specialties: Vec<String>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spell {
    pub id: String,
    pub name: String,
    pub technique: String,
    pub form: String,
    #[serde(default)]
    pub requisites: Vec<String>,
    pub level: u32,
    #[serde(default)]
    pub general: bool,
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default)]
    pub text: String,
    pub range: String,
    pub duration: String,
    pub target: String,
    #[serde(default)]
    pub ritual: bool,
    pub summary: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub procedure: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Time {
    pub seasons_per_year: u64,
    pub season_names: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub max_sources_per_season: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wounds {
    pub first_band: i64,
    pub order: Vec<String>,
    pub penalties: BTreeMap<String, i64>,
    pub typical_part_share_percent: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fatigue {
    pub levels: Vec<String>,
    pub penalties: Vec<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreationFile {
    version: u32,
    rules: Rules,
    characteristic: Vec<Named>,
    art: Vec<Art>,
    house: Vec<House>,
    virtue: Vec<Trait>,
    flaw: Vec<Trait>,
    ability: Vec<Ability>,
    step: BTreeMap<String, String>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct EquipmentFile {
    version: u32,
    weapon: Vec<Weapon>,
    armor: Vec<Armor>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct TemplateFile {
    version: u32,
    template: Vec<Template>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct CreatureFile {
    version: u32,
    creature: Vec<Creature>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpellFile {
    version: u32,
    spell: Vec<Spell>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayFile {
    version: u32,
    time: Time,
    study: Study,
    wounds: Wounds,
    fatigue: Fatigue,
}

#[derive(Clone, Debug)]
pub struct Records {
    pub rules: Rules,
    pub characteristics: Vec<Named>,
    pub arts: Vec<Art>,
    pub houses: Vec<House>,
    pub virtues: Vec<Trait>,
    pub flaws: Vec<Trait>,
    pub abilities: Vec<Ability>,
    pub spells: Vec<Spell>,
    pub weapons: Vec<Weapon>,
    pub armor: Vec<Armor>,
    pub templates: Vec<Template>,
    pub creatures: Vec<Creature>,
    pub steps: BTreeMap<String, String>,
    pub time: Time,
    pub study: Study,
    pub wounds: Wounds,
    pub fatigue: Fatigue,
}

impl Records {
    pub fn from_packs(packs: &[&EditionPack]) -> Result<Self, String> {
        use super::compose::read;
        let mut records = Self::from_files(read(packs, "creation")?, read(packs, "spells")?, read(packs, "play")?)?;
        let equipment: EquipmentFile = read(packs, "equipment")?;
        let templates: TemplateFile = read(packs, "templates")?;
        let creatures: CreatureFile = read(packs, "creatures")?;
        if [equipment.version, templates.version, creatures.version] != [1, 1, 1] {
            return Err("unsupported Ars record version".into());
        }
        records.weapons = equipment.weapon;
        records.armor = equipment.armor;
        records.templates = templates.template;
        records.creatures = creatures.creature;
        Ok(records)
    }

    pub fn parse(creation: &str, spells: &str, play: &str) -> Result<Self, String> {
        let c: CreationFile = toml::from_str(creation).map_err(|e| format!("Ars creation records: {e}"))?;
        let s: SpellFile = toml::from_str(spells).map_err(|e| format!("Ars spells: {e}"))?;
        let p: PlayFile = toml::from_str(play).map_err(|e| format!("Ars play numbers: {e}"))?;
        Self::from_files(c, s, p)
    }

    fn from_files(c: CreationFile, s: SpellFile, p: PlayFile) -> Result<Self, String> {
        if c.version != 1 || s.version != 1 || p.version != 1 {
            return Err("unsupported Ars record version".into());
        }
        let records = Self {
            rules: c.rules, characteristics: c.characteristic, arts: c.art, houses: c.house,
            virtues: c.virtue, flaws: c.flaw, abilities: c.ability, spells: s.spell, steps: c.step,
            time: p.time, study: p.study, wounds: p.wounds, fatigue: p.fatigue,
            weapons: Vec::new(), armor: Vec::new(), templates: Vec::new(), creatures: Vec::new(),
        };
        records.check()?;
        Ok(records)
    }

    fn check(&self) -> Result<(), String> {
        let mut ids = std::collections::BTreeSet::new();
        let all = self.characteristics.iter().map(|c| &c.id)
            .chain(self.arts.iter().map(|a| &a.id))
            .chain(self.abilities.iter().map(|a| &a.id));
        for id in all {
            if !ids.insert(id) {
                return Err(format!("Ars record id {id} is used twice"));
            }
        }
        let mut traits = std::collections::BTreeSet::new();
        for entry in self.virtues.iter().chain(&self.flaws) {
            if !traits.insert(&entry.id) { return Err(format!("Ars trait {} is used twice", entry.id)); }
        }
        for spell in &self.spells {
            if !self.art(&spell.technique).is_some_and(|a| a.kind == "technique")
                || !self.art(&spell.form).is_some_and(|a| a.kind == "form") {
                return Err(format!("spell {} needs a known Technique and Form", spell.id));
            }
            for art in &spell.requisites {
                self.art(art).ok_or_else(|| format!("spell {} names unknown Art {art}", spell.id))?;
            }
        }
        for house in &self.houses {
            if !house.benefit.is_empty() {
                self.trait_(&house.benefit).ok_or_else(|| format!("House {} grants unknown {}", house.id, house.benefit))?;
            }
        }
        if self.time.seasons_per_year == 0 || self.wounds.first_band <= 0 {
            return Err("Ars play numbers out of range".into());
        }
        Ok(())
    }

    pub fn art(&self, id: &str) -> Option<&Art> {
        self.arts.iter().find(|a| a.id == id)
    }
    pub fn ability(&self, id: &str) -> Option<&Ability> {
        self.abilities.iter().find(|a| a.id == id)
    }
    pub fn trait_(&self, id: &str) -> Option<&Trait> {
        self.virtues.iter().chain(&self.flaws).find(|t| t.id == id)
    }
    pub fn spell(&self, id: &str) -> Option<&Spell> {
        self.spells.iter().find(|s| s.id == id)
    }
    pub fn weapon(&self, id: &str) -> Option<&Weapon> {
        self.weapons.iter().find(|w| w.id == id)
    }
    pub fn armour(&self, id: &str) -> Option<&Armor> {
        self.armor.iter().find(|a| a.id == id)
    }
    pub fn template(&self, id: &str) -> Option<&Template> {
        self.templates.iter().find(|t| t.id == id)
    }
    pub fn creature(&self, id: &str) -> Option<&Creature> {
        self.creatures.iter().find(|c| c.id == id)
    }
    pub fn house(&self, id: &str) -> Option<&House> {
        self.houses.iter().find(|h| h.id == id)
    }
    pub fn name(&self, id: &str) -> String {
        self.ability(id).map(|a| a.name.clone())
            .or_else(|| self.art(id).map(|a| a.name.clone()))
            .or_else(|| self.characteristics.iter().find(|c| c.id == id).map(|c| c.name.clone()))
            .unwrap_or_else(|| id.to_owned())
    }
    pub fn step(&self, kind: &str) -> &str {
        self.steps.get(kind).map_or("", String::as_str)
    }
}

pub fn builtin() -> &'static Records {
    static RECORDS: OnceLock<Records> = OnceLock::new();
    RECORDS.get_or_init(|| {
        let core = isocosm_campaign::bundled_pack(PACK).expect("bundled Ars Magica pack");
        Records::from_packs(&[core]).expect("bundled Ars Magica records load")
    })
}
