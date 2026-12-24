use super::*;

struct Bid {
    eater: usize,
    target: usize,
    carrion: bool,
    quantity: u64,
}

impl Place<'_> {
    /// The bites a kind's hungry members take in the window. A member bites on its turns until
    /// it holds its fill: the rule's fullness, or all its body has room for, and the window's
    /// upkeep on top. A bite leaves it `kept` thousandths of a unit.
    fn turns(&self, b: &Biology, f: &Form, rows: &mut [Row], kept: u64) -> u64 {
        let mut all = 0u64;
        for r in &mut rows[f.start..f.dormant] {
            r.turns = 0;
            if r.count == 0 {
                continue;
            }
            let each = r.held.saturating_add(r.room);
            let upkeep = self.clock(r, b.upkeep_period).saturating_mul(b.upkeep);
            let fed = b.fullness.min(each).saturating_add(upkeep);
            // The tissue is spread evenly: `over` members hold one unit more than the rest.
            let (holds, over) = (r.matter / r.count, r.matter % r.count);
            let (mut hungry, mut needed) = (0u64, 0u64);
            for (holds, members) in [(holds, r.count - over), (holds + 1, over)] {
                if members == 0 || holds >= fed {
                    continue;
                }
                let short = u128::from(fed - holds) * 1000;
                // A gated eater's last bite may carry it past its fullness; one that eats while it has room stops short.
                let bites = if b.fullness == u64::MAX { short / u128::from(kept) } else { short.div_ceil(u128::from(kept)) };
                hungry += members;
                needed = needed.saturating_add(members.saturating_mul(wide(bites)));
            }
            if hungry == 0 {
                continue;
            }
            // A deliberating kind takes one turn each pace; the last part of a turn is settled by a draw.
            let offered = if b.feed_paced {
                fraction(hungry.saturating_mul(self.now - r.from), 1, b.feed_period, self.draw(b, 1, r.first))
            } else {
                hungry.saturating_mul(self.clock(r, b.feed_period))
            };
            r.turns = offered.min(needed);
            all = all.saturating_add(r.turns);
        }
        all
    }

    /// Every eater's bites land across what it can find, in proportion to each food's weight;
    /// a bite takes one part of one body, and each food is shared among its bidders.
    /// Thin food is hard to find: bites are met in the share `found / (found + search)`.
    pub(super) fn meals(&self, at: &mut [Form], rows: &mut [Row], tally: &mut Tally) -> Result<()> {
        // The last few of a line at a place cannot be found, whatever bodies they wear.
        let mut lines: BTreeMap<&str, u64> = BTreeMap::new();
        for f in at.iter() {
            *lines.entry(self.plan.forms[f.form].lineage.as_str()).or_default() += f.members;
        }
        for f in at.iter_mut() {
            let all = lines[self.plan.forms[f.form].lineage.as_str()];
            f.reach = f.supply - share(f.supply, all.min(self.daily.refuge), all);
        }
        let mut bids: Vec<Bid> = Vec::new();
        let mut means = vec![0u64; at.len()];
        for i in 0..at.len() {
            let b = &self.plan.forms[at[i].form];
            if b.meal == 0 || b.feed_period == 0 || at[i].members == 0 {
                continue;
            }
            let start = bids.len();
            let (mut weights, mut bites): (Vec<u128>, Vec<u64>) = (Vec::new(), Vec::new());
            let mut found = 0u128;
            for (j, t) in at.iter().enumerate() {
                let Some(&[live, dead]) = self.plan.links.get(&(at[i].form, t.form)) else { continue };
                let held = u128::from(self.plan.forms[t.form].held.max(1));
                let reach = if i == j && t.members < 2 { 0 } else { t.reach };
                for (carrion, weight, there, bite) in [(false, live, reach, t.bite[0]), (true, dead, t.carrion, t.bite[1])] {
                    if weight == 0 || there == 0 {
                        continue;
                    }
                    let w = if weight == 1 { u128::from(there) } else { (u128::from(there) * u128::from(weight) / held).max(1) };
                    weights.push(w);
                    // A bite takes the part it lands on, and no more than the eater's meal.
                    bites.push(bite.min(b.meal.saturating_mul(1000)).max(1));
                    found += u128::from(there);
                    bids.push(Bid { eater: i, target: j, carrion, quantity: 0 });
                }
            }
            let total: u128 = weights.iter().sum();
            let mean = match total {
                0 => b.meal.saturating_mul(1000),
                _ => wide(weights.iter().zip(&bites).map(|(w, bite)| w * u128::from(*bite)).sum::<u128>() / total).max(1),
            };
            let dung = match (b.leaves_dung, self.rules.detritus.as_ref()) {
                (true, Some(rule)) => wide(u128::from(mean) * u128::from(rule.share[0]) / u128::from(rule.share[1].max(1))),
                _ => 0,
            };
            let turns = self.turns(b, &at[i], rows, mean.saturating_sub(dung).max(1));
            let ask = wide(u128::from(turns) * u128::from(mean) / 1000);
            (at[i].turns, at[i].unfed, means[i]) = (turns, turns, mean);
            tally.asked += ask;
            if found == 0 || turns == 0 {
                continue;
            }
            let half = u128::from(self.daily.search) * u128::from(ask) / 1000;
            let got = wide(u128::from(turns) * found / (found + half).max(1)).max(1).min(turns);
            let pivot = self.draw(b, 3, 0) as usize % weights.len();
            let (mut through, mut prior) = (0u128, 0u64);
            for k in (pivot..weights.len()).chain(0..pivot) {
                through += weights[k];
                let upto = wide(u128::from(got) * through / total);
                let bid = &mut bids[start + k];
                bid.quantity = fraction(upto - prior, bites[k], 1000, self.draw(b, 4, k as u64));
                prior = upto;
                if bid.quantity == 0 {
                    continue;
                }
                let t = &mut at[bid.target];
                if bid.carrion { t.gone.ask(bid.quantity)? } else { t.live.ask(bid.quantity)? }
            }
        }
        for bid in bids.iter().filter(|b| b.quantity > 0) {
            let t = &mut at[bid.target];
            let (reach, carrion) = (t.reach, t.carrion);
            let earned = if bid.carrion { t.gone.award(bid.quantity, carrion) } else { t.live.award(bid.quantity, reach) };
            at[bid.eater].food += earned;
            tally.eaten += earned;
        }
        for (f, mean) in at.iter_mut().zip(means) {
            let met = wide(u128::from(f.food) * 1000 / u128::from(mean.max(1)));
            f.unfed = f.turns.saturating_sub(met);
        }
        Ok(())
    }
}
