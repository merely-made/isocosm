use crate::{anatomy, rules::{Binding, Expr, Query, Reading, Rules}, schema::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Want {
    pub account: Key,
    pub below: u64,
    pub held: u64,
    pub weight: i64,
}

impl Want {
    pub fn deficit(&self) -> u64 {
        self.below.saturating_sub(self.held)
    }
    pub fn felt(&self) -> bool {
        self.held < self.below
    }
}

pub fn account(query: &Query) -> Option<&Key> {
    match query {
        Query::Below { who: Binding::Actor, key, .. } => Some(key),
        Query::Computed(Expr::AtLeast(left, right)) if **right == Expr::Const(1) => {
            match left.as_ref() {
                Expr::Read(Reading::Room { who: Binding::Actor, key }) => Some(key),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn hunger(rules: &Rules, query: &Query) -> bool {
    matches!(query, Query::HoldsBelow { who: Binding::Actor, .. })
        || account(query).is_some_and(|key| crate::meaning::matter(rules, key))
}

pub fn wants(rules: &Rules, e: &Entity) -> Vec<Want> {
    let Some(mind) = &rules.mind else {
        return vec![];
    };
    mind.needs
        .iter()
        .filter(|n| n.traits.is_subset(&e.traits))
        .filter_map(|n| {
            let key = account(&n.query)?;
            let held = anatomy::held(e, rules, key);
            let below = match &n.query {
                Query::Below { amount, .. } => *amount,
                _ => held.saturating_add(anatomy::room(e, rules, key)),
            };
            Some(Want { account: key.clone(), below, held, weight: n.weight })
        })
        .collect()
}

pub fn want(rules: &Rules, e: &Entity, account: &str) -> Option<Want> {
    wants(rules, e).into_iter().find(|w| w.account == account)
}
