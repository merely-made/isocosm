// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "endpoint")]

use std::{collections::BTreeSet, path::Path};

use chirograph::{IntentInvocation, IntentResult};
use cosmograph::Execution;
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, ProjectionCatalog, ProjectionSource};
use isocosm_native::{
    AUTHORING, SHEETS, VttEndpoint,
    founding::{Campaign, PackSet},
    ruleset,
};
use isocosm_system::ars::{records::Catalog, sample::BONISAGUS_MAGUS};
use isonetry::family::{FamilyHost, FamilyLedgerLimits, FamilyLimits, SessionId};

#[path = "support/admitted.rs"]
mod admitted;
#[path = "native_founding/fixture.rs"]
mod content_fixture;
#[path = "ars_installed_policy/install.rs"]
mod install;
#[path = "support/table.rs"]
mod table;

const NARROW: &str = "ars-test-narrow-wounds";
const WIDE: &str = "ars-test-wide-wounds";
const AGREEMENT: &str = "ars-test-wound-reconciliation";
const TARGET: &str = "play.wounds.first_band";
const EDITOR: &str = "ars-rules";
const CAMPAIGN: &str = "isocosm-native:campaign";

fn rule_id(pack: &str) -> String {
    format!("{pack}:band")
}

fn click(endpoint: &mut VttEndpoint, projection: &str, card: &str, intent: &str) -> IntentResult {
    let request = endpoint
        .describe()
        .projections
        .into_iter()
        .map(|offer| offer.request)
        .find(|request| request.session.0 == projection)
        .unwrap();
    let snap = endpoint.snapshot(request).unwrap();
    let target = snap
        .scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, item)| {
            snap.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                == card
        })
        .unwrap_or_else(|| panic!("missing {card} for {intent}"))
        .0;
    endpoint
        .invoke(IntentInvocation {
            session: snap.session,
            target,
            intent: intent.into(),
            payload: Vec::new(),
            observed_epoch: snap.scene.epoch,
            observed_revision: snap.scene.revision,
        })
        .unwrap()
}

fn edit(endpoint: &mut VttEndpoint, card: &str, intent: &str) {
    assert_eq!(
        click(endpoint, AUTHORING, card, intent),
        IntentResult::Accepted
    );
}

fn enabled_choice(set: &mut PackSet, pack: &str) {
    set.rules.enabled.insert(rule_id(pack));
}

fn selected(ids: &[&str]) -> PackSet {
    let ids: BTreeSet<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    PackSet::selected("ars5", &ids).unwrap()
}

fn read_policy(host: &FamilyHost) -> (PackSet, i64) {
    let saved = host.world().save().unwrap();
    let sets = ruleset::pack_set(&saved.sections).unwrap();
    let catalog = Catalog::configured(
        &sets.resolve().unwrap(),
        &sets.rules.enabled,
        &sets.rules.resolutions,
    )
    .unwrap();
    (sets, catalog.records.wounds.first_band)
}

fn open_new(path: &Path, world: World, campaign: &Campaign, tag: u8) -> FamilyHost {
    world
        .put_section(
            CAMPAIGN,
            serde_json::to_vec(&serde_json::json!({"content": campaign.content(), "origin": null}))
                .unwrap(),
        )
        .unwrap();
    FamilyHost::create_file(
        path,
        SessionId([tag; 16]),
        world,
        FamilyLimits::default(),
        FamilyLedgerLimits::default(),
    )
    .unwrap()
}

fn reopen(path: &Path) -> FamilyHost {
    FamilyHost::resume_file(
        path,
        Execution::Grouped,
        FamilyLimits::default(),
        FamilyLedgerLimits::default(),
    )
    .unwrap()
}

#[test]
fn installed_authored_ars_packs_change_a_running_table() {
    install::run_child();
}

// Run by the normal test in a new process so the edition root is beside the
// test executable before the loader caches its first discovery.
#[test]
#[ignore = "worker launched by installed_authored_ars_packs_change_a_running_table"]
fn installed_pack_worker() {
    install::assert_isolated();
    let main = Campaign::from_draft_bench(
        content_fixture::genesis(),
        &content_fixture::draft(),
        Execution::Grouped,
    )
    .unwrap()
    .campaign;
    let mut unresolved = selected(&[NARROW, WIDE]);
    enabled_choice(&mut unresolved, NARROW);
    enabled_choice(&mut unresolved, WIDE);
    let refused = main
        .with_packs(unresolved)
        .err()
        .expect("founding needs a resolution")
        .to_string();
    assert!(refused.contains("need a resolution"), "{refused}");

    test_saved_winner(&main);
    test_selected_reconciliation(&main);
}

