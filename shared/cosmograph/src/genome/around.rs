use super::{Event, Genetics, Haze, Reads, chemical::SHARED};
use crate::{rules::Rules, schema::{Site, Tick}, simulation::Simulation};

const LIT: i64 = 170;
const PARCHED: i64 = 40;
const DRY: u8 = 60;

#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    pub events: u16,
    pub water: u8,
    pub nutrient: u8,
    pub scarce: u8,
    pub dawn: bool,
    pub moving: bool,
    pub air: Haze,
    pub ground: Haze,
}

pub(super) fn full(held: u64, half: u64) -> u8 {
    (u128::from(held) * 255 / (u128::from(held) + u128::from(half.max(1)))) as u8
}

impl Around {
    fn of(rules: &Rules, g: &Genetics, site: &Site, from: Tick, now: Tick, lit: bool) -> Self {
        let has = |key: &str| site.conditions.get(key).copied();
        let habitable = has("world:habitable").unwrap_or(1) > 0;
        let drowned = match (has("terrain:elevation"), has("terrain:water")) {
            (Some(height), Some(sea)) => height <= sea,
            _ => false,
        };
        let water = match (drowned, habitable) {
            (true, _) => 255,
            (_, true) => LIT as u8,
            _ => PARCHED as u8,
        };
        let soil = |key: &str| site.accounts.get(key).copied().unwrap_or(0);
        let axes = rules.nutrients.as_ref().map_or(1, |n| n.axes);
        let scarce = (1..axes).map(|a| soil(&crate::ecology::axis(a))).min().unwrap_or(0);
        let mut events = if lit { Event::Light.bit() } else { Event::Dark.bit() };
        if !habitable {
            events |= Event::Cold.bit();
        }
        if water < DRY {
            events |= Event::Dry.bit();
        }
        Self {
            events,
            water,
            nutrient: full(soil("world:soil"), 64),
            scarce: full(scarce, 64),
            dawn: now / g.day != from / g.day,
            ..Self::default()
        }
    }

    pub(super) fn lights(&mut self, lit: bool) {
        let (on, off) = if lit { (Event::Light, Event::Dark) } else { (Event::Dark, Event::Light) };
        self.events = self.events & !off.bit() | on.bit();
    }

    pub(super) fn read(&self, levels: &mut [u8], g: &Genetics, fuel: u8) {
        for (level, shared) in levels.iter_mut().zip(&g.shared[..SHARED]) {
            match shared.reads {
                Some(Reads::Fuel) => *level = fuel,
                Some(Reads::Water) => *level = self.water,
                Some(Reads::Nutrient) => *level = self.nutrient,
                Some(Reads::Scarce) => *level = self.scarce,
                None => {},
            }
        }
    }
}

impl Simulation {
    pub(crate) fn around(&self, site_id: crate::schema::Id, from: Tick, now: Tick) -> Option<Around> {
        let rules = &self.genesis.rules;
        let g = rules.genome.as_ref()?;
        let site = self.state.sites.get(&site_id)?;
        let lit = self.sun.credit(rules, now, 1000) > 0;
        let mut around = Around::of(rules, g, site, from, now, lit);
        around.air = self.air_at(site_id);
        around.ground = self.state.haze.get(&site_id).map(|h| h.ground.clone()).unwrap_or_default();
        Some(around)
    }
}
