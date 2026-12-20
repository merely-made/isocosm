use super::*;
use crate::journal::{
    FOUNDING_CLASS, HEADLINE_CLASS, JOURNAL_CLASS, JournalClasses, JournalModel, JournalRow,
    LIVE_CLASS, ROW_CLASS, SELECTED_CLASS, journal, journal_row, journal_rows,
};

fn session_rows() -> Vec<JournalRow> {
    vec![
        JournalRow {
            live: Some(String::new()),
            ..JournalRow::new("Reach", "reach · strike · tick 40").marked("paredros-fixture:reach")
        },
        JournalRow {
            live: Some("now paredros-fixture:fasten · authored revision".to_owned()),
            ..JournalRow::new("Strike", "strike · volley-resolved · tick 64")
                .marked("paredros-fixture:strike")
        },
    ]
}

const BOARD: JournalClasses<'static> = JournalClasses {
    journal: None,
    row: Some("board-row"),
    selected: Some("board-row-on"),
    headline: Some("board-row-name"),
    founding: Some("board-row-figures"),
    live: Some("board-row-reason"),
};

#[test]
fn the_mark_follows_the_headline_by_two_spaces() {
    let rows = session_rows();
    assert_eq!(rows[0].headline_text(), "Reach  paredros-fixture:reach");
    assert_eq!(
        JournalRow::new("the status quo", "+0 mg over 900 ticks")
            .marked("(nothing to build)")
            .headline_text(),
        "the status quo  (nothing to build)"
    );
    assert_eq!(
        JournalRow::new("unmarked", "a founding line").headline_text(),
        "unmarked",
        "a row with no mark says nothing extra"
    );
}

#[test]
fn every_row_is_its_lines_in_order() {
    let rows = session_rows();
    let first = rows[0].lines(&JournalClasses::SHARED);
    assert_eq!(
        first.iter().map(|(class, _)| *class).collect::<Vec<_>>(),
        [HEADLINE_CLASS, FOUNDING_CLASS, LIVE_CLASS]
    );
    assert_eq!(first[1].1, "reach · strike · tick 40");
    assert_eq!(first[2].1, "", "an unrevised row still emits its live line");

    let silent = JournalRow::new("the status quo", "+0 mg over 900 ticks");
    assert_eq!(silent.lines(&JournalClasses::SHARED).len(), 2);
}

#[test]
fn the_cursor_class_is_appended_and_only_when_selected() {
    let plain = JournalRow::new("a", "b");
    assert_eq!(plain.class(&JournalClasses::SHARED), ROW_CLASS);
    let on = JournalRow {
        selected: true,
        ..JournalRow::new("a", "b")
    };
    assert_eq!(
        on.class(&JournalClasses::SHARED),
        format!("{ROW_CLASS} {SELECTED_CLASS}")
    );
    assert_eq!(on.class(&BOARD), "board-row board-row-on");
    assert_eq!(plain.class(&BOARD), "board-row");
}

#[test]
fn a_products_own_classes_replace_every_shared_one() {
    let row = JournalRow {
        live: Some("no room in the line".to_owned()),
        ..JournalRow::new("hunting", "+12 mg over 900 ticks").marked("(the pack's)")
    };
    let lines = row.lines(&BOARD);
    assert_eq!(
        lines.iter().map(|(class, _)| *class).collect::<Vec<_>>(),
        ["board-row-name", "board-row-figures", "board-row-reason"]
    );
    assert_eq!(lines[0].1, "hunting  (the pack's)");
    assert_eq!(lines[2].1, "no room in the line");
}

#[test]
fn the_shared_sheet_styles_the_journal_lines() {
    let rules = shared();
    for class in [FOUNDING_CLASS, LIVE_CLASS] {
        assert!(
            rules.contains(class),
            "the shared sheet never styles {class}"
        );
    }
    let rule = rules
        .lines()
        .find(|line| line.contains(FOUNDING_CLASS))
        .expect("a rule naming the founding line");
    assert!(
        rule.contains(".field-name"),
        "the journal lines must ride the reading row's rule, not a new one: {rule}"
    );
}

#[test]
fn an_empty_journal_says_the_products_note() {
    let empty: crate::viewport::Child<u32, ()> =
        journal_rows(&[], Some("Nothing acquired yet."), &JournalClasses::SHARED);
    drop(empty);
    let model = JournalModel {
        summary: Some(("journal-summary", "0 of 3 acquired".to_owned())),
        note: Some("Nothing acquired yet."),
        ..JournalModel::new("Acquisition journal")
    };
    assert_eq!(model.classes, JournalClasses::SHARED);
    assert_eq!(model.class, None, "a bare aside is what everyone else does");
    assert!(model.rows.is_empty());
}

#[test]
fn the_journal_builds_for_a_products_own_state() {
    struct Product {
        read: usize,
    }
    let model = JournalModel {
        rows: session_rows(),
        summary: Some(("journal-summary", "2 of 3 acquired".to_owned())),
        class: Some("panel"),
        ..JournalModel::new("Acquisition journal")
    };
    let _: crate::viewport::Child<Product, ()> = journal(&model);
    let _: crate::viewport::Child<Product, ()> =
        journal_rows(&session_rows(), None, &JournalClasses::SHARED);
    let _: crate::viewport::Child<Product, ()> = journal_row(&session_rows()[0], &BOARD);
    assert_eq!(Product { read: 0 }.read, 0);
    assert!(!shared().contains(&format!(".{JOURNAL_CLASS} {{")));
    assert!(!shared().contains(&format!(".{ROW_CLASS} {{")));
}
