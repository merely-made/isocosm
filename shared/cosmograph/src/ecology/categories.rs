use crate::{
    Founding, Result,
    ecology::Rates,
    process::{IntakePort, Tolerance},
    schema::{Entity, PartId, Tick},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};

const FIX: &str = "function:fix";
const SUPPORT: &str = "function:support";
const FLORA: &str = "kingdom:flora";

fn one() -> u64 {
    1
}

fn is_one(n: &u64) -> bool {
    *n == 1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Categories {
    pub harm: u32,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub wood_rot_every: u64,
}

impl Default for Categories {
    fn default() -> Self {
        Self { harm: 2, wood_rot_every: 1 }
    }
}

#[must_use]
pub fn tough(e: &Entity, id: PartId) -> bool {
    e.kingdom == FLORA
        && e.parts.get(&id).is_some_and(|p| {
            let held = |f: &str| p.cells.get(f).copied().unwrap_or(0) > 0;
            !held(FIX) || held(SUPPORT)
        })
}

impl Categories {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.harm == 0 {
            return Err("categories' harm must be at least one cell".into());
        }
        if self.wood_rot_every == 0 {
            return Err("categories' wood_rot_every must be at least one tick".into());
        }
        Ok(())
    }

    #[must_use]
    pub fn founded(&self, port: IntakePort) -> IntakePort {
        if port.admits_deadstock() { port.tolerating(Tolerance::ToughPlant) } else { port }
    }

    #[must_use]
    pub fn rests(&self, now: Tick) -> bool {
        now % self.wood_rot_every != 0
    }
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rule) = founding.categories else { return Ok(()) };
    if !founding.ecology {
        return Err("categories are built for an ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("categories layer on the stock and A1 rates, not world time".into());
    }
    rule.validate()?;
    g.rules.categories = Some(rule);
    Ok(())
}
