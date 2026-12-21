use super::{Rates, Role};
use crate::{
    Founding, Result,
    generate::process,
    rules::*,
    process::Trade,
    schema::{Id, Tick},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const SOIL: &str = "world:soil";
const SUN: &str = "sim:energy";
pub const MAX_AXES: u32 = 4;
const CHUNKS: [u64; 3] = [64, 8, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nutrients {
    pub axes: u32,
    pub base: u64,
    pub tilt: u64,
    pub spread: [u64; 2],
    pub uptake: u64,
    pub period: u64,
}

impl Default for Nutrients {
    fn default() -> Self {
        Self { axes: 2, base: 1, tilt: 1, spread: [30, 170], uptake: 1, period: 4 }
    }
}

#[must_use]
pub fn axis(a: u32) -> String {
    if a == 0 { SOIL.into() } else { format!("{SOIL}-{a}") }
}

pub(super) fn owed(a: u32) -> String {
    format!("nutrients:owed-{a}")
}

impl Nutrients {
    pub(crate) fn validate(&self) -> Result<()> {
        if !(2..=MAX_AXES).contains(&self.axes) {
            return Err(format!("nutrients' axes must be from two to {MAX_AXES}"));
        }
        if self.base.saturating_add(self.tilt) == 0 {
            return Err("nutrients' base and tilt must not both be nought: a producer would take nothing".into());
        }
        let [lo, hi] = self.spread;
        if lo == 0 || lo > hi || hi > 1000 {
            return Err("nutrients' spread must be two percents, the first above nought and no more than the second, at most 1000".into());
        }
        if self.uptake == 0 || self.period == 0 {
            return Err("nutrients' uptake and period must each be above nought".into());
        }
        Ok(())
    }

    #[must_use]
    pub fn need(&self, line: u32, a: u32) -> u64 {
        self.base + if a == line % self.axes { self.tilt } else { 0 }
    }

    #[must_use]
    pub fn yields(&self, line: u32) -> u64 {
        (0..self.axes).map(|a| self.need(line, a)).sum()
    }

    #[must_use]
    pub fn held(&self, soil: u64, roll: u64) -> u64 {
        let [lo, hi] = self.spread;
        let percent = u128::from(lo) + u128::from(roll) % u128::from(hi - lo + 1);
        u64::try_from(u128::from(soil) * percent / 100).unwrap_or(u64::MAX)
    }
}

fn fixing(rule: &Nutrients, line: u32) -> Vec<Effect> {
    let need: Vec<(u32, u64)> = (0..rule.axes).map(|a| (a, rule.need(line, a))).filter(|(_, n)| *n > 0).collect();
    let mut out = vec![Effect::Transfer { from: Binding::Place, to: Binding::Actor, account: SUN.into(), amount: 1.into() }];
    out.extend(need.iter().map(|(a, n)| Effect::Transfer {
        from: Binding::Place,
        to: Binding::Actor,
        account: axis(*a),
        amount: (*n).into(),
    }));
    out.push(Effect::Transform {
        who: Binding::Actor,
        take: need.iter().map(|(a, n)| (axis(*a), *n)).collect(),
        give: BTreeMap::from([(format!("matter:{line}-0"), rule.yields(line))]),
        conversion: None,
    });
    out.push(Effect::Transform { who: Binding::Actor, take: [(SUN.into(), 1)].into(), give: BTreeMap::new(), conversion: None });
    out.extend(need.iter().filter(|(a, _)| *a > 0).map(|(a, n)| Effect::Condition { key: owed(*a), delta: i64::try_from(*n).unwrap_or(i64::MAX) }));
    out
}

fn retune(p: &mut Process, rule: &Nutrients, line: u32, pool: bool) {
    let mut effects = fixing(rule, line);
    if !pool {
        effects.retain(|e| !matches!(e, Effect::Transfer { account, .. } if account != SUN));
    }
    p.effects = effects;
    p.requires.retain(|q| !matches!(q, Query::Account { key, .. } if key == SOIL));
    let who = if pool { Binding::Place } else { Binding::Actor };
    for a in (0..rule.axes).filter(|&a| rule.need(line, a) > 0) {
        p.requires.push(Query::Account { who, key: axis(a), at_least: rule.need(line, a) });
    }
    p.requires.retain(|q| !matches!(q, Query::Sensed { reading, .. } if reading == "sense:soil-share"));
    if pool && p.requires.iter().any(|q| matches!(q, Query::Sensed { .. })) && rule.need(line, 0) > 0 {
        p.requires.push(Query::Sensed { reading: "sense:soil-share".into(), at_least: rule.need(line, 0) });
    }
}

fn carry(p: &mut Process, rule: &Nutrients, plant: u32, acts: u64) {
    let moves = (0..rule.axes).filter(|&a| rule.need(plant, a) > 0).flat_map(|a| {
        let amount = Amount::Fixed(rule.need(plant, a) * acts);
        let transfer = |from, to| Effect::Transfer { from, to, account: axis(a), amount: amount.clone() };
        [transfer(Binding::Place, Binding::Actor), transfer(Binding::Actor, Binding::Target)]
    });
    p.effects.splice(0..2, moves.collect::<Vec<_>>());
    p.requires.retain(|q| !matches!(q, Query::Account { who: Binding::Place, key, .. } if key == SOIL));
    for a in (0..rule.axes).filter(|&a| rule.need(plant, a) > 0) {
        p.requires.push(Query::Account { who: Binding::Place, key: axis(a), at_least: rule.need(plant, a) * acts });
    }
}

fn sort(a: u32, chunk: u64) -> Process {
    let mut turn = process(
        &format!("nutrients:sort-{a}-{chunk}"),
        Causation::Agentless,
        vec![
            Effect::Transform {
                who: Binding::Place,
                take: BTreeMap::from([(SOIL.into(), chunk)]),
                give: BTreeMap::from([(axis(a), chunk)]),
                conversion: None,
            },
            Effect::Condition { key: owed(a), delta: -i64::try_from(chunk).unwrap_or(i64::MAX) },
        ],
    );
    turn.requires.extend([
        Query::Account { who: Binding::Place, key: SOIL.into(), at_least: chunk },
        Query::Condition { key: owed(a), at_least: i64::try_from(chunk).unwrap_or(i64::MAX) },
    ]);
    turn.period = Some(1);
    turn.priority = 51;
    turn
}

fn tuned(rule: &Nutrients, line: u32, a: u32, every: Tick) -> Process {
    let held = |b: u32| Expr::Read(Reading::Account { who: Binding::Place, key: axis(b) });
    let scarcest = Expr::Mul((0..rule.axes).filter(|&b| b != a).map(|b| Expr::AtLeast(Box::new(held(b)), Box::new(held(a)))).collect());
    let body = format!("matter:{line}-0");
    let mut effects = vec![
        Effect::Transfer { from: Binding::Place, to: Binding::Actor, account: axis(a), amount: rule.uptake.into() },
        Effect::Transform {
            who: Binding::Actor,
            take: BTreeMap::from([(axis(a), rule.uptake)]),
            give: BTreeMap::from([(body, rule.uptake)]),
            conversion: None,
        },
    ];
    if a > 0 {
        effects.push(Effect::Condition { key: owed(a), delta: i64::try_from(rule.uptake).unwrap_or(i64::MAX) });
    }
    let mut turn = process(&format!("nutrients:tuned-{line}-{a}"), Causation::Transition, effects);
    turn.requires.extend([
        Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{line}") },
        Query::Trades { who: Binding::Actor, what: Trade::Draws },
        Query::Account { who: Binding::Place, key: axis(a), at_least: rule.uptake },
        Query::Computed(scarcest),
    ]);
    turn.period = Some(every);
    turn.priority = 5;
    turn
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rule) = founding.nutrients else { return Ok(()) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("nutrients are built for the bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("nutrients layer on the stock and A1 rates, not world time".into());
    }
    rule.validate()?;
    let every = crate::rules::minutes_ticks(rule.period, g.rules.tick_microseconds());
    let body_driven = founding.composed();
    let drawers = (0..founding.lineages).filter(|&i| body_driven || matches!(founding.role(i), Role::Producer | Role::Decomposer));
    let mut made: Vec<Process> = (1..rule.axes).flat_map(|a| CHUNKS.map(|c| sort(a, c))).collect();
    made.extend(drawers.flat_map(|i| (0..rule.axes).map(move |a| (i, a))).map(|(i, a)| tuned(&rule, i, a, every)));
    if g.rules.processes.len() + made.len() > g.rules.limits.processes {
        return Err("nutrients' turns exceed the world's process limit".into());
    }
    for i in 0..founding.lineages {
        if let Some(grow) = g.rules.processes.get_mut(&format!("ecology:produce-{i}")) {
            retune(grow, &rule, i, true);
        }
        if let Some(grow) = g.rules.processes.get_mut(&format!("mutualism:grow-{i}")) {
            retune(grow, &rule, i, false);
        }
    }
    if let Some(m) = founding.mutualism {
        let acts = (m.nutrient / 2).max(1);
        for (id, p) in g.rules.processes.iter_mut().filter(|(id, _)| id.starts_with("mutualism:nutrient-")) {
            if let Some(plant) = id.rsplit('-').next().and_then(|n| n.parse::<u32>().ok()) {
                carry(p, &rule, plant, acts);
            }
        }
    }
    g.rules.processes.extend(made.into_iter().map(|p| (p.id.clone(), p)));
    for a in 1..rule.axes {
        g.rules.accounts.insert(axis(a), AccountKind::Matter { lineage: "world:ground".into(), reserve: false, provision: false });
        g.rules.conditions.insert(owed(a));
    }
    g.rules.nutrients = Some(rule);
    Ok(())
}

pub(super) fn seed(rule: Nutrients, seed: u64, id: Id, site: &mut crate::schema::Site) {
    let soil = site.accounts.get(SOIL).copied().unwrap_or(0);
    for a in 1..rule.axes {
        site.accounts.insert(axis(a), rule.held(soil, roll(seed, id, a)));
    }
}

fn roll(seed: u64, site: Id, a: u32) -> u64 {
    crate::draw(seed, "nutrient", &[site, u64::from(a)])
}
