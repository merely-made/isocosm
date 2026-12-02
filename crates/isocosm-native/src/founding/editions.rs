// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What a campaign is founded on (cases 1029, 1064, 1067): an edition, the
//! packs it plays pinned by id, version and content hash, the primary first,
//! and optionally a named hybrid profile. A save from before packs carries
//! only the edition key and reads as that edition's bundled pack.

use super::subsystems;
use isocosm_campaign::{EditionPack, PackPin, bundled};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(feature = "ars-rules")]
use std::{collections::VecDeque, sync::{Arc, Mutex, OnceLock}};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RuleSelection {
    pub enabled: BTreeSet<String>,
    pub resolutions: BTreeMap<String, String>,
}

impl RuleSelection {
    pub fn is_empty(&self) -> bool {
        self.enabled.is_empty() && self.resolutions.is_empty()
    }

    #[cfg(feature = "ars-rules")]
    pub fn retain_available(&mut self, options: &super::ArsRuleOptions) -> Result<(), String> {
        self.enabled.retain(|id| options.rules.contains_key(id));
        let conflicts = options.conflicts(&self.enabled)?;
        self.resolutions.retain(|target, id| conflicts.get(target)
            .is_some_and(|contenders| valid_resolution(options, target, contenders, id)));
        Ok(())
    }

    #[cfg(feature = "ars-rules")]
    pub fn choose_resolution(&mut self, options: &super::ArsRuleOptions, target: &str, choice: Option<&str>)
        -> Result<(), String> {
        let conflicts = options.conflicts(&self.enabled)?;
        let contenders = conflicts.get(target).ok_or_else(|| format!("No competing amendments for {target}"))?;
        if let Some(id) = choice {
            if !valid_resolution(options, target, contenders, id) {
                return Err(format!("{id} does not resolve the enabled amendments for {target}"));
            }
            self.resolutions.insert(target.to_owned(), id.to_owned());
        } else {
            self.resolutions.remove(target);
        }
        Ok(())
    }
}

#[cfg(feature = "ars-rules")]
fn valid_resolution(options: &super::ArsRuleOptions, target: &str, contenders: &[String], id: &str) -> bool {
    contenders.iter().any(|contender| contender == id)
        || options.matching_reconciliations(target, contenders).any(|(key, _)| key == id)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Repr", into = "Repr")]
pub struct PackSet {
    pub edition: String,
    /// Pinned packs, the edition's own first. Empty reads as its bundled pack.
    pub packs: Vec<PackPin>,
    pub hybrid: Option<String>,
    pub rules: RuleSelection,
}

/// An unpinned set keeps the bare key it was always saved as.
#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum Repr {
    Key(String),
    Set {
        edition: String,
        packs: Vec<PackPin>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hybrid: Option<String>,
        #[serde(default, skip_serializing_if = "RuleSelection::is_empty")]
        rules: RuleSelection,
    },
}

impl From<Repr> for PackSet {
    fn from(repr: Repr) -> Self {
        match repr {
            Repr::Key(edition) => edition.into(),
            Repr::Set { edition, packs, hybrid, rules } => Self { edition, packs, hybrid, rules },
        }
    }
}

impl From<PackSet> for Repr {
    fn from(set: PackSet) -> Self {
        if set.packs.is_empty() && set.hybrid.is_none() && set.rules.is_empty() {
            Repr::Key(set.edition)
        } else {
            Repr::Set { edition: set.edition, packs: set.packs, hybrid: set.hybrid, rules: set.rules }
        }
    }
}

impl From<String> for PackSet {
    fn from(edition: String) -> Self {
        Self { edition, packs: Vec::new(), hybrid: None, rules: RuleSelection::default() }
    }
}

impl From<&str> for PackSet {
    fn from(edition: &str) -> Self {
        edition.to_owned().into()
    }
}

/// The edition a table that never chose is founded under.
pub fn default_edition<T: From<&'static str>>() -> T {
    "5e-srd".into()
}

