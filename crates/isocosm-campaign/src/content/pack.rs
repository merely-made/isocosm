use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::GenValue;

pub const CONTENT_PACK_FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentPackManifest {
    pub format: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
    #[serde(default)]
    pub generators: Vec<GeneratorEntry>,
    #[serde(default)]
    pub choreography: Vec<BeatEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quickstarts: Vec<QuickstartEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<crate::EditionSection>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickstartEntry {
    pub file: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeatEntry {
    pub name: String,
    #[serde(default)]
    pub emote: Option<String>,
    pub style: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratorEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub default_args: Option<GenValue>,
    #[serde(default)]
    pub lock_presets: Vec<GeneratorLockPreset>,
    pub script: String,
    #[serde(default)]
    pub fixtures: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratorLockPreset {
    pub key: String,
    pub label: String,
    pub value: GenValue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratorChoice {
    pub id: String,
    pub name: String,
    pub default_args: GenValue,
    pub lock_presets: Vec<GeneratorLockPreset>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentPackError {
    UnsupportedFormat(u32),
    MissingPackId,
    InvalidPackId(String),
    MissingPackName,
    BlankTerms(&'static str),
    MissingGeneratorId,
    DuplicateGenerator(String),
    InvalidLockPreset(String),
    UnsafePath(String),
    InvalidBeatName(String),
    DuplicateBeat(String),
}

impl ContentPackManifest {
    pub fn validate(&self) -> Result<(), ContentPackError> {
        if self.format != CONTENT_PACK_FORMAT {
            return Err(ContentPackError::UnsupportedFormat(self.format));
        }
        if self.id.trim().is_empty() {
            return Err(ContentPackError::MissingPackId);
        }
        if self.id.contains(':') {
            return Err(ContentPackError::InvalidPackId(self.id.clone()));
        }
        if self.name.trim().is_empty() {
            return Err(ContentPackError::MissingPackName);
        }
        for (key, value) in [("license", &self.license), ("credit", &self.credit)] {
            if value.as_deref().is_some_and(|v| v.trim().is_empty()) {
                return Err(ContentPackError::BlankTerms(key));
            }
        }
        let mut generator_ids = BTreeSet::new();
        for generator in &self.generators {
            if generator.id.trim().is_empty() || generator.id.contains(':') {
                return Err(ContentPackError::MissingGeneratorId);
            }
            if !generator_ids.insert(&generator.id) {
                return Err(ContentPackError::DuplicateGenerator(generator.id.clone()));
            }
            if !is_pack_path(&generator.script) {
                return Err(ContentPackError::UnsafePath(generator.script.clone()));
            }
            for fixture in &generator.fixtures {
                if !is_pack_path(fixture) {
                    return Err(ContentPackError::UnsafePath(fixture.clone()));
                }
            }
            let mut lock_keys = BTreeSet::new();
            for preset in &generator.lock_presets {
                if preset.key.trim().is_empty()
                    || preset.label.trim().is_empty()
                    || !lock_keys.insert(&preset.key)
                {
                    return Err(ContentPackError::InvalidLockPreset(format!(
                        "{}:{}",
                        generator.id, preset.key
                    )));
                }
            }
        }
        let mut beats = BTreeSet::new();
        for beat in &self.choreography {
            if beat.name.trim().is_empty()
                || !beat
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                return Err(ContentPackError::InvalidBeatName(beat.name.clone()));
            }
            if !beats.insert(&beat.name) {
                return Err(ContentPackError::DuplicateBeat(beat.name.clone()));
            }
            if !is_pack_path(&beat.style) {
                return Err(ContentPackError::UnsafePath(beat.style.clone()));
            }
        }
        if let Some(entry) = self.quickstarts.iter().find(|q| !is_pack_path(&q.file)) {
            return Err(ContentPackError::UnsafePath(entry.file.clone()));
        }
        if let Some(edition) = &self.edition {
            let files = edition.records.values().flatten();
            if let Some(file) = files.into_iter().find(|f| !is_pack_path(f)) {
                return Err(ContentPackError::UnsafePath(file.clone()));
            }
        }
        Ok(())
    }

    pub fn generator_id(&self, entry: &GeneratorEntry) -> String {
        format!("{}:{}", self.id, entry.id)
    }

    pub fn generator(&self, id: &str) -> Option<&GeneratorEntry> {
        self.generators
            .iter()
            .find(|entry| self.generator_id(entry) == id)
    }

    pub fn generator_choices(&self) -> Vec<GeneratorChoice> {
        self.generators
            .iter()
            .map(|entry| GeneratorChoice {
                id: self.generator_id(entry),
                name: if entry.name.trim().is_empty() {
                    entry.id.clone()
                } else {
                    entry.name.clone()
                },
                default_args: entry
                    .default_args
                    .clone()
                    .unwrap_or_else(|| GenValue::Text {
                        value: String::new(),
                    }),
                lock_presets: entry.lock_presets.clone(),
            })
            .collect()
    }
}

impl std::fmt::Display for ContentPackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedFormat(format) => {
                write!(f, "unsupported content-pack format: {format}")
            }
            Self::MissingPackId => write!(f, "content-pack id is required"),
            Self::InvalidPackId(id) => write!(f, "content-pack id cannot contain ':': {id}"),
            Self::MissingPackName => write!(f, "content-pack name is required"),
            Self::BlankTerms(key) => {
                write!(f, "content-pack {key} is declared but blank; omit it or fill it")
            }
            Self::MissingGeneratorId => write!(
                f,
                "content-pack generator id is required and cannot contain ':'"
            ),
            Self::DuplicateGenerator(id) => write!(f, "duplicate content-pack generator: {id}"),
            Self::InvalidLockPreset(id) => {
                write!(f, "invalid or duplicate generator lock preset: {id}")
            }
            Self::InvalidBeatName(name) => write!(
                f,
                "beat name must be alphanumeric, '-' or '_' (it becomes a CSS class): {name:?}"
            ),
            Self::DuplicateBeat(name) => {
                write!(f, "duplicate beat within one content pack: {name}")
            }
            Self::UnsafePath(path) => write!(
                f,
                "content-pack asset path must stay below the pack root: {path}"
            ),
        }
    }
}

impl std::error::Error for ContentPackError {}

fn is_pack_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\\')
        && !path.starts_with('/')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beat(name: &str, style: &str) -> BeatEntry {
        BeatEntry {
            name: name.to_owned(),
            emote: None,
            style: style.to_owned(),
        }
    }

    #[test]
    fn a_beat_name_cannot_smuggle_a_selector() {
        let mut m = manifest();
        m.choreography = vec![beat("cheer } .app { display: none; ", "beats/x.css")];
        assert!(matches!(
            m.validate(),
            Err(ContentPackError::InvalidBeatName(_))
        ));

        m.choreography = vec![beat("cheer", "../../../etc/passwd")];
        assert!(matches!(m.validate(), Err(ContentPackError::UnsafePath(_))));

        m.choreography = vec![beat("cheer", "beats/cheer.css"), beat("fall", "beats/f.css")];
        assert!(m.validate().is_ok());

        m.choreography = vec![beat("cheer", "beats/a.css"), beat("cheer", "beats/b.css")];
        assert!(matches!(
            m.validate(),
            Err(ContentPackError::DuplicateBeat(_))
        ));
    }

    fn manifest() -> ContentPackManifest {
        ContentPackManifest {
            format: CONTENT_PACK_FORMAT,
            id: "demo".to_owned(),
            name: "Demo Pack".to_owned(),
            version: "0.1.0".to_owned(),
            license: None,
            credit: None,
            choreography: Vec::new(),
            quickstarts: Vec::new(),
            edition: None,
            generators: vec![GeneratorEntry {
                id: "forge_item".to_owned(),
                name: "Forge item".to_owned(),
                default_args: Some(GenValue::Text {
                    value: "river".to_owned(),
                }),
                lock_presets: Vec::new(),
                script: "generators/forge_item.lua".to_owned(),
                fixtures: vec!["fixtures/forge_item.json".to_owned()],
            }],
        }
    }

    #[test]
    fn manifest_qualifies_generator_ids() {
        let manifest = manifest();
        manifest.validate().unwrap();
        assert_eq!(
            manifest.generator_id(&manifest.generators[0]),
            "demo:forge_item"
        );
        assert!(manifest.generator("demo:forge_item").is_some());
    }

    #[test]
    fn manifest_rejects_parent_paths() {
        let mut manifest = manifest();
        manifest.generators[0].script = "../outside.lua".to_owned();
        assert_eq!(
            manifest.validate(),
            Err(ContentPackError::UnsafePath("../outside.lua".to_owned()))
        );
    }

    #[test]
    fn terms_travel_with_the_pack_and_stay_out_of_packs_without_them() {
        let declared: ContentPackManifest = serde_json::from_str(
            r#"{"format": 1, "id": "saga", "name": "Saga", "license": "CC-BY-SA-4.0",
                "credit": "Based on the material for Ars Magica"}"#,
        )
        .unwrap();
        declared.validate().unwrap();
        assert_eq!(declared.license.as_deref(), Some("CC-BY-SA-4.0"));
        assert_eq!(declared.credit.as_deref(), Some("Based on the material for Ars Magica"));

        let plain = serde_json::to_string(&manifest()).unwrap();
        assert!(!plain.contains("license") && !plain.contains("credit"));
    }

    #[test]
    fn declared_terms_cannot_be_blank() {
        let mut m = manifest();
        m.license = Some("  ".to_owned());
        assert_eq!(m.validate(), Err(ContentPackError::BlankTerms("license")));
        m.license = Some("OGL-1.0a".to_owned());
        m.credit = Some(String::new());
        assert_eq!(m.validate(), Err(ContentPackError::BlankTerms("credit")));
    }

    #[test]
    fn manifest_reserves_colons_for_fully_qualified_generator_ids() {
        let mut manifest = manifest();
        manifest.id = "demo:bad".to_owned();
        assert_eq!(
            manifest.validate(),
            Err(ContentPackError::InvalidPackId("demo:bad".to_owned()))
        );
    }
}
