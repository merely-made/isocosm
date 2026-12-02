//! Browsable source sections from the campaign's selected books.
use isocosm_campaign::EditionPack;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub version: u32,
    pub title: String,
    pub url: String,
    pub blob: String,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(from = "SectionRow")]
pub struct Section {
    pub id: String,
    pub title: String,
    pub first: u32,
    pub last: u32,
    /// Verbatim mechanics from this source section for browsing.
    pub parameters: Option<Parameters>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SectionRow {
    WithParameters(String, String, u32, u32, Parameters),
    Heading(String, String, u32, u32),
}

impl From<SectionRow> for Section {
    fn from(row: SectionRow) -> Self {
        let (id, title, first, last, parameters) = match row {
            SectionRow::Heading(id, title, first, last) => (id, title, first, last, None),
            SectionRow::WithParameters(id, title, first, last, parameters) => {
                (id, title, first, last, Some(parameters))
            }
        };
        Self { id, title, first, last, parameters }
    }
}

impl Section {
    pub fn parent(&self) -> Option<&str> {
        self.id.rsplit_once('/').map(|(parent, _)| parent)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(from = "(Vec<ParameterLine>, ParameterLine)")]
pub struct Parameters {
    /// One compact source line, or the separate Arts and level headings from the core.
    pub arts_and_level: Vec<ParameterLine>,
    pub range_duration_target: ParameterLine,
}

impl From<(Vec<ParameterLine>, ParameterLine)> for Parameters {
    fn from((arts_and_level, range_duration_target): (Vec<ParameterLine>, ParameterLine)) -> Self {
        Self { arts_and_level, range_duration_target }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(from = "(u32, String)")]
pub struct ParameterLine {
    pub line: u32,
    pub text: String,
}

impl From<(u32, String)> for ParameterLine {
    fn from((line, text): (u32, String)) -> Self {
        Self { line, text }
    }
}

impl ParameterLine {
    fn has_text(&self) -> bool {
        !self.text.trim().is_empty() && !self.text.contains(['\r', '\n'])
    }
}

impl Parameters {
    fn valid_for(&self, section: &Section, earlier: &BTreeMap<&str, u32>) -> bool {
        let range = &self.range_duration_target;
        if range.line <= section.first || range.line > section.last
            || !range.has_text() || !self.arts_and_level.iter().all(ParameterLine::has_text) {
            return false;
        }
        match self.arts_and_level.as_slice() {
            [compact] => section.first < compact.line && compact.line < range.line,
            [arts, level] => {
                let Some(level_id) = section.parent() else { return false };
                let Some((arts_id, _)) = level_id.rsplit_once('/') else { return false };
                arts.line < level.line && level.line < section.first
                    && earlier.get(level_id) == Some(&level.line) && earlier.get(arts_id) == Some(&arts.line)
            }
            _ => false,
        }
    }
}

impl Book {
    fn validate(&self, key: &str) -> Result<(), String> {
        if self.version != 1 || self.title.is_empty() || !self.url.starts_with("https://")
            || self.blob.len() != 40 || !self.blob.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("{key}: invalid source reference"));
        }
        let mut earlier = BTreeMap::new();
        for section in &self.sections {
            if section.first == 0 || section.first > section.last || section.id.is_empty()
                || section.parent().is_some_and(|parent| !earlier.contains_key(parent))
                || section.parameters.as_ref().is_some_and(|p| !p.valid_for(section, &earlier))
                || earlier.insert(section.id.as_str(), section.first).is_some() {
                return Err(format!("{key}: invalid source section {}", section.id));
            }
        }
        Ok(())
    }
}

pub(super) fn load(packs: &[&EditionPack]) -> Result<BTreeMap<String, Book>, String> {
    let mut books = BTreeMap::new();
    for pack in packs {
        for (path, text) in pack.record_files("references") {
            let key = format!("{}:{path}", pack.id());
            let book: Book = toml::from_str(text).map_err(|e| format!("{key}: {e}"))?;
            book.validate(&key)?;
            books.insert(key, book);
        }
    }
    Ok(books)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOK: &str = r####"
version = 1
title = "Source"
url = "https://example.test/source"
blob = "0000000000000000000000000000000000000000"
sections = [
    ["magic", "Magic", 1, 30],
    ["magic/level-5", "Level 5", 5, 20],
    ["magic/level-5/spell", "Spell", 8, 14, [[[1, "## Magic"], [5, "### Level 5"]], [9, "R: Touch, D: Sun, T: Ind<br>"]]],
    ["other", "Other spell", 32, 36, [[[33, "ReAn 15<br>"]], [34, "R: Touch, D: Conc, T: Group<br>"]]],
]
"####;

    #[test]
    fn a_book_reads_older_headings_and_both_technical_layouts() {
        let book: Book = toml::from_str(BOOK).unwrap();
        book.validate("book").unwrap();
        assert!(book.sections[0].parameters.is_none());
        let heading = book.sections[2].parameters.as_ref().unwrap();
        assert_eq!(heading.arts_and_level[0].line, 1);
        assert_eq!(heading.arts_and_level[1].text, "### Level 5");
        let local = book.sections[3].parameters.as_ref().unwrap();
        assert_eq!(local.arts_and_level[0].text, "ReAn 15<br>");
        assert_eq!(local.range_duration_target.line, 34);
    }

    #[test]
    fn unrelated_source_lines_cannot_be_used_as_parameters() {
        for altered in [
            BOOK.replace("[5, \"### Level 5\"]", "[3, \"### Level 5\"]"),
            BOOK.replace("[34, \"R:", "[37, \"R:"),
            BOOK.replace("[33, \"ReAn", "[34, \"ReAn"),
        ] {
            let book: Book = toml::from_str(&altered).unwrap();
            assert!(book.validate("book").is_err());
        }
    }
}
