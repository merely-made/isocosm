pub(crate) const TILE_TINTS: &[(&str, &str)] = &[
    ("tile-selected", "#ffd766"),
    ("tile-reach", "#4a6ea8"),
    ("tile-path", "#7fa3d8"),
    ("tile-template", "#d98a4a"),
    ("tile-door", "#9a7bd8"),
    ("tile-encounter", "#b38b49"),
];

pub(crate) const MARK_TURN: &str = "#ffd766";
pub(crate) const MARK_CHOSEN: &str = "#7fd8a3";

pub(crate) const SHROUD: ([f32; 3], f32) = ([8.0 / 255.0, 10.0 / 255.0, 16.0 / 255.0], 0.6);

pub(crate) const PANE_GROUND: &str = "#101218";

pub(crate) fn hex_rgb(hex: &str) -> [f32; 3] {
    let digits = hex.strip_prefix('#').unwrap_or(hex);
    let byte = |i: usize| {
        u8::from_str_radix(digits.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f32 / 255.0
    };
    [byte(0), byte(2), byte(4)]
}

pub(crate) fn shrouded(colour: [f32; 3]) -> [f32; 3] {
    let (shroud, alpha) = SHROUD;
    [0, 1, 2].map(|c| colour[c] * (1.0 - alpha) + shroud[c] * alpha)
}
