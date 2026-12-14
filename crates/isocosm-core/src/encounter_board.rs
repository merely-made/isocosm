//! Portable, seat-disclosed native encounter geometry for a table card.
//! Positions are native base cells in x, y (height), z order.
use serde::{Deserialize, Serialize};

pub const BADGE: &str = "pf2e-board-v1";
pub const VALUE: &str = "Board";
/// A separate card value. Old boards without object geometry remain readable.
pub const HUNK_VALUE: &str = "Hunks";

/// Only the occupied base cells this seat can see. Hunk ids are local to
/// the site. The value conveys geometry, never permission to modify it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkLayer {
    pub site: u64,
    pub terrain: Vec<TerrainCell>,
    pub hunks: Vec<HunkCell>,
    /// Identifies this disclosed motion for a peer's animation clock.
    /// Zero when there is nothing to animate.
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerrainCell {
    pub at: [i64; 3],
    pub material: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkCell {
    pub id: u64,
    /// The admitted target, even while its shown pose is in flight.
    pub at: [i64; 3],
    pub material: u16,
    /// This same voxel's previous position, rounded to the nearest grid.
    /// Presentation only. Omitted for a hidden start or a stationary cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<[i64; 3]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncounterBoard {
    pub site: u64,
    /// Display spacing in base cells. An unmeasured table uses one base cell.
    pub cells_per_square: u32,
    pub cells: Vec<BoardCell>,
    pub tokens: Vec<BoardToken>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardCell {
    pub at: [i64; 3],
    /// The advertised intent on this very card for moving to this exact cell.
    pub stride: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardToken {
    pub body: u64,
    pub name: String,
    pub at: [i64; 3],
    pub active: bool,
}
