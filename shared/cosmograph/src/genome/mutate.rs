use super::{Act, At, Cause, Chem, ChemId, Cue, Event, Gene, Genetics, Genome, Into, Stage, Urge, When, chemical::SHARED};
use crate::rng::Rng;
use std::sync::Arc;

const TRIES: u32 = 8;

fn pick<T: Copy>(rng: &mut Rng, all: &[T]) -> T {
    all[rng.range_i32(0, all.len() as i32 - 1) as usize]
}

fn nudged(rng: &mut Rng, n: u8) -> u8 {
    let most = (i32::from(n) / 4).max(2);
    let by = rng.range_i32(1, most);
    let by = if rng.range_i32(0, 1) == 0 { -by } else { by };
    (i32::from(n) + by).clamp(1, 255) as u8
}

fn number(rng: &mut Rng, gene: &mut Gene) {
    match gene {
        Gene::Produce { amount, .. } => *amount = nudged(rng, *amount),
        Gene::React { rate, .. } => *rate = nudged(rng, *rate),
        Gene::Respond { cause: Cause::Over(_, n) | Cause::Under(_, n), .. } => *n = nudged(rng, *n),
        Gene::Respond { cause, .. } => *cause = Cause::On(pick(rng, &EVENTS)),
        Gene::Wire { weight, .. } => {
            let by = if rng.range_i32(0, 1) == 0 { -1 } else { 1 };
            *weight = (i32::from(*weight) + by).clamp(-16, 16) as i8;
        },
    }
}

const EVENTS: [Event; 10] = [
    Event::Fed, Event::Eating, Event::Touched, Event::Wounded, Event::Bitten, Event::Light, Event::Dark,
    Event::Cold, Event::Dry, Event::Released,
];

const PLACES: [Into; 7] = [Into::Body, Into::Gut, Into::Flesh, Into::Skin, Into::Bite, Into::Air, Into::Ground];

fn chem(rng: &mut Rng, genome: &Genome, g: &Genetics, written: bool) -> Chem {
    let own = genome.drawn.len();
    let level = |rng: &mut Rng| loop {
        let i = rng.range_i32(0, SHARED as i32 - 1) as u8;
        if !written || g.shared[usize::from(i)].reads.is_none() {
            return Chem::Shared(i);
        }
    };
    match rng.range_i32(0, 9) {
        0..=5 if own > 0 => Chem::Own(rng.range_i32(0, own as i32 - 1) as u8),
        9 if !written => Chem::Any(rng.range_i32(0, g.kinds.len() as i32 - 1) as u8),
        _ => level(rng),
    }
}

fn repoint(rng: &mut Rng, genome: &Genome, g: &Genetics, gene: &mut Gene) {
    match gene {
        Gene::Produce { what, when, into, costs, .. } => match rng.range_i32(0, 2) {
            0 => *what = chem(rng, genome, g, true),
            1 => *when = When::On(pick(rng, &EVENTS)),
            _ => {
                *into = pick(rng, &PLACES);
                *costs = true;
            },
        },
        Gene::React { take, give, at, .. } => match rng.range_i32(0, 3) {
            0 => take[0] = Some(chem(rng, genome, g, false)),
            1 => take[1] = Some(chem(rng, genome, g, false)),
            2 => *give = Some(chem(rng, genome, g, true)),
            _ => *at = if *at == At::Body { At::Gut } else { At::Body },
        },
        Gene::Respond { cause, act } => match (rng.range_i32(0, 1), &mut *cause) {
            (0, Cause::Over(c, _) | Cause::Under(c, _)) => *c = chem(rng, genome, g, false),
            _ => *act = pick(rng, &Act::ALL),
        },
        Gene::Wire { from, to, .. } => match (rng.range_i32(0, 1), &mut *from) {
            (0, Cue::Level(c) | Cue::Lack(c)) => *c = chem(rng, genome, g, false),
            _ => *to = pick(rng, &Urge::ALL),
        },
    }
}

fn change(rng: &mut Rng, genome: &mut Genome, g: &Genetics) {
    if genome.rows.is_empty() {
        return;
    }
    let at = rng.range_i32(0, genome.rows.len() as i32 - 1) as usize;
    match rng.range_i32(0, 99) {
        0..=49 => number(rng, &mut genome.rows[at].gene),
        50..=61 => {
            let mut copy = genome.rows[at].clone();
            let twins = genome.rows.iter().filter(|r| (&r.from, r.at) == (&copy.from, copy.at)).map(|r| r.copy).max();
            copy.copy = twins.unwrap_or(0).saturating_add(1);
            genome.rows.insert(at + 1, copy);
        },
        62..=71 => drop(genome.rows.remove(at)),
        72..=89 => {
            let whole = genome.clone();
            repoint(rng, &whole, g, &mut genome.rows[at].gene);
        },
        90..=94 => {
            let row = &mut genome.rows[at];
            row.stage = pick(rng, &[Stage::Always, Stage::Early, Stage::Late].map(|s| if s == row.stage { Stage::Always } else { s }));
        },
        _ if !genome.drawn.is_empty() => {
            let i = rng.range_i32(0, genome.drawn.len() as i32 - 1) as usize;
            let kind = genome.drawn[i].id.kind();
            genome.drawn[i].id = ChemId::drawn(kind, crate::draw(u64::from(genome.drawn[i].id.0), "chemical:changed", &[rng.range_i32(0, i32::MAX) as u64]));
        },
        _ => {},
    }
}

pub(crate) fn mutated(genome: &Genome, g: &Genetics, seed: u64) -> Option<Genome> {
    for t in 0..TRIES {
        let mut rng = Rng::from_seed(crate::draw(seed, "genome:change", &[u64::from(t)]));
        let mut next = Genome::new(genome.drawn.clone(), genome.rows.clone());
        change(&mut rng, &mut next, g);
        if next != *genome && next.validate(g).is_ok() {
            return Some(next);
        }
    }
    None
}

pub(crate) fn child(genome: &Arc<Genome>, g: &Genetics, seed: u64) -> Option<Arc<Genome>> {
    if crate::draw(seed, "genome:birth", &[]) % 1000 >= u64::from(g.mutation) {
        return None;
    }
    mutated(genome, g, seed).map(Arc::new)
}
