use super::super::records::Catalog;
use super::*;
use isocosm_campaign::bundled_pack;

const SPELL_LEVELS: &str = "creation.rules.apprenticeship_spell_levels";

fn pack(id: &str, body: &str) -> EditionPack {
    let manifest = format!(
        r#"
format = 1
id = "{id}"
name = "{id}"
version = "1"

[edition]
extends = "ars5"

[edition.records]
options = ["options.toml"]
"#
    );
    EditionPack::from_files(
        &manifest,
        BTreeMap::from([("options.toml".into(), format!("version = 1\n{body}"))]),
    )
    .unwrap()
}

fn amendment(id: &str, target: &str, value: i64) -> EditionPack {
    pack(
        id,
        &format!(
            r#"
[[rule]]
id = "option"
name = "Example amendment"
source = "https://example.test/optional-rule"
kind = "amendment"
target = "{target}"
value = {value}
"#
        ),
    )
}

fn reconciled(id: &str, first: &str, second: &str, value: i64) -> EditionPack {
    pack(
        id,
        &format!(
            r#"
[[reconciliation]]
id = "agree"
name = "Example reconciliation"
source = "https://example.test/reconciliation"
target = "{SPELL_LEVELS}"
contenders = ["{first}:option", "{second}:option"]
value = {value}
"#
        ),
    )
}

#[test]
fn published_manual_options_follow_their_selected_books() {
    let core = bundled_pack("ars5").unwrap();
    let legends = bundled_pack("ars5-legends-of-hermes").unwrap();
    let africa = bundled_pack("ars5-between-sand-sea-mythic-africa").unwrap();
    let charters = bundled_pack("ars5-transforming-mythic-europe").unwrap();
    let legends_id = "ars5-legends-of-hermes:swarms";
    let africa_id = "ars5-between-sand-sea-mythic-africa:swarms";
    let charters_id = "ars5-transforming-mythic-europe:charter-strength";
    assert!(Options::from_packs(&[core]).unwrap().rules.is_empty());
    let only_legends = Options::from_packs(&[core, legends]).unwrap();
    assert_eq!(only_legends.rules.keys().collect::<Vec<_>>(), [legends_id]);
    let packs = [core, legends, africa, charters];
    let both = Options::from_packs(&packs).unwrap();
    assert!(both.rules[legends_id].source.ends_with("#L1850-L1858"));
    assert!(both.rules[africa_id].source.ends_with("#L5874-L5881"));
    assert!(both.rules[charters_id].source.ends_with("#L1150-L1171"));
    assert!(
        both.rules
            .values()
            .all(|rule| rule.kind == RuleKind::Manual)
    );
    let enabled = both.rules.keys().cloned().collect();
    assert!(both.conflicts(&enabled).unwrap().is_empty());
    let configured = Catalog::configured(&packs, &enabled, &BTreeMap::new()).unwrap();
    let default = Catalog::from_packs(&packs).unwrap();
    assert_eq!(
        configured.records.rules.apprenticeship_spell_levels,
        default.records.rules.apprenticeship_spell_levels
    );
    assert_eq!(configured.effects.0.len(), default.effects.0.len());
}

#[test]
fn a_combat_book_exposes_its_individual_options() {
    let core = bundled_pack("ars5").unwrap();
    let lords = bundled_pack("ars5-lords-of-men").unwrap();
    let older =
        bundled_pack("ars-4e-sanctuary-of-ice-the-greater-alps-tribunal-reference").unwrap();
    let options = Options::from_packs(&[core, lords, older]).unwrap();
    assert_eq!(options.rules.len(), 19);
    let fast = &options.rules["ars5-lords-of-men:fast-actions"];
    let ready = &options.rules["ars5-lords-of-men:ready-missiles"];
    assert!(fast.source.ends_with("#L4912-L4933"));
    assert!(ready.source.ends_with("#L5209-L5216"));
    assert_ne!(fast.target, ready.target);
    assert!(
        options
            .rules
            .values()
            .all(|rule| rule.kind == RuleKind::Manual)
    );
}

