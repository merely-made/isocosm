use super::*;
use std::collections::BTreeSet;

#[test]
fn every_catalogue_entry_says_what_it_adds_to_a_genome() {
    let c = crate::catalog::catalog();
    let told: BTreeSet<&str> = entries().iter().map(|e| e.key.as_str()).collect();
    let wanted = c.traits().iter().map(|t| &t.key).chain(c.effects().iter().map(|e| &e.key));
    let missing: Vec<&String> = wanted.filter(|key| !told.contains(key.as_str())).collect();
    assert!(missing.is_empty(), "no entry for {missing:?}");
    assert_eq!(told.len(), entries().len(), "an entry is told twice");
    for e in entries() {
        assert!(e.rows() > 0 || !e.by.is_empty() || !e.wants.is_empty(), "{} does nothing and says nothing", e.key);
    }
}

#[test]
fn every_entry_reads_into_rows_alone_and_with_its_neighbour() {
    let keys: Vec<&str> = entries().iter().map(|e| e.key.as_str()).collect();
    for pair in keys.windows(2) {
        let own = genome("a", pair);
        let rows: usize = entries().iter().filter(|e| pair.contains(&e.key.as_str())).map(Entry::rows).sum();
        assert_eq!(own.rows.len(), rows);
    }
}

#[test]
fn each_line_draws_chemicals_of_its_own() {
    let (a, b) = (genome("a", &["trait:alkaloid"]), genome("b", &["trait:alkaloid"]));
    assert_eq!(a, genome("a", &["trait:alkaloid"]));
    assert_eq!(a.drawn[0].name, b.drawn[0].name);
    assert_eq!(a.drawn[0].id.kind(), b.drawn[0].id.kind());
    assert_ne!(a.drawn[0].id, b.drawn[0].id);
}

#[test]
fn a_changed_genome_still_makes_sense_and_keeps_its_history() {
    let g = Genetics::default();
    let keys: Vec<&str> = entries().iter().filter(|e| e.rows() > 0).map(|e| e.key.as_str()).take(12).collect();
    let mut own = (*genome("a", &keys)).clone();
    let (mut more, mut fewer) = (0, 0);
    for seed in 0..400 {
        let Some(next) = mutated(&own, &g, seed) else { continue };
        next.validate(&g).unwrap();
        assert_ne!(next, own);
        more += usize::from(next.rows.len() > own.rows.len());
        fewer += usize::from(next.rows.len() < own.rows.len());
        assert!(next.rows.iter().all(|r| keys.contains(&r.from.as_str())));
        own = next;
    }
    assert!(more > 10 && fewer > 10, "{more} gained a row and {fewer} lost one");
}

#[test]
fn a_world_may_change_its_chemicals_but_not_break_them() {
    let mut g = Genetics::default();
    g.shared[4].name = "ache".into();
    g.kinds.iter_mut().for_each(|k| if k.onto.as_deref() == Some("hurt") { k.onto = Some("ache".into()) });
    g.validate().unwrap();
    let mut short = g.clone();
    short.shared.pop();
    assert!(short.validate().is_err());
    let mut twice = g.clone();
    twice.shared[5].name = "ache".into();
    assert!(twice.validate().is_err());
    let mut lost = g;
    lost.kinds[0].onto = Some("nothing".into());
    assert!(lost.validate().is_err());
}
