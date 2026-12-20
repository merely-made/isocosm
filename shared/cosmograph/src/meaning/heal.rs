use super::{Parties, spend};
use crate::{
    Result, anatomy,
    harm::{HEAL, healing},
    rules::*,
    schema::*,
};

pub(crate) const REST_LEAVES: u64 = 2;

pub(crate) fn price(h: anatomy::Half, rules: &Rules, rest: bool, heals: bool) -> u64 {
    let mass = anatomy::cell_mass(h, rules.body());
    match (rest, heals) {
        (false, _) => mass,
        (true, false) => mass.div_ceil(4).max(1),
        (true, true) => mass.div_ceil(8).max(1),
    }
}

pub(crate) fn heal(p: &mut impl Parties, rules: &Rules, into: &Key, rest: bool) -> Result<Ledger> {
    let mut paid = Ledger::new();
    let lineage = p.body(Binding::Actor)?.lineage.clone();
    let heals = p.lineage_trait(&lineage, HEAL);
    if !rest && !heals {
        return Ok(paid);
    }
    let anatomy::Own {
        tissue, reserve, ..
    } = anatomy::own(rules, &lineage);
    let pay: Vec<Key> = reserve.into_iter().chain(tissue).collect();
    loop {
        let body = p.body(Binding::Actor)?;
        let Some((id, cell)) = healing::next(body) else {
            break;
        };
        let price = price(body.extent(id), rules, rest, heals);
        let funds = pay
            .iter()
            .map(|k| anatomy::held(body, rules, k))
            .fold(0, u64::saturating_add);
        if funds < price + if rest { REST_LEAVES } else { 0 } {
            break;
        }
        for (key, n) in spend(p, &pay, Binding::Place, Some(into), price)? {
            *paid.entry(key).or_default() += n;
        }
        healing::restore(p.body(Binding::Actor)?, id, cell)?;
        if rest {
            break;
        }
    }
    Ok(paid)
}
