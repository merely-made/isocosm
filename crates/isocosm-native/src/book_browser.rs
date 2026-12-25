use std::collections::{BTreeMap, BTreeSet};

use super::{Act, Built, VttEndpoint, game};
use chirograph::{AdvertisedAction, IntentEffect};
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::Seat;
use isocosm_campaign::EditionPack;
use isocosm_system::ars::{
    self,
    records::Catalog,
    references::{Book, Section},
};
use serde::{Deserialize, Serialize};

const REFERENCES: &str = "isocosm-native:book-references";
const SEARCH: &str = "?";
const FOUND: usize = 40;
const EVERY: &str = "all";

#[derive(Clone, Copy, Debug)]
pub(crate) enum Ask {
    Search,
    Add,
}

pub(super) fn ask(endpoint: &mut VttEndpoint, ask: Ask, payload: &[u8]) -> Result<(), String> {
    let params = crate::ruleset::ars::Params::read(payload)?;
    match ask {
        Ask::Search => {
            let words = params.words("words");
            endpoint.book = (!words.is_empty()).then(|| (SEARCH.to_owned(), Some(words.to_owned())));
            Ok(())
        },
        Ask::Add => add(endpoint, params.words("book")),
    }
}

fn add(endpoint: &VttEndpoint, chosen: &str) -> Result<(), String> {
    let access = endpoint.window.projection()?.access;
    if access.seat != Seat::Dm {
        return Err("adding books requires the GM seat".into());
    }
    endpoint.world.product_sections(endpoint.window.cut()?, |session, sections| {
        crate::native::current_access(session, access)?;
        crate::native::seats::require_held(&game(sections), access)?;
        let set = crate::ruleset::pack_set(sections)?;
        if set.edition != ars::SYSTEM {
            return Err("this campaign has no Ars Magica book catalog".into());
        }
        let mut added = crate::ruleset::ars::added_books(sections)?;
        let offered = crate::ruleset::ars::supplements()?;
        let wanted: Vec<&str> = offered.iter().map(|p| p.id())
            .filter(|id| (chosen == EVERY || chosen == *id) && !set.packs.iter().any(|pin| pin.id == *id)).collect();
        if wanted.is_empty() {
            return Err("choose a book the campaign does not already use".into());
        }
        added.extend(wanted.into_iter().map(str::to_owned));
        let mut next = sections.clone();
        next.insert(crate::ruleset::ars::BOOKS.into(), serde_json::to_vec(&added).map_err(|e| e.to_string())?);
        crate::ruleset::pack_set(&next)?;
        crate::ruleset::State::read(&next)?;
        Ok(((), next))
    })
}

fn form(id: &str, label: &str, why: &str, schema: serde_json::Value) -> AdvertisedAction {
    action(id, label, why, &schema.to_string(), IntentEffect::Curation)
}

fn shelf(set: &crate::founding::PackSet, built: &mut Built) -> Result<(), String> {
    let offered = crate::ruleset::ars::supplements()?;
    let missing: Vec<(&str, &str)> = offered.iter().filter(|p| !set.packs.iter().any(|pin| pin.id == p.id()))
        .map(|p| (p.id(), p.manifest().name.as_str())).collect();
    let mut actions = vec![form("vtt.ars-book-search", "Search the books", "Words to look for in section titles.",
        serde_json::json!({"type": "object", "required": ["words"], "properties":
            {"words": {"type": "string", "title": "Words"}}}))];
    let mut acts = vec![Act::Books(Ask::Search)];
    if !missing.is_empty() {
        let mut ids = vec![EVERY];
        let mut names = vec!["Every book"];
        for (id, name) in &missing {
            ids.push(id);
            names.push(name);
        }
        actions.push(form("vtt.ars-book-add", "Add a book to the campaign", "A book cannot be taken out again.",
            serde_json::json!({"type": "object", "required": ["book"], "properties":
                {"book": {"type": "string", "title": "Book", "enum": ids, "x-labels": names}}})));
        acts.push(Act::Books(Ask::Add));
    }
    built.push(Item { id: "book-shelf".into(), card: card("Books", vec![
        value("In this campaign", offered.len() - missing.len()),
        value("Not yet added", missing.len()),
    ], &["reference"]), actions }, acts);
    Ok(())
}

