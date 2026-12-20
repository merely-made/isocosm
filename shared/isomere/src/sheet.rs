use crate::palette::{Palette, Seeds, css_vars, derive};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub font: &'static str,
    pub line: &'static str,
    pub header_gap: &'static str,
    pub h1: &'static str,
    pub h2: &'static str,
    pub h2_gap: &'static str,
    pub p_gap: &'static str,
    pub main_gap: &'static str,
    pub card_pad: &'static str,
    pub viewport_height: &'static str,
    pub viewport_pad: &'static str,
    pub viewport_border_width: &'static str,
    pub toolbar_gap: &'static str,
    pub toolbar_top: &'static str,
    pub button_pad: &'static str,
    pub button_radius: &'static str,
    pub button_font: &'static str,
    pub parts_gap: &'static str,
    pub parts_height: &'static str,
    pub parts_gap_bottom: &'static str,
    pub reading_height: &'static str,
    pub field_gap: &'static str,
    pub field_name_font: &'static str,
    pub field_name_gap: &'static str,
    pub field_value_font: &'static str,
    pub field_value_line: &'static str,
    pub error_height: &'static str,
    pub error_font: &'static str,
    pub help_font: &'static str,
}

impl Sizes {
    pub const DEFAULT: Self = Self {
        font: "15px",
        line: "1.5",
        header_gap: "20px",
        h1: "28px",
        h2: "20px",
        h2_gap: "16px",
        p_gap: "8px",
        main_gap: "24px",
        card_pad: "16px",
        viewport_height: "440px",
        viewport_pad: "8px",
        viewport_border_width: "3px",
        toolbar_gap: "8px",
        toolbar_top: "14px",
        button_pad: "8px 12px",
        button_radius: "5px",
        button_font: "14px",
        parts_gap: "6px",
        parts_height: "150px",
        parts_gap_bottom: "18px",
        reading_height: "430px",
        field_gap: "12px",
        field_name_font: "12px",
        field_name_gap: "3px",
        field_value_font: "14px",
        field_value_line: "1.4",
        error_height: "24px",
        error_font: "15px",
        help_font: "12px",
    };
}

impl Default for Sizes {
    fn default() -> Self {
        Self::DEFAULT
    }
}

pub fn css_sizes(sizes: &Sizes) -> String {
    let rows: [(&str, &str); 29] = [
        ("font-size", sizes.font),
        ("line", sizes.line),
        ("header-gap", sizes.header_gap),
        ("h1", sizes.h1),
        ("h2", sizes.h2),
        ("h2-gap", sizes.h2_gap),
        ("p-gap", sizes.p_gap),
        ("main-gap", sizes.main_gap),
        ("card-pad", sizes.card_pad),
        ("viewport-height", sizes.viewport_height),
        ("viewport-pad", sizes.viewport_pad),
        ("viewport-border-width", sizes.viewport_border_width),
        ("toolbar-gap", sizes.toolbar_gap),
        ("toolbar-top", sizes.toolbar_top),
        ("button-pad", sizes.button_pad),
        ("button-radius", sizes.button_radius),
        ("button-font", sizes.button_font),
        ("parts-gap", sizes.parts_gap),
        ("parts-height", sizes.parts_height),
        ("parts-gap-bottom", sizes.parts_gap_bottom),
        ("reading-height", sizes.reading_height),
        ("field-gap", sizes.field_gap),
        ("field-name-font", sizes.field_name_font),
        ("field-name-gap", sizes.field_name_gap),
        ("field-value-font", sizes.field_value_font),
        ("field-value-line", sizes.field_value_line),
        ("error-height", sizes.error_height),
        ("error-font", sizes.error_font),
        ("help-font", sizes.help_font),
    ];
    let mut out = String::from(":root {\n");
    for (name, value) in rows {
        out.push_str("  --isomere-");
        out.push_str(name);
        out.push_str(": ");
        out.push_str(value);
        out.push_str(";\n");
    }
    out.push_str("}\n");
    out
}

pub fn shared() -> &'static str {
    SHARED
}

const SHARED: &str = r#"
* { box-sizing:border-box; }
html, body { margin:0; padding:0; background:var(--isomere-background); color:var(--isomere-ink); font:var(--isomere-font-size) sans-serif; }
header { margin-bottom:var(--isomere-header-gap); }
h1 { margin:0; font-size:var(--isomere-h1); font-weight:700; }
h2 { margin:0 0 var(--isomere-h2-gap); font-size:var(--isomere-h2); }
p { margin:var(--isomere-p-gap) 0; line-height:var(--isomere-line); }
header p { color:var(--isomere-muted); }
#controls-help, .controls-help { color:var(--isomere-help); font-size:var(--isomere-help-font); }
main { display:flex; gap:var(--isomere-main-gap); align-items:flex-start; }
.scene-card { position:relative; overflow:hidden; padding:var(--isomere-card-pad); border:2px solid var(--isomere-card-border); background:var(--isomere-card); }
.viewport { display:block; width:100%; height:var(--isomere-viewport-height); min-height:240px; padding:var(--isomere-viewport-pad); border:var(--isomere-viewport-border-width) solid var(--isomere-viewport-border); color:rgb(255,255,255); }
.toolbar { display:flex; flex-wrap:wrap; gap:var(--isomere-toolbar-gap); margin-top:var(--isomere-toolbar-top); }
button { padding:var(--isomere-button-pad); border:1px solid var(--isomere-button-border); border-radius:var(--isomere-button-radius); background:var(--isomere-button-bg); color:var(--isomere-button-ink); font:var(--isomere-button-font) sans-serif; cursor:pointer; }
button:hover { background:var(--isomere-hover); }
button:focus { outline:2px solid var(--isomere-focus); outline-offset:2px; }
.parts { display:flex; flex-wrap:wrap; gap:var(--isomere-parts-gap); max-height:var(--isomere-parts-height); overflow:auto; margin-bottom:var(--isomere-parts-gap-bottom); }
.part.selected { background:var(--isomere-selected); color:var(--isomere-selected-ink); border-color:var(--isomere-selected-border); }
.reading { max-height:var(--isomere-reading-height); overflow:auto; }
.field { margin-bottom:var(--isomere-field-gap); }
.field-name, .journal-founding, .journal-live { font-size:var(--isomere-field-name-font); color:var(--isomere-muted); margin-bottom:var(--isomere-field-name-gap); }
.field-value { font-size:var(--isomere-field-value-font); line-height:var(--isomere-field-value-line); }
#notice, #viewport-error, .error-line { min-height:var(--isomere-error-height); font-size:var(--isomere-error-font); color:var(--isomere-error); }
"#;

pub fn sheet(seeds: &Seeds, extra: &str) -> String {
    sheet_with(seeds, &Sizes::DEFAULT, extra)
}

pub fn sheet_with(seeds: &Seeds, sizes: &Sizes, extra: &str) -> String {
    from_palette(&derive(seeds), sizes, extra)
}

pub fn from_palette(palette: &Palette, sizes: &Sizes, extra: &str) -> String {
    let mut out = String::with_capacity(4096);
    out.push('\n');
    out.push_str(&css_vars(palette));
    out.push_str(&css_sizes(sizes));
    out.push_str(SHARED.trim_start_matches('\n'));
    out.push_str(extra.trim_start_matches('\n'));
    out
}