pub fn is_default_edition(set: &PackSet) -> bool {
    *set == default_edition::<PackSet>()
}

/// The bundled pack a campaign founded under `edition` plays.
pub fn edition_pack(edition: &str) -> Result<&'static EditionPack, String> {
    bundled()?
        .iter()
        .find(|pack| pack.edition().system.as_deref() == Some(edition))
        .ok_or_else(|| format!("unknown edition {edition}"))
}

/// The editions founding offers: bundled packs naming a system whose every
/// declared subsystem is registered.
pub fn editions() -> Vec<&'static str> {
    let Ok(packs) = bundled() else { return Vec::new() };
    packs
        .iter()
        .filter(|pack| {
            let edition = pack.edition();
            !edition.subsystems.is_empty()
                && edition.subsystems.iter().all(|key| subsystems::subsystem(key).is_some())
        })
        .filter_map(|pack| pack.edition().system.as_deref())
        .collect()
}

/// What the table calls an edition: its pack's name.
pub fn edition_label(edition: &str) -> String {
    edition_pack(edition).map_or_else(|_| edition.to_owned(), |pack| pack.manifest().name.clone())
}

impl PackSet {
    /// Pin `edition`'s bundled pack as the whole set.
    pub fn bundled(edition: &str) -> Result<Self, String> {
        Ok(Self { edition: edition.to_owned(), packs: vec![edition_pack(edition)?.pin()], hybrid: None, rules: RuleSelection::default() })
    }

    pub fn with_supplements(edition: &str, ids: &std::collections::BTreeSet<String>) -> Result<Self, String> {
        let set = Self::selected(edition, ids)?;
        set.validate()?;
        Ok(set)
    }

    /// The picker may hold competing amendments while the GM is choosing their resolution.
    pub fn selected(edition: &str, ids: &BTreeSet<String>) -> Result<Self, String> {
        let mut set = Self::bundled(edition)?;
        for id in ids {
            let pack = isocosm_campaign::bundled_pack(id)?;
            if pack.edition().extends.as_deref() != Some(edition) {
                return Err(format!("pack {id} is not a supplement for {edition}"));
            }
            set.packs.push(pack.pin());
        }
        Ok(set)
    }

    #[cfg(feature = "ars-rules")]
    pub fn rule_options(&self) -> Result<Arc<super::ArsRuleOptions>, String> {
        static EMPTY: OnceLock<Arc<super::ArsRuleOptions>> = OnceLock::new();
        if self.edition != isocosm_system::ars::SYSTEM {
            return Ok(Arc::clone(EMPTY.get_or_init(Arc::default)));
        }
        // The installed pack inventory is immutable for the process. Bare
        // saves resolve to the same cache key as their pinned primary book.
        let primary;
        let pins = if self.packs.is_empty() {
            primary = [edition_pack(&self.edition)?.pin()];
            &primary[..]
        } else {
            &self.packs[..]
        };
        type Cached = (Vec<PackPin>, Result<Arc<super::ArsRuleOptions>, String>);
        static RECENT: Mutex<VecDeque<Cached>> = Mutex::new(VecDeque::new());
        const CAPACITY: usize = 8;
        let mut recent = RECENT.lock().map_err(|_| "Ars rule options cache is unavailable")?;
        if let Some(index) = recent.iter().position(|(key, _)| key.as_slice() == pins) {
            let entry = recent.remove(index).expect("found cached Ars rule options");
            let result = entry.1.clone();
            recent.push_front(entry);
            return result;
        }
        let result = self.resolve().and_then(|packs| super::ArsRuleOptions::from_packs(&packs)).map(Arc::new);
        recent.push_front((pins.to_vec(), result.clone()));
        recent.truncate(CAPACITY);
        result
    }

