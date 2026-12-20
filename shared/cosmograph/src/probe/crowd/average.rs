use super::{Crowd, Who, normalize};
use crate::{rules::AccountKind, schema::*};
use std::collections::BTreeMap;

type Class = Vec<(Entity, u64, Who)>;

impl Crowd<'_> {
    pub(super) fn average(&mut self) {
        let kinds = self.world.kinds();
        let rules = &self.world.genesis.rules;
        let averaged = |e: &Entity| -> Vec<Key> {
            if kinds.is_empty() {
                let own = |k: &AccountKind| matches!(k, AccountKind::Matter { lineage, .. } if *lineage == e.lineage);
                let found = rules.accounts.iter().filter(|(_, k)| own(k));
                found.map(|(key, _)| key.clone()).collect()
            } else {
                let kind = kinds.iter().find(|k| e.traits.contains(&k.identity));
                kind.map(|k| k.body.clone()).into_iter().collect()
            }
        };
        let all = self.bins.keys().chain(self.kin.values());
        let accounts = all.map(|e| averaged(e).len()).max();
        for which in 0..accounts.unwrap_or(0) {
            let mut classes: BTreeMap<(Key, Id), Class> = BTreeMap::new();
            let bins = self.bins.iter().map(|(e, &n)| (e, n, Who::Bin));
            let kin = self.kin.iter().map(|(id, e)| (e, 1, Who::Kin(*id)));
            for (e, n, who) in bins.chain(kin) {
                let Some(site) = e.resident_site() else { continue; };
                if let Some(key) = averaged(e).into_iter().nth(which).filter(|_| e.alive) {
                    let class = classes.entry((key, site)).or_default();
                    class.push((e.clone(), n, who));
                }
            }
            for ((key, _), members) in classes {
                average_class((&mut self.bins, &mut self.kin), rules, &key, &members);
            }
        }
    }
}

fn average_class(
    (bins, kin): (&mut BTreeMap<Entity, u64>, &mut BTreeMap<Id, Entity>),
    rules: &crate::rules::Rules,
    key: &Key,
    members: &[(Entity, u64, Who)],
) {
    let total: u64 = members
        .iter()
        .map(|(e, m, _)| crate::anatomy::held(e, rules, key) * m)
        .sum();
    for (e, m, who) in members {
        if let Who::Bin = who {
            let slot = bins.get_mut(e).expect("member bin exists");
            *slot -= m;
            if *slot == 0 {
                bins.remove(e);
            }
        }
    }
    let mut place = |e: Entity, count: u64, who: Who| match who {
        Who::Bin => *bins.entry(normalize(e)).or_default() += count,
        Who::Kin(id) => {
            kin.insert(id, normalize(e));
        },
    };
    let cap = |e: &Entity| match crate::anatomy::anatomical(e, rules, key) {
        true => crate::anatomy::held(e, rules, key) + crate::anatomy::room(e, rules, key),
        false => u64::MAX,
    };
    let fill = |level: u64| -> u128 {
        let each = members
            .iter()
            .map(|(e, m, _)| u128::from(cap(e).min(level)) * u128::from(*m));
        each.sum()
    };
    let (mut lo, mut hi) = (0u64, total);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        match fill(mid) <= u128::from(total) {
            true => lo = mid,
            false => hi = mid - 1,
        }
    }
    let mut extra = u128::from(total) - fill(lo);
    for (e, m, who) in members {
        let room_above = cap(e) > lo;
        let high = if room_above {
            extra.min(u128::from(*m)) as u64
        } else {
            0
        };
        extra -= u128::from(high);
        let base = cap(e).min(lo);
        for (amount, count) in [(base + 1, high), (base, m - high)] {
            if count > 0 {
                let (e, left) = averaged_into(e, rules, key, amount);
                debug_assert_eq!(left, 0, "filled within its bound");
                place(e, count, *who);
            }
        }
    }
    debug_assert_eq!(extra, 0, "an average fits its class");
}

fn averaged_into(e: &Entity, rules: &crate::rules::Rules, key: &Key, amount: u64) -> (Entity, u64) {
    let mut e = e.clone();
    if !crate::anatomy::anatomical(&e, rules, key) {
        e.accounts.insert(key.clone(), amount);
        return (e, 0);
    }
    for part in e.parts.values_mut().filter(|p| p.matter.contains_key(key)) {
        std::sync::Arc::make_mut(part).matter.remove(key);
    }
    let fits = amount.min(crate::anatomy::room(&e, rules, key));
    crate::anatomy::give(&mut e, rules, key, fits)
        .expect("the key lives in parts")
        .expect("given within room");
    (e, amount - fits)
}
