use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ContentPackManifest;

pub const MANIFEST_FILE: &str = "isocosm-pack.toml";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditionSection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subsystems: Vec<String>,
    #[serde(default)]
    pub records: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackPin {
    pub id: String,
    pub version: String,
    pub hash: String,
}

#[derive(Clone, Debug)]
pub struct EditionPack {
    manifest: ContentPackManifest,
    files: BTreeMap<String, String>,
    hash: String,
}

impl EditionPack {
    pub fn from_files(manifest_text: &str, files: BTreeMap<String, String>) -> Result<Self, String> {
        let manifest: ContentPackManifest =
            toml::from_str(manifest_text).map_err(|e| format!("edition pack manifest: {e}"))?;
        manifest.validate().map_err(|e| format!("edition pack {}: {e}", manifest.id))?;
        let edition = manifest
            .edition
            .as_ref()
            .ok_or_else(|| format!("pack {} declares no edition section", manifest.id))?;
        for file in edition.records.values().flatten() {
            if !files.contains_key(file) {
                return Err(format!("pack {} is missing record file {file}", manifest.id));
            }
        }
        if let Some(extra) = files.keys().find(|f| !edition.records.values().flatten().any(|d| d == *f)) {
            return Err(format!("pack {} carries an undeclared file {extra}", manifest.id));
        }
        let hash = content_hash(manifest_text, &files);
        Ok(Self { manifest, files, hash })
    }

    pub fn load(dir: impl AsRef<Path>) -> Result<Self, String> {
        let root = dir
            .as_ref()
            .canonicalize()
            .map_err(|e| format!("open edition pack {}: {e}", dir.as_ref().display()))?;
        let manifest_text = std::fs::read_to_string(root.join(MANIFEST_FILE))
            .map_err(|e| format!("read {}: {e}", root.join(MANIFEST_FILE).display()))?;
        let manifest: ContentPackManifest = toml::from_str(&manifest_text)
            .map_err(|e| format!("parse {}: {e}", root.join(MANIFEST_FILE).display()))?;
        let mut files = BTreeMap::new();
        for file in manifest.edition.iter().flat_map(|e| e.records.values().flatten()) {
            let path = root
                .join(file)
                .canonicalize()
                .map_err(|e| format!("open {} in pack {}: {e}", file, manifest.id))?;
            if !path.starts_with(&root) {
                return Err(format!("pack {} file {file} leaves the pack root", manifest.id));
            }
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            files.insert(file.clone(), text);
        }
        Self::from_files(&manifest_text, files)
    }

    pub fn manifest(&self) -> &ContentPackManifest {
        &self.manifest
    }

    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    pub fn edition(&self) -> &EditionSection {
        self.manifest.edition.as_ref().expect("checked when built")
    }

    pub fn records(&self, kind: &str) -> Vec<&str> {
        self.record_files(kind).map(|(_, text)| text).collect()
    }

    pub fn record_files(&self, kind: &str) -> impl Iterator<Item = (&str, &str)> {
        self.edition()
            .records
            .get(kind)
            .into_iter()
            .flatten()
            .map(|file| (file.as_str(), self.files[file].as_str()))
    }

    pub fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }

    pub fn pin(&self) -> PackPin {
        PackPin {
            id: self.manifest.id.clone(),
            version: self.manifest.version.clone(),
            hash: self.hash.clone(),
        }
    }
}

fn content_hash(manifest_text: &str, files: &BTreeMap<String, String>) -> String {
    let mut hasher = Sha256::new();
    let mut part = |bytes: &[u8]| {
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(bytes);
    };
    part(MANIFEST_FILE.as_bytes());
    part(manifest_text.as_bytes());
    for (path, text) in files {
        part(path.as_bytes());
        part(text.as_bytes());
    }
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn bundle_resources(executable: &Path) -> Option<PathBuf> {
    let macos = executable.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (macos.ends_with("MacOS") && contents.ends_with("Contents") && bundle.extension()? == "app")
        .then(|| contents.join("Resources"))
}

pub fn bundled_root() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok();
    if let Some(resources) = executable.as_deref().and_then(bundle_resources) {
        let packs = resources.join("packs");
        return packs.is_dir().then_some(packs);
    }
    let beside = executable.as_deref()
        .and_then(Path::parent)
        .map(|dir| dir.join("packs"))
        .filter(|dir| dir.is_dir());
    beside.or_else(|| {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
        source.is_dir().then_some(source)
    })
}

