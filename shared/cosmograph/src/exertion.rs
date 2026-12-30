use crate::{
    climate::{paying, upkeeps},
    rules::{Amount, Binding, Effect, Exertion, Query, Rules, ease},
    schema::{Entity, Key},
};

const CONTRACT: &str = "function:contract";

pub(crate) fn upkeep_for(rules: &Rules, e: &Entity) -> Option<(Vec<Key>, Key)> {
    upkeep_plan(rules, e).map(|(_, from, into, _)| (from, into))
}

pub(crate) fn upkeep_plan<'a>(
    rules: &'a Rules,
    e: &Entity,
) -> Option<(&'a str, Vec<Key>, Key, u64)> {
    upkeeps(rules).into_values().find_map(|(id, _)| {
        let upkeep = &rules.processes[id];
        let mine = upkeep.requires.iter().all(|q| match q {
            Query::Trait {
                who: Binding::Actor,
                key,
            } => e.traits.contains(key),
            _ => true,
        });
        if !mine {
            return None;
        }
        let (from, into) = upkeep.effects.iter().find_map(paying)?;
        let period = upkeep.period.unwrap_or(1).max(1);
        let raw_amount = upkeep
            .effects
            .iter()
            .find_map(|eff| match eff {
                Effect::Spend { amount, .. } => match amount {
                    Amount::Fixed(n) => Some(*n),
                    Amount::Computed(expr) => u64::try_from(
                        expr.eval(
                            &mut |r| Ok(crate::meaning::body_reading(e, r, rules, None)),
                            &mut |_, _| Ok(0),
                        )
                        .ok()?
                        .max(0),
                    )
                    .ok(),
                },
                Effect::Transform { take, .. } => Some(take.values().copied().sum()),
                _ => None,
            })
            .unwrap_or(1);
        let per_tick = raw_amount.div_ceil(period).max(1);
        Some((id, from, into, per_tick))
    })
}

pub(crate) fn easy(rules: &Rules, e: &Entity) -> u32 {
    let Some(exertion) = &rules.exertion else {
        return 0;
    };
    easy_with(exertion, e)
}

pub(crate) fn easy_with(exertion: &Exertion, e: &Entity) -> u32 {
    let (mut contract, mut cells) = (0u64, 0u64);
    for (_, part) in e.living() {
        contract += u64::from(part.cells.get(CONTRACT).copied().unwrap_or(0));
        cells += part.cells.values().map(|n| u64::from(*n)).sum::<u64>();
    }
    ease(exertion, contract, cells)
}
