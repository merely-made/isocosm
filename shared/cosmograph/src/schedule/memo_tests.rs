use super::frame::FORGETFUL;
use crate::{
    Execution, Founding, Session,
    bodied::Bodies,
    directing::Played,
    ecology::{Rates, Web},
    map::{Grid, Layout},
    rules::Dormancy,
    simulation::Genesis,
};

fn a1(seed: u64) -> Genesis {
    let grid = Grid { width: 3, height: 2, ..Grid::drawn(seed) };
    Founding {
        seed,
        population: 256,
        sites: grid.width * grid.height,
        map: Some(Layout::Grid(grid)),
        ecology: true,
        ecology_rates: Rates::A1,
        bodies: Some(Bodies {
            hazard: crate::harm::hazard::RATE,
            wound: crate::harm::hazard::CELLS,
            ..Bodies::default()
        }),
        played: Some(Played { lineage: 1, region_sites: 2 }),
        dormancy: Some(Dormancy::flat()),
        ..Founding::default()
    }
    .generate()
    .unwrap()
}

fn world_time(seed: u64) -> Genesis {
    let grid = Grid { width: 2, height: 2, ..Grid::drawn(seed) };
    Founding {
        seed,
        sites: 4,
        population: 240,
        cohort_size: 1,
        lineages: 10,
        ecology: true,
        web: Web::Diets,
        ecology_rates: Rates::WorldTime,
        experimental_food_contract: true,
        bodies: Some(Bodies {
            clutch: [1, 1],
            sensing: true,
            grazing: true,
            hazard: [0, 0],
            wound: [0, 0],
            ..Bodies::default()
        }),
        map: Some(Layout::Grid(grid)),
        ..Founding::default()
    }
    .generate()
    .unwrap()
}

fn history(genesis: &Genesis, mode: Execution, ticks: u64, forgetful: bool) -> Vec<u64> {
    FORGETFUL.set(forgetful);
    let mut s = Session::new(genesis.clone(), mode).unwrap();
    let hashes = (0..ticks)
        .map(|_| {
            s.advance(1).unwrap();
            s.sim.state_hash()
        })
        .collect();
    FORGETFUL.set(false);
    hashes
}

fn same_with_and_without(genesis: &Genesis, ticks: u64) {
    let kept = history(genesis, Execution::Individuals, ticks, false);
    assert!(kept.windows(2).any(|w| w[0] != w[1]), "the world moves");
    for (mode, forgetful) in [
        (Execution::Individuals, true),
        (Execution::Grouped, false),
        (Execution::Grouped, true),
    ] {
        let other = history(genesis, mode, ticks, forgetful);
        let parted = kept.iter().zip(&other).position(|(a, b)| a != b);
        assert_eq!(parted, None, "{mode:?}, forgetful {forgetful}: parts at tick {parted:?}");
    }
}

#[test]
fn a_played_world_runs_the_same_with_every_reading_taken_afresh() {
    same_with_and_without(&a1(9), 120);
}

#[test]
fn a_sensing_world_runs_the_same_with_every_reading_taken_afresh() {
    same_with_and_without(&world_time(9), 1_000);
}
