// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What the played critter has learned and how the world's lines regard the
//! player, in words. The sim answers both; this only names and ranks them.

use cosmograph::directing::{policy::{Leaning, LineagePolicy, UNIT}, readings};
use cosmograph::{rules::{Query, Rules}, schema::Id, simulation::Simulation};

/// How many of each the panel names.
const NAMED: usize = 3;

/// `rows` strongest first, ties by name, each name once at its strongest, cut
/// to what the panel names.
fn strongest<N: Ord + Clone>(mut rows: Vec<(N, i64)>) -> Vec<(N, i64)> {
    rows.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()).then_with(|| a.0.cmp(&b.0)));
    let mut named = std::collections::BTreeSet::new();
    rows.retain(|(name, _)| named.insert(name.clone()));
    rows.truncate(NAMED);
    rows
}

/// An act's process key as a player reads it: `ecology:feed-1` is `feed`.
fn act(key: &str) -> &str {
    let name = key.rsplit(':').next().unwrap_or(key);
    match name.rsplit_once('-') {
        Some((stem, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => stem,
        _ => name,
    }
}

/// A need by what it measures: a founding grades hunger over several needs,
/// and only the catalogue's own have keys.
fn need(rules: &Rules, query: &Query, key: &str) -> String {
    match query {
        query if cosmograph::needs::hunger(rules, query) => "hunger".into(),
        Query::Wounded { .. } => "wounds".into(),
        _ => key.trim_start_matches("need:").into(),
    }
}

/// What `critter`'s own experience has added to its line's mind, strongest
/// first. None where the world keeps no learning.
pub fn learned_words(sim: &Simulation, critter: Id) -> Option<String> {
    let delta = readings::learned::learned(sim, critter)?;
    let rules = &sim.genesis().rules;
    let count = rules.mind.as_ref().map_or(0, |mind| mind.needs.len());
    let named = Leaning::of(rules, &LineagePolicy::founding(count)).drives;
    let needs = delta.weights.iter().map(|(k, w)| {
        let key = named.get(*k).map_or("need", |(key, _)| key);
        let query = rules.mind.as_ref().and_then(|mind| mind.needs.get(*k)).map(|n| &n.query);
        (query.map_or_else(|| key.to_owned(), |query| need(rules, query, key)), i64::from(*w))
    });
    let acts = delta.acts.iter().map(|(key, w)| (act(key).to_owned(), i64::from(*w)));
    let rows = strongest(needs.chain(acts).collect());
    if rows.is_empty() {
        return Some("nothing yet".into());
    }
    Some(rows.iter().map(|(name, w)| format!("{name} {:+}%", w * 100 / i64::from(UNIT)))
        .collect::<Vec<_>>().join(", "))
}

/// How the lines regard `participant`, strongest first. None where the world
/// keeps no regard.
pub fn regard_words(sim: &Simulation, participant: Id) -> Option<String> {
    sim.genesis().rules.directing_ref().regard?;
    let held = readings::known::regard(sim, participant);
    let rows = strongest(held.into_iter().filter(|(_, v)| *v != 0).collect());
    if rows.is_empty() {
        return Some("no line knows you yet".into());
    }
    Some(rows.iter().map(|(line, v)| {
        let kingdom = sim.state().lineages.get(line).map_or("", |line| line.kingdom.as_str());
        format!("{} {} {v:+}", crate::kingdom_word(kingdom), crate::short_key(line))
    }).collect::<Vec<_>>().join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strongest_are_named_first_and_an_act_drops_its_line_number() {
        let rows = strongest(vec![("a", 2), ("b", -9), ("c", 4), ("d", 1)]);
        assert_eq!(rows, vec![("b", -9), ("c", 4), ("a", 2)]);
        assert_eq!(strongest(vec![("a", 2), ("a", -5)]), vec![("a", -5)]);
        assert_eq!(act("ecology:feed-1"), "feed");
        assert_eq!(act("ecology:half-turn"), "half-turn");
    }
}
