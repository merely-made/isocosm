use super::*;
use crate::simulation::Genesis;

#[derive(Clone, Debug, Default)]
pub(super) struct Basis {
    genesis: Weak<Genesis>,
    immediate: bool,
    routes: BTreeMap<Id, Vec<Route>>,
    conditions: BTreeMap<Id, BTreeMap<Key, i64>>,
    settled: BTreeSet<Id>,
}

impl Basis {
    fn of(genesis: &Arc<Genesis>, state: &State) -> Self {
        let sites = &state.sites;
        Self {
            genesis: Arc::downgrade(genesis),
            immediate: state.movement.immediate(),
            routes: sites.iter().map(|(id, s)| (*id, s.routes.clone())).collect(),
            conditions: sites.iter().map(|(id, s)| (*id, s.conditions.clone())).collect(),
            settled: state.settled.clone(),
        }
    }
}

impl Filed {
    pub(crate) fn build(genesis: &Arc<Genesis>, state: &State) -> Option<Self> {
        let rules = &genesis.rules;
        let immediate = state.movement.immediate();
        let gated: BTreeMap<Key, Gates> = rules
            .processes
            .values()
            .filter(|p| p.period.is_some())
            .map(|p| (p.id.clone(), Gates::of(p, rules).residing(p, &state.sites, immediate).reading(p, rules).drawing(p, genesis)))
            .filter(|(_, g)| !g.none())
            .collect();
        if gated.is_empty() {
            return None;
        }
        let mut filed = Self::new(&state.population, gated, &World::of(state, rules));
        filed.basis = Basis::of(genesis, state);
        Some(filed)
    }

    pub(crate) fn answers(&self, genesis: &Arc<Genesis>, state: &State) -> bool {
        let b = &self.basis;
        std::ptr::eq(b.genesis.as_ptr(), Arc::as_ptr(genesis))
            && b.immediate == state.movement.immediate()
            && b.routes.len() == state.sites.len()
            && state.sites.iter().all(|(id, s)| b.routes.get(id) == Some(&s.routes))
    }

    pub(crate) fn reconcile(&mut self, state: &State, rules: &Rules) {
        let world = World::of(state, rules);
        let population = &state.population;
        if self.basis.settled != state.settled {
            let turned: Vec<Id> = self.basis.settled.symmetric_difference(&state.settled).copied().collect();
            for site in turned {
                self.touch_site(population, site, &world);
            }
            self.basis.settled = state.settled.clone();
        }
        let same = |f: &Filing, e: &Arc<Entity>| std::ptr::eq(f.body.as_ptr(), Arc::as_ptr(e));
        let mut firsts: Vec<Id> = Vec::new();
        let mut kept = self.filings.iter().peekable();
        for (first, g) in &population.groups {
            while let Some((gone, _)) = kept.next_if(|(f, _)| *f < first) {
                firsts.push(*gone);
            }
            if !kept.next_if(|(f, _)| *f == first).is_some_and(|(_, f)| same(f, &g.entity)) {
                firsts.push(*first);
            }
        }
        firsts.extend(kept.map(|(f, _)| *f));
        #[cfg(debug_assertions)]
        for (first, g) in population.groups.iter().filter(|(f, g)| self.filings.get(f).is_some_and(|f| same(f, &g.entity))) {
            let mut candidates = self.untraited.clone();
            for bits in g.entity.traits.iter().filter_map(|t| self.by_trait.get(t)) {
                candidates.union(bits);
            }
            let whole = passing(&self.gates, &candidates, &mut Reading::new(&g.entity, &world));
            debug_assert_eq!(self.filings[first].passed, whole, "group {first}'s kept filing differs from a whole reading");
        }
        self.refile(population, firsts, &BTreeMap::new(), &world, false);
        let moved: Vec<Id> = state
            .sites
            .iter()
            .filter(|(id, _)| !state.settled.contains(id))
            .filter(|(id, s)| self.basis.conditions.get(id).is_none_or(|was| self.reads_shift(was, &s.conditions)))
            .map(|(id, _)| *id)
            .collect();
        for site in moved {
            self.touch_site(population, site, &world);
        }
        self.settle(state);
    }

    pub(crate) fn settle(&mut self, state: &State) {
        for (id, s) in &state.sites {
            if !state.settled.contains(id) && self.basis.conditions.get(id) != Some(&s.conditions) {
                self.basis.conditions.insert(*id, s.conditions.clone());
            }
        }
        self.basis.conditions.retain(|id, _| state.sites.contains_key(id));
    }
}
