use super::*;
use crate::{Execution, Founding, Simulation, schema::Id};

fn lived(seed: u64) -> Simulation {
    let mut sim = Simulation::new(Founding::starter(seed).generate().unwrap(), Execution::Grouped).unwrap();
    sim.advance(1440).unwrap();
    sim
}

fn read(sim: &Simulation) -> Vec<(Id, Reading)> {
    sim.state().population.groups.keys().filter_map(|id| Some((*id, reading(sim, *id)?))).collect()
}

#[test]
fn what_a_body_is_doing_is_always_a_row_at_work() {
    let sim = lived(3);
    let mut doing = 0;
    for (id, r) in read(&sim).into_iter().filter(|(id, _)| sim.state().population.groups[id].entity.alive) {
        assert!(r.working.is_sorted_by(|a, b| a.row < b.row), "body {id} lists a row twice");
        for act in r.acts.iter().filter(|act| !matches!(act, Act::Turn | Act::Sleep)) {
            let why = r.working.iter().any(|w| matches!(r.genome.rows[w.row].gene, Gene::Respond { act: a, .. } if a == *act));
            assert!(why, "body {id} is at {act:?} with no row at work for it");
            doing += 1;
        }
    }
    assert!(doing > 0);
}

#[test]
fn a_row_held_to_nothing_is_not_at_work() {
    let mut sim = lived(3);
    let id = read(&sim).into_iter().find(|(id, _)| sim.state().population.groups[id].entity.alive).unwrap().0;
    let chem = |name: &str| Chem::Shared(Genetics::default().shared.iter().position(|s| s.name == name).unwrap() as u8);
    let row = |at, control| Row {
        from: "test".into(),
        at,
        copy: 0,
        stage: Stage::Always,
        control,
        steady: 0,
        gene: Gene::Wire { from: Cue::Level(chem("growth")), to: Urge::Rest, weight: 4 },
    };
    let own = Genome::new(Vec::new(), vec![row(0, None), row(1, Some(Control::Held(chem("hurt"))))]);
    let cohort = sim.state.population.groups.get_mut(&id).unwrap();
    let vitals = cohort.vitals.get_or_insert_default();
    vitals.own = Some(Arc::new(own));
    vitals.levels = [255; 16];
    let r = reading(&sim, id).unwrap();
    assert!(r.changed);
    assert_eq!(r.working, [Working { row: 0, strength: 4 * 255 }]);
}

#[test]
fn a_memory_names_the_line_that_smells_like_it() {
    let mut sim = lived(3);
    let (id, e) = sim.state().population.groups.iter().find(|(_, c)| c.entity.alive && c.vitals.is_some()).map(|(id, c)| (*id, c.entity.clone())).unwrap();
    let smell = sim.smell_of(id, &e).unwrap();
    let vitals = sim.state.population.groups.get_mut(&id).unwrap().vitals.as_mut().unwrap();
    vitals.memories = vec![Memory { smell, worth: -480 }];
    let r = reading(&sim, id).unwrap();
    assert_eq!(r.memories.len(), 1);
    assert_eq!(r.memories[0].worth, -50);
    assert!(r.memories[0].like.contains(&e.lineage));
}
