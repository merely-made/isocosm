use super::matter;
use crate::{Result, rules::*, schema::*};
use std::collections::{BTreeMap, BTreeSet};

const WORLD: &str = "kingdom:world";

pub(super) fn declared(rules: &Rules, id: &str, e: &Effect) -> Result<()> {
    if let Effect::Convert {
        who, conversion, ..
    } = e
    {
        let body = matches!(who, Binding::Actor | Binding::Target);
        if *conversion != Conversion::Mineralization && !body {
            return Err(format!(
                "{id} declares {conversion:?} for what is not a body"
            ));
        }
        return Ok(());
    }
    let Effect::Transform {
        who,
        take,
        give,
        conversion: Some(kind),
    } = e
    else {
        return Ok(());
    };
    for key in take.keys().chain(give.keys()) {
        matter(rules, key).map_err(|why| format!("{id} declares {kind:?}: {why}"))?;
    }
    if take.values().all(|v| *v == 0) {
        return Err(format!("{id} declares {kind:?} of nothing"));
    }
    let body = matches!(who, Binding::Actor | Binding::Target);
    if *kind != Conversion::Mineralization && !body {
        return Err(format!("{id} declares {kind:?} for what is not a body"));
    }
    Ok(())
}

pub(crate) fn kinds(rules: &Rules, lineages: &BTreeMap<Key, Lineage>) -> Result<()> {
    crate::rules::pace::validate_lineages(rules, lineages)?;
    let of = |key: &Key| match rules.accounts.get(key) {
        Some(AccountKind::Matter { lineage, .. }) => {
            let world = lineages.get(lineage).is_some_and(|l| l.kingdom == WORLD);
            Some((lineage, world))
        },
        _ => None,
    };
    for p in rules.processes.values() {
        let effects = p
            .commitments
            .iter()
            .chain(&p.effects)
            .chain(p.risk.iter().flat_map(|r| &r.effects));
        let effects = effects.flat_map(|e| std::iter::once(e).chain(e.branches()));
        for e in effects {
            let side = |l: &Ledger| -> Vec<(&Key, bool)> {
                let moved = l.iter().filter(|(_, v)| **v > 0);
                moved.filter_map(|(k, _)| of(k)).collect()
            };
            let keys = |ks: &'_ [Key]| -> Vec<(&Key, bool)> { ks.iter().filter_map(&of).collect() };
            let (kind, took, gave) = match e {
                Effect::Transform {
                    take,
                    give,
                    conversion: Some(kind),
                    ..
                } => (*kind, side(take), side(give)),
                Effect::Convert {
                    from,
                    to,
                    conversion,
                    ..
                } => (*conversion, keys(from), keys(std::slice::from_ref(to))),
                Effect::Heal { into, .. } => {
                    if !keys(std::slice::from_ref(into)).iter().all(|(_, w)| *w) {
                        return Err(format!(
                            "{} heals into matter that is not the world's",
                            p.id
                        ));
                    }
                    continue;
                },
                Effect::Grow {
                    from,
                    into,
                    conversion,
                } => {
                    let hand = keys(std::slice::from_ref(from));
                    let world_hand = hand.iter().all(|(_, w)| *w);
                    let fits = match conversion {
                        Conversion::Synthesis => world_hand,
                        _ => !world_hand,
                    };
                    let price = keys(std::slice::from_ref(into));
                    if !fits || !price.iter().all(|(_, w)| *w) {
                        return Err(format!(
                            "{} grows by {conversion:?} but moves the wrong kinds of matter",
                            p.id
                        ));
                    }
                    continue;
                },
                Effect::Spend {
                    from,
                    into: Some(into),
                    ..
                } => (
                    Conversion::Mineralization,
                    keys(from),
                    keys(std::slice::from_ref(into)),
                ),
                _ => continue,
            };
            let world = |s: &[(&Key, bool)]| s.iter().all(|(_, w)| *w);
            let living = |s: &[(&Key, bool)]| s.iter().all(|(_, w)| !*w);
            let one = gave.iter().map(|(l, _)| *l).collect::<BTreeSet<_>>().len() == 1;
            let fits = match kind {
                Conversion::Synthesis => world(&took) && living(&gave) && one,
                Conversion::Digestion => living(&took) && living(&gave) && one,
                Conversion::Mineralization => !world(&took) && world(&gave),
            };
            if !fits {
                return Err(format!(
                    "{} declares {kind:?} but moves the wrong kinds of matter",
                    p.id
                ));
            }
        }
    }
    Ok(())
}
