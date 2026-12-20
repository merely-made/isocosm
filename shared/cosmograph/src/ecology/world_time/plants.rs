use super::{DETRITUS, RoleTime};
use crate::{Result, anatomy, rules::*, schema::{Key, Tick}, simulation::Genesis};
use std::collections::BTreeMap;

pub const STORE: u64 = 20;
const STORE_CELLS: u32 = 4;
const STORE_KEPT: u64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plants {
    pub span: ([u64; 2], [u64; 2]),
}

impl Default for Plants {
    fn default() -> Self {
        Self { span: ([1, 2], [4, 8]) }
    }
}

impl Plants {
    pub(crate) fn storing(&self, kinds: &mut BTreeMap<Key, Template>, recipe: &mut Recipe) -> Result<()> {
        let root = recipe.tagmata[0].segment.clone();
        let name = format!("{root}-storing");
        if !kinds.contains_key(&name) {
            let mut t = kinds.get(&root).ok_or(format!("an unknown root kind {root}"))?.clone();
            let mut moved = 0;
            while moved < STORE_CELLS {
                let Some(f) = t.cells.iter().filter(|(f, _)| f.as_str() != anatomy::REPRODUCE)
                    .max_by_key(|(_, n)| **n).map(|(f, _)| f.clone()) else { break };
                let n = t.cells.get_mut(&f).expect("found above");
                *n -= 1;
                if *n == 0 { t.cells.remove(&f); }
                moved += 1;
            }
            *t.cells.entry(anatomy::STORE.into()).or_default() += moved;
            kinds.insert(name.clone(), t);
        }
        recipe.tagmata[0].segment = name;
        Ok(())
    }
}

pub fn reserve(i: u32) -> Key {
    format!("reserve:{i}")
}

pub(super) fn bodied(g: &mut Genesis, i: u32, time: &RoleTime, period: &dyn Fn(u64) -> Tick) {
    let (tissue, store, lineage) = (format!("matter:{i}-0"), reserve(i), format!("lineage:{i}"));
    let grown = time.adult - STORE;
    g.rules.accounts.insert(store.clone(), AccountKind::Matter { lineage: lineage.clone(), reserve: true, provision: false });
    for group in g.population.groups.values_mut() {
        if group.entity.lineage == lineage {
            let e = group.entity_mut();
            e.accounts.insert(tissue.clone(), grown);
            e.accounts.insert(store.clone(), STORE);
        }
    }
    let below = |key: &Key, amount| Query::Below { who: Binding::Actor, key: key.clone(), amount };
    let holds = |key: &Key, at_least| Query::Account { who: Binding::Actor, key: key.clone(), at_least };
    let processes = &mut g.rules.processes;
    if let Some(grow) = processes.get_mut(&format!("ecology:produce-{i}")) {
        grow.requires.retain(|q| !matches!(q, Query::Below { .. }));
        let mut stocking = grow.clone();
        grow.requires.push(below(&tissue, grown));
        stocking.id = format!("ecology:produce-{i}-reserve");
        for e in &mut stocking.effects {
            if let Effect::Transform { give, .. } = e && let Some(n) = give.remove(&tissue) {
                give.insert(store.clone(), n);
            }
        }
        stocking.requires.extend([holds(&tissue, grown), below(&store, STORE)]);
        processes.insert(stocking.id.clone(), stocking);
    }
    if let Some(regrow) = processes.get_mut(&format!("ecology:regrow-{i}")) {
        regrow.effects = vec![Effect::Transform { who: Binding::Actor, take: BTreeMap::from([(store.clone(), 2)]),
            give: BTreeMap::from([(tissue.clone(), 2)]), conversion: None }];
        regrow.requires.retain(|q| matches!(q, Query::Alive(_) | Query::Trait { .. }));
        regrow.requires.extend([holds(&store, 2), below(&tissue, grown)]);
        regrow.period = Some(period(time.regrow));
    }
    if let Some(upkeep) = processes.get_mut(&format!("ecology:upkeep-{i}")) {
        upkeep.effects = vec![Effect::Spend { from: vec![store.clone(), tissue.clone()], to: Binding::Place,
            amount: 1.into(), into: Some(DETRITUS.into()) }];
    }
    if let Some(birth) = processes.get_mut(&format!("ecology:birth-{i}")) {
        let fill = Effect::Transform { who: Binding::Actor, take: BTreeMap::from([(store.clone(), time.child)]),
            give: BTreeMap::from([(tissue.clone(), time.child)]), conversion: None };
        birth.effects.insert(0, fill.clone());
        if let Some(risk) = &mut birth.risk { risk.effects.insert(0, fill); }
        birth.requires.retain(|q| !matches!(q, Query::Account { .. }));
        birth.requires.push(holds(&store, time.child + STORE_KEPT));
    }
    if let Some(death) = processes.get_mut(&format!("ecology:death-{i}")) {
        death.requires.push(below(&store, 1));
    }
}
