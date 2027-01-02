use super::*;
use cosmograph::{Execution, Founding, genome::Act};

fn lived(seed: u64) -> Simulation {
    let mut sim = Simulation::new(Founding::starter(seed).generate().unwrap(), Execution::Grouped).unwrap();
    sim.advance(1440).unwrap();
    sim
}

#[test]
fn every_living_body_with_a_genome_reads_in_plain_words() {
    let sim = lived(3);
    let (mut read, mut remembers) = (0, 0);
    for (id, c) in sim.state().population.groups.iter().filter(|(_, c)| c.entity.alive) {
        let Some(insides) = insides_of(&sim, *id) else {
            assert!(!c.entity.lineage.starts_with("lineage:"), "body {id} has no reading");
            continue;
        };
        read += 1;
        remembers += insides.memories.len();
        assert!(insides.levels.len() >= 8 && insides.levels.iter().all(|(name, _)| !name.is_empty()));
        assert!(!insides.working.is_empty());
        for (from, does) in &insides.working {
            assert!(!from.contains([':', '$', '-']) && !does.contains([':', '$', '{']), "{from}: {does}");
        }
    }
    assert!(read > 0);
    assert!(remembers > 0);
}

#[test]
fn a_memory_says_which_way_it_leans() {
    assert_eq!(memory_words(-40), "bad (-40%)");
    assert_eq!(memory_words(3), "slightly good (+3%)");
    assert_eq!(act_words(Act::Breed), "ready to breed");
    assert_eq!(row_source("trait:fast-legs"), "fast legs");
}

#[test]
fn a_world_without_a_genome_has_no_insides_to_show() {
    let mut founding = Founding::starter(3);
    founding.genome = None;
    let sim = Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
    let id = *sim.state().population.groups.keys().next().unwrap();
    assert_eq!(insides_of(&sim, id), None);
}
