pub(crate) const BASE_TILE_KINDS: &[(&str, &str, Option<&str>)] = &[
    ("grass", "#4f8f3b", Some("#478536")),
    ("water", "#2f629e", Some("#2a5a93")),
    ("stone", "#8d9098", Some("#84878f")),
    ("timber", "#8a6540", Some("#805d3a")),
];

pub(crate) const WATCHTOWER_TILE_KINDS: &[(&str, &str, Option<&str>)] = &[
    ("rubble", "#81775f", None),
    ("forest-floor", "#405b35", Some("#46613a")),
    ("forest-path", "#8a7953", None),
];

pub(crate) fn tile_kind_css(kinds: &[(&str, &str, Option<&str>)]) -> String {
    let mut css = String::new();
    for (kind, base, alt) in kinds {
        css.push_str(&format!(".tile-{kind} {{ background-color: {base}; }}\n"));
        if let Some(alt) = alt {
            css.push_str(&format!(
                ".tile-{kind}.alt {{ background-color: {alt}; }}\n"
            ));
        }
    }
    css
}

pub fn tile_kind_colour(kind: &str) -> Option<[f32; 3]> {
    BASE_TILE_KINDS
        .iter()
        .chain(WATCHTOWER_TILE_KINDS)
        .find(|(k, _, _)| *k == kind)
        .map(|(_, base, _)| super::overlays::hex_rgb(base))
}
