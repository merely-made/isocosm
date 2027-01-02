use super::{Act, At, Chem, Gene, Genetics, Genome, Into, Program, Vitals, chemical::SHARED, choice::scent, compile::{Mix, Reader, Ref, Sense}, felt::odour, memory::{LIKE, likeness}};
use super::Around;
use crate::{schema::{Id, Key}, simulation::Simulation};
use serde::Serialize;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Recall {
    pub smell: u16,
    pub worth: i32,
    pub like: Vec<Key>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Working {
    pub row: usize,
    pub strength: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub levels: Vec<(String, u8)>,
    pub carried: Vec<(String, u8)>,
    pub gut: Vec<(String, u8)>,
    pub acts: Vec<Act>,
    pub memories: Vec<Recall>,
    pub genome: Arc<Genome>,
    pub working: Vec<Working>,
    pub changed: bool,
}

impl Vitals {
    #[must_use]
    pub fn acts(&self) -> Vec<Act> {
        Act::ALL.into_iter().filter(|act| self.acting(*act)).collect()
    }

    fn mixing(&self, m: &Mix) -> i32 {
        let doses = if m.gut { &self.gut } else { &self.carried };
        let held = |of: Ref| match of {
            Ref::Level(_) if m.gut => 0,
            Ref::Level(i) => self.levels[usize::from(i)],
            Ref::Dose(id) => doses.iter().find(|d| d.id == id).map_or(0, |d| d.level),
            Ref::Kind(k) => doses.iter().filter(|d| d.id.kind() == k).map(|d| d.level).max().unwrap_or(0),
        };
        let least = m.take.into_iter().flatten().map(held).min().unwrap_or(0);
        if least == 0 { 0 } else { self.dialled(i32::from(m.rate), m.dial).min(255) }
    }

    fn working(&self, genome: &Genome, p: &Program, g: &Genetics, a: &Around) -> Vec<Working> {
        let mut all: Vec<Working> = Vec::new();
        let mut add = |row: usize, strength: i32| {
            if strength != 0 {
                all.push(Working { row, strength });
            }
        };
        for (at, row) in genome.rows.iter().enumerate() {
            match row.gene {
                Gene::Produce { into: Into::Flesh | Into::Bite | Into::Skin, amount, .. } => add(at, i32::from(amount)),
                Gene::React { at: At::Bitten, rate, .. } => add(at, i32::from(rate)),
                _ => {},
            }
        }
        let (events, late) = (self.events | a.events, self.late);
        for m in p.makes.iter().filter(|m| m.stage.open(late) && m.into != Into::Skin && self.sets_off(m.when, events, a)) {
            add(usize::from(m.row), self.dialled(i32::from(m.amount), m.dial).min(i32::from(g.outlet)));
        }
        for m in p.mixes.iter().filter(|m| m.stage.open(late)) {
            add(usize::from(m.row), self.mixing(m));
        }
        for r in p.answers.iter().filter(|r| r.stage.open(late)) {
            let going = match r.sense {
                Sense::On(_) => self.acting(r.act),
                _ => self.fires(r, events),
            };
            add(usize::from(r.row), i32::from(going));
        }
        for w in p.wires.iter().filter(|w| w.stage.open(late)) {
            let level = match w.reader {
                Reader::Level(of) => i64::from(self.read(of)),
                Reader::Lack(of) => 255 - i64::from(self.read(of)),
                Reader::Near => if self.near { 255 } else { 0 },
                Reader::Smell(of) => scent(self, g, &a.air, of),
            };
            add(usize::from(w.row), self.dialled(i32::from(w.weight), w.dial) * level as i32);
        }
        all.sort_by_key(|w| w.row);
        all
    }
}

impl Genome {
    #[must_use]
    pub fn makes(&self, name: &str) -> bool {
        self.rows.iter().any(|row| match row.gene {
            Gene::Produce { what: Chem::Own(i), .. } => self.drawn.get(usize::from(i)).is_some_and(|n| n.name == name),
            _ => false,
        })
    }

    #[must_use]
    pub fn called(&self, g: &Genetics, chem: Chem) -> String {
        let name = match chem {
            Chem::Shared(i) => g.shared.get(usize::from(i)).map(|s| &s.name),
            Chem::Own(i) => self.drawn.get(usize::from(i)).map(|n| &n.name),
            Chem::World(i) => g.world.get(usize::from(i)).map(|w| &w.name),
            Chem::Any(i) => g.kinds.get(usize::from(i)).map(|k| &k.name),
        };
        name.cloned().unwrap_or_default()
    }
}

fn like(smells: &[(u16, &Key)], smell: u16) -> Vec<Key> {
    let best = smells.iter().map(|(s, _)| likeness(*s, smell)).max().unwrap_or(0);
    if best < LIKE {
        return Vec::new();
    }
    smells.iter().filter(|(s, _)| likeness(*s, smell) == best).map(|(_, key)| (*key).clone()).collect()
}

#[must_use]
pub fn reading(sim: &Simulation, id: Id) -> Option<Reading> {
    let g = sim.genesis().rules.genome.as_ref()?;
    let body = sim.state().population.get(id)?;
    let vitals = sim.vitals_of(id)?;
    let genome = sim.genome_of(id, body)?;
    let program = genome.program(g);
    let mut levels: Vec<(String, u8)> = g.shared.iter().zip(&vitals.levels).map(|(s, n)| (s.name.clone(), *n)).collect();
    for (i, own) in program.slots.iter().enumerate() {
        let name = genome.drawn.iter().find(|n| n.id == *own).map_or_else(|| g.describe(*own), |n| n.name.clone());
        levels.push((name, vitals.levels[SHARED + i]));
    }
    let doses = |all: &[super::Dose]| all.iter().map(|d| (g.describe(d.id), d.level)).collect();
    let now = sim.state().tick;
    let mut around = body.resident_site().and_then(|site| sim.around(site, now, now)).unwrap_or_default();
    around.moving = vitals.near;
    let lines = &sim.state().lineages;
    let smells: Vec<(u16, &Key)> = lines
        .iter()
        .filter_map(|(key, line)| Some((odour(line.genome.as_ref()?.program(g).smell, key), key)))
        .collect();
    let mut memories: Vec<Recall> = vitals
        .memories
        .iter()
        .map(|m| Recall { smell: m.smell, worth: i32::from(m.worth) * 100 / i32::from(g.bound), like: like(&smells, m.smell) })
        .collect();
    memories.sort_by_key(|m| std::cmp::Reverse(m.worth.unsigned_abs()));
    Some(Reading {
        levels,
        carried: doses(&vitals.carried),
        gut: doses(&vitals.gut),
        acts: vitals.acts(),
        memories,
        working: vitals.working(genome, program, g, &around),
        genome: Arc::clone(genome),
        changed: vitals.own.is_some(),
    })
}
