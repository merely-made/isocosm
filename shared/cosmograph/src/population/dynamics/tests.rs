use super::{day::{Place, Way, firings}, rows::Row, *};
use crate::{Execution, Founding};

mod day;
mod hosted;
mod world;

const DAY: Tick = 1440;
const NOW: Tick = 10 * DAY;
static CALM: BTreeMap<Key, i64> = BTreeMap::new();

/// A played starter world settled by the day at real-time rates.
fn starter(seed: u64, daily: Daily) -> Simulation {
    let mut founding = Founding::starter(seed);
    founding.daily = Some(daily);
    founding.real_time = true;
    Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap()
}

fn rules() -> &'static Rules {
    static RULES: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    let small = || Founding { seed: 7, sites: 3, population: 24, cohort_size: 8, lineages: 2, ..Founding::default() };
    RULES.get_or_init(|| {
        let mut rules = small().generate().unwrap().rules;
        // A founded world draws the tie between its moves; the bare default takes the first.
        let ties = crate::rules::MovementTies::Seeded;
        rules.directing = Some(crate::rules::Directing { movement_ties: ties, ..rules.directing_ref().clone() });
        rules
    })
}

fn plant() -> Biology {
    Biology {
        lineage: "lineage:0".into(),
        line: 0,
        tissue: "matter:0-0".into(),
        held: 10,
        upkeep: 1,
        upkeep_period: 720,
        production_period: 360,
        production: Uptake { light: 5, cost: [2, 0, 0, 0], fixing: (1, 1), full: 1, canopy: None },
        child: 4,
        gate: 12,
        birth_period: DAY,
        ..Biology::default()
    }
}

fn grazer() -> Biology {
    Biology {
        lineage: "lineage:1".into(),
        line: 1,
        tissue: "matter:1-0".into(),
        held: 10,
        upkeep: 1,
        upkeep_period: 480,
        feed_period: 240,
        meal: 2,
        fullness: 14,
        decides: 240,
        ..Biology::default()
    }
}

fn plan(forms: Vec<Biology>, links: &[((usize, usize), [u64; 2])]) -> Plan {
    Plan { forms, links: links.iter().copied().collect(), rot: [1, 50], ..Plan::default() }
}

fn row(first: Id, form: usize, life: Life, count: u64, matter: u64) -> Row {
    Row {
        first,
        count,
        form,
        life,
        born: 0,
        from: NOW - DAY,
        held: 10,
        room: 1000,
        bite: [1, 10],
        lit: None,
        mood: Mood::default(),
        turns: 0,
        meal: 0,
        matter,
        pinned: false,
        gain: 0,
        lost: 0,
        dead: 0,
        dead_matter: 0,
        woke: 0,
        woke_matter: 0,
        left: Vec::new(),
        young: 0,
        sown: Vec::new(),
        husk: false,
        was: (count, matter),
    }
}

fn ground() -> Ground {
    Ground { soil: [10_000, 0, 0, 0], owed: [0; 4], light: 1_000_000, dung: 0 }
}

fn route(to: Id) -> crate::schema::Route {
    crate::schema::Route { to, travel: 1, transmission: 0, border: None, authored: None }
}

/// Everything a place holds that the world counts as matter.
fn held(ground: &Ground, rows: &[Row], plan: &Plan) -> u64 {
    let rows: u64 = rows
        .iter()
        .map(|r| r.matter + r.dead_matter + r.woke_matter + r.gone().1 + r.young * plan.forms[r.form].child)
        .sum();
    ground.soil.iter().sum::<u64>() + ground.dung + rows
}

/// One day at one place under one draw; returns the tally and the ground left.
fn settle(plan: &Plan, key: u64, routes: &[crate::schema::Route], rows: &mut [Row]) -> (Tally, Ground) {
    settle_under(Daily::default(), plan, key, routes, rows)
}

fn settle_under(daily: Daily, plan: &Plan, key: u64, routes: &[crate::schema::Route], rows: &mut [Row]) -> (Tally, Ground) {
    settle_in(&CALM, daily, plan, key, routes, rows)
}

fn settle_in(conditions: &BTreeMap<Key, i64>, daily: Daily, plan: &Plan, key: u64, routes: &[crate::schema::Route], rows: &mut [Row]) -> (Tally, Ground) {
    let ways: Vec<Way> = routes.iter().enumerate().map(|(side, r)| Way { name: format!("move:side-{side}"), to: r.to, every: r.travel }).collect();
    let place = Place { plan, rules: rules(), daily, key: mix(key), from: NOW - DAY, now: NOW, habitable: true, conditions, routes, ways: &ways, seed: 0, credit: 0 };
    let (mut ground, mut tally, mut room) = (ground(), Tally::default(), u64::MAX);
    let before = held(&ground, rows, plan);
    place.settle(&mut ground, rows, &mut room, &mut tally).unwrap();
    assert_eq!(held(&ground, rows, plan), before, "draw {key} moved matter");
    for r in rows.iter() {
        assert_eq!(r.count + r.dead + r.woke + r.gone().0, r.was.0, "draw {key} lost a member of {}", r.first);
    }
    (tally, ground)
}
