use super::{sheet::Draft, *};
use std::sync::Arc;

mod body;
mod catalogue;
mod change;
mod read;
mod world;

const SEED: u64 = 7;

fn genome(line: &str, keys: &[&str]) -> Arc<Genome> {
    let g = Genetics::default();
    let mut draft = Draft::new(&g, SEED, line);
    for key in keys {
        draft.add(key).unwrap();
    }
    let genome = draft.done();
    genome.validate(&g).unwrap();
    Arc::new(genome)
}

fn level(v: &Vitals, name: &str) -> u8 {
    let g = Genetics::default();
    v.levels[g.shared.iter().position(|s| s.name == name).unwrap()]
}

fn live_for(v: &mut Vitals, genome: &Genome, around: &Around, steps: u64) -> Vec<Outcome> {
    let g = Genetics::default();
    (0..steps)
        .map(|_| {
            let mut out = Outcome::default();
            step(v, &Body { program: genome.program(&g), fuel: 128, rooted: false, count: 1 }, &g, around, &mut out);
            out
        })
        .collect()
}
