#![cfg_attr(doctest, doc = include_str!("../tests/doctests.md"))]
pub mod examiner;
#[cfg(feature = "host")]
pub mod host;
pub mod journal;
pub mod palette;
pub mod sheet;
pub mod status;
pub mod viewport;

pub use examiner::{
    ExaminerModel, ExaminerRow, FIELD_CLASS, FIELD_NAME_CLASS, FIELD_VALUE_CLASS, PART_CLASS,
    PARTS_CLASS, READING_CLASS, examiner, field, field_cells, parts_palette, reading_column,
};
pub use journal::{
    FOUNDING_CLASS, HEADLINE_CLASS, JOURNAL_CLASS, JournalClasses, JournalModel, JournalRow,
    LIVE_CLASS, ROW_CLASS, SELECTED_CLASS, journal, journal_row, journal_rows,
};
pub use palette::{Palette, Picked, Seeds, css_vars, derive, text_contrast};
pub use sheet::{Sizes, css_sizes, from_palette, shared, sheet, sheet_with};
pub use status::{
    Binding, HELP_CLASS, Keymap, STATUS_LINE_CLASS, STATUS_LINES_CLASS, StatusPanel, help_attrs,
    help_line, status_attrs, status_line, status_panel,
};
pub use viewport::{
    CARD_CLASS, ERROR_CLASS, LEAF_CLASS, ViewportCard, error_attrs, error_line, scene_card,
    viewport_card, viewport_leaf,
};

pub use tinct::{Srgb, best_on, color_from_hex, color_to_hex, contrast, mix};

#[cfg(test)]
mod tests;
