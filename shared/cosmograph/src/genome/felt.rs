use super::{ChemId, Event, Genome, Vitals};
use crate::{schema::{Entity, Id}, simulation::Simulation};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) enum Feeling {
    Event(Event),
    Gut(ChemId, u8),
    Body(ChemId, u8),
    Taste(u16),
    Spend,
    Born(Id),
    Split(Id),
}

#[derive(Clone, Debug)]
pub(crate) struct Felt {
    pub first: Id,
    pub count: u64,
    pub feeling: Feeling,
}

const LINE_BITS: u32 = 2;

pub(crate) fn odour(smell: u16, line: &str) -> u16 {
    let mut draw = crate::draw(0, line, &[]);
    let mut own = 0u16;
    while own.count_ones() < LINE_BITS {
        own |= 1 << (draw % 16);
        draw = draw.rotate_right(5).wrapping_mul(0x9e37_79b9_7f4a_7c15).wrapping_add(1);
    }
    smell | own
}

pub(crate) fn sized(level: u8, giver: u64, taker: u64) -> u8 {
    let scaled = u64::from(level) * giver.max(1) / taker.max(1);
    scaled.clamp(u64::from(level.div_ceil(4)), u64::from(level)) as u8
}

impl Simulation {
    pub(crate) fn vitals_of(&self, id: Id) -> Option<&Vitals> {
        let (&first, cohort) = self.state.population.groups.range(..=id).next_back()?;
        (id - first < cohort.count).then_some(cohort.vitals.as_deref()).flatten()
    }

    pub(crate) fn genome_of(&self, id: Id, e: &Entity) -> Option<&Arc<Genome>> {
        let line = self.state.lineages.get(&e.lineage)?;
        self.vitals_of(id).map_or(line.genome.as_ref(), |vitals| vitals.genome(line))
    }
}
