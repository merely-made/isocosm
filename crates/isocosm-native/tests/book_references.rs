// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "endpoint")]

use chirograph::{IntentInvocation, IntentResult, ProjectionSnapshot};
use cosmograph::Execution;
use cosmograph_overlay::Seat;
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_native::{
    AUTHORING, VttEndpoint,
    founding::{Content, PackSet, TableMetadata},
};
use isonetry::family::{FamilyHost, FamilyLimits, SessionId};

#[path = "support/admitted.rs"]
mod admitted;
#[path = "native_founding/fixture.rs"]
mod content_fixture;
#[path = "support/table.rs"]
mod table;

const REFERENCES: &str = "isocosm-native:book-references";
const BOOK: &str = "book:ars5-covenants:references.toml";
const CHAPTER: &str = "book:ars5-covenants:references.toml:chapter-four-covenfolk";
const KEPT: &str = "book-kept:ars5-covenants:references.toml:chapter-four-covenfolk";

fn snapshot(endpoint: &mut VttEndpoint) -> ProjectionSnapshot {
    let offer = endpoint
        .describe()
        .projections
        .into_iter()
        .find(|offer| offer.request.session.0 == AUTHORING)
        .unwrap();
    endpoint.snapshot(offer.request).unwrap()
}

fn ids(snapshot: &ProjectionSnapshot) -> Vec<&str> {
    snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .map(|(_, item)| {
            snapshot.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                .as_str()
        })
        .collect()
}

fn invocation(snapshot: ProjectionSnapshot, id: &str, intent: &str) -> IntentInvocation {
    let target = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, item)| {
            snapshot.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                == id
        })
        .unwrap()
        .0;
    IntentInvocation {
        session: snapshot.session,
        target,
        intent: intent.into(),
        payload: Vec::new(),
        observed_epoch: snapshot.scene.epoch,
        observed_revision: snapshot.scene.revision,
    }
}

fn click(endpoint: &mut VttEndpoint, id: &str, intent: &str) -> IntentResult {
    let request = invocation(snapshot(endpoint), id, intent);
    endpoint.invoke(request).unwrap()
}

