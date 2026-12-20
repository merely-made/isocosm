use serde::{Deserialize, Serialize};

use isometer_core::snapshot::hash_bytes;
use isometer_core::{BodyDocument, PartId, Role, classify};

mod port;
mod registry;

pub use port::{Carried, DeadClass, Good, IntakePort, LightResponse, MOST_GOODS, NisKind, Strength, Tolerance, Trade};
pub use registry::{NATIVE_ABI, Registry, RulesetDigest};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Process {
    Contract,
    Intake,
    Sense,
    Fix,
    Secrete,
}

impl Process {
    pub const ALL: [Process; 5] = [
        Process::Contract,
        Process::Intake,
        Process::Sense,
        Process::Fix,
        Process::Secrete,
    ];
}

pub trait ShapeProcesses {
    fn processes(self) -> &'static [Process];
}

impl ShapeProcesses for Role {
    fn processes(self) -> &'static [Process] {
        match self {
            Role::Limb => &[Process::Contract],
            Role::Mass => &[Process::Intake],
            Role::Sensor => &[Process::Sense],
            Role::Plate => &[Process::Fix],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Capability {
    Reach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FeedingMode {
    Producer,
    Grazer,
    Predator,
    Omnivore,
    Scavenger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unmet {
    NoProcess {
        capability: Capability,
        needs: Process,
    },
    TooFar { reach: i32, distance: i32 },
}

pub const BULK_REACH: i32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ProcessId {
    pub namespace: String,
    pub name: String,
}

impl ProcessId {
    pub fn new(namespace: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            name: name.into(),
        }
    }

    pub fn qualified(&self) -> String {
        format!("{}:{}", self.namespace, self.name)
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct DefinitionDigest(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ProcessRef {
    pub definition: DefinitionDigest,
}

pub use crate::rules::Seeding;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessDef {
    pub id: ProcessId,
    pub native: Option<Process>,
    pub expressed_by: Vec<Role>,
    pub seeding: Seeding,
}

impl ProcessDef {
    pub fn digest(&self) -> DefinitionDigest {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(self.id.namespace.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(self.id.name.as_bytes());
        bytes.push(0);
        for role in &self.expressed_by {
            bytes.push(*role as u8);
        }
        bytes.push(0);
        bytes.push(self.seeding as u8);
        DefinitionDigest(hash_bytes(&bytes))
    }

    pub fn seeded(&self) -> bool {
        self.seeding == Seeding::Grown
    }

    pub fn reference(&self) -> ProcessRef {
        ProcessRef {
            definition: self.digest(),
        }
    }

    pub fn admits(&self, _role: Role) -> bool {
        true
    }
}

impl Process {
    pub fn id(self) -> &'static ProcessId {
        &Registry::native().of_native(self).id
    }
}

pub trait BodyProcesses {
    fn processes(&self, id: PartId) -> &'static [Process];
    fn performs(&self, process: Process) -> bool;
    fn reach(&self) -> i32;
    fn can_reach(&self, distance: i32) -> Result<(), Unmet>;
}

impl BodyProcesses for BodyDocument {
    fn processes(&self, id: PartId) -> &'static [Process] {
        match self.part(id) {
            Some(part) if !part.severed => classify(part.half_extent).processes(),
            _ => &[],
        }
    }

    fn performs(&self, process: Process) -> bool {
        self.living()
            .any(|part| classify(part.half_extent).processes().contains(&process))
    }

    fn reach(&self) -> i32 {
        let Some(origin) = self.world_pivot(self.root) else {
            return 0;
        };

        let actuated = self
            .living()
            .filter(|part| {
                classify(part.half_extent)
                    .processes()
                    .contains(&Process::Contract)
            })
            .filter_map(|part| {
                let at = self.world_pivot(part.id)?;
                let span = (0..3)
                    .map(|axis| (at[axis] - origin[axis]).abs() + part.half_extent[axis].abs())
                    .max()
                    .unwrap_or(0);
                Some(span)
            })
            .max();

        let bulk = self
            .part(self.root)
            .map(|root| BULK_REACH + root.half_extent.iter().map(|d| d.abs()).max().unwrap_or(0))
            .unwrap_or(0);

        actuated.map(|span| span.max(bulk)).unwrap_or(bulk)
    }

    fn can_reach(&self, distance: i32) -> Result<(), Unmet> {
        let reach = self.reach();
        if distance <= reach {
            return Ok(());
        }
        if !self.performs(Process::Contract) {
            return Err(Unmet::NoProcess {
                capability: Capability::Reach,
                needs: Process::Contract,
            });
        }
        Err(Unmet::TooFar { reach, distance })
    }
}

#[cfg(test)]
mod tests;
