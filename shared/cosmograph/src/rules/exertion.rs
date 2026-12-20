use crate::{Result, schema::Tick};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exertion {
    pub span: Tick,
    pub ease: u32,
    pub fit: u32,
    pub cost: u64,
}

impl Default for Exertion {
    fn default() -> Self {
        Self { span: 24, ease: 4, fit: 8, cost: 1 }
    }
}

#[must_use]
pub fn ease(exertion: &Exertion, contract: u64, cells: u64) -> u32 {
    if cells == 0 {
        return exertion.ease;
    }
    let share = u128::from(exertion.fit) * u128::from(contract.min(cells)) / u128::from(cells);
    exertion.ease.saturating_add(u32::try_from(share).unwrap_or(u32::MAX))
}

impl Exertion {
    pub fn validate(&self) -> Result<()> {
        if self.span == 0 {
            return Err("an exertion's span must last some ticks".into());
        }
        Ok(())
    }
}