#[test]
fn a_kept_source_is_gm_only_idempotent_and_survives_family_replay() {
    let admitted::Admitted {
        world, dm, player, ..
    } = admitted::admitted_table();
    let draft = content_fixture::draft();
    let edition = PackSet::with_supplements("ars5", &["ars5-covenants".into()].into()).unwrap();
    let book_hash = edition.packs[1].hash.clone();
    let content = Content {
        id: "ars-book-reference".into(),
        name: "Ars book reference".into(),
        maps: draft.maps,
        storylets: draft.world.storylets,
        rewards: Vec::new(),
        starting_map: draft.starting_map,
        final_storylet: draft.final_storylet,
        table: TableMetadata::default(),
        edition,
    };
    content.validate().unwrap();
    world
        .put_section(
            "isocosm-native:campaign",
            serde_json::to_vec(&serde_json::json!({"content": content, "origin": null})).unwrap(),
        )
        .unwrap();
    let mut host = FamilyHost::new(SessionId([89; 16]), world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let mut player_view = VttEndpoint::open(host.world(), player, Seat::Player).unwrap();
    host.drain_records();
    let start = host.checkpoint().unwrap();
    let before = host.world().save().unwrap();
    let sequence = host.sequence();

    assert_ne!(
        click(&mut player_view, "authoring", "vtt.book-keep"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut gm, BOOK, "vtt.book-open"),
        IntentResult::Accepted
    );
    assert_eq!(host.sequence(), sequence);
    assert!(!before.sections.contains_key(REFERENCES));

    assert_eq!(
        click(&mut gm, CHAPTER, "vtt.book-keep"),
        IntentResult::Accepted
    );
    assert_eq!(host.sequence(), sequence + 1);
    let saved = host.world().save().unwrap();
    assert_eq!(saved.native, before.native);
    let locator: serde_json::Value = serde_json::from_slice(&saved.sections[REFERENCES]).unwrap();
    assert_eq!(
        locator,
        serde_json::json!([{
            "pack_id": "ars5-covenants", "pack_hash": book_hash, "record": "references.toml",
            "section": "chapter-four-covenfolk",
        }])
    );
    assert!(ids(&snapshot(&mut gm)).contains(&KEPT));
    assert!(!ids(&snapshot(&mut player_view)).contains(&KEPT));
    assert_eq!(
        click(&mut gm, CHAPTER, "vtt.book-keep"),
        IntentResult::Accepted
    );
    assert_eq!(host.sequence(), sequence + 1);
    assert_eq!(host.world().save().unwrap(), saved);

    let records = host.drain_records();
    assert_eq!(records.len(), 1);
    let reopened =
        FamilyHost::resume(start, &records, Execution::Grouped, FamilyLimits::default()).unwrap();
    assert_eq!(reopened.world().save().unwrap(), saved);
    let mut gm = VttEndpoint::for_table(reopened.world(), dm, Seat::Dm).unwrap();
    let reopened_cards = snapshot(&mut gm);
    assert!(ids(&reopened_cards).contains(&KEPT));
    assert!(
        !ids(&reopened_cards).contains(&CHAPTER),
        "reopening also restored transient navigation"
    );
}

#[test]
fn gm_rule_edits_commit_together_and_old_windows_cannot_replace_them() {
    use isocosm_native::ruleset;
    let admitted::Admitted {
        world, dm, player, ..
    } = admitted::admitted_table();
    let draft = content_fixture::draft();
    let selections = [
        "ars5-legends-of-hermes".into(),
        "ars-4e-nigrasaxa-reference".into(),
    ]
    .into();
    let content = Content {
        id: "ars-rule-selection".into(),
        name: "Ars rule selection".into(),
        maps: draft.maps,
        storylets: draft.world.storylets,
        rewards: Vec::new(),
        starting_map: draft.starting_map,
        final_storylet: draft.final_storylet,
        table: TableMetadata::default(),
        edition: PackSet::with_supplements("ars5", &selections).unwrap(),
    };
    world
        .put_section(
            "isocosm-native:campaign",
            serde_json::to_vec(&serde_json::json!({
                "content": content, "origin": null
            }))
            .unwrap(),
        )
        .unwrap();
    let mut host = FamilyHost::new(SessionId([87; 16]), world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let mut second = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let mut player = VttEndpoint::open(host.world(), player, Seat::Player).unwrap();
    host.drain_records();
    let checkpoint = host.checkpoint().unwrap();
    let sequence = host.sequence();
    let before = host.world().save().unwrap();
    let editor = "ars-rules";
    let rule = "ars-rule:ars5-legends-of-hermes:swarms";
    assert!(!ids(&snapshot(&mut player)).contains(&editor));
    assert_ne!(
        click(&mut player, "authoring", "vtt.ars-rules-open"),
        IntentResult::Accepted
    );
    for window in [&mut gm, &mut second] {
        assert_eq!(
            click(window, editor, "vtt.ars-rules-open"),
            IntentResult::Accepted
        );
    }
    let old_save = invocation(snapshot(&mut second), editor, "vtt.ars-rules-save");
    assert_eq!(
        click(&mut gm, rule, "vtt.ars-rule-enable"),
        IntentResult::Accepted
    );
    assert_eq!(host.sequence(), sequence);
    let edit_view = snapshot(&mut gm);
    let enable_card = invocation(edit_view.clone(), rule, "vtt.ars-rule-disable").target;
    let offer = &edit_view.presentation.offers_for(enable_card).unwrap()[0];
    let resource = chirograph::ResourceRequest {
        session: edit_view.session,
        resource: offer.resource,
    };
    assert!(gm.resource(resource.clone()).is_ok());
    assert_eq!(
        click(&mut gm, editor, "vtt.ars-rules-save"),
        IntentResult::Accepted
    );
    let closed = snapshot(&mut gm);
    assert!(!ids(&closed).contains(&rule));
    assert!(gm.resource(resource).unwrap_err().contains("not disclosed"));
    let saved = host.world().save().unwrap();
    assert_eq!(saved.native, before.native);
    assert_eq!(
        saved.sections["isocosm-native:campaign"],
        before.sections["isocosm-native:campaign"]
    );
    assert_eq!(
        ruleset::pack_set(&saved.sections).unwrap().rules.enabled,
        ["ars5-legends-of-hermes:swarms".into()].into()
    );
    assert_ne!(second.invoke(old_save).unwrap(), IntentResult::Accepted);
    assert_eq!(
        click(&mut second, editor, "vtt.ars-rules-open"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut second, rule, "vtt.ars-rule-disable"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut second, editor, "vtt.ars-rules-cancel"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut gm, editor, "vtt.ars-rules-open"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut gm, editor, "vtt.ars-rules-save"),
        IntentResult::Accepted
    );
    assert_eq!(host.sequence(), sequence + 1);
    assert_eq!(host.world().save().unwrap(), saved);
    let records = host.drain_records();
    assert_eq!(records.len(), 1);
    let reopened = FamilyHost::resume(
        checkpoint,
        &records,
        Execution::Grouped,
        FamilyLimits::default(),
    )
    .unwrap();
    assert_eq!(reopened.world().save().unwrap(), saved);
    let mut gm = VttEndpoint::for_table(reopened.world(), dm, Seat::Dm).unwrap();
    assert_eq!(
        click(&mut gm, editor, "vtt.ars-rules-open"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut gm, rule, "vtt.ars-rule-disable"),
        IntentResult::Accepted
    );
    assert_eq!(
        click(&mut gm, editor, "vtt.ars-rules-save"),
        IntentResult::Accepted
    );
    assert!(
        ruleset::pack_set(&reopened.world().save().unwrap().sections)
            .unwrap()
            .rules
            .is_empty()
    );
}
