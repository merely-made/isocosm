use super::{hosting::{Guest, held}, *};
use crate::{anatomy::books, genome::Vitals};

const YOUNGER: Tick = 96;

struct Stand<'a> {
    firsts: Vec<(Id, u64)>,
    bare: Arc<Entity>,
    life: Life,
    born: Tick,
    count: u64,
    lead: u64,
    pinned: bool,
    carries: Vec<usize>,
    vitals: Option<&'a Vitals>,
}

impl Stand<'_> {
    fn joins(&self, other: &Self) -> bool {
        let (a, b) = (&self.bare, &other.bare);
        !self.pinned && !other.pinned && self.life == other.life && a.lineage == b.lineage && a.branch() == b.branch()
    }

    fn alike(&self, other: &Self) -> bool {
        self.joins(other) && self.carries == other.carries && (Arc::ptr_eq(&self.bare, &other.bare) || self.bare == other.bare)
    }

    fn same(&self, other: &Self) -> bool {
        self.alike(other) && self.born == other.born && self.vitals == other.vitals
    }

    fn gap(&self, other: &Self) -> u64 {
        let born = self.born.abs_diff(other.born);
        match (self.vitals, other.vitals) {
            (Some(a), Some(b)) => (born / YOUNGER).saturating_add(a.distance(b)),
            _ => born,
        }
    }

    fn order(&self, other: &Self, rest: impl Fn(&Self, &Self) -> std::cmp::Ordering) -> std::cmp::Ordering {
        let (a, b) = (&self.bare, &other.bare);
        (a.lineage.cmp(&b.lineage))
            .then_with(|| a.branch().cmp(&b.branch()))
            .then_with(|| self.life.cmp(&other.life))
            .then_with(|| rest(self, other))
            .then_with(|| (self.born, self.firsts[0].0).cmp(&(other.born, other.firsts[0].0)))
    }

    fn absorb(&mut self, other: Self) {
        let all = u128::from(self.count) + u128::from(other.count);
        let born = (u128::from(self.born) * u128::from(self.count) + u128::from(other.born) * u128::from(other.count)) / all.max(1);
        self.born = born as Tick;
        if other.lead > self.lead {
            (self.bare, self.lead, self.vitals) = (other.bare, other.lead, other.vitals);
        }
        self.count += other.count;
        self.firsts.extend(other.firsts);
    }
}

fn close<'a>(stands: &mut Vec<Stand<'a>>, cap: usize, may: impl Fn(&Stand<'a>, &Stand<'a>) -> bool) -> bool {
    if stands.len() <= cap {
        return true;
    }
    let gap = |all: &[Stand<'a>], i: usize| may(&all[i - 1], &all[i]).then(|| all[i - 1].gap(&all[i]));
    let mut gaps: Vec<Option<u64>> = (1..stands.len()).map(|i| gap(stands, i)).collect();
    while stands.len() > cap {
        let closest = gaps.iter().enumerate().filter_map(|(k, gap)| Some(((*gap)?, k))).min();
        let Some((_, k)) = closest else { return false };
        let other = stands.remove(k + 1);
        stands[k].absorb(other);
        gaps.remove(k);
        if k > 0 {
            gaps[k - 1] = gap(stands, k);
        }
        if k < gaps.len() {
            gaps[k] = gap(stands, k + 1);
        }
    }
    true
}

impl Simulation {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn cap(
        &mut self,
        daily: &Daily,
        key: u64,
        standing: Vec<Id>,
        pinned: &BTreeSet<Id>,
        guests: &[Guest],
        plan: &mut Plan,
        seen: &mut HashMap<usize, Seen>,
        tally: &mut Tally,
    ) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let mut stands: Vec<Stand<'_>> = Vec::with_capacity(standing.len());
        for first in standing {
            let group = &self.state.population.groups[&first];
            let Some(s) = plan.see(seen, &genesis.rules, &self.state.lineages, group)? else { continue };
            stands.push(Stand {
                vitals: group.vitals.as_deref(),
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
        let mut merged: Vec<Stand<'_>> = Vec::with_capacity(stands.len());
        for s in stands {
            match merged.last_mut() {
                Some(last) if last.same(&s) => last.absorb(s),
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
        let merged: Vec<_> = merged.into_iter().filter(|s| s.firsts.len() > 1).map(|s| (s.firsts, s.born, s.count)).collect();
        for (firsts, born, count) in merged {
            let mut pick = mix(key ^ firsts[0].0) % count.max(1);
            let lead = firsts
                .iter()
                .position(|(_, n)| {
                    let here = pick < *n;
                    pick = pick.saturating_sub(*n);
                    here
                })
                .unwrap_or(0);
            tally.merged += firsts.len() as u64 - 1;
            self.fuse(&firsts, lead, born)?;
        }
        Ok(())
    }

    fn fuse(&mut self, firsts: &[(Id, u64)], lead: usize, born: Tick) -> Result<()> {
        let population = &self.state.population;
        let kept = &population.groups[&firsts[lead].0];
        let (mut body, vitals) = (Arc::clone(&kept.entity), kept.vitals.clone());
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
        group.vitals = vitals;
        Ok(())
    }
}
