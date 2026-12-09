// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The world settings hunks and the site store run under (destructible
//! volumes brief §16; the hunks plan's H18). Each default is the brief's,
//! as its measurements fixed them, and every value is the world's to
//! change; nothing outside this table is a literal for one of them. The per-peer settings (simulation between
//! admissions, ease time) are presentation and live with the peer.

use serde::{Deserialize, Serialize};

/// A world's hunk settings. Absent from a world's record, each field reads
/// its default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Cells a side a hunk's content may span. Derived: at 64 the worst
    /// case is 512 bricks, 256 KiB, 3% of the 8 MiB atlas.
    pub size_cap: u32,
    /// Neighbours a split joins cells by: 6 (faces), 18 (and edges) or 26
    /// (and corners). By analogy with case 1299's 6-connected parts.
    pub connectivity: u8,
    /// Every admitted placement a cube rotation, moving ones too (case
    /// 1306). Ruled.
    pub cube_only: bool,
    /// Cells a resting snap searches from its rounded origin. Measured
    /// (the hunks plan's H18): drawn collapsing walls refuse a fifth of
    /// their snaps at 2 and none from 4, and a snap moves a hunk 5 cells
    /// at most.
    pub snap_radius: u32,
    /// Physics steps an act may settle within. Measured (H18): drawn
    /// collapsing walls sleep within 615 steps, half within 344.
    pub settle_steps: u32,
    /// Cells an island flood visits before it leaves the ground anchored.
    /// Provisional: a flood at the budget takes about a second (H18).
    pub flood_budget: u64,
    /// A hunk with fewer voxels than this is rubble. Provisional.
    pub rubble_under: u32,
    /// Rubble hunks a site holds before the smallest weld where they lie,
    /// or pool in the site rubble account with welding off. Provisional.
    pub rubble_cap: u32,
    /// A resting hunk welds back into the ground (case 1310). Provisional.
    pub weld: bool,
    /// A square blocks when the solid share of its body-height band is at
    /// or over this ratio; edition packs override it per size. Provisional.
    pub square_blocked: [u32; 2],
    /// A square is difficult when its floor is covered at or over this
    /// ratio. Provisional.
    pub square_difficult: [u32; 2],
    /// Fluid and fire cells a site holds active at once. Provisional.
    pub active_cells: u32,
    /// Ticks a fluid cell stays unchanged before its brick sleeps.
    /// Provisional.
    pub settle_ticks: u32,
    /// Revision log entries each site store keeps (Seiche's hunk seams
    /// plan). Provisional: measure the slowest consumer's lag during a
    /// collapse.
    pub store_log: u32,
    /// Heat every cell loses a tick (brief §11.5). Provisional.
    pub cooling: u8,
    /// A fluid cell at or over this share of full reads as its fluid to
    /// places and the board; under it, as air (brief §11.5). Provisional.
    pub fluid_depth: [u32; 2],
    /// Cells over the highest ground beneath it a fluid's bricks reach
    /// upward; past them the air reads as a lid. Provisional.
    pub fluid_ceiling: u32,
    /// The table hand a player grant holds out of initiative, over what its
    /// characters own inside places they own (brief §12.2): each op off
    /// turns it off. Provisional.
    pub player_hand: PlayerHand,
}

/// The ops a player's table hand holds by the world's setting (brief
/// §12.2): move and turn hunks, stamp prefabs, remove hunks, carve, fill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerHand {
    pub arrange: bool,
    pub spawn: bool,
    pub remove: bool,
    pub carve: bool,
    pub fill: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            size_cap: 64,
            connectivity: 6,
            cube_only: false,
            snap_radius: 8,
            settle_steps: 900,
            flood_budget: 1 << 20,
            rubble_under: 27,
            rubble_cap: 4096,
            weld: true,
            square_blocked: [1, 2],
            square_difficult: [1, 4],
            active_cells: 1 << 18,
            settle_ticks: 8,
            store_log: 1024,
            cooling: 1,
            fluid_depth: [1, 2],
            fluid_ceiling: 64,
            player_hand: PlayerHand { arrange: true, ..PlayerHand::default() },
        }
    }
}

impl Settings {
    /// Whether every value is its default, so a world that never set one
    /// serializes as before.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Refuses a value no rule can run under: a zero cap, radius, budget
    /// or log; a connectivity other than 6, 18 or 26; a ratio with a zero
    /// denominator or over one.
    ///
    /// # Errors
    ///
    /// The first such value, named.
    pub fn check(&self) -> Result<(), &'static str> {
        let ratio = |[n, d]: [u32; 2]| d > 0 && n <= d;
        if self.size_cap == 0 {
            return Err("size_cap");
        }
        if ![6, 18, 26].contains(&self.connectivity) {
            return Err("connectivity");
        }
        if self.settle_steps == 0 {
            return Err("settle_steps");
        }
        if self.flood_budget == 0 {
            return Err("flood_budget");
        }
        if !ratio(self.square_blocked) {
            return Err("square_blocked");
        }
        if !ratio(self.square_difficult) {
            return Err("square_difficult");
        }
        if !ratio(self.fluid_depth) {
            return Err("fluid_depth");
        }
        if self.active_cells == 0 {
            return Err("active_cells");
        }
        if self.store_log == 0 {
            return Err("store_log");
        }
        Ok(())
    }
}
