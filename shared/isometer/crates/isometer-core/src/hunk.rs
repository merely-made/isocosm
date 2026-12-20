mod content;
mod cube;
mod fill;
mod quat;
mod settings;
#[cfg(test)]
mod tests;

pub use content::{ContentError, HunkContent};
pub use cube::CubeRotation;
pub use fill::{Prim, THIN, boxed, fill, inscribed};
pub use quat::{ONE, Quat};
pub use settings::{PlayerHand, Settings};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{PartId, VolumeRef};

pub const MOTION_SCALE: i64 = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct HunkId(pub u64);

impl HunkId {
    pub const DERIVED: u64 = 1 << 63;

    pub fn derived(seed: u64, site: u64, ordinal: u64) -> Self {
        const DOMAIN: &str = "hunk.id";
        let mut hash = Sha256::new();
        hash.update(seed.to_le_bytes());
        hash.update((DOMAIN.len() as u64).to_le_bytes());
        hash.update(DOMAIN.as_bytes());
        hash.update(site.to_le_bytes());
        hash.update(ordinal.to_le_bytes());
        let digest = hash.finalize();
        let mut low = [0u8; 8];
        low.copy_from_slice(&digest[..8]);
        Self(u64::from_le_bytes(low) | Self::DERIVED)
    }

    pub fn allocated(n: u64) -> Option<Self> {
        (n & Self::DERIVED == 0).then_some(Self(n))
    }

    pub fn is_derived(self) -> bool {
        self.0 & Self::DERIVED != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ActId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BodyKey(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Orientation {
    Cube(CubeRotation),
    Free(Quat),
}

impl Orientation {
    pub fn quat(self) -> Quat {
        match self {
            Orientation::Cube(r) => r.quat(),
            Orientation::Free(q) => q,
        }
    }

    pub fn rotate(self, v: [i64; 3]) -> Option<[i64; 3]> {
        match self {
            Orientation::Cube(r) => Some(r.apply(v)),
            Orientation::Free(q) => q.rotate(v),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Placement {
    pub at: [i64; 3],
    pub orientation: Orientation,
}

impl Placement {
    pub fn on_grid(&self, pivot: [i64; 3]) -> Option<(CubeRotation, [i64; 3])> {
        let Orientation::Cube(r) = self.orientation else {
            return None;
        };
        let turned = r.apply(pivot);
        let mut origin = [0; 3];
        for k in 0..3 {
            let o = self.at[k].checked_sub(turned[k])?;
            if o.rem_euclid(MOTION_SCALE) != 0 {
                return None;
            }
            origin[k] = o.div_euclid(MOTION_SCALE);
        }
        Some((r, origin))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rest {
    Resting {
        on: Support,
    },
    Moving,
    Held {
        by: (BodyKey, PartId),
        grip: [i64; 3],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Support {
    Ground,
    Hunk(HunkId),
    Body(BodyKey),
    Joint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hunk {
    pub id: HunkId,
    pub content: VolumeRef,
    pub pivot: [i64; 3],
    pub placement: Placement,
    pub rest: Rest,
    pub cause: Option<ActId>,
    pub origin: Option<u64>,
    pub revision: u64,
}

impl Hunk {
    pub fn keeps_rest(&self) -> bool {
        !matches!(self.rest, Rest::Resting { .. }) || self.placement.on_grid(self.pivot).is_some()
    }

    pub fn footprint(&self, content: &HunkContent) -> Option<Vec<([i64; 3], u8)>> {
        if !matches!(self.rest, Rest::Resting { .. }) {
            return None;
        }
        let (r, origin) = self.placement.on_grid(self.pivot)?;
        Some(
            content
                .solid()
                .map(|(v, m)| {
                    let c = r.cell(v.map(i64::from));
                    ([0, 1, 2].map(|k| origin[k] + c[k]), m)
                })
                .collect(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Joint {
    pub a: Anchor,
    pub b: Anchor,
    pub kind: JointKind,
}

impl Joint {
    pub fn touches(&self, id: HunkId) -> bool {
        [self.a, self.b]
            .iter()
            .any(|end| matches!(end, Anchor::Hunk(h, _) if *h == id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Anchor {
    Ground([i64; 3]),
    Hunk(HunkId, [i64; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JointKind {
    Fixed,
    Hinge {
        axis: CubeRotation,
        min: i32,
        max: i32,
    },
    Ball,
}
