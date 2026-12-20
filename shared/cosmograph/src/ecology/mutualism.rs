pub(crate) mod partners;
pub use partners::{IN_PASSAGE, bargain, goods, supplies};

use super::{Rates, Role};
use crate::{
    Founding, Result,
    generate::process,
    process::{Trade, Trade::{Gives, Takes}},
    rules::*,
    schema::{Entity, Tick},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const SOIL: &str = "world:soil";
const SUN: &str = "sim:energy";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mutualism {
    pub period: u64,
    pub nutrient: u64,
    pub fee: u64,
    pub sugar: u64,
    pub credit: u32,
}

impl Default for Mutualism {
    fn default() -> Self {
        Self { period: 4, nutrient: 4, fee: 1, sugar: 3, credit: 1 }
    }
}

impl Mutualism {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.period == 0 {
            return Err("mutualism's period must be at least a minute".into());
        }
        if self.nutrient == 0 || self.fee == 0 || self.sugar == 0 {
            return Err("mutualism's nutrient, fee and sugar must each be above nought".into());
        }
        if self.credit == 0 {
            return Err("mutualism's credit must be at least one gift".into());
        }
        Ok(())
    }
}

#[must_use]
pub fn trades(e: &Entity, what: Trade) -> bool {
    e.living().any(|(_, p)| crate::mosaic::ports::active(p).is_some_and(|port| port.trades(what)))
}

fn counts(decomposer: u32, producer: u32) -> (String, String) {
    (format!("mutualism:trust-{decomposer}-{producer}"), format!("mutualism:owed-{decomposer}-{producer}"))
}

fn matter(i: u32) -> String {
    format!("matter:{i}-0")
}

fn nutrient(rule: &Mutualism, d: u32, p: u32, every: Tick) -> Process {
    let (trust, owed) = counts(d, p);
    let n = Amount::Fixed(rule.nutrient);
    let transfer = |from, to| Effect::Transfer { from, to, account: SOIL.into(), amount: n.clone() };
    let mut turn = process(
        &format!("mutualism:nutrient-{d}-{p}"),
        Causation::Transition,
        vec![
            transfer(Binding::Place, Binding::Actor),
            transfer(Binding::Actor, Binding::Target),
            Effect::Spend { from: vec![matter(d)], to: Binding::Place, amount: Amount::Fixed(rule.fee), into: Some(SOIL.into()) },
            Effect::Condition { key: trust.clone(), delta: -1 },
            Effect::Condition { key: owed, delta: 1 },
        ],
    );
    turn.requires.extend([
        Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{d}") },
        Query::Trades { who: Binding::Actor, what: Gives },
        Query::Trades { who: Binding::Target, what: Takes },
        Query::Condition { key: trust, at_least: 1 },
        Query::Account { who: Binding::Place, key: SOIL.into(), at_least: rule.nutrient },
        Query::Account { who: Binding::Actor, key: matter(d), at_least: rule.fee },
    ]);
    turn.target = Some(partner(p));
    turn.period = Some(every);
    turn.priority = 1;
    turn
}

fn sugar(rule: &Mutualism, p: u32, d: u32, every: Tick) -> Process {
    let (trust, owed) = counts(d, p);
    let mut turn = process(
        &format!("mutualism:sugar-{p}-{d}"),
        Causation::Transition,
        vec![
            Effect::Spend { from: vec![matter(p)], to: Binding::Target, amount: Amount::Fixed(rule.sugar), into: None },
            Effect::Condition { key: owed.clone(), delta: -1 },
            Effect::Condition { key: trust, delta: 1 },
        ],
    );
    turn.requires.extend([
        Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{p}") },
        Query::Trades { who: Binding::Actor, what: Gives },
        Query::Trades { who: Binding::Target, what: Takes },
        Query::Condition { key: owed, at_least: 1 },
        Query::Account { who: Binding::Actor, key: matter(p), at_least: rule.sugar },
    ]);
    turn.target = Some(partner(d));
    turn.period = Some(every);
    turn.priority = 2;
    turn
}

fn digest(rule: &Mutualism, d: u32, p: u32, every: Tick) -> Process {
    let mut turn = process(
        &format!("mutualism:digest-{d}-{p}"),
        Causation::Transition,
        vec![Effect::Convert {
            who: Binding::Actor,
            from: vec![matter(p)],
            to: matter(d),
            amount: Amount::Fixed(rule.sugar),
            conversion: Conversion::Digestion,
        }],
    );
    turn.requires.extend([
        Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{d}") },
        Query::Account { who: Binding::Actor, key: matter(p), at_least: 1 },
    ]);
    turn.period = Some(every);
    turn.priority = 4;
    turn
}

fn partner(line: u32) -> Target {
    Target { same_place: true, alive: Some(true), lineage: None, among: BTreeSet::from([format!("lineage:{line}")]), weighted: true }
}

fn grow(p: u32, sensing: bool, every: Tick) -> Process {
    let mut grow = process(
        &format!("mutualism:grow-{p}"),
        Causation::Transition,
        vec![
            Effect::Transfer { from: Binding::Place, to: Binding::Actor, account: SUN.into(), amount: 1.into() },
            Effect::Transform {
                who: Binding::Actor,
                take: [(SOIL.into(), 2)].into(),
                give: [(matter(p), 2)].into(),
                conversion: None,
            },
            Effect::Transform { who: Binding::Actor, take: [(SUN.into(), 1)].into(), give: Default::default(), conversion: None },
        ],
    );
    grow.requires.extend([
        Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{p}") },
        Query::Condition { key: "world:habitable".into(), at_least: 1 },
        Query::Account { who: Binding::Actor, key: SOIL.into(), at_least: 2 },
    ]);
    if sensing {
        grow.requires.push(Query::Sensed { reading: "sense:light-share".into(), at_least: 1 });
    }
    grow.period = Some(every);
    grow.priority = 3;
    grow
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rule) = founding.mutualism else { return Ok(()) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("mutualism is built for the bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("mutualism layers on the stock and A1 rates, not world time".into());
    }
    rule.validate()?;
    if founding.pocket.is_none() && founding.repertoire.is_some() {
        return partners::install(founding, g, rule);
    }
    let lines = |role| (0..founding.lineages).filter(move |&i| founding.role(i) == role).collect::<Vec<_>>();
    let (producers, decomposers) = (lines(Role::Producer), lines(Role::Decomposer));
    let every = crate::rules::minutes_ticks(rule.period, g.rules.tick_microseconds());
    let fixing = crate::rules::minutes_ticks(2, g.rules.tick_microseconds());
    let sensing = founding.bodies.as_ref().is_some_and(|b| b.sensing);
    let mut made: Vec<Process> = producers.iter().map(|&p| {
        let mut partnered = grow(p, sensing, fixing);
        partnered.requires.extend(super::canopy_requirement(founding, p, fixing));
        partnered
    }).collect();
    for &d in &decomposers {
        for &p in &producers {
            made.extend([nutrient(&rule, d, p, every), sugar(&rule, p, d, every), digest(&rule, d, p, every)]);
            let (trust, owed) = counts(d, p);
            for site in g.sites.values_mut() {
                site.conditions.insert(trust.clone(), i64::from(rule.credit));
            }
            g.rules.conditions.extend([trust, owed]);
        }
    }
    if g.rules.processes.len() + made.len() > g.rules.limits.processes {
        return Err("mutualism's turns exceed the world's process limit".into());
    }
    g.rules.processes.extend(made.into_iter().map(|p| (p.id.clone(), p)));
    g.rules.mutualism = Some(rule);
    Ok(())
}
