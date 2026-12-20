mod carry;
mod nerves;
mod vary;

pub use carry::{Carried, capacity, carry};
pub(crate) use carry::nutrients;
pub use nerves::joined;
pub use vary::{Riff, founded, inherit, regrow, riff, take_up, vary};

use crate::{
    rules::{Fill, Role, System},
    schema::*,
};
use std::collections::BTreeSet;

fn fills(p: &Part, fill: &Fill, bitten: bool) -> bool {
    match fill {
        Fill::Function(f) => p.functions.contains(f),
        Fill::Living => true,
        Fill::Bitten => bitten,
    }
}

pub fn filling(e: &Entity, role: &BTreeSet<Fill>, bitten: Option<PartId>) -> BTreeSet<PartId> {
    e.living()
        .filter(|(id, p)| role.iter().any(|f| fills(p, f, bitten == Some(*id))))
        .map(|(id, _)| id)
        .collect()
}

pub fn realizes(e: &Entity, s: &System) -> bool {
    let filled = |role: &BTreeSet<Fill>| {
        e.living()
            .flat_map(|(_, p)| role.iter().map(move |f| fills(p, f, true)))
            .any(|v| v)
    };
    filled(&s.sources) && (s.effects.is_empty() || filled(&s.effects))
}

pub fn union(e: &Entity, function: &str, role: Role) -> Option<System> {
    let mut naming = e.systems.values().filter(|s| s.routes(function, role));
    let first = naming.next()?.clone();
    Some(naming.fold(first, |mut u, s| {
        for r in Role::ALL {
            u.role_mut(r).extend(s.role(r).iter().cloned());
        }
        u
    }))
}

pub fn routes(e: &Entity, function: &str, role: Role) -> bool {
    let expressed = e.living().any(|(_, p)| p.functions.contains(function));
    expressed && union(e, function, role).is_some_and(|u| realizes(e, &u))
}

#[cfg(test)]
mod nerves_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod vary_tests;
