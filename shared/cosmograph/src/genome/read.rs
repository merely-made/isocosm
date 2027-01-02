use super::{Act, Chem, Gene, Genome, Vitals};
use crate::{schema::Id, simulation::Simulation};
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub levels: Vec<(String, u8)>,
    pub carried: Vec<(String, u8)>,
    pub gut: Vec<(String, u8)>,
    pub acts: Vec<Act>,
    pub memories: Vec<(u16, i16)>,
    pub rows: usize,
    pub changed: bool,
}

impl Vitals {
    #[must_use]
    pub fn acts(&self) -> Vec<Act> {
        Act::ALL.into_iter().filter(|act| self.acting(*act)).collect()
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
        levels.push((name, vitals.levels[super::chemical::SHARED + i]));
    }
    let doses = |all: &[super::Dose]| all.iter().map(|d| (g.describe(d.id), d.level)).collect();
    Some(Reading {
        levels,
        carried: doses(&vitals.carried),
        gut: doses(&vitals.gut),
        acts: vitals.acts(),
        memories: vitals.memories.iter().map(|m| (m.smell, m.worth)).collect(),
        rows: genome.rows.len(),
        changed: vitals.own.is_some(),
    })
}
