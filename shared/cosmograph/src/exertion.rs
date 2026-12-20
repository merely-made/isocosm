use crate::{
    climate::{paying, upkeeps},
    rules::{Binding, Query, Rules, ease},
    schema::{Entity, Key},
};

const CONTRACT: &str = "function:contract";

pub(crate) fn upkeep_for(rules: &Rules, e: &Entity) -> Option<(Vec<Key>, Key)> {
    upkeeps(rules).into_values().find_map(|(id, _)| {
        let upkeep = &rules.processes[id];
        let mine = upkeep.requires.iter().all(|q| match q {
            Query::Trait { who: Binding::Actor, key } => e.traits.contains(key),
            _ => true,
        });
        mine.then(|| upkeep.effects.iter().find_map(paying)).flatten()
    })
}

pub(crate) fn easy(rules: &Rules, e: &Entity) -> u32 {
    let Some(exertion) = &rules.exertion else { return 0 };
    let (mut contract, mut cells) = (0u64, 0u64);
    for (_, part) in e.living() {
        contract += u64::from(part.cells.get(CONTRACT).copied().unwrap_or(0));
        cells += part.cells.values().map(|n| u64::from(*n)).sum::<u64>();
    }
    ease(exertion, contract, cells)
}
