use crate::{
    meaning::{Named, Scene},
    rules::{Rate, Rules},
    schema::*,
};

fn rated(rules: &Rules) -> Option<(&Key, Rate)> {
    let mind = rules.mind.as_ref()?;
    Some((&mind.strain, mind.rate?))
}

pub(crate) fn is_rated(rules: &Rules, key: &str) -> bool {
    rated(rules).is_some_and(|(k, _)| k == key)
}

pub(crate) fn at(e: &Entity, rules: &Rules, tick: Tick) -> u64 {
    let Some((key, rate)) = rated(rules) else {
        return e.accounts.get(key_of(rules)).copied().unwrap_or(0);
    };
    let held = e.accounts.get(key).copied().unwrap_or(0);
    let ticks = tick.saturating_sub(e.settled.unwrap_or(e.born));
    if ticks == 0 || !e.alive || e.method == Method::Inert {
        return held;
    }
    let related = |_: &Key| -> crate::Result<bool> { Err("no target".into()) };
    let scene = Scene {
        actor: Some(e),
        target: Named::Unnamed,
        part: None,
        site: None,
        tick,
        related: &related,
        rules,
        lineages: None,
    };
    let low = crate::meaning::mood(&scene).is_ok_and(|m| m < -(rate.low_mood as i64));
    match low {
        true => held.saturating_add(rate.build.saturating_mul(ticks)),
        false => held.saturating_sub(rate.bleed.saturating_mul(ticks)),
    }
}

fn key_of(rules: &Rules) -> &str {
    rules.mind.as_ref().map_or("", |m| m.strain.as_str())
}

pub(crate) fn gained(e: &Entity, rules: &Rules, tick: Tick) -> Option<i128> {
    let (key, _) = rated(rules)?;
    let before = e.accounts.get(key).copied().unwrap_or(0);
    Some(at(e, rules, tick) as i128 - before as i128)
}

pub(crate) fn carry(e: &mut Entity, rules: &Rules, gained: i128, tick: Tick) {
    let Some((key, _)) = rated(rules) else {
        return;
    };
    let held = e.accounts.get(key).copied().unwrap_or(0) as i128;
    match (held + gained).clamp(0, u64::MAX as i128) as u64 {
        0 => e.accounts.remove(key),
        v => e.accounts.insert(key.clone(), v),
    };
    e.settled = Some(tick);
}
