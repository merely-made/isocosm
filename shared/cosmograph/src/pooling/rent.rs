// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Reserve-funded upkeep (1339). The body still prices one bill. Its parts
//! pay proportionally, drawing first on their own and fused stores, then on
//! attached tissue's finite routes. A deficit weakens activity until the next
//! payment and consumes only the tissue of the part that incurred it.

use crate::{
    Result, anatomy,
    meaning::Parties,
    rules::{AccountKind, Binding, Development, Rules},
    schema::*,
    switching, systems,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The last rent shortage, before the part paid the difference in tissue.
/// Full provision is represented by absence, including in old worlds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Nourishment {
    pub due: u64,
    pub received: u64,
}

impl Nourishment {
    pub(crate) fn scale(self, full: u64) -> u64 {
        (u128::from(full) * u128::from(self.received.min(self.due)) / u128::from(self.due.max(1)))
            as u64
    }
}

/// Only two distinct accounts of the same lineage. A root holding some
/// of the body's ordinary tissue is not a reserve account.
pub(crate) fn backed(rules: &Rules, from: &[Key]) -> bool {
    let [reserve, tissue] = from else {
        return false;
    };
    matches!((rules.accounts.get(reserve), rules.accounts.get(tissue)),
        (Some(AccountKind::Matter { lineage: a, reserve: true, .. }),
         Some(AccountKind::Matter { lineage: b, reserve: false, provision: false })) if a == b)
}

type Amounts = BTreeMap<PartId, u64>;

#[cfg(test)]
#[path = "rent_tests.rs"]
mod rent_tests;

#[derive(Default)]
struct Bill {
    reserve: Amounts,
    tissue: Amounts,
    short: BTreeMap<PartId, Nourishment>,
    routes: Option<Vec<RouteUse>>,
}

fn drain(stock: &mut Amounts, used: &mut Amounts, id: PartId, amount: u64) {
    if amount > 0 {
        *stock.get_mut(&id).expect("store in bill") -= amount;
        *used.entry(id).or_default() += amount;
    }
}

fn fused(parts: &[PartId], stock: &mut Amounts, due: &mut Amounts, used: &mut Amounts) {
    let asks: Vec<_> = parts.iter().map(|&id| (id, due[&id])).collect();
    let stores: Vec<_> = parts.iter().map(|&id| (id, stock[&id])).collect();
    let available = stores.iter().fold(0u64, |n, (_, x)| n.saturating_add(*x));
    let mut paid = 0;
    for (id, amount) in anatomy::apportion(&asks, available) {
        *due.get_mut(&id).expect("pool member") -= amount;
        paid += amount;
    }
    for (id, amount) in anatomy::apportion(&stores, paid) {
        drain(stock, used, id, amount);
    }
}

