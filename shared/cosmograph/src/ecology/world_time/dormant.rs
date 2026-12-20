use super::LIGHT_PER_GROWTH;
use crate::{Result, rules::*, schema::Tick, simulation::Genesis};

pub(super) fn declare(founding: &crate::Founding, g: &mut Genesis) -> Result<Option<Dormancy>> {
    let Some(rule) = founding.dormancy.clone() else { return Ok(None) };
    if !founding.bodies.as_ref().is_some_and(|b| b.sensing) {
        return Err("dormancy wakes on the plant light-share sense, which needs sensing bodies".into());
    }
    g.rules.traits.insert(rule.key.clone());
    Ok(Some(rule))
}

pub(super) fn seeds(g: &mut Genesis, i: u32, rule: &Dormancy, share: u64, season: Tick) {
    let light = Query::Sensed { reading: "sense:light-share".into(), at_least: Dormancy::waking(LIGHT_PER_GROWTH, share) };
    crate::ecology::dormant::seeds(g, i, rule, season, vec![light]);
}

pub(super) fn record(rule: &mut Dormancy, i: u32, share: u64) {
    crate::ecology::dormant::record(rule, i, share);
}
