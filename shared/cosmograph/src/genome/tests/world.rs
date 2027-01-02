use super::*;
use crate::{Execution, Founding, Simulation, population::dynamics::Daily};

fn world(seed: u64, daily: bool) -> Simulation {
    let mut founding = Founding::starter(seed);
    founding.movement = None;
    founding.real_time = daily;
    founding.daily = daily.then(Daily::default);
    Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap()
}

fn living(sim: &Simulation) -> impl Iterator<Item = (u64, &crate::population::Cohort)> {
    sim.state().population.groups.iter().map(|(id, c)| (*id, c)).filter(|(_, c)| c.entity.alive && c.entity.lineage.starts_with("lineage:"))
}

fn changed(sim: &Simulation) -> usize {
    living(sim).filter(|(_, c)| c.vitals.as_ref().is_some_and(|v| v.levels != Vitals::default().levels)).count()
}

#[test]
fn a_new_world_founds_a_genome_for_every_living_line() {
    let sim = world(3, true);
    assert!(sim.genesis().rules.genome.is_some());
    for (id, c) in living(&sim) {
        let genome = sim.genome_of(id, &c.entity).unwrap();
        genome.validate(sim.genesis().rules.genome.as_ref().unwrap()).unwrap();
        assert!(!genome.rows.is_empty());
        assert!(reading(&sim, id).is_some());
    }
}

#[test]
fn a_world_by_the_day_lives_by_its_rows_and_keeps_its_matter() {
    let mut sim = world(3, true);
    assert_eq!(sim.daily_refusal(), None);
    let matter = sim.matter();
    sim.advance(3 * 1440).unwrap();
    assert_eq!(sim.matter(), matter);
    assert!(changed(&sim) > 0);
}

#[test]
fn the_same_world_runs_the_same_twice_and_after_a_save() {
    let mut a = world(1, true);
    a.advance(1440).unwrap();
    let saved = serde_json::to_string(a.state()).unwrap();
    let mut b = a.clone();
    b.state = serde_json::from_str(&saved).unwrap();
    assert_eq!(a.state(), b.state());
    a.advance(3 * 1440).unwrap();
    b.advance(3 * 1440).unwrap();
    assert_eq!(a.state(), b.state());
}

#[test]
fn a_world_by_the_minute_lives_by_its_rows_and_keeps_its_matter() {
    let mut sim = world(1, false);
    let matter = sim.matter();
    sim.advance(60).unwrap();
    assert_eq!(sim.matter(), matter);
    assert!(changed(&sim) > 0);
}
