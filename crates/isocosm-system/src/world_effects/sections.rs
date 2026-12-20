use cosmograph::hunks::{Section, SectionHit};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    pub cells_per_square: u32,
    pub feet_per_square: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Thin,
    Object,
    Structure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionStats {
    #[serde(default)]
    pub ac: u32,
    pub hit_points: u64,
    #[serde(default)]
    pub hardness: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Substance {
    pub substance: String,
    pub thin: SectionStats,
    pub object: SectionStats,
    pub structure: SectionStats,
}

impl Substance {
    pub fn tier(&self, t: Tier) -> SectionStats {
        match t {
            Tier::Thin => self.thin,
            Tier::Object => self.object,
            Tier::Structure => self.structure,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionRules {
    pub immune: Vec<String>,
    pub object_in: u32,
    pub structure_in: u32,
    pub materials: BTreeMap<String, String>,
    pub default: String,
    pub substances: Vec<Substance>,
}

impl SectionRules {
    pub(super) fn validate(&self) -> Result<(), String> {
        let mut named = BTreeSet::new();
        for s in &self.substances {
            if !named.insert(s.substance.as_str()) {
                return Err(format!("substance {} named twice", s.substance));
            }
        }
        if let Some(m) = std::iter::once(&self.default)
            .chain(self.materials.values())
            .find(|m| !named.contains(m.as_str()))
        {
            return Err(format!("sections map to an unnamed substance {m}"));
        }
        if self.object_in == 0 || self.object_in >= self.structure_in {
            return Err("section tiers out of order".into());
        }
        Ok(())
    }

    pub fn substance(&self, material: &str) -> &Substance {
        let tail = material.rsplit(':').next().unwrap_or(material);
        let named = |n: &str| self.substances.iter().find(|s| s.substance == n);
        self.materials
            .get(material)
            .or_else(|| self.materials.get(tail))
            .and_then(|n| named(n))
            .or_else(|| named(tail))
            .or_else(|| named(&self.default))
            .expect("validated: the default substance is named")
    }

    pub fn tier(&self, cells: usize, scale: Scale) -> Tier {
        let cps = u128::from(scale.cells_per_square.max(1));
        let inches = cells as u128 * 12 * u128::from(scale.feet_per_square) / (cps * cps * cps);
        if inches >= u128::from(self.structure_in) {
            Tier::Structure
        } else if inches >= u128::from(self.object_in) {
            Tier::Object
        } else {
            Tier::Thin
        }
    }

    pub fn stats(
        &self,
        section: &Section,
        scale: Scale,
        key: impl Fn(u8) -> String,
    ) -> Option<SectionStats> {
        let mut count: BTreeMap<u8, usize> = BTreeMap::new();
        for (_, m) in &section.cells {
            *count.entry(*m).or_default() += 1;
        }
        let most = count
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))?
            .0;
        let tier = self.tier(section.cells.len(), scale);
        Some(self.substance(&key(*most)).tier(tier))
    }
}

pub fn read_strike(
    rules: &SectionRules,
    sections: &[Section],
    damage: u64,
    kind: &str,
    scale: Scale,
    key: impl Fn(u8) -> String,
    sees: impl Fn(&Section) -> bool,
) -> Vec<SectionHit> {
    if rules.immune.iter().any(|k| k.eq_ignore_ascii_case(kind)) {
        return Vec::new();
    }
    sections
        .iter()
        .filter(|s| sees(s))
        .filter_map(|s| {
            let stats = rules.stats(s, scale, &key)?;
            let damage = damage.saturating_sub(stats.hardness);
            (damage > 0).then_some(SectionHit {
                key: s.key,
                hit_points: stats.hit_points,
                damage,
            })
        })
        .collect()
}