fn found(catalog: &Catalog, words: &str, built: &mut Built) {
    let wanted: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
    let mut hits = Vec::new();
    for (key, book) in &catalog.books {
        for section in &book.sections {
            let title = section.title.to_lowercase();
            if wanted.iter().all(|word| title.contains(word)) {
                hits.push((key, book, section));
            }
        }
    }
    built.push(Item { id: "book-found".into(), card: card(&format!("Sections matching \"{words}\""), vec![
        value("Found", hits.len()),
        value("Shown", hits.len().min(FOUND)),
    ], &["reference"]), actions: Vec::new() }, Vec::new());
    for (key, book, section) in hits.into_iter().take(FOUND) {
        let (keep, save) = keep_action(key, &section.id);
        built.push(Item {
            id: format!("book-hit:{key}:{}", section.id),
            card: card(&section.title, vec![value("Book", &book.title), value("Source", source_link(book, section))],
                &["reference"]),
            actions: vec![action("vtt.book-section", "Open section", "Show its source and subsections.", NULL,
                IntentEffect::Curation), keep],
        }, vec![Act::BrowseBook { key: key.clone(), section: Some(section.id.clone()) }, save]);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    pack_id: String,
    pack_hash: String,
    record: String,
    section: String,
}

fn read(sections: &BTreeMap<String, Vec<u8>>) -> Result<BTreeSet<Reference>, String> {
    sections.get(REFERENCES).map_or_else(
        || Ok(BTreeSet::new()),
        |bytes| {
            serde_json::from_slice(bytes).map_err(|error| format!("campaign references: {error}"))
        },
    )
}

fn entry<'a>(
    catalog: &'a Catalog,
    key: &str,
    section: &str,
) -> Result<(&'a Book, &'a Section), String> {
    let book = catalog
        .books
        .get(key)
        .ok_or("book is absent from the campaign packs")?;
    let section = book
        .sections
        .iter()
        .find(|entry| entry.id == section)
        .ok_or("section is absent from the campaign book")?;
    Ok((book, section))
}

fn pack_for<'a>(packs: &[&'a EditionPack], id: &str) -> Result<&'a EditionPack, String> {
    packs
        .iter()
        .copied()
        .find(|pack| pack.id() == id)
        .ok_or_else(|| "book pack is absent from the campaign pins".into())
}

pub(super) fn keep(endpoint: &VttEndpoint, key: &str, section: &str) -> Result<(), String> {
    let access = endpoint.window.projection()?.access;
    if access.seat != Seat::Dm {
        return Err("keeping a book reference requires the GM seat".into());
    }
    endpoint
        .world
        .product_sections(endpoint.window.cut()?, |session, sections| {
            crate::native::current_access(session, access)?;
            crate::native::seats::require_held(&game(sections), access)?;
            let set = crate::ruleset::pack_set(sections)?;
            if set.edition != ars::SYSTEM {
                return Err("this campaign has no Ars Magica book catalog".into());
            }
            let catalog = crate::ruleset::ars::catalog(&set)?;
            entry(&catalog, key, section)?;
            let (pack_id, record) = key
                .split_once(':')
                .ok_or("book source has no relative record")?;
            let packs = set.resolve()?;
            let pack = pack_for(&packs, pack_id)?;
            let mut saved = read(sections)?;
            let mut next = sections.clone();
            if saved.insert(Reference {
                pack_id: pack_id.into(),
                pack_hash: pack.hash().into(),
                record: record.into(),
                section: section.into(),
            }) {
                let bytes = serde_json::to_vec(&saved).map_err(|error| error.to_string())?;
                next.insert(REFERENCES.into(), bytes);
            }
            Ok(((), next))
        })
}

fn source_text(line: &str) -> &str {
    line.trim().trim_start_matches('#').trim().trim_end_matches("<br>").trim()
}

fn source_link(book: &Book, section: &Section) -> String {
    format!("{}#L{}-L{}", book.url, section.first, section.last)
}

fn keep_action(key: &str, section: &str) -> (AdvertisedAction, Act) {
    (
        action(
            "vtt.book-keep",
            "Keep as a reference",
            "Save this source section in the campaign.",
            NULL,
            IntentEffect::Curation,
        ),
        Act::KeepBookReference {
            key: key.into(),
            section: section.into(),
        },
    )
}

