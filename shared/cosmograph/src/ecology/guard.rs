use super::Rates;
use crate::{Founding, Result, generate::process, rules::*, simulation::Genesis};
use serde::{Deserialize, Serialize};

pub mod read;
pub use read::Ward;

const SUPPORT: &str = "function:support";
const SECRETE: &str = "function:secrete";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guard {
    pub bite: u8,
    pub gland: u8,
    pub spine_harm: u32,
    pub dose: u32,
    pub toxin_cap: u32,
    pub rent_cells: u32,
}

impl Default for Guard {
    fn default() -> Self {
        Self { bite: 2, gland: 2, spine_harm: 2, dose: 16, toxin_cap: 4, rent_cells: 8 }
    }
}

impl Guard {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.bite > 10 || self.gland > 10 {
            return Err("guard's bite and gland are strengths of nought to ten".into());
        }
        if self.spine_harm == 0 {
            return Err("guard's spine_harm must be at least one cell".into());
        }
        if self.dose == 0 {
            return Err("guard's dose must be above nought".into());
        }
        if self.toxin_cap == 0 {
            return Err("guard's toxin_cap must be at least one cell".into());
        }
        if self.rent_cells == 0 {
            return Err("guard's rent_cells must be above nought".into());
        }
        Ok(())
    }

    fn rent(&self) -> Expr {
        let cells = |function: &str| Expr::Read(Reading::Cells { who: Binding::Actor, function: function.into() });
        let held = Expr::Add(vec![cells(SUPPORT), cells(SECRETE), Expr::Const(i64::from(self.rent_cells) - 1)]);
        Expr::Div(Box::new(held), Box::new(Expr::Const(i64::from(self.rent_cells))))
    }
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rule) = founding.guard else { return Ok(()) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("guard is built for the bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("guard layers on the stock and A1 rates, not world time".into());
    }
    rule.validate()?;
    g.rules.guard = Some(rule);
    let mut made = Vec::new();
    for i in 0..founding.lineages {
        let Some(upkeep) = g.rules.processes.get(&format!("ecology:upkeep-{i}")) else { continue };
        let Some((from, into)) = upkeep.effects.iter().find_map(crate::climate::paying) else { continue };
        let spend = Effect::Spend { from, to: Binding::Place, amount: Amount::Computed(rule.rent()), into: Some(into) };
        let mut rent = process(&format!("guard:rent-{i}"), Causation::Transition, vec![spend]);
        rent.requires = upkeep.requires.iter().filter(|q| matches!(q, Query::Trait { .. })).cloned().collect();
        rent.period = upkeep.period;
        rent.priority = upkeep.priority;
        made.push(rent);
    }
    if g.rules.processes.len() + made.len() > g.rules.limits.processes {
        return Err("guard's rent per lineage exceeds the world's process limit".into());
    }
    g.rules.processes.extend(made.into_iter().map(|p| (p.id.clone(), p)));
    Ok(())
}
