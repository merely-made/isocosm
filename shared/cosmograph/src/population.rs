use crate::{Result, schema::*};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};

pub mod dynamics;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cohort {
    pub count: u64,
    pub entity: Arc<Entity>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pool: Pool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) offspring: Option<crate::lineage::offspring::Counts>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vitals: Option<Box<crate::genome::Vitals>>,
}

pub type Pool = BTreeMap<Key, i128>;

fn share(pool: &Pool, count: u64, of: u64) -> Pool {
    pool.iter()
        .map(|(k, v)| (k.clone(), v * i128::from(count) / i128::from(of)))
        .filter(|(_, v)| *v != 0)
        .collect()
}

fn less(pool: &Pool, taken: &[&Pool]) -> Pool {
    let mut left = pool.clone();
    for t in taken {
        for (k, v) in *t {
            *left.entry(k.clone()).or_default() -= v;
        }
    }
    left.retain(|_, v| *v != 0);
    left
}

impl Cohort {
    pub fn entity_mut(&mut self) -> &mut Entity {
        Arc::make_mut(&mut self.entity)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Population {
    pub groups: BTreeMap<Id, Cohort>,
    pub next_id: Id,
}

impl Population {
    pub fn count(&self) -> u64 {
        self.groups.values().map(|g| g.count).sum()
    }
    pub fn get_shared(&self, id: Id) -> Option<&Arc<Entity>> {
        let (&first, group) = self.groups.range(..=id).next_back()?;
        (id - first < group.count).then_some(&group.entity)
    }
    pub fn get(&self, id: Id) -> Option<&Entity> {
        let (&first, group) = self.groups.range(..=id).next_back()?;
        (id - first < group.count).then_some(&group.entity)
    }
    pub fn insert(&mut self, entity: impl Into<Arc<Entity>>, count: u64) -> Result<Id> {
        if count == 0 {
            return Err("empty cohort".into());
        }
        let first = self.next_id;
        self.next_id = first.checked_add(count).ok_or("identity exhausted")?;
        self.groups.insert(first, Cohort { count, entity: entity.into(), pool: Pool::new(), offspring: None, vitals: None });
        Ok(first)
    }
    pub(crate) fn ground(&self, id: Id, started: Tick) -> Result<Cohort> {
        if id >= self.next_id || self.get(id).is_some() {
            return Err(format!("ground identity {id} is not reserved"));
        }
        let ground = Entity {
            drawn: None,
            lineage: "world:ground".into(),
            kingdom: "kingdom:world".into(),
            scale: "scale:macro".into(),
            provenance: Provenance::Intrinsic("world:ground".into()),
            method: Method::Inert,
            place: id,
            arrived: started,
            visits: vec![], movement: None,
            journey: None,
            born: started,
            alive: true,
            body_revision: 1,
            body: None,
            parts: BTreeMap::new(),
            traits: BTreeSet::new(),
            accounts: BTreeMap::new(),
            skills: BTreeMap::new(),
            tenets: BTreeMap::new(),
            disposition: [0; 5],
            soma: vec![],
            absent: vec![],
            systems: BTreeMap::new(),
            varied: vec![],
            patch: None,
            authored: None,
            settled: None,
            spent: None,
            learned: None,
            died: None,
            places: None,
            switched: Vec::new(),
            ancestry: None,
            work: None,
        };
        Ok(Cohort {
            count: 1,
            entity: Arc::new(ground),
            pool: Pool::new(),
            offspring: None,
            vitals: None,
        })
    }
    pub fn lift(&mut self, id: Id) -> Result<&mut Entity> {
        Ok(self.lift_shared(id)?.entity_mut())
    }
    pub fn lift_shared(&mut self, id: Id) -> Result<&mut Cohort> {
        let (&first, group) = self
            .groups
            .range(..=id)
            .next_back()
            .ok_or("unknown entity")?;
        if id - first >= group.count {
            return Err("unknown entity".into());
        }
        if group.count == 1 {
            return Ok(self.groups.get_mut(&id).unwrap());
        }
        let group = group.clone();
        let end = first + group.count;
        self.groups.remove(&first);
        let (before, after) = (id - first, end - id - 1);
        let pools = [share(&group.pool, before, group.count), share(&group.pool, after, group.count)];
        let own = less(&group.pool, &[&pools[0], &pools[1]]);
        let [pool_before, pool_after] = pools;
        let [births_before, births_own, births_after] =
            crate::lineage::offspring::split(group.offspring.as_ref(), before, after, group.count);
        if id > first {
            self.groups.insert(
                first,
                Cohort {
                    count: before,
                    entity: group.entity.clone(),
                    pool: pool_before,
                    offspring: births_before,
                    vitals: group.vitals.clone(),
                },
            );
        }
        if id + 1 < end {
            self.groups.insert(
                id + 1,
                Cohort {
                    count: after,
                    entity: group.entity.clone(),
                    pool: pool_after,
                    offspring: births_after,
                    vitals: group.vitals.clone(),
                },
            );
        }
        self.groups.insert(
            id,
            Cohort {
                count: 1,
                entity: group.entity,
                pool: own,
                offspring: births_own,
                vitals: group.vitals,
            },
        );
        Ok(self.groups.get_mut(&id).unwrap())
    }
    pub fn restrict(&mut self, protected: &BTreeSet<Id>) {
        self.restrict_logged(protected, &mut |_, _| {});
    }
    pub(crate) fn restrict_logged(
        &mut self,
        protected: &BTreeSet<Id>,
        log: &mut dyn FnMut(Id, Option<&Cohort>),
    ) {
        for &id in protected {
            if let Some((&first, group)) = self.groups.range(..=id).next_back() {
                if group.count == 1 || id - first >= group.count { continue; }
                for key in [first, id, id.saturating_add(1)] {
                    log(key, self.groups.get(&key));
                }
            }
            let _ = self.lift_shared(id);
        }
        let mut joins: Vec<(Id, Id)> = Vec::new();
        let mut last: Option<(Id, Id, &Cohort)> = None;
        for (&first, group) in &self.groups {
            if let Some((previous, end, head)) = &mut last
                && *end == first
                && head.pool.is_empty()
                && group.pool.is_empty()
                && !protected.contains(previous)
                && !protected.contains(&first)
                && head.vitals == group.vitals
                && head.entity == group.entity
            {
                joins.push((*previous, first));
                *end += group.count;
                continue;
            }
            last = Some((first, first + group.count, group));
        }
        for (previous, first) in joins {
            log(previous, self.groups.get(&previous));
            log(first, self.groups.get(&first));
            let group = self.groups.remove(&first).expect("a group to join");
            let last = self.groups.get_mut(&previous).expect("a group to join to");
            last.count += group.count;
            crate::lineage::offspring::merge(&mut last.offspring, group.offspring.as_ref());
        }
    }
    pub fn normalized(&self) -> Self {
        let mut result = self.clone();
        result.restrict(&BTreeSet::new());
        result
    }
    pub fn totals(&self) -> Result<BTreeMap<Key, u128>> {
        let mut totals = BTreeMap::new();
        let mut pooled: BTreeMap<Key, i128> = BTreeMap::new();
        for group in self.groups.values() {
            for (key, value) in &crate::anatomy::books(&group.entity) {
                let slot = totals.entry(key.clone()).or_insert(0u128);
                *slot = slot
                    .checked_add(u128::from(*value) * u128::from(group.count))
                    .ok_or("account total overflow")?;
            }
            for (key, value) in &group.pool {
                *pooled.entry(key.clone()).or_default() += value;
            }
        }
        for (key, value) in pooled {
            let slot = totals.entry(key).or_insert(0u128);
            let total = i128::try_from(*slot).map_err(|_| "account total overflow")? + value;
            *slot = u128::try_from(total).map_err(|_| "a pool holds more than its band")?;
        }
        Ok(totals)
    }
    pub fn validate(&self, limit: u64) -> Result<()> {
        let mut end = 0;
        let mut total = 0u64;
        for (&first, group) in &self.groups {
            if group.count == 0 || first < end {
                return Err("overlapping or empty population".into());
            }
            end = first.checked_add(group.count).ok_or("identity overflow")?;
            total = total
                .checked_add(group.count)
                .ok_or("population overflow")?;
        }
        if end > self.next_id || total > limit {
            return Err("population limit or next identity invalid".into());
        }
        Ok(())
    }
}
