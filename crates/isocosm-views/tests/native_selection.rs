// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

#[path = "../../isocosm-native/tests/native_founding/fixture.rs"]
mod fixture;
#[path = "../../isocosm-native/tests/native_setup/fixture.rs"]
mod setup_fixture;
use cambium::TextInput;
use cosmograph::Execution;
use isocosm_views::{NativeAcceptance as Acceptance, NativeUi};

#[test]
fn ordinary_table_acceptance_needs_no_native_profile_and_native_acceptance_requires_preview() {
    let record = fixture::record();
    let mut ui = NativeUi::default();
    assert!(matches!(ui.acceptance(&record).unwrap(), Acceptance::TableOnly),
        "table-only acceptance was forced to select a native profile");
    ui.enabled = true;
    assert!(ui.acceptance(&record).unwrap_err().contains("preview a world profile"),
        "native acceptance fabricated an unselected world");
    let setup = setup_fixture::setup(Execution::Grouped);
    ui.profile_path = TextInput::new("world-profile.json");
    ui.preview_for(
        &serde_json::to_vec(&setup).unwrap(),
        None,
        &record,
        isocosm_native::founding::Purpose::Bench,
        None,
    )
    .unwrap();
    let Acceptance::Native(selected) = ui.acceptance(&record).unwrap() else { panic!("selected world was ignored") };
    assert_eq!(selected.setup, setup);
    assert_eq!(selected.preview.load(Execution::Individuals).unwrap().reading().authored_site("ford").unwrap().0, 0);
    assert_eq!(selected.sites.len(), 2);
}

#[test]
fn malformed_preview_and_stale_path_or_draft_cannot_replace_an_inspected_world() {
    let record = fixture::record();
    let mut ui = NativeUi::default(); ui.enabled = true;
    ui.profile_path = TextInput::new("world-profile.json");
    let bytes = serde_json::to_vec(&setup_fixture::setup(Execution::Individuals)).unwrap();
    ui.preview_for(
        &bytes,
        None,
        &record,
        isocosm_native::founding::Purpose::Bench,
        None,
    )
    .unwrap();
    let before = ui.selection.as_ref().unwrap().preview.clone();
    assert!(ui
        .preview_for(
            b"{}",
            None,
            &record,
            isocosm_native::founding::Purpose::Bench,
            None,
        )
        .is_err());
    assert_eq!(ui.selection.as_ref().unwrap().preview, before, "refused profile replaced native preview");
    let mut rerolled = record.clone(); rerolled.entropy ^= 1;
    assert!(ui.acceptance(&rerolled).unwrap_err().contains("another generated draft"),
        "stale draft preview was accepted");
    ui.profile_path = TextInput::new("other-profile.json");
    assert!(ui.acceptance(&record).unwrap_err().contains("changed since preview"),
        "unpreviewed profile selection was accepted");
    assert!(ui.world.is_none(), "preview published a native world");
}

#[test]
fn actual_ui_controls_arm_preview_and_commit_only_for_the_host() {
    use isocosm_views::{GenerationRequest, UiState};
    let mut ui = UiState::new(isocosm_core::MapDocument::new("table", 4, 4));
    ui.can_edit_inventory = false;
    ui.choose_native_world(true);
    assert!(!ui.native.enabled, "client selected the host's native world");
    ui.generator_preview = Some(fixture::record());
    ui.preview_native_world();
    assert!(!ui.native.preview_request, "client armed native world preview");
    ui.can_edit_inventory = true;
    ui.choose_native_world(true); ui.preview_native_world();
    assert!(ui.native.enabled && ui.native.preview_request);
    ui.choose_native_world(false);
    ui.commit_generation_preview();
    assert_eq!(ui.generation_request, Some(GenerationRequest::Commit),
        "ordinary table-only commit is no longer reachable through the real UI");
    assert!(ui.native.selection.is_none());
}

#[test]
fn quickstart_request_captures_host_edition_and_supplements_at_the_click() {
    use isocosm_views::{QuickstartChoice, UiState};

    let mut ui = UiState::new(isocosm_core::MapDocument::new("table", 4, 4));
    ui.native.quickstarts.push(QuickstartChoice {
        name: "Mill Ford".into(), source: "carried".into(),
        text: cosmograph::quickstart::PACKS[0].1.into(),
    });
    ui.can_edit_inventory = false;
    ui.choose_edition("ars5");
    ui.toggle_supplement("ars5-covenants");
    ui.request_quickstart(0);
    assert!(ui.native.supplements.is_empty() && ui.native.quickstart_request.is_none());

    ui.can_edit_inventory = true;
    ui.toggle_supplement("ars5-covenants");
    assert!(ui.native.supplements.is_empty(), "a supplement appeared under the wrong edition");
    ui.choose_edition("ars5");
    ui.toggle_supplement("ars5-covenants");
    ui.request_quickstart(0);
    ui.choose_edition("5e-srd");
    let (index, packs) = ui.native.quickstart_request.take().unwrap();
    assert_eq!(index, 0);
    assert_eq!(packs.edition, "ars5");
    assert_eq!(packs.packs.iter().map(|pin| pin.id.as_str()).collect::<Vec<_>>(), ["ars5", "ars5-covenants"]);
    assert!(ui.native.supplements.is_empty());
}

