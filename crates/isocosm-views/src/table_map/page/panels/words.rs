pub(crate) const SHEETS: &str = "vtt:sheets";

pub(crate) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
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
        .replace("disclosed ", "known ");
    capital(&words)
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
    Some((capital(label), capital(value)))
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
            shown_value("Ticks needed", "open"),
            Some(("Ticks needed".into(), "Open".into()))
        );
        assert_eq!(plain_words("native body 4 is not disclosed here"), "Character 4 is not known here");
        assert_eq!(
            shown_value("Wounds", "[none] yet"),
            Some(("Wounds".into(), "[none] yet".into()))
        );
        assert!(shown_badge("GM") && !shown_badge("experimental"));
    }
}
