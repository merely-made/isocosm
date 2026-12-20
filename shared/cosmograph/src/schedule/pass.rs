use crate::{population::Population, schema::*};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub(crate) struct Pass {
    pub(super) bound: Id,
    split: BTreeMap<Id, u64>,
    pub(crate) births: Option<BirthPass>,
    #[cfg(debug_assertions)]
    began: BTreeMap<Id, u64>,
}

#[derive(Clone, Debug)]
pub(crate) struct BirthPass {
    pub protected: BTreeSet<Id>,
    pub population: u64,
    pub counted: bool,
}

impl Pass {
    pub(crate) fn new(population: &Population) -> Self {
        Self {
            bound: population.next_id,
            split: BTreeMap::new(),
            births: None,
            #[cfg(debug_assertions)]
            began: population
                .groups
                .iter()
                .map(|(&first, g)| (first, g.count))
                .collect(),
        }
    }

    fn span(&self, id: Id) -> Option<(Id, u64)> {
        let (&first, &count) = self.split.range(..=id).next_back()?;
        (id < first + count).then_some((first, count))
    }

    pub(crate) fn target_span(&self, population: &Population, id: Id) -> Option<(Id, u64)> {
        if id >= self.bound {
            return None;
        }
        if let Some(span) = self.span(id) {
            return Some(span);
        }
        let (&first, group) = population.groups.range(..=id).next_back()?;
        (id < first + group.count).then_some((first, group.count.min(self.bound - first)))
    }

    pub(crate) fn lifting(&mut self, population: &Population, id: Id) {
        if id >= self.bound || self.span(id).is_some() {
            return;
        }
        if let Some((&first, group)) = population.groups.range(..=id).next_back()
            && id < first + group.count
            && group.count > 1
        {
            self.split.insert(first, group.count);
        }
    }

    pub(super) fn origin(&self, population: &Population, first: Id) -> (Id, u64) {
        let span = self
            .span(first)
            .unwrap_or_else(|| (first, population.groups[&first].count));
        #[cfg(debug_assertions)]
        {
            let began = self.began.range(..=first).next_back();
            let began = began.map(|(&f, &c)| (f, c));
            debug_assert_eq!(Some(span), began, "the pass lost a group's span");
        }
        span
    }
}
