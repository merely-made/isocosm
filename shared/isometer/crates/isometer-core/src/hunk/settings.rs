use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub size_cap: u32,
    pub connectivity: u8,
    pub cube_only: bool,
    pub snap_radius: u32,
    pub settle_steps: u32,
    pub flood_budget: u64,
    pub rubble_under: u32,
    pub rubble_cap: u32,
    pub weld: bool,
    pub square_blocked: [u32; 2],
    pub square_difficult: [u32; 2],
    pub active_cells: u32,
    pub settle_ticks: u32,
    pub store_log: u32,
    pub cooling: u8,
    pub fluid_depth: [u32; 2],
    pub fluid_ceiling: u32,
    pub player_hand: PlayerHand,
}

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
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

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
