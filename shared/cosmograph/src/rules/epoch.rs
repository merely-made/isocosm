use crate::{Result, schema::Tick};
use serde::{Deserialize, Serialize};

pub const YEAR_MICROSECONDS: u64 = 31_557_600_000_000;

pub fn year_ticks(tick_microseconds: u64) -> Tick {
    (YEAR_MICROSECONDS / tick_microseconds.max(1)).max(1)
}

pub const MINUTE_MICROSECONDS: u64 = 60_000_000;

pub fn minutes_ticks(minutes: u64, tick_microseconds: u64) -> Tick {
    minutes.saturating_mul(MINUTE_MICROSECONDS).div_ceil(tick_microseconds.max(1)).max(1)
}

pub fn per_minute_per_tick(per_million: u32, tick_microseconds: u64) -> u32 {
    let scaled = u128::from(per_million) * u128::from(tick_microseconds) / u128::from(MINUTE_MICROSECONDS);
    u32::try_from(scaled.min(1_000_000)).unwrap_or(1_000_000)
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum EpochRule {
    #[default]
    Timed,
    Gated,
    PlayerTriggered,
}

impl EpochRule {
    pub fn is_timed(&self) -> bool {
        matches!(self, Self::Timed)
    }
    pub fn built(self) -> bool {
        !matches!(self, Self::Gated)
    }
    pub fn admits_demand(self) -> bool {
        self.built()
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct DeepTimeSpan {
    pub epochs: u32,
}

impl DeepTimeSpan {
    pub fn is_bare(&self) -> bool {
        self.epochs == 0
    }
}

impl From<DeepTimeSpan> for hagiograph::DeepTime {
    fn from(span: DeepTimeSpan) -> Self {
        Self {
            epochs: span.epochs,
        }
    }
}

pub fn deep_time_ceiling(rule: EpochRule, epoch_ticks: Tick, span: DeepTimeSpan) -> Result<Tick> {
    match (span.epochs, rule) {
        (0, _) => Ok(0),
        (epochs, EpochRule::Timed) if epoch_ticks > 0 => Ok(u64::from(epochs)
            .saturating_add(1)
            .saturating_mul(epoch_ticks)),
        (epochs, rule) => Err(format!(
            "a deep-time span of {epochs} epoch(s) cannot run under {rule:?}, which never \
             closes an epoch on its own"
        )),
    }
}
