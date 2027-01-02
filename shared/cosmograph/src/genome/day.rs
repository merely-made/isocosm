use super::{Act, Around, Body, ChemId, Dose, Event, Genetics, Outcome, Program, Vitals, place::Emitted, step};
use crate::schema::Tick;

#[derive(Clone, Debug, Default)]
pub(crate) struct Mouthful {
    pub smell: u16,
    pub gut: Vec<Dose>,
    pub skin: Vec<Dose>,
}

pub(crate) struct Day<'a> {
    pub g: &'a Genetics,
    pub program: &'a Program,
    pub lit: &'a [bool],
    pub first: Tick,
    pub held: u64,
    pub fed: u64,
    pub rooted: bool,
    pub count: u64,
    pub meals: &'a [Mouthful],
    pub hits: u64,
    pub bite: &'a [Dose],
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Lived {
    pub steps: u64,
    pub shut: u64,
    pub wounds: u64,
    pub shed: u64,
    pub sleeps: bool,
    pub ready: bool,
    pub due: u64,
    pub emitted: Emitted,
}

fn nth(k: u64, of: u64, steps: u64) -> u64 {
    (2 * k + 1) * steps / (2 * of.max(1))
}

impl Lived {
    fn add(&mut self, v: &Vitals, out: &Outcome, times: u64) {
        self.steps += times;
        if v.acting(Act::Shut) {
            self.shut += times;
        }
        self.ready |= v.acting(Act::Breed);
        self.wounds += u64::from(out.wounds) * times;
        self.shed += u64::from(out.shed);
        self.sleeps |= out.sleeps;
        for (mine, theirs) in [(&mut self.emitted.air, &out.emitted.air), (&mut self.emitted.ground, &out.emitted.ground)] {
            for &(id, n) in theirs {
                Emitted::add(mine, id, n.saturating_mul(times));
            }
        }
    }
}

pub(crate) fn live(v: &mut Vitals, d: &Day<'_>, around: &mut Around) -> Lived {
    let (g, steps) = (d.g, d.lit.len() as u64);
    let (meals, hits) = ((d.meals.len() as u64).min(steps), d.hits.min(steps));
    let dawns = |i: u64| {
        let end = (d.first + i) * g.step;
        end / g.day != (end - g.step) / g.day
    };
    let mut lived = Lived::default();
    let mut was = Vitals::default();
    let (mut i, mut eaten, mut hit) = (0u64, 0u64, 0u64);
    while i < steps {
        let mut stirred = false;
        while eaten < meals && nth(eaten, meals, steps) <= i {
            let m = &d.meals[eaten as usize];
            v.feel(Event::Eating);
            if g.learns_by_the_day {
                v.taste(m.smell);
            }
            m.gut.iter().for_each(|dose| v.swallow(g, dose.id, dose.level));
            m.skin.iter().for_each(|dose| v.absorb(g, d.program, dose.id, dose.level));
            (eaten, stirred) = (eaten + 1, true);
        }
        while hit < hits && nth(hit, hits, steps) <= i {
            [Event::Wounded, Event::Touched, Event::Bitten].into_iter().for_each(|e| v.feel(e));
            d.bite.iter().for_each(|dose| v.absorb(g, d.program, dose.id, dose.level));
            (hit, stirred) = (hit + 1, true);
        }
        around.lights(d.lit[i as usize]);
        around.dawn = dawns(i);
        let held = d.held + d.fed * eaten / meals.max(1);
        let body = Body { program: d.program, fuel: super::fuel(g, held), rooted: d.rooted, count: d.count };
        let mut out = Outcome::default();
        was.copy(v);
        step(v, &body, g, around, &mut out);
        lived.add(v, &out, 1);
        i += 1;
        if stirred || around.dawn || !v.steady(&was) {
            continue;
        }
        let lit = d.lit[i as usize - 1];
        let mut until = i;
        while until < steps
            && d.lit[until as usize] == lit
            && !dawns(until)
            && (eaten == meals || nth(eaten, meals, steps) > until)
            && (hit == hits || nth(hit, hits, steps) > until)
        {
            until += 1;
        }
        if until > i {
            v.owes(was.owing(), until - i);
            lived.add(v, &out, until - i);
            i = until;
        }
    }
    lived.due = v.due(g);
    lived
}

pub(crate) fn mouthful(program: &Program, smell: u16, scale: impl Fn(u8) -> u8, extra: Option<(ChemId, u8)>) -> Mouthful {
    let sized = |all: &[Dose]| all.iter().map(|d| Dose { id: d.id, level: scale(d.level) }).collect::<Vec<_>>();
    let mut gut = sized(&program.flesh);
    gut.extend(extra.map(|(id, level)| Dose { id, level }));
    Mouthful { smell, gut, skin: sized(&program.skin) }
}
