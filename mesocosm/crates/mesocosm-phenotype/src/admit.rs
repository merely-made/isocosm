use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use cosmograph::process::{Process, ProcessDef, ProcessId, Registry};

use crate::pack::{Manifest, ProcessFile, SUPPORTED_ABI, role_of, seeding_of};

pub const MANIFEST: &str = "mesocosm-pack.toml";

pub const MANIFEST_JSON: &str = "mesocosm-pack.json";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    NoManifest { root: String },
    Unreadable { path: String, why: String },
    MalformedSchema { path: String, why: String },
    UnknownAbi { found: u32, supported: u32 },
    PathEscape { declared: String },
    UndeclaredFile { path: String },
    DuplicateId { id: String },
    UnqualifiedId { path: String },
    UnknownRole { path: String, word: String },
    UnknownSeeding { path: String, word: String },
    NoTract { path: String },
    EmptyPack { root: String },
}

impl Admission {
    pub fn words(&self) -> String {
        match self {
            Admission::NoManifest { root } => {
                format!("no {MANIFEST} or {MANIFEST_JSON} in {root}")
            },
            Admission::Unreadable { path, why } => format!("{path} could not be read: {why}"),
            Admission::MalformedSchema { path, why } => format!("{path} is malformed: {why}"),
            Admission::UnknownAbi { found, supported } => {
                format!("pack format {found}, and this build reads {supported}")
            },
            Admission::PathEscape { declared } => {
                format!("{declared} leaves the pack root")
            },
            Admission::UndeclaredFile { path } => {
                format!("{path} is in the pack and the manifest does not declare it")
            },
            Admission::DuplicateId { id } => format!("two definitions claim {id}"),
            Admission::UnqualifiedId { path } => format!("{path} has no qualified id"),
            Admission::UnknownRole { path, word } => {
                format!("{path} expects a shape this world does not hold: {word}")
            },
            Admission::UnknownSeeding { path, word } => {
                format!("{path} names a seeding rule this world does not hold: {word}")
            },
            Admission::NoTract { path } => format!("{path} names no shape that could express it"),
            Admission::EmptyPack { root } => format!("{root} declares no definitions"),
        }
    }
}

pub fn discover(root: &Path) -> Result<Manifest, Admission> {
    let Some(path) = manifest_path(root) else {
        return Err(Admission::NoManifest {
            root: root.display().to_string(),
        });
    };
    let manifest: Manifest = read_data(&path)?;
    if manifest.abi != SUPPORTED_ABI {
        return Err(Admission::UnknownAbi {
            found: manifest.abi,
            supported: SUPPORTED_ABI,
        });
    }
    check_terms(&manifest)?;
    check_styles(&manifest)?;
    check_affinity(&manifest)?;
    Ok(manifest)
}

pub fn admit_dir(root: &Path) -> Result<Registry, Admission> {
    admit(root, &discover(root)?)
}

pub fn admit(root: &Path, manifest: &Manifest) -> Result<Registry, Admission> {
    check_terms(manifest)?;
    check_styles(manifest)?;
    check_affinity(manifest)?;
    if manifest.processes.is_empty() {
        return Err(Admission::EmptyPack {
            root: root.display().to_string(),
        });
    }

    let mut declared: BTreeSet<PathBuf> = BTreeSet::new();
    let mut defs = Vec::with_capacity(manifest.processes.len());
    for relative in &manifest.processes {
        let path = inside(root, relative)?;
        let file: ProcessFile = read_data(&path)?;
        defs.push(lower(relative, &file)?);
        declared.insert(path);
    }
    for relative in manifest.expression.iter().chain(&manifest.fixtures) {
        declared.insert(inside(root, relative)?);
    }

    undeclared(root, &declared)?;

    Registry::admit(defs).map_err(|id: ProcessId| Admission::DuplicateId { id: id.qualified() })
}

fn check_terms(manifest: &Manifest) -> Result<(), Admission> {
    manifest.terms.validate().map_err(|why| Admission::MalformedSchema {
        path: format!("{} display terms", manifest.pack), why,
    })
}

