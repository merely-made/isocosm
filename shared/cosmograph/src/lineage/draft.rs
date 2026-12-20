use super::tree;
use crate::{
    Result, Session,
    development::{Soma, develop},
    geometry::Body,
    rules::{Development, Rules, weighed},
    schema::*,
};
use std::collections::{BTreeMap, BTreeSet};

pub fn needed(
    lines: &BTreeMap<Key, Lineage>,
    rules: &Rules,
    eater: &str,
    donor: &str,
    kind: &str,
) -> u8 {
    let (mine, theirs) = (lines.get(eater), lines.get(donor));
    let kingdom = match (mine, theirs) {
        (Some(a), Some(b)) if a.kingdom == b.kingdom => 0,
        _ => 1,
    };
    let kin: u8 = if eater == donor {
        0
    } else {
        match tree::distance(lines, eater, donor) {
            Some(d) if d <= 1 => 0,
            Some(_) => 1,
            None => 2,
        }
    };
    let functions = |k: &str| rules.kinds.get(k).map(|t| t.cells.keys().collect::<BTreeSet<_>>());
    let known: BTreeSet<&Key> = mine
        .and_then(|l| l.development.as_ref())
        .map(|d| d.recipe.kinds())
        .unwrap_or_default()
        .iter()
        .filter_map(|k| functions(k))
        .flatten()
        .collect();
    let familiar = functions(kind).is_some_and(|f| !f.is_empty() && f.is_subset(&known));
    (1 + kingdom + kin - u8::from(familiar)).max(1)
}

pub fn learn(
    lines: &mut BTreeMap<Key, Lineage>,
    rules: &Rules,
    eater: &str,
    donor: &str,
    kind: &Key,
    tick: Tick,
) {
    let counted = rules.directing.as_ref().is_some_and(|d| d.draft.is_some());
    let asked = counted.then(|| needed(lines, rules, eater, donor, kind));
    let Some(line) = lines.get_mut(eater) else {
        return;
    };
    if let Some(d) = line.development.as_mut() {
        keep_partner(d, kind);
    }
    if eater != donor && rules.directing.as_ref().is_some_and(|d| d.regard.is_some()) {
        line.ate.insert(donor.to_string());
    }
    let Some(asked) = asked else {
        if let Some(d) = line.development.as_mut() {
            d.lexicon.insert(kind.clone());
        }
        return;
    };
    let Some(d) = line.development.as_mut() else {
        return;
    };
    let meal = line.meals.entry(kind.clone()).or_insert(Eaten {
        count: 0,
        needed: asked,
        last: tick,
    });
    meal.count = meal.count.saturating_add(1);
    meal.needed = meal.needed.min(asked);
    meal.last = tick;
    if meal.count >= u32::from(meal.needed) {
        d.lexicon.insert(kind.clone());
    }
}

fn keep_partner(d: &mut Development, kind: &Key) {
    let free = d.recipe.tagmata.iter().position(|t| t.slot.as_ref().is_some_and(|s| s.kept.is_none()));
    let Some(at) = free else { return };
    d.recipe.tagmata[at].slot = Some(crate::rules::Slot { kept: Some(kind.clone()) });
    d.lexicon.insert(kind.clone());
    let rules = d.grammar.iter_mut().flat_map(|g| g.rules.iter_mut());
    let free = rules.filter_map(|r| match r {
        crate::rules::Rule::Partner { tagma, kept } if usize::from(*tagma) == at && kept.is_none() => Some(kept),
        _ => None,
    });
    for kept in free.take(1) {
        *kept = Some(kind.clone());
    }
}

pub fn eaten_since(lineage: &Lineage, since: Tick) -> BTreeSet<Key> {
    lineage
        .meals
        .iter()
        .filter(|(_, m)| m.last >= since)
        .map(|(k, _)| k.clone())
        .collect()
}

pub(super) fn grown_body(rules: &Rules, d: &Development) -> Result<Body> {
    let soma = Soma {
        segments: d.recipe.tagmata.iter().map(|t| t.segments).collect(),
        absent: vec![],
        seed: 0,
    };
    develop(rules, d, &soma)
}

fn grown(rules: &Rules, kingdom: &str, d: &Development) -> Result<u128> {
    let b = rules.body();
    let body = grown_body(rules, d)?;
    Ok(body
        .doc
        .parts
        .iter()
        .map(|p| {
            let mass = u128::from(crate::anatomy::ceiling(p.half_extent, b));
            body.parts.get(&p.id).map_or(mass, |part| weighed(rules, kingdom, part, mass))
        })
        .sum())
}

pub fn cost(rules: &Rules, kingdom: &str, had: &Development, moved: &Development) -> Result<u128> {
    Ok(grown(rules, kingdom, moved)?.saturating_sub(grown(rules, kingdom, had)?))
}

pub fn budget(session: &Session, lineage: &str) -> Option<u128> {
    let draft = session.sim.genesis().rules.directing().draft?;
    let (held, members) = super::boundary::standing(session, lineage);
    if members == 0 {
        return Some(0);
    }
    let [top, bottom] = draft.share.map(u128::from);
    Some(held * top / (u128::from(members) * bottom))
}
