use super::policy;
use super::tests::{chosen_upkeep, founding, played};
use super::*;
use crate::{
    Execution, Session,
    history::Command,
    rules::{Learning, PolicyVariation},
};

mod cohorts;
mod credit;
mod culture;
mod mechanics;
mod tasks;

pub(super) const HUNGER: u32 = 1;

pub(super) const GATE: PolicyVariation = PolicyVariation { founding: 0, expression: 0, candidates: 1 };

pub(super) struct Setup {
    pub learning: Option<Learning>,
    pub upkeep: i32,
    pub mode: Execution,
    pub found: bool,
}

impl Setup {
    pub fn new(learning: Option<Learning>, upkeep: i32) -> Self {
        Self { learning, upkeep, mode: Execution::Individuals, found: true }
    }
}

pub(super) fn build(seed: u64, setup: Setup, tune: impl FnOnce(&mut crate::simulation::Genesis)) -> Session {
    let mut g = chosen_upkeep(founding(seed));
    let d = g.rules.directing.as_mut().unwrap();
    d.policy = GATE;
    d.learning = setup.learning;
    g.rules.processes.get_mut("ecology:upkeep-1").unwrap().priority = setup.upkeep;
    for q in &mut g.rules.processes.get_mut("ecology:age-1").unwrap().requires {
        if let crate::rules::Query::Age { at_least } = q {
            *at_least = 1_000_000;
        }
    }
    for n in &mut g.rules.mind.as_mut().unwrap().needs {
        if n.traits.contains("ability:cycle-1") {
            n.query = crate::rules::Query::Below { who: crate::rules::Binding::Actor, key: "matter:1-0".into(), amount: 1_000_000 };
        }
    }
    tune(&mut g);
    let mut s = Session::new(g, setup.mode).unwrap();
    let (_, c) = played(&mut s);
    if setup.found {
        let lineage = s.sim.state().population.get(c).unwrap().lineage.clone();
        let found = policy::founding(&s, &lineage);
        s.command(found).unwrap();
    }
    s
}

pub(super) fn fixture(seed: u64, learning: Option<Learning>, upkeep: i32) -> Session {
    build(seed, Setup::new(learning, upkeep), |_| {})
}

pub(super) fn prey(s: &Session, c: Id) -> bool {
    let pop = &s.sim.state().population;
    let place = pop.get(c).unwrap().place;
    pop.groups.values().any(|g| g.entity.alive && g.entity.place == place && g.entity.lineage == "lineage:0")
}

pub(super) fn fed_seed(make: impl Fn(u64) -> Session) -> (u64, Session) {
    (1..40)
        .map(|seed| (seed, make(seed)))
        .find(|(_, s)| prey(s, super::tests::critter(s)))
        .expect("some seed puts prey beside the consumer")
}

pub(super) fn stored(s: &Session, c: Id) -> Option<i32> {
    let e = s.sim.state().population.get(c)?;
    e.learned.as_ref()?.weights.get(&HUNGER).copied()
}


#[test]
fn two_biological_days_remain_after_a_month_on_the_calendar() {
    use crate::Founding;
    let mut f = Founding::starter(3);
    f.played = None;
    let mut g = f.generate().unwrap();
    let day = g.rules.daily.as_ref().unwrap().day;
    let (id, body, maturity) = g.population.groups.iter_mut().find_map(|(&id, group)| {
        let e = &group.entity;
        let m = crate::directing::learn::maturity(&g.rules, e)?;
        (e.alive && m > 2 * day && m <= g.started).then_some((id, group, m))
    }).expect("a growing founder");
    body.entity_mut().born = g.started - (maturity - 2 * day);
    let mut trial = Session::new(g, Execution::Grouped).unwrap();
    trial.command(Command::DailyRunning(true)).unwrap();
    assert_eq!(trial.sim.state().sites.len(), trial.sim.settled_places().len());
    let mut reference = trial.clone();
    let remaining = |s: &Session| {
        let born = s.sim.state().population.get(id).unwrap().born;
        (born + maturity).saturating_sub(s.sim.biological_tick())
    };
    trial.command(Command::DailyRunning(false)).unwrap();
    trial.advance(43_830).unwrap();
    assert_eq!(remaining(&trial), 2 * day);
    trial.command(Command::DailyRunning(true)).unwrap();
    for expected in [day, 0] {
        trial.advance(day).unwrap();
        reference.advance(day).unwrap();
        assert_eq!(remaining(&trial), expected);
        assert_eq!(trial.sim.state().tick, reference.sim.state().tick + 43_830);
        assert_eq!(trial.sim.daily_tally(), reference.sim.daily_tally());
        assert_eq!(trial.sim.state().population, reference.sim.state().population);
        assert_eq!(trial.sim.state().sites, reference.sim.state().sites);
    }
    let replay = Session::load(trial.save(), Execution::Grouped).unwrap();
    assert_eq!(trial.sim.state_hash(), replay.sim.state_hash());
}
