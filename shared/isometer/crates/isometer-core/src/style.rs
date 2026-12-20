use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BodyDisplay {
    #[default]
    #[serde(rename = "srgb")]
    Srgb,
    #[serde(rename = "neutral")]
    NeutralGamma22,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    #[serde(default)]
    pub display: BodyDisplay,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownStyle(pub String);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StyleTable(BTreeMap<String, Style>);

impl StyleTable {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn declares(&self, tag: &str) -> bool {
        self.0.contains_key(tag)
    }

    pub fn resolve(&self, tag: &str) -> Result<Style, UnknownStyle> {
        self.0
            .get(tag)
            .copied()
            .ok_or_else(|| UnknownStyle(tag.to_owned()))
    }

    pub fn overlay(&mut self, later: StyleTable) {
        self.0.extend(later.0);
    }

    pub fn validate(&self) -> Result<(), String> {
        match self
            .0
            .keys()
            .find(|tag| tag.trim().is_empty() || tag.trim() != tag.as_str())
        {
            Some(tag) => Err(format!("style tag {tag:?} is empty or padded")),
            None => Ok(()),
        }
    }
}

impl FromIterator<(String, Style)> for StyleTable {
    fn from_iter<I: IntoIterator<Item = (String, Style)>>(tags: I) -> Self {
        Self(tags.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_declared_tag_resolves_and_an_unknown_one_is_refused() {
        let film = Style {
            display: BodyDisplay::NeutralGamma22,
        };
        let table: StyleTable = [("film".to_owned(), film)].into_iter().collect();
        assert_eq!(table.resolve("film"), Ok(film));
        assert_eq!(table.resolve("fog"), Err(UnknownStyle("fog".into())));
        assert!(table.validate().is_ok());
        let padded: StyleTable = [(" film".to_owned(), film)].into_iter().collect();
        assert!(padded.validate().is_err());
    }
}