fn bill(
    e: &Entity,
    rules: &Rules,
    d: Option<&Development>,
    reserve: &str,
    tissue: &str,
    amount: u64,
    tick: Tick,
) -> Result<Bill> {
    let mut bill = Bill::default();
    let stage = d.map(|dev| switching::staged(dev, e));
    let mut pools: BTreeMap<u8, Vec<PartId>> = BTreeMap::new();
    let mut stocks = Amounts::new();
    let mut weights = Vec::new();
    for (id, p) in e.living().filter(|(id, _)| e.bodied(*id)) {
        let pool = e
            .situs(id)
            .and_then(|s| stage.as_ref()?.recipe.tagmata.get(usize::from(s[0]))?.pool);
        if let Some(group) = pool {
            pools.entry(group).or_default().push(id);
        }
        stocks.insert(id, crate::meaning::value(&p.matter, reserve));
        weights.push((id, crate::meaning::value(&p.matter, tissue)));
    }
    // Distribute by tissue carried (464), retaining the total even if it
    // exceeds the remaining tissue (reserve can cover the difference).
    let total: u128 = weights.iter().map(|(_, n)| u128::from(*n)).sum();
    if total == 0 {
        weights = stocks.iter().map(|(&id, &n)| (id, n)).collect();
    }
    let asks: Amounts = anatomy::proportions(&weights, amount).into_iter().collect();
    let mut due = Amounts::new();
    for (&id, &stock) in &stocks {
        let ask = asks.get(&id).copied().unwrap_or(0);
        let paid = stock.min(ask);
        due.insert(id, ask - paid);
        if paid > 0 {
            bill.reserve.insert(id, paid);
        }
    }
    for (&id, &paid) in &bill.reserve {
        *stocks.get_mut(&id).expect("paying part") -= paid;
    }
    for parts in pools.values() {
        fused(parts, &mut stocks, &mut due, &mut bill.reserve);
    }
    let carried = systems::nutrients(e, rules, &due, &stocks, tick)?;
    bill.routes = carried.routes;
    for (id, amount) in carried.debits {
        drain(&mut stocks, &mut bill.reserve, id, amount);
    }
    for (id, ask) in asks {
        let missing = due[&id] - carried.parts.get(&id).copied().unwrap_or(0);
        if missing > 0 {
            bill.short.insert(
                id,
                Nourishment {
                    due: ask,
                    received: ask - missing,
                },
            );
            let held = crate::meaning::value(&e.parts[&id].matter, tissue);
            if held > 0 {
                bill.tissue.insert(id, held.min(missing));
            }
        }
    }
    Ok(bill)
}

/// The same binding-level spend in both runners. Only reserve-backed
/// body costs use this path. Each actual take and give goes through the
/// runner so ownership, carried room, flow records and multiplicity stand.
pub(crate) fn spend(
    p: &mut impl Parties,
    rules: &Rules,
    from: &[Key],
    to: Binding,
    into: Option<&str>,
    amount: u64,
) -> Result<Vec<(Key, u64)>> {
    if !rules.local_reserve
        || !backed(rules, from)
        || !matches!(to, Binding::Place | Binding::Actor)
    {
        return crate::meaning::spend(p, from, to, into, amount);
    }
    let tick = p.tick();
    let upkeep = p.upkeep();
    let actor = p.body(Binding::Actor)?;
    if !anatomy::anatomical(actor, rules, &from[0]) || !anatomy::anatomical(actor, rules, &from[1])
    {
        return crate::meaning::spend(p, from, to, into, amount);
    }
    // An account is not an organ (1342). A store emptied by hunger
    // still needs refeeding; a body without storage uses tissue directly.
    let stores = actor.living().any(|(id, part)| {
        actor.bodied(id) && part.cells.get(anatomy::STORE).copied().unwrap_or(0) > 0
    });
    if !stores {
        if upkeep {
            for part in actor.parts.values_mut().filter(|p| p.nourishment.is_some()) {
                std::sync::Arc::make_mut(part).nourishment = None;
            }
        }
        return crate::meaning::spend(p, &from[1..], to, into, amount);
    }
    let lineage = actor.lineage.clone();
    let dev = p.development(&lineage).ok();
    let actor = p.body(Binding::Actor)?;
    let plan = bill(actor, rules, dev.as_ref(), &from[0], &from[1], amount, tick)?;
    if upkeep {
        for (&id, part) in &mut actor.parts {
            let now = plan.short.get(&id).copied();
            if now != part.nourishment {
                std::sync::Arc::make_mut(part).nourishment = now;
            }
        }
    }
    let mut paid = Vec::new();
    for (key, split) in from.iter().zip([plan.reserve, plan.tissue]) {
        if split.is_empty() {
            continue;
        }
        let n = split.values().sum();
        p.take_parts(key, split.into_iter().collect())?;
        p.give(to, into.unwrap_or(key), n)?;
        paid.push((key.clone(), n));
    }
    // Both Parties implementations stage their private actor. Nothing is
    // charged on a preview or if any leg above is refused.
    if let Some(routes) = plan.routes {
        p.body(Binding::Actor)?
            .work
            .get_or_insert_with(Default::default)
            .routes = routes;
    }
    Ok(paid)
}
