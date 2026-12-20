use serde::{Deserialize, Serialize};

pub const PLACE_NOTE: &str = "sim:place";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Telling {
    pub base: i64,
    pub related: i64,
    pub per_caution: i64,
    pub caution_clamp: i64,
    pub floor: i64,
    pub ceiling: i64,
    #[serde(default)]
    pub place_notes: bool,
    #[serde(default = "default_hops")]
    pub event_hops: u32,
}

fn default_hops() -> u32 { DEFAULT_HOPS }

pub const DEFAULT_HOPS: u32 = 2;

impl Default for Telling {
    fn default() -> Self {
        Self { base: 700, related: 150, per_caution: 2, caution_clamp: 100, floor: 50, ceiling: 950,
            place_notes: false, event_hops: DEFAULT_HOPS }
    }
}

impl Telling {
    pub fn validate(&self, rules: &super::Rules) -> crate::Result<()> {
        if !(0..=1000).contains(&self.floor) || self.floor > self.ceiling || self.ceiling > 1000
            || self.caution_clamp < 0 {
            return Err("telling chances must lie within 0 to 1000 with floor below ceiling".into());
        }
        if self.place_notes && !rules.note_kinds.contains(PLACE_NOTE) {
            return Err("place notes need the world to keep the sim:place note kind".into());
        }
        Ok(())
    }
}
