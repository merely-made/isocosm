use super::Parties;
use crate::{
    Result,
    anatomy::{self, Caps},
    growth,
    rules::{Binding, Development, Role, Rules},
    schema::*,
    systems,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn asks(
    e: &Entity,
    rules: &Rules,
    d: Option<&Development>,
    heals: bool,
    (function, role): (&str, Role),
    (ask, lands): (u64, &[Key]),
    bitten: Option<PartId>,
) -> (BTreeMap<PartId, u64>, BTreeSet<PartId>) {
    let Some(system) = systems::union(e, function, role) else {
        return Default::default();
    };
    let effects = systems::filling(e, &system.effects, bitten);
    let cells = |p: &Part| p.cells.values().map(|n| u64::from(*n)).sum::<u64>();
    let room = |id: &PartId| {
        lands
            .iter()
            .map(|k| anatomy::space(e.extent(*id), &e.parts[id], rules, k))
            .fold(0, u64::saturating_add)
    };
    let mut weights: Vec<(PartId, u64)> = effects
        .iter()
        .map(|id| {
            let p = &e.parts[id];
            let by_cells = cells(p).saturating_mul(ask.max(1));
            (*id, if lands.is_empty() { by_cells } else { room(id) })
        })
        .collect();
    if heals && !lands.is_empty() {
        for (id, room) in crate::harm::healing::asks(e, rules, lands) {
            if let Some((_, w)) = weights.iter_mut().find(|(effect, _)| *effect == id) {
                *w = w.saturating_add(room);
            }
        }
    }
    if !lands.is_empty()
        && let Some(d) = d
        && let Ok(Some(next)) = growth::lacking(rules, d, e)
        && let Some(w) = weights
            .iter_mut()
            .find(|(id, _)| Some(*id) == next.0.parent)
    {
        w.1 = w.1.saturating_add(growth::lacking_mass(rules, d, e));
    }
    let total = match lands.is_empty() {
        true => ask,
        false => ask.min(weights.iter().map(|(_, w)| *w).fold(0, u64::saturating_add)),
    };
    let asked = anatomy::apportion(&weights, total).into_iter().collect();
    (asked, effects)
}

pub(crate) fn carried(
    e: &Entity,
    rules: &Rules,
    d: Option<&Development>,
    heals: bool,
    route: (&str, Role),
    (ask, lands): (u64, &[Key]),
    bitten: Option<PartId>,
    joined: Option<(&str, Role)>,
) -> Result<u64> {
    let ask = match joined {
        Some(first) => {
            let (reached, total) = systems::joined(e, rules, first, route, bitten);
            let share = u128::from(ask) * u128::from(reached) / u128::from(total.max(1));
            u64::try_from(share).unwrap_or(u64::MAX)
        },
        None => ask,
    };
    let (asked, _) = asks(e, rules, d, heals, route, (ask, lands), bitten);
    Ok(systems::carry(e, rules, route, &asked, bitten)?.total)
}

pub(crate) fn carry(
    p: &mut impl Parties,
    rules: &Rules,
    who: Binding,
    route: (&str, Role),
    landing: (u64, &[Key]),
) -> Result<()> {
    let bitten = p.bitten();
    let lineage = p.body(who)?.lineage.clone();
    let d = p.development(&lineage).ok();
    let heals = p.lineage_trait(&lineage, crate::harm::HEAL);
    let body = p.body(who)?;
    let (asked, effects) = asks(body, rules, d.as_ref(), heals, route, landing, bitten);
    let carried = systems::carry(body, rules, route, &asked, bitten)?;
    let living: BTreeSet<PartId> = body.living().map(|(id, _)| id).collect();
    let short = asked
        .iter()
        .any(|(id, n)| carried.parts.get(id).copied().unwrap_or(0) < *n);
    if short || effects != living {
        let caps: Caps = living
            .iter()
            .map(|id| (*id, carried.parts.get(id).copied().unwrap_or(0)))
            .collect();
        p.bound(who, caps)?;
    }
    Ok(())
}