fn test_saved_winner(founder: &Campaign) {
    let path = Path::new("saved-winner.family");
    let campaign = founder.with_packs(selected(&[NARROW, WIDE])).unwrap();
    let admitted::Admitted { world, dm, .. } = admitted::admitted_table();
    let host = open_new(path, world, &campaign, 88);
    assert_eq!(read_policy(&host).1, 5);
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let before = host.world().save().unwrap();
    let sequence = host.sequence();
    edit(&mut gm, EDITOR, "vtt.ars-rules-open");
    for pack in [NARROW, WIDE] {
        edit(
            &mut gm,
            &format!("ars-rule:{}", rule_id(pack)),
            "vtt.ars-rule-enable",
        );
    }
    let rejected = click(&mut gm, AUTHORING, EDITOR, "vtt.ars-rules-save");
    assert!(
        matches!(rejected, IntentResult::Rejected { ref reason } if reason.contains("need a resolution")),
        "{rejected:?}"
    );
    assert_eq!(host.sequence(), sequence);
    assert_eq!(host.world().save().unwrap(), before);
    assert_eq!(read_policy(&host).1, 5);

    let conflict = format!("ars-conflict:{TARGET}");
    // The choices are ordered by qualified ID. The narrow proposal sorts first.
    edit(&mut gm, &conflict, "vtt.ars-rules-prefer-0");
    edit(&mut gm, EDITOR, "vtt.ars-rules-save");
    assert_eq!(host.sequence(), sequence + 1);
    let (saved, band) = read_policy(&host);
    assert_eq!(
        saved.rules.enabled,
        BTreeSet::from([rule_id(NARROW), rule_id(WIDE)])
    );
    assert_eq!(saved.rules.resolutions[TARGET], rule_id(NARROW));
    assert_eq!(band, 4);
    drop(gm);
    drop(host);
    assert_eq!(read_policy(&reopen(path)), (saved, 4));
}

fn test_selected_reconciliation(founder: &Campaign) {
    let path = Path::new("selected-reconciliation.family");
    let mut selection = selected(&[NARROW, WIDE, AGREEMENT]);
    enabled_choice(&mut selection, WIDE);
    let campaign = founder.with_packs(selection.clone()).unwrap();
    let admitted::Admitted {
        world,
        dm,
        characters,
        ..
    } = admitted::admitted_table();
    let host = open_new(path, world, &campaign, 89);
    assert_eq!(read_policy(&host), (selection, 8));
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let sequence = host.sequence();
    edit(&mut gm, EDITOR, "vtt.ars-rules-open");
    edit(
        &mut gm,
        &format!("ars-rule:{}", rule_id(NARROW)),
        "vtt.ars-rule-enable",
    );
    edit(&mut gm, EDITOR, "vtt.ars-rules-save");
    assert_eq!(host.sequence(), sequence + 1);
    let (resolved, band) = read_policy(&host);
    assert!(
        resolved.rules.resolutions.is_empty(),
        "the selected pack supplies the reconciliation"
    );
    assert!(resolved.packs.iter().any(|pin| pin.id == AGREEMENT));
    assert_eq!(band, 14);
    drop(gm);
    drop(host);

    let host = reopen(path);
    assert_eq!(read_policy(&host), (resolved, 14));
    assert_reconciled_wound(&host, dm, characters[1]);
}

fn assert_reconciled_wound(host: &FamilyHost, dm: ParticipantHandle, body: u64) {
    let mut gm = VttEndpoint::for_table(host.world(), dm, Seat::Dm).unwrap();
    let card = format!("sheet:{body}");
    let click_sheet = |gm: &mut VttEndpoint, id: &str| {
        assert_eq!(click(gm, SHEETS, &card, id), IntentResult::Accepted, "{id}");
    };
    click_sheet(&mut gm, "vtt.sheet-create");
    for (_, value) in BONISAGUS_MAGUS {
        click_sheet(&mut gm, &format!("vtt.draft-{value}"));
    }
    click_sheet(&mut gm, "vtt.draft-finish");
    click_sheet(&mut gm, "vtt.sheet-damage-15");
    let saved = host.world().save().unwrap();
    let state = ruleset::State::read(&saved.sections).unwrap().unwrap();
    let sheet = &state.sheets[&ruleset::token(body).unwrap()];
    assert_eq!(sheet.int("ars:sta"), Some(1));
    assert_eq!(
        sheet.int("ars:wounds:light"),
        Some(1),
        "the reconciled band changes the native damage action"
    );
    assert_eq!(
        sheet.int("ars:wounds:heavy"),
        None,
        "the default band would have inflicted a Heavy Wound"
    );
}