#[test]
fn conflicting_amendments_require_a_winner_or_exact_selected_reconciliation() {
    let core = bundled_pack("ars5").unwrap();
    let a = amendment("test-amendment-a", SPELL_LEVELS, 90);
    let b = amendment("test-amendment-b", SPELL_LEVELS, 150);
    let different = reconciled("test-reconcile-unrelated", a.id(), "not-selected", 140);
    let resolution = reconciled("test-reconcile", a.id(), b.id(), 105);
    let rival = reconciled("test-reconcile-rival", b.id(), a.id(), 115);
    let a_id = "test-amendment-a:option".to_owned();
    let b_id = "test-amendment-b:option".to_owned();
    let enabled = BTreeSet::from([a_id.clone(), b_id.clone()]);
    let none = BTreeMap::new();

    let packs = [core, &b, &a];
    let options = Options::from_packs(&packs).unwrap();
    let conflicts = options.conflicts(&enabled).unwrap();
    assert_eq!(conflicts[SPELL_LEVELS], vec![a_id.clone(), b_id.clone()]);
    assert!(
        Catalog::configured(&packs, &enabled, &none)
            .unwrap_err()
            .contains("need a resolution")
    );
    assert!(Catalog::configured(&[core, &a, &b, &different], &enabled, &none).is_err());

    let saved = BTreeMap::from([(SPELL_LEVELS.into(), a_id.clone())]);
    let held = Catalog::configured(&packs, &enabled, &saved).unwrap();
    assert_eq!(held.records.rules.apprenticeship_spell_levels, 90);
    assert!(Catalog::configured(&packs, &BTreeSet::from([a_id]), &saved).is_err());

    let packs = [core, &b, &resolution, &a];
    let held = Catalog::configured(&packs, &enabled, &none).unwrap();
    assert_eq!(held.records.rules.apprenticeship_spell_levels, 105);
    let packs = [core, &a, &b, &rival, &resolution];
    let options = Options::from_packs(&packs).unwrap();
    assert_eq!(
        options
            .matching_reconciliations(SPELL_LEVELS, &conflicts[SPELL_LEVELS])
            .count(),
        2
    );
    assert!(Catalog::configured(&packs, &enabled, &none).is_err());
    let saved = BTreeMap::from([(SPELL_LEVELS.into(), "test-reconcile-rival:agree".into())]);
    let held = Catalog::configured(&packs, &enabled, &saved).unwrap();
    assert_eq!(held.records.rules.apprenticeship_spell_levels, 115);
}

#[test]
fn agreeing_values_compose_and_invalid_options_are_refused() {
    let core = bundled_pack("ars5").unwrap();
    let a = amendment("test-amendment-a", SPELL_LEVELS, 100);
    let b = amendment("test-amendment-b", SPELL_LEVELS, 100);
    let wound = amendment("test-amendment-wounds", "play.wounds.first_band", 6);
    let enabled = BTreeSet::from([
        "test-amendment-a:option".to_owned(),
        "test-amendment-b:option".to_owned(),
        "test-amendment-wounds:option".to_owned(),
    ]);
    let packs = [core, &a, &b, &wound];
    let options = Options::from_packs(&packs).unwrap();
    assert!(options.conflicts(&enabled).unwrap().is_empty());
    let default = Catalog::from_packs(&packs).unwrap();
    assert_eq!(default.records.rules.apprenticeship_spell_levels, 120);
    let catalog = Catalog::configured(&packs, &enabled, &BTreeMap::new()).unwrap();
    assert_eq!(catalog.records.rules.apprenticeship_spell_levels, 100);
    assert_eq!(catalog.records.wounds.first_band, 6);

    assert!(
        options
            .conflicts(&BTreeSet::from(["absent:option".into()]))
            .is_err()
    );
    for invalid in [
        amendment("test-bad-field", "play.wounds.unknown", 1),
        amendment("test-negative", SPELL_LEVELS, -1),
        amendment("test-nonpositive-wound", "play.wounds.first_band", 0),
    ] {
        assert!(Options::from_packs(&[core, &invalid]).is_err());
    }
}