    /// The packs this set plays, each checked against its pin. An unpinned
    /// set is its edition's bundled pack. Pack transfer at join is not built:
    /// a pin this host's bundled packs do not match is refused.
    pub fn resolve(&self) -> Result<Vec<&'static EditionPack>, String> {
        let primary = edition_pack(&self.edition)?;
        if self.packs.is_empty() {
            return Ok(vec![primary]);
        }
        if self.packs[0].id != primary.id() {
            return Err(format!("the first pinned pack must be edition {}'s own", self.edition));
        }
        let packs = bundled()?;
        self.packs
            .iter()
            .map(|pin| {
                let pack = packs
                    .iter()
                    .find(|pack| pack.id() == pin.id)
                    .ok_or_else(|| format!("pack {} is pinned but not held here", pin.id))?;
                if pack.hash() != pin.hash {
                    return Err(format!(
                        "pack {} {} is pinned at {}, but this host holds {} at {}",
                        pin.id, pin.version, pin.hash, pack.manifest().version, pack.hash()
                    ));
                }
                if pack.manifest().version != pin.version {
                    return Err(format!("pack {} declares version {}, expected {}", pin.id, pack.manifest().version, pin.version));
                }
                if let Some(required) = &pack.edition().extends {
                    if required != &self.edition || pack.edition().system.is_some() {
                        return Err(format!("pack {} extends {required} and cannot serve this role in {}", pin.id, self.edition));
                    }
                }
                Ok(pack)
            })
            .collect()
    }

    /// The founding checks: the edition is offered, every pin holds, and the
    /// declared subsystems do not overlap unless the hybrid profile settles it.
    pub fn validate(&self) -> Result<(), String> {
        if !editions().contains(&self.edition.as_str()) {
            bundled()?;
            return Err(format!("unknown edition {}", self.edition));
        }
        if self.edition != "ars5" && !self.rules.is_empty() {
            return Err("Ars rule choices require an Ars campaign".into());
        }
        let packs = self.resolve()?;
        let mut ids: Vec<&str> = packs.iter().map(|pack| pack.id()).collect();
        ids.sort();
        if ids.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("a pack is pinned twice".into());
        }
        let keys: Vec<&str> = packs
            .iter()
            .flat_map(|pack| pack.edition().subsystems.iter().map(String::as_str))
            .collect();
        subsystems::check(&keys, self.hybrid.as_deref())?;
        #[cfg(feature = "endpoint")]
        if self.edition == isocosm_system::ars::SYSTEM {
            crate::ruleset::ars::catalog(self)?;
        }
        #[cfg(all(feature = "ars-rules", not(feature = "endpoint")))]
        if self.edition == isocosm_system::ars::SYSTEM {
            isocosm_system::ars::records::Catalog::configured(&packs, &self.rules.enabled, &self.rules.resolutions)?;
        }
        #[cfg(not(feature = "ars-rules"))]
        if !self.rules.is_empty() {
            return Err("Ars rule choices require the ars-rules feature".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "ars-rules")]
    #[test]
    fn options_share_exact_book_pins_across_rule_choices() {
        let bare: PackSet = "ars5".into();
        let primary = PackSet::bundled("ars5").unwrap();
        assert!(Arc::ptr_eq(&bare.rule_options().unwrap(), &primary.rule_options().unwrap()));
        let mut books = PackSet::selected("ars5", &["ars5-legends-of-hermes".into()].into()).unwrap();
        let options = books.rule_options().unwrap();
        books.rules.enabled.insert("ars5-legends-of-hermes:swarms".into());
        assert!(Arc::ptr_eq(&options, &books.rule_options().unwrap()));
        books.packs[1].hash = "0".repeat(64);
        assert!(books.rule_options().is_err(), "a changed pin reused another selection's options");
    }

    #[cfg(feature = "ars-rules")]
    #[test]
    fn stale_book_reconciliations_are_pruned_and_valid_ones_survive() {
        const TARGET: &str = "creation.rules.apprenticeship_spell_levels";
        fn pack(id: &str, options: &str) -> EditionPack {
            let manifest = format!(r#"
format = 1
id = "{id}"
name = "{id}"
version = "1"
[edition]
extends = "ars5"
[edition.records]
options = ["options.toml"]
"#);
            EditionPack::from_files(&manifest, BTreeMap::from([
                ("options.toml".to_owned(), format!("version = 1\n{options}")),
            ])).unwrap()
        }
        let amendment = |id, value| pack(id, &format!(r#"
[[rule]]
id = "amendment"
name = "Example amendment"
source = "https://example.test/amendment"
kind = "amendment"
target = "{TARGET}"
value = {value}
"#));
        let lower = amendment("lower", 90);
        let higher = amendment("higher", 150);
        let reconcile = pack("reconcile", &format!(r#"
[[reconciliation]]
id = "combined"
name = "Example reconciliation"
source = "https://example.test/reconciliation"
target = "{TARGET}"
contenders = ["lower:amendment", "higher:amendment"]
value = 105
"#));
        let combined = super::super::ArsRuleOptions::from_packs(&[&lower, &higher, &reconcile]).unwrap();
        let without_book = super::super::ArsRuleOptions::from_packs(&[&lower, &higher]).unwrap();
        let mut selection = RuleSelection {
            enabled: ["lower:amendment".into(), "higher:amendment".into()].into(),
            ..Default::default()
        };
        assert!(selection.choose_resolution(&without_book, TARGET, Some("reconcile:combined")).is_err());
        assert!(selection.resolutions.is_empty());
        selection.choose_resolution(&combined, TARGET, Some("reconcile:combined")).unwrap();
        selection.retain_available(&combined).unwrap();
        assert_eq!(selection.resolutions[TARGET], "reconcile:combined");
        selection.retain_available(&without_book).unwrap();
        assert!(selection.resolutions.is_empty());
        selection.choose_resolution(&without_book, TARGET, Some("lower:amendment")).unwrap();
        assert_eq!(selection.resolutions[TARGET], "lower:amendment");
        let only_lower = super::super::ArsRuleOptions::from_packs(&[&lower]).unwrap();
        selection.retain_available(&only_lower).unwrap();
        assert_eq!(selection.enabled, ["lower:amendment".into()].into());
        assert!(selection.resolutions.is_empty());
    }

    #[test]
    fn an_unpinned_set_saves_as_the_bare_key_and_a_pinned_one_resolves() {
        let old: PackSet = serde_json::from_str("\"pf2e-srd\"").unwrap();
        assert_eq!(serde_json::to_string(&old).unwrap(), "\"pf2e-srd\"");
        assert!(old.validate().is_ok());
        let pinned = PackSet::bundled("pf2e-srd").unwrap();
        let text = serde_json::to_string(&pinned).unwrap();
        assert_eq!(serde_json::from_str::<PackSet>(&text).unwrap(), pinned);
        assert!(pinned.validate().is_ok());
        let mut stale = pinned.clone();
        stale.packs[0].hash = "0".repeat(64);
        assert!(stale.validate().unwrap_err().contains("pinned at"));
        let mut mixed = pinned;
        mixed.packs.push(edition_pack("5e-srd").unwrap().pin());
        assert!(mixed.validate().unwrap_err().contains("both govern"));
        let mut ars = PackSet::bundled("5e-srd").unwrap();
        ars.packs.push(edition_pack("ars5").unwrap().pin());
        assert!(ars.validate().unwrap_err().contains("both govern"), "two editions' creation overlap");
    }

    #[test]
    fn founding_offers_the_playable_bundled_editions() {
        assert_eq!(editions(), ["5e-srd", "ars5", "pf2e-srd"]);
        assert_eq!(edition_label("pf2e-srd"), "Pathfinder 2e Player Core (Remaster)");
        assert!(PackSet::from("ars5").validate().is_ok());
        assert!(PackSet::from("unknown").validate().is_err());
    }
}