pub fn bundled() -> Result<&'static [EditionPack], String> {
    static PACKS: OnceLock<Result<Vec<EditionPack>, String>> = OnceLock::new();
    PACKS
        .get_or_init(|| {
            let root = bundled_root().ok_or("no bundled edition packs found")?;
            let mut packs = Vec::new();
            let entries = std::fs::read_dir(&root).map_err(|e| format!("read {}: {e}", root.display()))?;
            for entry in entries {
                let dir = entry.map_err(|e| e.to_string())?.path();
                let manifest = dir.join(MANIFEST_FILE);
                if !manifest.is_file() {
                    continue;
                }
                let text = std::fs::read_to_string(&manifest)
                    .map_err(|e| format!("read {}: {e}", manifest.display()))?;
                let declared: ContentPackManifest = toml::from_str(&text)
                    .map_err(|e| format!("parse {}: {e}", manifest.display()))?;
                if declared.edition.is_some() {
                    packs.push(EditionPack::load(&dir)?);
                }
            }
            packs.sort_by(|a, b| a.id().cmp(b.id()));
            if let Some(pair) = packs.windows(2).find(|pair| pair[0].id() == pair[1].id()) {
                return Err(format!("two bundled packs share the id {}", pair[0].id()));
            }
            Ok(packs)
        })
        .as_deref()
        .map_err(Clone::clone)
}

pub fn bundled_pack(id: &str) -> Result<&'static EditionPack, String> {
    bundled()?
        .iter()
        .find(|pack| pack.id() == id)
        .ok_or_else(|| format!("no bundled pack {id}"))
}

pub fn bundled_records(id: &str, kind: &str) -> Result<Vec<&'static str>, String> {
    Ok(bundled_pack(id)?.records(kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
format = 1
id = "demo-edition"
name = "Demo edition"
version = "1"
license = "CC-BY-4.0"
credit = "Demo credit"
[edition]
system = "demo"
records = { items = ["items.json"] }
"#;

    fn files(text: &str) -> BTreeMap<String, String> {
        BTreeMap::from([("items.json".to_owned(), text.to_owned())])
    }

    #[test]
    fn a_pack_is_pinned_by_its_bytes() {
        let a = EditionPack::from_files(MANIFEST, files("[]")).unwrap();
        let b = EditionPack::from_files(MANIFEST, files("[ ]")).unwrap();
        assert_eq!(a.records("items"), ["[]"]);
        assert!(a.records("spells").is_empty());
        assert_eq!(a.pin().id, "demo-edition");
        assert_ne!(a.hash(), b.hash(), "one changed byte changes the pin");
        assert_eq!(a.hash(), EditionPack::from_files(MANIFEST, files("[]")).unwrap().hash());
    }

    #[test]
    fn a_pack_refuses_missing_extra_and_escaping_files() {
        assert!(EditionPack::from_files(MANIFEST, BTreeMap::new()).is_err());
        let mut extra = files("[]");
        extra.insert("other.json".into(), "[]".into());
        assert!(EditionPack::from_files(MANIFEST, extra).is_err());
        let escaping = MANIFEST.replace("items.json", "../items.json");
        assert!(EditionPack::from_files(&escaping, files("[]")).is_err());
        assert!(EditionPack::from_files(&MANIFEST.replace("[edition]", "[unrelated]"), files("[]")).is_err());
    }

    #[test]
    fn both_packaged_executables_share_the_resources_directory() {
        let bundle = Path::new("/Applications/Isocosm.app/Contents");
        for binary in ["isocosm-genet", "pf2e_table"] {
            assert_eq!(bundle_resources(&bundle.join("MacOS").join(binary)), Some(bundle.join("Resources")));
        }
        assert!(bundle_resources(Path::new("/opt/isocosm/isocosm-genet")).is_none());
    }

    #[test]
    fn the_bundled_editions_declare_their_terms() {
        let packs = bundled().unwrap();
        for id in ["5e-srd", "pf2e-srd", "ars5"] {
            let pack = packs.iter().find(|p| p.id() == id).unwrap();
            assert!(pack.manifest().license.is_some() && pack.manifest().credit.is_some(), "{id}");
        }
    }
}
