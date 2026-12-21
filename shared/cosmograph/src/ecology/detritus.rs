use super::{Rates, Role};
use crate::{
    Founding, Result,
    generate::process,
    process::DeadClass,
    rules::*,
    schema::{Entity, Tick},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DUNG: &str = "world:dung";
const SOIL: &str = "world:soil";
const FAUNA: &str = "kingdom:fauna";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detritus {
    pub share: [u64; 2],
    pub bite: u64,
    pub kept: u64,
    pub period: u64,
    pub rot: u64,
}

impl Default for Detritus {
    fn default() -> Self {
        Self { share: [1, 3], bite: 3, kept: 2, period: 3, rot: 1 }
    }
}

impl Detritus {
    pub(crate) fn validate(&self) -> Result<()> {
        let [n, d] = self.share;
        if n == 0 || d == 0 || n >= d {
            return Err("detritus's share must be a ratio of two numbers, above nought and below one".into());
        }
        if self.bite == 0 || self.kept > self.bite {
            return Err("detritus's bite must be above nought and keep no more than it takes".into());
        }
        if self.period == 0 || self.rot == 0 {
            return Err("detritus's period and rot must each be above nought".into());
        }
        Ok(())
    }

    #[must_use]
    pub fn dung(&self, taken: u64, roll: u64) -> u64 {
        let [n, d] = self.share;
        let (d, whole) = (u128::from(d.max(1)), u128::from(taken) * u128::from(n));
        let extra = u128::from(u128::from(roll) % d < whole % d);
        u64::try_from(whole / d + extra).unwrap_or(u64::MAX)
    }
}

#[must_use]
pub fn left_by(rule: Option<Detritus>, eater: &Entity, taken: u64, seed: Option<u64>, tick: Tick, site: crate::schema::Id) -> u64 {
    match rule {
        Some(rule) if eater.kingdom == FAUNA => {
            rule.dung(taken, seed.map_or(u64::MAX, |seed| crate::draw(seed, "dung", &[tick, site, taken])))
        },
        _ => 0,
    }
}

#[must_use]
pub fn takes(e: &Entity, class: DeadClass) -> bool {
    if e.kingdom == "kingdom:myco" && e.parts.values().all(|p| p.port.is_none()) {
        return true;
    }
    e.living().any(|(_, p)| {
        crate::mosaic::ports::active(p).is_some_and(|port| port.admits_deadstock() && port.takes(class))
    })
}

fn matter(i: u32) -> String {
    format!("matter:{i}-0")
}

fn eat(rule: &Detritus, i: u32, cap: u64, every: Tick) -> Process {
    let rest = rule.bite - rule.kept;
    let mut turn = process(
        &format!("detritus:eat-{i}"),
        Causation::Transition,
        vec![
            Effect::Transfer { from: Binding::Place, to: Binding::Actor, account: DUNG.into(), amount: rule.bite.into() },
            Effect::Transform {
                who: Binding::Actor,
                take: BTreeMap::from([(DUNG.into(), rule.bite)]),
                give: BTreeMap::from([(matter(i), rule.kept), (SOIL.into(), rest)]),
                conversion: None,
            },
            Effect::Transfer { from: Binding::Actor, to: Binding::Place, account: SOIL.into(), amount: rest.into() },
        ],
    );
    turn.requires.extend([
        Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{i}") },
        Query::Takes { who: Binding::Actor, class: DeadClass::Dung },
        Query::Below { who: Binding::Actor, key: matter(i), amount: cap },
        Query::Account { who: Binding::Place, key: DUNG.into(), at_least: rule.bite },
    ]);
    turn.period = Some(every);
    turn.priority = 11;
    turn
}

fn rot(rule: &Detritus) -> Process {
    let mut rot = process(
        "detritus:rot",
        Causation::Agentless,
        vec![Effect::Transform {
            who: Binding::Place,
            take: BTreeMap::from([(DUNG.into(), rule.rot)]),
            give: BTreeMap::from([(SOIL.into(), rule.rot)]),
            conversion: None,
        }],
    );
    rot.requires.push(Query::Account { who: Binding::Place, key: DUNG.into(), at_least: rule.rot });
    rot.period = Some(1);
    rot.priority = 50;
    rot
}

pub(super) fn seed(site: &mut crate::schema::Site) {
    site.accounts.insert(DUNG.into(), 0);
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rule) = founding.detritus else { return Ok(()) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("detritus is built for the bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("detritus layers on the stock and A1 rates, not world time".into());
    }
    if founding.categories.is_none() {
        return Err("detritus leans on the categories rule, which classes dead stock".into());
    }
    rule.validate()?;
    let unit = g.rules.tick_microseconds();
    let every = crate::rules::minutes_ticks(rule.period, unit);
    let child = founding.stock_min.max(2);
    let mut made = vec![self::rot(&rule)];
    for i in (0..founding.lineages).filter(|&i| founding.role(i) != Role::Producer) {
        let consumer = founding.role(i).consumer();
        made.push(eat(&rule, i, founding.ecology_rates.birth_gate(founding.stock_min, consumer) + child, every));
    }
    if g.rules.processes.len() + made.len() > g.rules.limits.processes {
        return Err("detritus's turns exceed the world's process limit".into());
    }
    g.rules.processes.extend(made.into_iter().map(|p| (p.id.clone(), p)));
    g.rules.accounts.insert(DUNG.into(), AccountKind::Matter { lineage: "world:ground".into(), reserve: false, provision: false });
    g.rules.detritus = Some(rule);
    Ok(())
}
