//! Campaign opt-ins and field-level amendments from pinned edition packs.

use std::collections::{BTreeMap, BTreeSet};

use isocosm_campaign::EditionPack;
use serde::Deserialize;

use super::records::Records;

mod published;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    /// A source rule the GM applies at the table.
    Manual,
    /// A replacement for a named field already read by the engine.
    Amendment,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    id: String,
    pub name: String,
    pub source: String,
    pub target: String,
    pub kind: RuleKind,
    /// Require the source book pin in addition to the declaring pack pin.
    pub source_pack: Option<String>,
    /// The replacement value for an executable amendment.
    pub value: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reconciliation {
    id: String,
    pub name: String,
    pub source: String,
    pub target: String,
    pub contenders: Vec<String>,
    pub value: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// IDs are qualified by the source book, or the declaring pack for its own content.
    pub rules: BTreeMap<String, Rule>,
    /// IDs are qualified by the declaring reconciliation pack.
    pub reconciliations: BTreeMap<String, Reconciliation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    #[serde(default)]
    rule: Vec<Rule>,
    #[serde(default)]
    reconciliation: Vec<Reconciliation>,
}

#[derive(Clone, Copy)]
enum Amendment {
    ApprenticeshipSpellLevels(u32),
    VirtuePointsMax(u32),
    WoundFirstBand(u32),
}

/// Table labels for the numeric fields the adapter can amend.
pub fn target_label(target: &str) -> &str {
    match target {
        "creation.rules.apprenticeship_spell_levels" => "Apprenticeship spell levels",
        "creation.rules.virtue_points_max" => "Maximum virtue points",
        "play.wounds.first_band" => "First wound band",
        _ => target,
    }
}

impl Amendment {
    fn read(target: &str, value: i64) -> Result<Self, String> {
        let value = u32::try_from(value)
            .map_err(|_| format!("Ars amendment {target} needs an unsigned integer"))?;
        match target {
            "creation.rules.apprenticeship_spell_levels" => {
                Ok(Self::ApprenticeshipSpellLevels(value))
            },
            "creation.rules.virtue_points_max" => Ok(Self::VirtuePointsMax(value)),
            "play.wounds.first_band" if value > 0 => Ok(Self::WoundFirstBand(value)),
            "play.wounds.first_band" => {
                Err(format!("Ars amendment {target} needs a positive integer"))
            },
            _ => Err(format!("unknown Ars amendment target {target}")),
        }
    }

    fn apply(self, records: &mut Records) {
        match self {
            Self::ApprenticeshipSpellLevels(value) => {
                records.rules.apprenticeship_spell_levels = value
            },
            Self::VirtuePointsMax(value) => records.rules.virtue_points_max = value,
            Self::WoundFirstBand(value) => records.wounds.first_band = i64::from(value),
        }
    }
}

impl Rule {
    fn amendment(&self) -> Result<Option<Amendment>, String> {
        match (self.kind, self.value) {
            (RuleKind::Manual, None)
                if self
                    .target
                    .strip_prefix("manual.")
                    .is_some_and(|target| target.split('.').all(key)) =>
            {
                Ok(None)
            },
            (RuleKind::Amendment, Some(value)) => Amendment::read(&self.target, value).map(Some),
            _ => Err(format!(
                "invalid Ars optional rule kind, target, or value for {}",
                self.target
            )),
        }
    }
}

impl Reconciliation {
    fn matches(&self, target: &str, active: &[String]) -> bool {
        self.target == target
            && self.contenders.len() == active.len()
            && self.contenders.iter().all(|id| active.contains(id))
    }
}

impl Options {
    pub fn from_packs(packs: &[&EditionPack]) -> Result<Self, String> {
        let mut options = Self::default();
        let selected: BTreeSet<&str> = packs.iter().map(|pack| pack.id()).collect();
        for pack in packs {
            for (path, text) in pack.record_files("options") {
                let location = format!("{}/{path}", pack.id());
                let file: File = toml::from_str(text).map_err(|e| format!("{location}: {e}"))?;
                options
                    .insert(file, pack.id(), &selected)
                    .map_err(|e| format!("{location}: {e}"))?;
            }
            published::load(pack, &mut options.rules)?;
        }
        for (id, reconciliation) in &options.reconciliations {
            for contender in &reconciliation.contenders {
                if options.rules.get(contender).is_some_and(|rule| {
                    rule.kind != RuleKind::Amendment || rule.target != reconciliation.target
                }) {
                    return Err(format!(
                        "Ars reconciliation {id} has the wrong target for {contender}"
                    ));
                }
            }
        }
        Ok(options)
    }

