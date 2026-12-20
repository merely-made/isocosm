use super::{Rates, Role};
use crate::{Founding, Result, generate::process, rules::*, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const SOIL: &str = "world:soil";

pub const DECOMPOSER_BITES: u64 = 12;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rot {
    pub rate: [u64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decomposer_bites: Option<u64>,
}

impl Default for Rot {
    fn default() -> Self {
        Self { rate: [1, 50], decomposer_bites: None }
    }
}

impl Rot {
    #[must_use]
    pub fn gives(&self, held: u64) -> u64 {
        let [n, d] = self.rate;
        let share = u128::from(held) * u128::from(n) / u128::from(d.max(1));
        u64::try_from(share).unwrap_or(u64::MAX).max(1)
    }

    fn amount(&self, key: &str) -> Amount {
        let [n, d] = self.rate;
        let held = Expr::Read(Reading::Account { who: Binding::Target, key: key.into() });
        let share = Expr::Div(
            Box::new(Expr::Mul(vec![held, Expr::Const(i64::try_from(n).unwrap_or(i64::MAX))])),
            Box::new(Expr::Const(i64::try_from(d).unwrap_or(i64::MAX))),
        );
        Amount::Computed(Expr::Max(vec![Expr::Const(1), share]))
    }
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rot) = &founding.rot else { return Ok(()) };
    if !founding.ecology {
        return Err("rot is built for an ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("rot layers on the stock and A1 rates, not world time".into());
    }
    if rot.rate[0] == 0 || rot.rate[1] == 0 {
        return Err("rot's rate must be a ratio of two numbers above nought".into());
    }
    if rot.decomposer_bites == Some(0) {
        return Err("rot's decomposer bites are nought feedings".into());
    }
    for i in 0..founding.lineages {
        if let Some(k) = rot.decomposer_bites
            && founding.role(i) == Role::Decomposer
            && let Some(feed) = g.rules.processes.get(&format!("ecology:feed-{i}")).cloned()
        {
            for n in 1..k {
                let mut more = feed.clone();
                more.id = format!("ecology:feed-{i}-{n}");
                g.rules.processes.insert(more.id.clone(), more);
            }
        }
        let mut p = process(
            &format!("ecology:rot-{i}"),
            Causation::Agentless,
            vec![Effect::Rot { who: Binding::Target, amount: rot.amount(&format!("matter:{i}-0")), into: Some(SOIL.into()) }],
        );
        p.requires.push(Query::Holds { who: Binding::Target, at_least: 1 });
        p.target = Some(Target {
            same_place: true,
            alive: Some(false),
            lineage: None,
            among: BTreeSet::from([format!("lineage:{i}")]),
            weighted: true,
        });
        p.period = Some(1);
        p.priority = 50;
        g.rules.processes.insert(p.id.clone(), p);
    }
    Ok(())
}
