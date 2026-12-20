use serde::{Deserialize, Serialize};

pub(super) const MATURE: u64 = 60;
pub(super) const HAZARD_PER_MILLION: u32 = 25_000;
pub(crate) const DECIDES: [u64; 3] = [10, 2, 5];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rates {
    #[default]
    Stock,
    A1,
    WorldTime,
}

impl Rates {
    pub fn is_stock(&self) -> bool {
        *self == Self::Stock
    }

    pub(super) fn birth_gate(self, stock_min: u64, consumer: bool) -> u64 {
        match (self, consumer) {
            (Self::Stock, _) => (stock_min + 2) * 3,
            (Self::A1 | Self::WorldTime, true) => 9,
            (Self::A1 | Self::WorldTime, false) => 12,
        }
    }

    pub(super) fn birth_period(self, consumer: bool) -> u64 {
        if self == Self::A1 && consumer { 14 } else { 7 }
    }

    pub(super) fn upkeep_period(self, role: super::Role) -> u64 {
        if self == Self::A1 && role.level() != 0 { 10 } else { 5 }
    }

    pub(super) fn meal(self, consumer: bool) -> u64 {
        if self == Self::A1 && consumer { 3 } else { 1 }
    }

    pub(super) fn feed_period(self, role: super::Role) -> u64 {
        if self == Self::A1 && role.level() == 2 { 1 } else { 3 }
    }

    pub(super) fn feed_priority(self, role: super::Role) -> i32 {
        if self == Self::A1 && role.level() == 2 { -1 } else { 10 }
    }

    pub(super) fn lifespan(self, draw: u64) -> u64 {
        let base = if self == Self::A1 { 100 } else { 20 };
        base + draw % 41
    }
}