    fn insert(&mut self, file: File, pack: &str, selected: &BTreeSet<&str>) -> Result<(), String> {
        if file.version != 1 {
            return Err("unsupported Ars options version".into());
        }
        for rule in file.rule {
            if !key(&rule.id)
                || rule.name.trim().is_empty()
                || rule.source.trim().is_empty()
                || rule
                    .source_pack
                    .as_deref()
                    .is_some_and(|source| !key(source))
            {
                return Err(format!("invalid Ars optional rule {}", rule.id));
            }
            rule.amendment()?;
            let source_pack = rule.source_pack.as_deref().unwrap_or(pack);
            if selected.contains(source_pack) {
                let id = format!("{source_pack}:{}", rule.id);
                insert_rule(&mut self.rules, id, rule)?;
            }
        }
        for reconciliation in file.reconciliation {
            let id = format!("{pack}:{}", reconciliation.id);
            let contenders: BTreeSet<&String> = reconciliation.contenders.iter().collect();
            if !key(&reconciliation.id)
                || reconciliation.name.trim().is_empty()
                || reconciliation.source.trim().is_empty()
                || contenders.len() < 2
                || contenders.len() != reconciliation.contenders.len()
                || contenders.iter().any(|id| {
                    !id.split_once(':')
                        .is_some_and(|(pack, rule)| key(pack) && key(rule))
                })
            {
                return Err(format!("invalid Ars reconciliation {id}"));
            }
            Amendment::read(&reconciliation.target, reconciliation.value)?;
            if self
                .reconciliations
                .insert(id.clone(), reconciliation)
                .is_some()
            {
                return Err(format!("duplicate Ars reconciliation {id}"));
            }
        }
        Ok(())
    }

    fn active_amendments(
        &self,
        enabled: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<String>>, String> {
        let mut active: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for id in enabled {
            let rule = self
                .rules
                .get(id)
                .ok_or_else(|| format!("unknown Ars optional rule {id}"))?;
            if rule.kind == RuleKind::Amendment {
                active
                    .entry(rule.target.clone())
                    .or_default()
                    .push(id.clone());
            }
        }
        Ok(active)
    }

    fn competing(&self, active: &[String]) -> bool {
        let value = self.rules[&active[0]].value;
        active[1..].iter().any(|id| self.rules[id].value != value)
    }

    pub fn conflicts(
        &self,
        enabled: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<String>>, String> {
        let mut active = self.active_amendments(enabled)?;
        active.retain(|_, ids| self.competing(ids));
        Ok(active)
    }

    /// Reconciliations declared by selected packs for this full active disagreement.
    pub fn matching_reconciliations<'a>(
        &'a self,
        target: &'a str,
        contenders: &'a [String],
    ) -> impl Iterator<Item = (&'a String, &'a Reconciliation)> + 'a {
        self.reconciliations
            .iter()
            .filter(move |(_, reconciliation)| reconciliation.matches(target, contenders))
    }

    pub(super) fn apply(
        &self,
        records: &mut Records,
        enabled: &BTreeSet<String>,
        resolutions: &BTreeMap<String, String>,
    ) -> Result<(), String> {
        let active = self.active_amendments(enabled)?;
        for target in resolutions.keys() {
            if !active.get(target).is_some_and(|ids| self.competing(ids)) {
                return Err(format!(
                    "Ars resolution for {target} has no active conflict"
                ));
            }
        }
        for (target, ids) in active {
            let amendment = if self.competing(&ids) {
                self.resolve(&target, &ids, resolutions.get(&target).map(String::as_str))?
            } else {
                Amendment::read(
                    &target,
                    self.rules[&ids[0]].value.expect("active amendment value"),
                )?
            };
            amendment.apply(records);
        }
        Ok(())
    }

    fn resolve(
        &self,
        target: &str,
        active: &[String],
        choice: Option<&str>,
    ) -> Result<Amendment, String> {
        if let Some(id) = choice {
            if active.iter().any(|contender| contender == id) {
                return Amendment::read(
                    target,
                    self.rules[id].value.expect("active amendment value"),
                );
            }
            if let Some((_, reconciliation)) = self
                .matching_reconciliations(target, active)
                .find(|(key, _)| key.as_str() == id)
            {
                return Amendment::read(target, reconciliation.value);
            }
            return Err(format!(
                "Ars resolution {id} does not resolve the active amendments for {target}"
            ));
        }
        let mut selected = self.matching_reconciliations(target, active);
        if let (Some((_, reconciliation)), None) = (selected.next(), selected.next()) {
            return Amendment::read(target, reconciliation.value);
        }
        Err(format!(
            "competing Ars amendments for {target} need a resolution: {}",
            active.join(", ")
        ))
    }
}

fn insert_rule(rules: &mut BTreeMap<String, Rule>, id: String, rule: Rule) -> Result<(), String> {
    if rules.insert(id.clone(), rule).is_some() {
        return Err(format!("duplicate Ars optional rule {id}"));
    }
    Ok(())
}

fn key(id: &str) -> bool {
    !id.is_empty()
        && id.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

#[cfg(test)]
mod tests;
