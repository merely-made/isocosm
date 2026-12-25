use cosmograph::{
    Execution, Founding, Session,
    history::Command,
    population::dynamics::{Daily, Ring},
    schema::Id,
};

const HOUR: Daily = Daily { day: 60, groups: 48, refuge: 0, search: 0, rings: Vec::new() };

fn founding(seed: u64, daily: Daily) -> Founding {
    let mut founding = Founding::starter(seed);
    founding.daily = Some(daily);
    founding.real_time = true;
    founding
}

fn session(seed: u64, daily: Daily, mode: Execution) -> Session {
    Session::new(founding(seed, daily).generate().unwrap(), mode).unwrap()
}

fn resident(s: &Session) -> Id {
    let settled = s.sim.settled_places();
    let groups = &s.sim.state().population.groups;
    let found = groups.iter().find(|(_, g)| {
        let e = &g.entity;
        e.alive && e.kingdom != "kingdom:world" && e.kingdom != "kingdom:participant" && settled.contains(&e.place)
    });
    *found.expect("a living body in a settled place").0
}

fn played(s: &mut Session) {
    s.advance(150).unwrap();
    let id = resident(s);
    s.command(Command::Inspect(id)).unwrap();
    s.advance(100).unwrap();
    s.command(Command::Speciate { founder: id, name: "split".into() }).unwrap();
    s.advance(70).unwrap();
    s.command(Command::Release(id)).unwrap();
    s.advance(160).unwrap();
}

#[test]
fn a_saved_world_replays_its_settled_days() {
    let mut first = session(1403, HOUR, Execution::Grouped);
    let held = first.sim.matter();
    played(&mut first);
    assert_eq!(first.sim.matter(), held);
    assert!(first.sim.daily_tally().days >= 8, "{:?}", first.sim.daily_tally());
    let saved = first.save();
    let json = serde_json::to_vec(&saved).unwrap();
    let again = Session::load_json(&json, Execution::Grouped).unwrap();
    assert_eq!(again.sim.state_hash(), first.sim.state_hash());
    assert_eq!(again.save(), saved);
}

#[test]
fn a_saved_world_replays_the_rings_round_a_followed_life() {
    let daily = Daily { day: 240, rings: vec![Ring { hops: 1, step: 20 }, Ring { hops: 2, step: 60 }], ..HOUR };
    let mut first = session(1403, daily, Execution::Grouped);
    played(&mut first);
    assert!(first.sim.daily_tally().ringed > 0, "{:?}", first.sim.daily_tally());
    let saved = first.save();
    let json = serde_json::to_vec(&saved).unwrap();
    let again = Session::load_json(&json, Execution::Grouped).unwrap();
    assert_eq!(again.sim.state_hash(), first.sim.state_hash());
    assert_eq!(again.save(), saved);
}

#[test]
fn both_execution_modes_settle_the_same_days() {
    let mut grouped = session(1403, HOUR, Execution::Grouped);
    let mut each = session(1403, HOUR, Execution::Individuals);
    played(&mut grouped);
    played(&mut each);
    assert_eq!(grouped.sim.state_hash(), each.sim.state_hash());
}

#[test]
fn the_same_seed_settles_the_same_world_and_another_seed_another() {
    let run = |seed| {
        let mut s = session(seed, HOUR, Execution::Grouped);
        s.advance(600).unwrap();
        (s.sim.state_hash(), s.sim.daily_tally())
    };
    assert_eq!(run(1403), run(1403));
    assert_ne!(run(1403).0, run(1404).0);
}

#[test]
fn a_founding_without_the_setting_never_settles() {
    let small = Founding { seed: 7, sites: 3, population: 24, cohort_size: 8, lineages: 2, ..Founding::default() };
    let mut plain = Session::new(small.generate().unwrap(), Execution::Grouped).unwrap();
    plain.advance(30).unwrap();
    assert!(plain.sim.settled_places().is_empty());
    assert_eq!(plain.sim.daily_tally().days, 0);
    let json = serde_json::to_string(&plain.save()).unwrap();
    assert!(!json.contains("\"settled\"") && !json.contains("\"through\"") && !json.contains("\"daily\"") && !json.contains("\"real_time\""));
}
