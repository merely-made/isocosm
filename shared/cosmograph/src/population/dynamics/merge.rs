use super::{hosting::{Guest, held}, *};
use crate::anatomy::books;

struct Stand {
    firsts: Vec<(Id, u64)>,
    /// The body apart from its holdings and birth; the largest member group's, once groups join.
    bare: Arc<Entity>,
    life: Life,
    born: Tick,
    count: u64,
    lead: u64,
    pinned: bool,
    /// The hosted stocks its members hold some of, by guest.
    carries: Vec<usize>,
}

impl Stand {
    /// One line and branch in one state of life, and nobody points at a member.
    fn joins(&self, other: &Self) -> bool {
        let (a, b) = (&self.bare, &other.bare);
        !self.pinned && !other.pinned && self.life == other.life && a.lineage == b.lineage && a.branch() == b.branch()
    }

    /// The same body apart from what it holds and when it was born, carrying the same stocks.
    fn alike(&self, other: &Self) -> bool {
        self.joins(other) && self.carries == other.carries && (Arc::ptr_eq(&self.bare, &other.bare) || self.bare == other.bare)
    }

    /// Line, branch and state of life, then `rest`: the order the joins walk.
    fn order(&self, other: &Self, rest: impl Fn(&Self, &Self) -> std::cmp::Ordering) -> std::cmp::Ordering {
        let (a, b) = (&self.bare, &other.bare);
        (a.lineage.cmp(&b.lineage))
            .then_with(|| a.branch().cmp(&b.branch()))
            .then_with(|| self.life.cmp(&other.life))
            .then_with(|| rest(self, other))
            .then_with(|| (self.born, self.firsts[0].0).cmp(&(other.born, other.firsts[0].0)))
    }

    fn absorb(&mut self, other: Stand) {
        let all = u128::from(self.count) + u128::from(other.count);
        let born = (u128::from(self.born) * u128::from(self.count) + u128::from(other.born) * u128::from(other.count)) / all.max(1);
        self.born = born as Tick;
        if other.lead > self.lead {
            (self.bare, self.lead) = (other.bare, other.lead);
        }
        self.count += other.count;
        self.firsts.extend(other.firsts);
    }
}

/// Joins the neighbours closest in age that `may` join until `cap` stand; false if some could not.
fn close(stands: &mut Vec<Stand>, cap: usize, may: impl Fn(&Stand, &Stand) -> bool) -> bool {
    while stands.len() > cap {
        let closest = (1..stands.len())
            .filter(|&i| may(&stands[i - 1], &stands[i]))
            .min_by_key(|&i| (stands[i].born.abs_diff(stands[i - 1].born), i));
        let Some(i) = closest else { return false };
        let other = stands.remove(i);
        stands[i - 1].absorb(other);
    }
    true
}

impl Simulation {
    /// Holds a settled place to its group cap. Like bodies born together always join. Past the cap
    /// the closest in age join: like bodies first, then unlike bodies of one line and branch, where
    /// one body drawn by head count stands for all. Lines and branches never join each other.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn cap(
        &mut self,
        daily: Daily,
        key: u64,
        standing: Vec<Id>,
        pinned: &BTreeSet<Id>,
        guests: &[Guest],
        plan: &mut Plan,
        seen: &mut HashMap<usize, Seen>,
        tally: &mut Tally,
    ) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let mut stands: Vec<Stand> = Vec::with_capacity(standing.len());
        for first in standing {
            let group = &self.state.population.groups[&first];
            let Some(s) = plan.see(seen, &genesis.rules, &self.state.lineages, group)? else { continue };
            stands.push(Stand {
                firsts: vec![(first, group.count)],
                bare: s.bare,
                life: s.life,
                born: group.entity.born,
                count: group.count,
                lead: group.count,
                pinned: group.entity.authored.is_some() || pinned.range(first..first.saturating_add(group.count)).next().is_some(),
                carries: (0..guests.len()).filter(|g| held(group, &guests[*g].key).is_ok_and(|n| n > 0)).collect(),
            });
        }
        stands.sort_by(|a, b| a.order(b, |a, b| a.bare.cmp(&b.bare).then_with(|| a.carries.cmp(&b.carries))));
        let mut merged: Vec<Stand> = Vec::with_capacity(stands.len());
        for s in stands {
            match merged.last_mut() {
                Some(last) if last.alike(&s) && last.born == s.born => last.absorb(s),
                _ => merged.push(s),
            }
        }
        let cap = daily.groups as usize;
        if !close(&mut merged, cap, Stand::alike) {
            merged.sort_by(|a, b| a.order(b, |_, _| std::cmp::Ordering::Equal));
            if !close(&mut merged, cap, Stand::joins) {
                tally.over_cap += (merged.len() - cap) as u64;
            }
        }
        for s in merged.into_iter().filter(|s| s.firsts.len() > 1) {
            let mut pick = mix(key ^ s.firsts[0].0) % s.count.max(1);
            let lead = s
                .firsts
                .iter()
                .position(|(_, n)| {
                    let here = pick < *n;
                    pick = pick.saturating_sub(*n);
                    here
                })
                .unwrap_or(0);
            tally.merged += s.firsts.len() as u64 - 1;
            self.fuse(&s.firsts, lead, s.born)?;
        }
        Ok(())
    }

    /// Joins cohorts under one body; the pool carries what the others held beyond it.
    fn fuse(&mut self, firsts: &[(Id, u64)], lead: usize, born: Tick) -> Result<()> {
        let population = &self.state.population;
        let mut body = Arc::clone(&population.groups[&firsts[lead].0].entity);
        if body.born != born {
            Arc::make_mut(&mut body).born = born;
        }
        let own = books(&body);
        let mut pool = Pool::new();
        let mut offspring = None;
        let mut count = 0u64;
        for (first, _) in firsts {
            let g = &population.groups[first];
            count += g.count;
            crate::lineage::offspring::merge(&mut offspring, g.offspring.as_ref());
            let theirs = books(&g.entity);
            let keys: BTreeSet<&Key> = theirs.keys().chain(own.keys()).collect();
            for k in keys {
                let gap = i128::from(*theirs.get(k).unwrap_or(&0)) - i128::from(*own.get(k).unwrap_or(&0));
                *pool.entry(k.clone()).or_default() += gap * i128::from(g.count);
            }
            for (k, v) in &g.pool {
                *pool.entry(k.clone()).or_default() += v;
            }
        }
        pool.retain(|_, v| *v != 0);
        let next = population.next_id;
        next.checked_add(count).ok_or("identity exhausted")?;
        if let Some(j) = &mut self.journal {
            for (first, _) in firsts {
                j.group(*first, self.state.population.groups.get(first));
            }
            j.group(next, None);
        }
        let population = &mut self.state.population;
        for (first, _) in firsts {
            population.groups.remove(first);
        }
        let band = population.insert(body, count)?;
        let group = population.groups.get_mut(&band).expect("inserted above");
        group.pool = pool;
        group.offspring = offspring;
        Ok(())
    }
}
