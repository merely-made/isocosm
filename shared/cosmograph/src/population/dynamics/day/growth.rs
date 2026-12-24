use super::*;

impl Place<'_> {
    /// Growth from light and soil, the scarce draw, dung and partner trade, each rationed across the place.
    pub(super) fn growth(&self, at: &mut [Form], rows: &mut [Row], ground: &mut Ground, tally: &mut Tally) {
        if at.is_empty() {
            return;
        }
        let mut wants: Vec<Vec<u64>> = vec![Vec::new(); at.len()];
        let (mut light, mut soil) = (0u128, [0u128; 4]);
        for (i, f) in at.iter().enumerate() {
            let b = &self.plan.forms[f.form];
            let unit: u64 = b.production.cost.iter().sum();
            if b.production_period == 0 || (b.needs_habitable[0] && !self.habitable) || unit == 0 {
                continue;
            }
            // The scarce draw feeds the canopy through the window while the ground holds it.
            let draws = match self.rules.nutrients.as_ref() {
                Some(rule) if b.tuned > 0 && ground.soil[..rule.axes as usize].iter().all(|held| *held >= rule.uptake) => rule.uptake,
                _ => 0,
            };
            for r in &rows[f.start..f.dormant] {
                let acts = self.grows(b, r, draws);
                let acts = acts.min(r.limit().saturating_sub(r.matter) / unit);
                wants[i].push(acts);
                light += u128::from(acts) * u128::from(b.production.light);
                for (a, cost) in b.production.cost.iter().enumerate() {
                    soil[a] += u128::from(acts) * u128::from(*cost);
                }
            }
        }
        let mut ration = (1u128, 1u128);
        for (have, need) in std::iter::once((ground.light, light)).chain((0..4).map(|a| (ground.soil[a], soil[a]))) {
            if need > u128::from(have) && u128::from(have) * ration.1 < ration.0 * need {
                ration = (u128::from(have), need);
            }
        }
        for (i, f) in at.iter().enumerate() {
            let b = &self.plan.forms[f.form];
            let unit: u64 = b.production.cost.iter().sum();
            for (r, want) in rows[f.start..f.dormant].iter_mut().zip(&wants[i]) {
                let granted = ground.fix(&b.production, wide(u128::from(*want) * ration.0 / ration.1));
                r.gain += granted * unit;
                tally.fixed += granted * unit;
            }
        }
        let pivot = mix(self.key ^ 0x5eed) as usize % at.len();
        for i in (pivot..at.len()).chain(0..pivot) {
            let f = at[i];
            let b = &self.plan.forms[f.form];
            if f.members == 0 {
                continue;
            }
            let active = f.start..f.dormant;
            if b.tuned > 0 && let Some(rule) = self.rules.nutrients.as_ref() {
                for r in &mut rows[active.clone()] {
                    let mut acts = r.count.min(r.matter).saturating_mul(self.clock(r, b.tuned));
                    acts = acts.min(r.limit().saturating_sub(r.matter + r.gain) / rule.uptake.max(1));
                    for pass in (1..=4).rev() {
                        let axis = (0..rule.axes as usize).min_by_key(|&a| ground.soil[a]).unwrap_or(0);
                        let took = acts.div_ceil(pass).min(ground.soil[axis] / rule.uptake.max(1));
                        ground.take(axis, took * rule.uptake);
                        r.gain += took * rule.uptake;
                        tally.fixed += took * rule.uptake;
                        acts -= acts.div_ceil(pass).min(acts);
                    }
                }
            }
            if b.takes_dung > 0 && let Some(rule) = self.rules.detritus.as_ref() {
                for r in &mut rows[active.clone()] {
                    let mouths = r.count - r.holding(b.dung_cap);
                    let bites = mouths.saturating_mul(self.clock(r, b.takes_dung)).min(ground.dung / rule.bite.max(1));
                    ground.dung -= bites * rule.bite;
                    ground.soil[0] += bites * (rule.bite - rule.kept);
                    r.gain += bites * rule.kept;
                    tally.recycled += bites * rule.bite;
                }
            }
            if b.exchange > 0 && (self.habitable || !b.needs_habitable[1]) && let Some(rule) = self.rules.mutualism.as_ref() {
                let pairs: Vec<usize> = (0..at.len())
                    .filter(|&j| j != i && at[j].members > 0 && self.plan.partners.get(&(f.form, at[j].form)) == Some(&true))
                    .collect();
                if pairs.is_empty() || rule.sugar < rule.fee || rule.sugar == 0 {
                    continue;
                }
                let j = pairs[self.draw(b, 22, 0) as usize % pairs.len()];
                let unit: u64 = b.trade.cost.iter().sum();
                let mut given = 0;
                for r in &mut rows[active.clone()] {
                    let mut acts = self.fixing(&b.trade, b.exchange, r);
                    acts = acts.min((r.matter + r.gain - r.lost) / rule.sugar).min(at[j].members);
                    if unit > rule.sugar {
                        acts = acts.min(r.limit().saturating_sub(r.matter + r.gain) / (unit - rule.sugar));
                    }
                    let times = ground.fix(&b.trade, acts);
                    r.gain += times * unit;
                    r.lost += times * rule.sugar;
                    tally.fixed += times * unit;
                    given += times;
                }
                ground.soil[0] += given * rule.fee;
                let (theirs, mut left) = (at[j], given * (rule.sugar - rule.fee));
                let mut members = theirs.members;
                for r in &mut rows[theirs.start..theirs.dormant] {
                    let part = share(left, r.count, members);
                    members -= r.count;
                    left -= part;
                    r.gain += part;
                }
                ground.soil[0] += left;
            }
        }
    }
}
