use super::{meals::Bid, *};
use crate::{
    genome::{Act, Day, Mouthful, Role, live, mouthful, odour, sized},
    mosaic::ports::admission::Cause,
};

fn times(all: u64, count: u64, draw: u64) -> u64 {
    all / count.max(1) + u64::from(draw % count.max(1) < all % count.max(1))
}

impl Form {
    fn smell(&self, rows: &[Row], g: &crate::genome::Genetics, line: &str) -> Option<u16> {
        let genome = rows[self.start..self.end].iter().find_map(|r| r.genome.as_ref())?;
        Some(odour(genome.program(g).smell, line))
    }

    fn hidden(&self, rows: &[Row], slips: u8) -> u64 {
        let hides = |r: &&Row| r.vitals.as_ref().is_some_and(|v| v.acting(Act::Still) || v.acting(Act::Dash));
        let hidden: u64 = rows[self.start..self.dormant].iter().filter(hides).map(|r| r.count).sum();
        share(hidden, u64::from(slips), 256) * 256 / self.members.max(1)
    }
}

impl Place<'_> {
    pub(super) fn likes(&self, at: &[Form], rows: &[Row]) -> Option<Vec<(Option<u16>, u64)>> {
        let g = self.rules.genome.as_ref()?;
        Some(at.iter().map(|f| (f.smell(rows, g, &self.plan.forms[f.form].lineage), f.hidden(rows, g.slips))).collect())
    }

    pub(super) fn takes(&self, eater: &Form, rows: &[Row], (smell, hidden): (Option<u16>, u64), carrion: bool) -> u64 {
        let Some(g) = &self.rules.genome else { return 256 };
        let fuel = g.role(Role::Fuel);
        let refused: u64 = rows[eater.start..eater.dormant]
            .iter()
            .filter_map(|r| r.vitals.as_ref().zip(smell).map(|(v, smell)| (r.count, v, smell)))
            .filter(|(_, v, _)| !v.memories.is_empty())
            .map(|(count, v, smell)| count * u64::from(v.refuses(g, smell, v.levels[fuel])))
            .sum();
        let left = 256 - (refused / eater.members.max(1)).min(255);
        if carrion { left } else { (left * (256 - hidden.min(255)) / 256).max(1) }
    }

    pub(super) fn bodies(&self, at: &[Form], bids: &[Bid], rows: &mut [Row]) {
        let (Some(g), Some(around)) = (&self.rules.genome, self.around) else { return };
        let mut around = around.clone();
        let first = self.from / g.step + 1;
        for (i, f) in at.iter().enumerate() {
            let b = &self.plan.forms[f.form];
            let eaten: Vec<&Bid> = bids.iter().filter(|bid| bid.eater == i && bid.earned > 0).collect();
            let food: u64 = eaten.iter().map(|bid| bid.earned).sum();
            let bitten = bids.iter().filter(|bid| bid.target == i && !bid.carrion && bid.earned > 0).max_by_key(|bid| bid.earned);
            for at_row in f.start..f.dormant {
                let r = &rows[at_row];
                let Some(genome) = r.genome.clone().filter(|_| r.count > 0) else { continue };
                let program = genome.program(g);
                let key = self.draw(b, 50, r.first);
                let bites = (r.meal.saturating_mul(1000) / f.mean.max(1)).max(u64::from(r.meal > 0));
                let meals: Vec<Mouthful> = (0..times(bites, r.count, mix(key ^ 1)).min(self.lit.len() as u64))
                    .filter_map(|k| self.mouthful(f, at, rows, &eaten, food, mix(key ^ (k + 2).wrapping_mul(0x9e37_79b9))))
                    .collect();
                let (mut hits, mut bite) = (0, Vec::new());
                if let Some(bid) = bitten.filter(|_| r.lost > 0) {
                    let eater = &at[bid.eater];
                    hits = times((r.lost.saturating_mul(1000) / eater.mean.max(1)).max(1), r.count, mix(key ^ 0xb17e));
                    if let Some(theirs) = rows[eater.start..eater.dormant].iter().find_map(|r| r.genome.as_ref()).filter(|_| hits > 0) {
                        let size = self.plan.forms[eater.form].cells;
                        bite = theirs.program(g).bite.clone();
                        bite.iter_mut().for_each(|d| d.level = sized(d.level, size, b.cells));
                    }
                }
                let start = first.max(r.from / g.step + 1);
                let day = Day {
                    g,
                    program,
                    lit: &self.lit[((start - first) as usize).min(self.lit.len())..],
                    first: start,
                    held: r.matter / r.count,
                    fed: r.meal / r.count,
                    rooted: self.plan.samples.get(f.form).is_some_and(|e| crate::genome::rooted(e)),
                    count: r.count,
                    meals: &meals,
                    hits,
                    bite: &bite,
                };
                let r = &mut rows[at_row];
                let Some(vitals) = r.vitals.as_mut() else { continue };
                r.lived = live(vitals, &day, &mut around);
                r.lived.ready |= !program.has(Act::Breed);
                if b.wake_period == 0 {
                    r.lived.sleeps = false;
                }
            }
        }
    }

    fn mouthful(&self, f: &Form, at: &[Form], rows: &[Row], eaten: &[&Bid], food: u64, draw: u64) -> Option<Mouthful> {
        let g = self.rules.genome.as_ref()?;
        let mut pick = draw.checked_rem(food)?;
        let bid = eaten.iter().find(|bid| {
            let here = pick < bid.earned;
            pick = pick.saturating_sub(bid.earned);
            here
        })?;
        let prey = &at[bid.target];
        let (mine, theirs) = (&self.plan.forms[f.form], &self.plan.forms[prey.form]);
        let harm = self.plan.harms.get(&(f.form, prey.form)).and_then(|h| h[usize::from(bid.carrion)]);
        let extra = match harm {
            Some(Cause::Tough) => g.world_id("fibre").map(|id| (id, g.tough)),
            Some(Cause::Flesh) => g.world_id("aged").map(|id| (id, g.spoiled)),
            None => None,
        };
        let lies = if bid.carrion { prey.dead..prey.end } else { prey.start..prey.dormant };
        let all: u64 = rows[lies.clone()].iter().map(|r| r.count).sum();
        let mut pick = mix(draw).checked_rem(all)?;
        let body = rows[lies].iter().find(|r| {
            let here = pick < r.count;
            pick = pick.saturating_sub(r.count);
            here
        })?;
        let program = body.genome.as_ref()?.program(g);
        Some(mouthful(program, odour(program.smell, &theirs.lineage), |level| sized(level, theirs.cells, mine.cells), extra))
    }

    pub(super) fn paid(&self, b: &Biology, r: &Row, m: u64) -> (u64, u64) {
        let Some(g) = &self.rules.genome else { return (0, 0) };
        let cells = b.cells.max(1);
        let gone = r.lived.wounds * u64::from(g.wound) + if r.lived.shed > 0 { b.limb } else { 0 };
        let due = r.count.saturating_mul(r.lived.due).saturating_add(share(m, gone.min(cells - 1), cells));
        (due.min(m), if r.lived.wounds * u64::from(g.wound) >= cells { r.count } else { 0 })
    }

    pub(super) fn worked(&self, r: &Row, acts: u64) -> u64 {
        match r.lived.steps {
            0 => acts,
            steps => share(acts, steps - r.lived.shut, steps),
        }
    }
}
