use crate::VttProjectionView;

pub(crate) const SHEETS: &str = "vtt:sheets";
const TABLE: &str = "vtt:table";
const JOURNEYS: &str = "vtt:journeys";
const OVERMAP: &str = "vtt:overmap";
const KNOWLEDGE: &str = "vtt:knowledge";
const ADVENTURE: &str = "vtt:adventure";
const AUTHORING: &str = "vtt:authoring";

pub(super) fn page_name(view: &VttProjectionView) -> String {
    let known = match view.id.as_str() {
        crate::table_map::MAP => "Map",
        SHEETS => "Characters",
        TABLE => "Table",
        JOURNEYS => "Journeys",
        OVERMAP => "Overmap",
        KNOWLEDGE => "Knowledge",
        ADVENTURE => "Adventures",
        AUTHORING => "World tools",
        _ => return plain_words(&view.label),
    };
    known.to_owned()
}

pub(super) fn card_title(title: &str) -> String {
    let known = match title {
        "Native operation authoring" => "World tools",
        "Seat cut" => "Your seat",
        "Disclosed overmap" => "Overmap",
        "Held map knowledge" => "What you know",
        "Ruleset physical scale" => "Map scale",
        "Adventures and current goals" => "Adventures",
        _ => return plain_words(title),
    };
    known.to_owned()
}

pub(crate) fn plain_words(words: &str) -> String {
    let words = words
        .replace("Native bodies", "Characters")
        .replace("native bodies", "characters")
        .replace("Native body", "Character")
        .replace("native body", "character")
        .replace("Native ", "")
        .replace("native ", "")
        .replace("Disclosed ", "Known ")
        .replace("disclosed ", "known ")
        .replace("payload", "details")
        .replace("Action refused: ", "Not possible: ")
        .replace("Action failed: ", "That did not work: ")
        .replace("projection", "view");
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => words,
    }
}

const HIDDEN: [&str; 7] = [
    "Native body",
    "Library copy",
    "Physical item",
    "Carried by",
    "Site",
    "Native source",
    "Participant",
];

fn structured(value: &str) -> bool {
    let value = value.trim_start();
    (value.starts_with('{') || value.starts_with('['))
        && serde_json::from_str::<serde_json::Value>(value).is_ok()
}

fn hash_like(value: &str) -> bool {
    value.len() >= 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(super) fn shown_value(label: &str, value: &str) -> Option<(String, String)> {
    let internal = HIDDEN.contains(&label)
        || label.contains('_')
        || label.starts_with(|first: char| first.is_ascii_lowercase());
    if internal || structured(value) || hash_like(value) {
        return None;
    }
    Some((plain_words(label), plain_words(value)))
}

pub(super) fn shown_badge(badge: &str) -> bool {
    badge.starts_with(|first: char| first.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_and_structures_never_reach_a_player() {
        assert_eq!(shown_value("Native body", "41"), None);
        assert_eq!(shown_value("item_source", "abc"), None);
        assert_eq!(shown_value("tick", "3"), None);
        assert_eq!(shown_value("Roster", "[1,2]"), None);
        assert_eq!(shown_value("Seal", &"a1".repeat(32)), None);
        assert_eq!(
            shown_value("Native ticks needed", "12"),
            Some(("Ticks needed".into(), "12".into()))
        );
        assert_eq!(
            shown_value("Wounds", "[none] yet"),
            Some(("Wounds".into(), "[none] yet".into()))
        );
        assert!(shown_badge("GM") && !shown_badge("experimental"));
    }
}