fn check_styles(manifest: &Manifest) -> Result<(), Admission> {
    manifest.style_sheet().validate().map_err(|why| Admission::MalformedSchema {
        path: format!("{} styles", manifest.pack), why,
    })
}

fn check_affinity(manifest: &Manifest) -> Result<(), Admission> {
    if let Some(affinity) = &manifest.affinity {
        affinity.validate().map_err(|why| Admission::MalformedSchema {
            path: format!("{} native affinity", manifest.pack), why,
        })?;
    }
    Ok(())
}

pub fn asset(root: &Path, manifest: &Manifest, relative: &str) -> Result<PathBuf, Admission> {
    if !manifest
        .processes
        .iter()
        .chain(&manifest.expression)
        .chain(&manifest.fixtures)
        .any(|declared| declared == relative)
    {
        return Err(Admission::UndeclaredFile {
            path: relative.to_string(),
        });
    }
    inside(root, relative)
}

fn inside(root: &Path, declared: &str) -> Result<PathBuf, Admission> {
    let escape = || Admission::PathEscape {
        declared: declared.to_string(),
    };
    let relative = Path::new(declared);
    for component in relative.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {},
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(escape());
            },
        }
    }
    let joined = root.join(relative);
    match (joined.canonicalize(), root.canonicalize()) {
        (Ok(resolved), Ok(base)) if !resolved.starts_with(&base) => Err(escape()),
        _ => Ok(joined),
    }
}

fn manifest_path(root: &Path) -> Option<PathBuf> {
    [MANIFEST, MANIFEST_JSON]
        .into_iter()
        .map(|name| root.join(name))
        .find(|path| path.is_file())
}

fn undeclared(root: &Path, declared: &BTreeSet<PathBuf>) -> Result<(), Admission> {
    let mut found: Vec<PathBuf> = Vec::new();
    walk(root, &mut found);
    found.sort();
    let manifest = manifest_path(root);
    for path in found {
        if manifest.as_ref() == Some(&path) {
            continue;
        }
        let resolved = path.canonicalize().unwrap_or_else(|_| path.clone());
        if declared
            .iter()
            .any(|one| one.canonicalize().unwrap_or_else(|_| one.clone()) == resolved)
        {
            continue;
        }
        return Err(Admission::UndeclaredFile {
            path: path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string(),
        });
    }
    Ok(())
}

fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, found);
        } else if crate::data::is_data(&path) {
            found.push(path);
        }
    }
}

fn lower(relative: &str, file: &ProcessFile) -> Result<ProcessDef, Admission> {
    if file.namespace.is_empty() || file.name.is_empty() {
        return Err(Admission::UnqualifiedId {
            path: relative.to_string(),
        });
    }
    let mut expressed_by = Vec::with_capacity(file.expressed_by.len());
    for word in &file.expressed_by {
        let Some(role) = role_of(word) else {
            return Err(Admission::UnknownRole {
                path: relative.to_string(),
                word: word.clone(),
            });
        };
        expressed_by.push(role);
    }
    let Some(seeding) = seeding_of(&file.seeding) else {
        return Err(Admission::UnknownSeeding {
            path: relative.to_string(),
            word: file.seeding.clone(),
        });
    };

    let id = ProcessId::new(&file.namespace, &file.name);
    if expressed_by.is_empty()
        && !Registry::native()
            .get(&id)
            .is_some_and(|native| native.expressed_by.is_empty() && native.seeding == seeding)
    {
        return Err(Admission::NoTract {
            path: relative.to_string(),
        });
    }
    let native = Process::ALL.into_iter().find(|process| process.id() == &id);
    Ok(ProcessDef {
        id,
        native,
        expressed_by,
        seeding,
    })
}

fn read_data<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, Admission> {
    let path_text = path.display().to_string();
    crate::data::read(path).map_err(|error| match error {
        crate::data::ReadError::Unreadable(why) => Admission::Unreadable {
            path: path_text,
            why,
        },
        crate::data::ReadError::Malformed(why) => Admission::MalformedSchema {
            path: path_text,
            why,
        },
    })
}
