use crate::schema::Key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Fill {
    Function(Key),
    Living,
    Bitten,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Role {
    Source,
    Store,
    Gate,
    Effect,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Source, Role::Store, Role::Gate, Role::Effect];
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct System {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub sources: BTreeSet<Fill>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub stores: BTreeSet<Fill>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub gates: BTreeSet<Fill>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub effects: BTreeSet<Fill>,
}

impl System {
    pub fn role(&self, r: Role) -> &BTreeSet<Fill> {
        match r {
            Role::Source => &self.sources,
            Role::Store => &self.stores,
            Role::Gate => &self.gates,
            Role::Effect => &self.effects,
        }
    }

    pub fn role_mut(&mut self, r: Role) -> &mut BTreeSet<Fill> {
        match r {
            Role::Source => &mut self.sources,
            Role::Store => &mut self.stores,
            Role::Gate => &mut self.gates,
            Role::Effect => &mut self.effects,
        }
    }

    pub fn routes(&self, function: &str, role: Role) -> bool {
        self.role(role)
            .iter()
            .any(|f| matches!(f, Fill::Function(k) if k == function))
    }

    pub fn functions(&self) -> BTreeSet<&Key> {
        Role::ALL
            .iter()
            .flat_map(|r| self.role(*r))
            .filter_map(|f| match f {
                Fill::Function(k) => Some(k),
                _ => None,
            })
            .collect()
    }
}

pub fn default_systems() -> BTreeMap<Key, System> {
    let f = |names: &[&str]| -> BTreeSet<Fill> {
        names
            .iter()
            .map(|n| match *n {
                "living" => Fill::Living,
                "bitten" => Fill::Bitten,
                n => Fill::Function(format!("function:{n}")),
            })
            .collect()
    };
    let system = |sources: &[&str], stores: &[&str], gates: &[&str], effects: &[&str]| System {
        sources: f(sources),
        stores: f(stores),
        gates: f(gates),
        effects: f(effects),
    };
    [
        (
            "digestive",
            system(&["intake"], &["store"], &["gate"], &["living"]),
        ),
        (
            "photosynthetic",
            system(&["fix"], &["store"], &["gate"], &["living"]),
        ),
        (
            "muscular",
            system(&["living"], &["store"], &["gate"], &["contract"]),
        ),
        ("nervous", system(&["sense"], &[], &["gate"], &[])),
        (
            "glandular",
            system(&["secrete"], &["store"], &["gate"], &["bitten"]),
        ),
        (
            "reproductive",
            system(&["living"], &["store"], &["gate"], &["reproduce"]),
        ),
        (
            "circulatory",
            system(&["circulate"], &["store"], &["gate"], &["living"]),
        ),
        (
            "respiratory",
            system(&["respire"], &[], &["gate"], &[]),
        ),
        (
            "excretory",
            system(&["living"], &[], &["gate"], &["excrete"]),
        ),
        ("integumentary", System::default()),
    ]
    .into_iter()
    .map(|(name, s)| (format!("system:{name}"), s))
    .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carriage {
    pub per_cell: u64,
}
