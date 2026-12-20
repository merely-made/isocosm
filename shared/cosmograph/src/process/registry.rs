use std::sync::LazyLock;

use super::{DefinitionDigest, Process, ProcessDef, ProcessId, ProcessRef};
use isometer_core::Role;
use isometer_core::snapshot::hash_bytes;
use serde::{Deserialize, Serialize};

pub const NATIVE_ABI: u32 = 1;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct RulesetDigest(pub u64);

impl RulesetDigest {
    pub fn hex(self) -> String {
        format!("{:016x}", self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry {
    defs: Vec<ProcessDef>,
    digests: Vec<DefinitionDigest>,
}

fn native_defs() -> Vec<ProcessDef> {
    let catalogue = crate::rules::default_functions();
    let bound = |name: &str| match name {
        "contract" => Some(Process::Contract),
        "fix" => Some(Process::Fix),
        "intake" => Some(Process::Intake),
        "secrete" => Some(Process::Secrete),
        "sense" => Some(Process::Sense),
        _ => None,
    };
    let mut defs: Vec<ProcessDef> = catalogue
        .iter()
        .map(|(key, f)| {
            let name = key.trim_start_matches("function:");
            let expressed_by = Role::ALL
                .into_iter()
                .filter(|role| f.shapes.contains(shape_of(*role)))
                .collect();
            ProcessDef {
                id: ProcessId::new("mesocosm", name),
                native: bound(name),
                expressed_by,
                seeding: f.seeding,
            }
        })
        .collect();
    defs.sort_by(|a, b| a.id.cmp(&b.id));
    defs
}

fn shape_of(role: Role) -> &'static str {
    match role {
        Role::Mass => "part-shape:lump",
        Role::Limb => "part-shape:rod",
        Role::Plate => "part-shape:sheet",
        Role::Sensor => "part-shape:point",
    }
}

static NATIVE: LazyLock<Registry> = LazyLock::new(|| {
    Registry::admit(native_defs()).expect("the native table is canonical and free of collisions")
});

impl Registry {
    pub fn native() -> &'static Registry {
        &NATIVE
    }

    pub fn admit(mut defs: Vec<ProcessDef>) -> Result<Self, ProcessId> {
        defs.sort_by(|a, b| a.id.cmp(&b.id));
        if let Some(pair) = defs.windows(2).find(|pair| pair[0].id == pair[1].id) {
            return Err(pair[0].id.clone());
        }
        let digests = defs.iter().map(ProcessDef::digest).collect();
        Ok(Self { defs, digests })
    }

    pub fn all(&self) -> impl Iterator<Item = &ProcessDef> {
        self.defs.iter()
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    pub fn get(&self, id: &ProcessId) -> Option<&ProcessDef> {
        self.defs.iter().find(|def| &def.id == id)
    }

    pub fn resolve(&self, reference: ProcessRef) -> Option<&ProcessDef> {
        self.defs
            .iter()
            .zip(&self.digests)
            .find(|(_, digest)| **digest == reference.definition)
            .map(|(def, _)| def)
    }

    pub fn of_native(&self, process: Process) -> &ProcessDef {
        self.defs
            .iter()
            .find(|def| def.native == Some(process))
            .expect("every native process is registered")
    }

    pub fn seeds(&self, role: Role) -> impl Iterator<Item = &ProcessDef> {
        self.defs
            .iter()
            .filter(move |def| def.seeded() && def.expressed_by.contains(&role))
    }

    pub fn digest(&self) -> RulesetDigest {
        let mut digests = self.digests.clone();
        digests.sort_unstable();
        let mut bytes = (digests.len() as u64).to_le_bytes().to_vec();
        for digest in digests {
            bytes.extend_from_slice(&digest.0.to_le_bytes());
        }
        RulesetDigest(hash_bytes(&bytes))
    }
}