#[test]
fn changing_books_requires_a_new_generated_world_preview() {
    use isocosm_views::UiState;

    let mut ui = UiState::new(isocosm_core::MapDocument::new("table", 4, 4));
    ui.can_edit_inventory = true;
    ui.choose_native_world(true);
    ui.choose_edition("ars5");
    ui.native.profile_path = TextInput::new("world-profile.json");
    let record = fixture::record();
    let profile = serde_json::to_vec(&setup_fixture::setup(Execution::Individuals)).unwrap();
    ui.native.preview_for(&profile, None, &record, isocosm_native::founding::Purpose::Bench, None).unwrap();
    ui.toggle_supplement("ars5-covenants");
    assert!(ui.native.acceptance(&record).unwrap_err().contains("changed since preview"));
    ui.native.preview_for(&profile, None, &record, isocosm_native::founding::Purpose::Bench, None).unwrap();
    let Acceptance::Native(selected) = ui.native.acceptance(&record).unwrap() else {
        panic!("the preview did not retain a native selection");
    };
    assert_eq!(selected.preview.load(Execution::Individuals).unwrap().content().edition, selected.packs);
    assert_eq!(selected.packs.packs[1].id, "ars5-covenants");
}

#[test]
fn founding_saves_only_explicit_optional_rules_and_clears_unavailable_choices() {
    use isocosm_views::{QuickstartChoice, UiState};

    const BOOK: &str = "ars5-legends-of-hermes";
    const SWARMS: &str = "ars5-legends-of-hermes:swarms";
    let mut ui = UiState::new(isocosm_core::MapDocument::new("table", 4, 4));
    ui.can_edit_inventory = true;
    ui.native.quickstarts.push(QuickstartChoice {
        name: "Mill Ford".into(), source: "carried".into(),
        text: cosmograph::quickstart::PACKS[0].1.into(),
    });
    ui.choose_edition("ars5");
    ui.toggle_optional_rule(SWARMS);
    assert!(ui.native.rule_choices.is_empty());
    ui.toggle_supplement(BOOK);
    assert!(ui.native.rule_options().unwrap().rules.contains_key(SWARMS));
    assert!(ui.native.chosen_packs().unwrap().rules.is_empty());

    ui.can_edit_inventory = false;
    ui.toggle_optional_rule(SWARMS);
    assert!(ui.native.rule_choices.is_empty());
    ui.can_edit_inventory = true;
    ui.toggle_optional_rule(SWARMS);
    ui.request_quickstart(0);
    ui.toggle_supplement(BOOK);
    assert!(ui.native.rule_choices.is_empty());
    let (_, packs) = ui.native.quickstart_request.take().unwrap();
    assert!(packs.rules.enabled.contains(SWARMS));
    assert_eq!(packs.packs[1].id, BOOK);

    ui.toggle_supplement(BOOK);
    assert!(ui.native.chosen_packs().unwrap().rules.is_empty(), "re-adding a book silently enabled its rule");
    ui.toggle_optional_rule(SWARMS);
    ui.choose_edition("5e-srd");
    assert!(ui.native.rule_choices.is_empty());
    assert!(ui.native.supplements.is_empty());
}

#[test]
fn enabling_a_rule_invalidates_a_generated_preview_until_reinspected() {
    use isocosm_views::UiState;

    let mut ui = UiState::new(isocosm_core::MapDocument::new("table", 4, 4));
    ui.can_edit_inventory = true;
    ui.choose_native_world(true);
    ui.choose_edition("ars5");
    ui.toggle_supplement("ars5-legends-of-hermes");
    let record = fixture::record();
    let profile = serde_json::to_vec(&setup_fixture::setup(Execution::Individuals)).unwrap();
    let bench = isocosm_native::founding::Purpose::Bench;
    ui.native.preview_for(&profile, None, &record, bench, None).unwrap();
    ui.toggle_optional_rule("ars5-legends-of-hermes:swarms");
    assert!(ui.native.acceptance(&record).unwrap_err().contains("rules changed"));
    ui.native.preview_for(&profile, None, &record, bench, None).unwrap();
    let Acceptance::Native(selected) = ui.native.acceptance(&record).unwrap() else {
        panic!("the preview did not retain the rule choices");
    };
    assert_eq!(selected.preview.load(Execution::Individuals).unwrap().content().edition, selected.packs);
    assert!(selected.packs.rules.enabled.contains("ars5-legends-of-hermes:swarms"));
}
