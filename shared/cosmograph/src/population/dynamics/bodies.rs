use super::{allocate::share, rows::Row, *};
use crate::genome::{Emitted, Vitals, mutated};

const SORTS: u64 = 3;

impl Simulation {
    pub(super) fn lit_steps(&self, from: Tick, now: Tick, known: &mut BTreeMap<Tick, Arc<[bool]>>) -> Arc<[bool]> {
        let rules = &self.genesis.rules;
        let step = rules.genome.as_ref().map_or(1, |g| g.step);
        let lit = known.entry(from).or_insert_with(|| {
            (from / step + 1..=now / step).map(|n| self.sun.credit(rules, n * step, 1000) > 0).collect()
        });
        Arc::clone(lit)
    }

    pub(super) fn exhale(&mut self, site: Id, rows: &[Row], steps: u64) {
        if self.genesis.rules.genome.is_none() || steps == 0 {
            return;
        }
        let rotting = rows.iter().filter(|r| r.life == Life::Dead).map(|r| r.count).sum();
        let mut all = self.stench(site, rotting);
        all.air.iter_mut().for_each(|(_, n)| *n *= steps);
        for r in rows {
            for (mine, theirs) in [(&mut all.air, &r.lived.emitted.air), (&mut all.ground, &r.lived.emitted.ground)] {
                theirs.iter().for_each(|&(id, n)| Emitted::add(mine, id, n));
            }
        }
        self.breathe(site, steps, &all);
    }

    pub(super) fn litters(&self, r: &Row, young: u64, to: Id) -> Vec<(u64, Option<Box<Vitals>>)> {
        let (Some(g), Some(vitals), Some(genome)) = (&self.genesis.rules.genome, &r.vitals, &r.genome) else {
            return vec![(young, None)];
        };
        let seed = crate::draw(self.genesis.dynamics_seed(), "genome:litter", &[r.first, self.state.tick, to]);
        let changed = fraction(young, u64::from(genome.rate(g).min(1000)), 1000, seed).min(young);
        let mut out = Vec::new();
        let (mut left, sorts) = (changed, changed.min(SORTS));
        for k in 0..sorts {
            let count = share(left, 1, sorts - k).max(1);
            if let Some(own) = mutated(genome, g, crate::draw(seed, "genome:sort", &[k])) {
                out.push((count, Some(Box::new(vitals.newborn(g, genome, Some(Arc::new(own)))))));
                left -= count;
            }
        }
        let same = young - out.iter().map(|(n, _)| n).sum::<u64>();
        if same > 0 {
            out.insert(0, (same, Some(Box::new(vitals.newborn(g, genome, vitals.own.clone())))));
        }
        out
    }
}