pub(super) fn append(endpoint: &VttEndpoint, built: &mut Built) -> Result<(), String> {
    endpoint.world.read_sections(|_, sections| {
        let set = crate::ruleset::pack_set(sections)?;
        if set.edition != ars::SYSTEM {
            return Ok(());
        }
        let catalog = crate::ruleset::ars::catalog(&set)?;
        let packs = set.resolve()?;
        shelf(&set, built)?;
        if let Some((key, Some(words))) = &endpoint.book && key == SEARCH {
            found(&catalog, words, built);
        }
        for reference in read(sections)? {
            if pack_for(&packs, &reference.pack_id)?.hash() != reference.pack_hash {
                return Err("kept reference differs from the campaign's book pin".into());
            }
            let key = format!("{}:{}", reference.pack_id, reference.record);
            let (book, section) = entry(&catalog, &key, &reference.section)?;
            built.push(
                Item {
                    id: format!("book-kept:{key}:{}", section.id),
                    card: card(
                        &section.title,
                        vec![
                            value("Book", &book.title),
                            value("Source", source_link(book, section)),
                            value("Status", "Kept as a reference"),
                        ],
                        &["reference"],
                    ),
                    actions: Vec::new(),
                },
                Vec::new(),
            );
        }
        for (key, book) in &catalog.books {
            let open = Act::BrowseBook {
                key: key.clone(),
                section: None,
            };
            let open_action = action(
                "vtt.book-open",
                "Contents",
                "Browse the sections of this book.",
                NULL,
                IntentEffect::Curation,
            );
            let mut details = vec![
                value("Source", &book.url),
                value("Sections", book.sections.len()),
            ];
            if endpoint.book.as_ref().is_some_and(|(id, _)| id == key) {
                let (id, _) = key.split_once(':').ok_or("invalid book record")?;
                let manifest = pack_for(&packs, id)?.manifest();
                if let Some(license) = &manifest.license {
                    details.push(value("License", license));
                }
                if let Some(credit) = &manifest.credit {
                    details.push(value("Credit", credit));
                }
            }
            built.push(
                Item {
                    id: format!("book:{key}"),
                    card: card(&book.title, details, &["reference"]),
                    actions: vec![open_action],
                },
                vec![open],
            );
            let Some((selected, parent)) = &endpoint.book else {
                continue;
            };
            if selected != key {
                continue;
            }
            if let Some(current) = parent
                .as_ref()
                .and_then(|id| book.sections.iter().find(|s| &s.id == id))
            {
                let (keep, save) = keep_action(key, &current.id);
                let mut details = vec![value("Source", source_link(book, current))];
                if let Some(parameters) = &current.parameters {
                    for line in &parameters.arts_and_level {
                        details.push(value(
                            format!("Arts and level (line {})", line.line),
                            source_text(&line.text),
                        ));
                    }
                    let line = &parameters.range_duration_target;
                    details.push(value(
                        format!("Range, duration, target (line {})", line.line),
                        source_text(&line.text),
                    ));
                }
                built.push(
                    Item {
                        id: format!("book-current:{key}"),
                        card: card(&current.title, details, &["reference"]),
                        actions: vec![
                            action(
                                "vtt.book-parent",
                                "Up one level",
                                "Return to the enclosing section.",
                                NULL,
                                IntentEffect::Curation,
                            ),
                            keep,
                        ],
                    },
                    vec![
                        Act::BrowseBook {
                            key: key.clone(),
                            section: current.parent().map(str::to_owned),
                        },
                        save,
                    ],
                );
            }
            for entry in book
                .sections
                .iter()
                .filter(|s| s.parent() == parent.as_deref())
            {
                let (keep, save) = keep_action(key, &entry.id);
                built.push(
                    Item {
                        id: format!("book:{key}:{}", entry.id),
                        card: card(&entry.title, Vec::new(), &["reference"]),
                        actions: vec![
                            action(
                                "vtt.book-section",
                                "Open section",
                                "Show its source and subsections.",
                                NULL,
                                IntentEffect::Curation,
                            ),
                            keep,
                        ],
                    },
                    vec![
                        Act::BrowseBook {
                            key: key.clone(),
                            section: Some(entry.id.clone()),
                        },
                        save,
                    ],
                );
            }
        }
        Ok(())
    })?
}
