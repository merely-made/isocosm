// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Hunks: loose voxel volumes beside the world grid (destructible volumes
//! brief §5, cases 1305 to 1317). A hunk is immutable content plus an
//! integer placement. Everything here is integer; floats live only in
//! conatus and the renderers.
//!
//! **The resting rule (case 1310).** A resting hunk is a cube rotation on
//! whole cells: `(at − r · pivot) mod MOTION_SCALE == 0` on each axis, so
//! every voxel is exactly one world cell. A free quat and a sub-cell
//! position exist only on moving and held hunks.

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

/// Sub-cell units per base cell for hunk placements and body motion
/// (case 1314); `eponym_play` re-exports it. Body feet at `legs::UNIT`
/// (1/1024) embed exactly: 65 536 = 64 × 1024.
pub const MOTION_SCALE: i64 = 65_536;

/// Stable within a site, never reused. The top bit names the range: clear,
/// allocated by the site counter; set, derived from the world seed, the
/// site and the generator's ordinal (Schema 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct HunkId(pub u64);

impl HunkId {
    /// The bit that marks a derived id.
    pub const DERIVED: u64 = 1 << 63;

    /// The id a generator's hunk takes: the low 63 bits of SHA-256 over
    /// the seed, a domain tag and the site and ordinal, laid out as the
    /// sim's own draw lays them out, with the top bit set.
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

    /// The id the site counter's `n`th allocation takes, if `n` is in range.
    pub fn allocated(n: u64) -> Option<Self> {
        (n & Self::DERIVED == 0).then_some(Self(n))
    }

    pub fn is_derived(self) -> bool {
        self.0 & Self::DERIVED != 0
    }
}

/// The act that set a hunk moving: the product's own act key, opaque here
/// as an origin tag is (Stack 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ActId(pub u64);

/// A body the product keys, opaque here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BodyKey(pub u64);

/// A hunk's rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Orientation {
    Cube(CubeRotation),
    Free(Quat),
}

impl Orientation {
    /// The orientation as a quat; a cube rotation's own.
    pub fn quat(self) -> Quat {
        match self {
            Orientation::Cube(r) => r.quat(),
            Orientation::Free(q) => q,
        }
    }

    /// Rotates a pivot-relative offset: exact for a cube rotation, rounded
    /// half away from zero for a quat.
    pub fn rotate(self, v: [i64; 3]) -> Option<[i64; 3]> {
        match self {
            Orientation::Cube(r) => Some(r.apply(v)),
            Orientation::Free(q) => q.rotate(v),
        }
    }
}

/// A hunk's pivot position, in base cells at 1/`MOTION_SCALE`, and its
/// orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Placement {
    pub at: [i64; 3],
    pub orientation: Orientation,
}

impl Placement {
    /// Where the content's local origin lands, in whole cells, and the
    /// rotation that turns it: `Some` exactly when the placement is a cube
    /// rotation on whole cells, the only placement a hunk may rest at.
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

/// What a hunk is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rest {
    Resting {
        on: Support,
    },
    Moving,
    /// Custody's `Carry` or `Equip`, read geometrically.
    Held {
        by: (BodyKey, PartId),
        grip: [i64; 3],
    },
}

/// What a resting hunk rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Support {
    Ground,
    Hunk(HunkId),
    Body(BodyKey),
    Joint,
}

/// A loose voxel volume beside the world grid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hunk {
    pub id: HunkId,
    /// The address of its [`HunkContent`].
    pub content: VolumeRef,
    /// Local, at 1/`MOTION_SCALE` of a voxel; the centre of mass at creation.
    pub pivot: [i64; 3],
    pub placement: Placement,
    pub rest: Rest,
    /// The act that set it moving, kept until it rests.
    pub cause: Option<ActId>,
    /// Opaque product tag (Stack 5).
    pub origin: Option<u64>,
    /// Bumps on a change of content or placement.
    pub revision: u64,
}

impl Hunk {
    /// Whether the hunk keeps the resting rule: not resting, or resting at a
    /// cube rotation on whole cells.
    pub fn keeps_rest(&self) -> bool {
        !matches!(self.rest, Rest::Resting { .. }) || self.placement.on_grid(self.pivot).is_some()
    }

    /// The world cells a resting hunk occupies, each with its voxel's
    /// material, in house order of the content's voxels. `None` for a
    /// moving or held hunk, or one resting off the grid. `content` is the
    /// content this hunk's address names.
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

/// Two anchors held together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Joint {
    pub a: Anchor,
    pub b: Anchor,
    pub kind: JointKind,
}

impl Joint {
    /// Whether either end is anchored to `id`.
    pub fn touches(&self, id: HunkId) -> bool {
        [self.a, self.b]
            .iter()
            .any(|end| matches!(end, Anchor::Hunk(h, _) if *h == id))
    }
}

/// One end of a joint, at 1/`MOTION_SCALE`: a world point, or a point local
/// to a hunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Anchor {
    Ground([i64; 3]),
    Hunk(HunkId, [i64; 3]),
}

/// How a joint moves. Angles in 1/65 536 of a full turn.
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
