//! Optional rulings whose mechanics remain at the table. Each is found in the
//! actual selected source book, so a rules update does not replace old pack bytes.

use super::super::references::{Book, Section};
use super::{BTreeMap, EditionPack, Rule, RuleKind, insert_rule};

const COMBAT_BOOK: &str = "ars5-lords-of-men";

struct Published {
    book: &'static str,
    id: &'static str,
    name: &'static str,
    heading: &'static str,
    first: u32,
    target: &'static str,
}

const PUBLISHED: &[Published] = &[
    Published {
        book: "ars5-legends-of-hermes",
        id: "swarms",
        name: "Swarms",
        heading: "Optional Rule: Swarms",
        first: 1850,
        target: "manual.swarms",
    },
    Published {
        book: "ars5-between-sand-sea-mythic-africa",
        id: "swarms",
        name: "Swarms and scorpion stings",
        heading: "Optional Rules: Swarms",
        first: 5874,
        target: "manual.swarms.scorpion-stings",
    },
    Published {
        book: "ars5-transforming-mythic-europe",
        id: "charter-strength",
        name: "Charter Strength",
        heading: "Optional Rule: Charter Strength",
        first: 1150,
        target: "manual.charter-strength",
    },
];

pub(super) fn load(pack: &EditionPack, rules: &mut BTreeMap<String, Rule>) -> Result<(), String> {
    if pack.id() != COMBAT_BOOK && !PUBLISHED.iter().any(|rule| rule.book == pack.id()) {
        return Ok(());
    }
    let books = super::super::references::load(&[pack])?;
    for published in PUBLISHED.iter().filter(|rule| rule.book == pack.id()) {
        let (book, section) = books
            .values()
            .find_map(|book| {
                let section = book.sections.iter().find(|section| {
                    section.first == published.first && section.title == published.heading
                })?;
                Some((book, section))
            })
            .ok_or_else(|| {
                format!(
                    "pack {} is missing published optional rule {}",
                    pack.id(),
                    published.heading
                )
            })?;
        add_section(
            rules,
            pack.id(),
            book,
            section,
            published.id,
            published.name,
            published.target.into(),
        )?;
    }
    if pack.id() == COMBAT_BOOK {
        let (book, chapter) = books
            .values()
            .find_map(|book| {
                let chapter = book.sections.iter().find(|section| {
                    section.first == 4814 && section.title == "Chapter Nine: Optional Combat Rules"
                })?;
                Some((book, chapter))
            })
            .ok_or_else(|| {
                format!("pack {COMBAT_BOOK} is missing its published optional combat chapter")
            })?;
        let prefix = format!("{}/", chapter.id);
        for section in book
            .sections
            .iter()
            .filter(|section| section.id.starts_with(&prefix))
        {
            if let Some(name) = section.title.strip_prefix("Option: ") {
                let id = section
                    .id
                    .rsplit('/')
                    .next()
                    .and_then(|slug| slug.strip_prefix("option-"))
                    .filter(|id| super::key(id))
                    .ok_or_else(|| {
                        format!("invalid published combat option ID in {}", section.id)
                    })?;
                add_section(
                    rules,
                    COMBAT_BOOK,
                    book,
                    section,
                    id,
                    name,
                    format!("manual.combat.{id}"),
                )?;
            }
        }
    }
    Ok(())
}

fn add_section(
    rules: &mut BTreeMap<String, Rule>,
    book_id: &str,
    book: &Book,
    section: &Section,
    id: &str,
    name: &str,
    target: String,
) -> Result<(), String> {
    let rule = Rule {
        id: id.into(),
        name: name.into(),
        source: format!("{}#L{}-L{}", book.url, section.first, section.last),
        target,
        kind: RuleKind::Manual,
        source_pack: Some(book_id.into()),
        value: None,
    };
    insert_rule(rules, format!("{book_id}:{id}"), rule)
}
