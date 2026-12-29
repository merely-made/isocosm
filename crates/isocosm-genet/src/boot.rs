use super::*;
use std::path::PathBuf;

fn pack_roots() -> Vec<PathBuf> {
    let resources = std::env::current_exe().ok().and_then(|exe| isocosm_campaign::bundle_resources(&exe));
    let core = resources.as_ref().map_or_else(
        || {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../isocosm-system/examples/packs/core")
        },
        |dir| dir.join("core"),
    );
    let mut roots = vec![core];
    if let Some(resources) = resources {
        roots.push(resources.join("packs"));
    }
    let local = PathBuf::from("packs");
    if local.is_dir() {
        roots.push(local);
    }
    if let Some(paths) = std::env::var_os("ISOCOSM_PACK_DIRS") {
        roots.extend(std::env::split_paths(&paths));
    }
    roots
}

fn following(flag: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|arg| arg == flag).and_then(|at| args.get(at + 1)).cloned()
}

fn parse_net_intent() -> Option<NetIntent> {
    if std::env::args().any(|arg| arg == "--host") {
        Some(NetIntent::Host)
    } else if let Some(path) = following("--resume-handoff") {
        Some(NetIntent::ResumeHandoff(path))
    } else {
        following("--join").map(NetIntent::Join)
    }
}

pub(crate) fn family_path(name: &str) -> PathBuf {
    use isocosm_core::table_files::{WORLD_FILE, file_stem};
    campaign_folder().join(format!("{}.{WORLD_FILE}", file_stem(name)))
}

fn absolute(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn documents() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    return absolute("USERPROFILE").map(|home| home.join("Documents"));
    #[cfg(not(target_os = "windows"))]
    absolute("XDG_DOCUMENTS_DIR").or_else(|| absolute("HOME").map(|home| home.join("Documents")))
}

pub(crate) fn campaign_folder() -> PathBuf {
    let here = PathBuf::from("campaigns");
    if here.is_dir() || cfg!(test) {
        return here;
    }
    documents().map_or(here, |documents| documents.join("Isocosm"))
}

/// What belongs to this device alone, apart from a documents folder that may
/// itself be copied between a person's devices.
pub(crate) fn device_folder() -> PathBuf {
    let campaigns = campaign_folder();
    if campaigns.is_relative() {
        return campaigns;
    }
    app_folder("Isocosm", "isocosm").unwrap_or(campaigns)
}

fn gather_campaigns() {
    let kept = campaign_folder();
    let earlier = app_folder("Isocosm", "isocosm").map(|folder| folder.join("campaigns"));
    if let (true, Some(earlier)) = (kept.is_absolute(), earlier) {
        crate::exchange::gather(&earlier, &kept);
    }
}

pub(crate) fn app_folder(title: &str, lower: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)?
        .join("Merely")
        .join(title);
    #[cfg(target_os = "macos")]
    let root = std::env::var_os("HOME")
        .map(PathBuf::from)?
        .join("Library/Application Support")
        .join(title);
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = xdg_root(
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )?
    .join(lower);
    let _ = (title, lower);
    root.is_absolute().then_some(root)
}

#[cfg(any(test, not(any(target_os = "windows", target_os = "macos"))))]
fn xdg_root(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    xdg.filter(|path| path.is_absolute()).or_else(|| {
        home.filter(|path| path.is_absolute())
            .map(|path| path.join(".config"))
    })
}

impl App {
    pub(crate) fn boot() -> Self {
        gather_campaigns();
        let mut sheet = isomere::host::game_window_sheet(app_css());
        sheet.push_str(
            ".cambium-window { background:#14161d; color:#e6e8ed; }
             .cambium-window-body > .app { height:100%; min-height:0; }",
        );
        let pack_appearance = pack_appearance(&pack_roots());
        let seed = std::env::var("ISOCOSM_GEN_SEED").ok().and_then(|seed| seed.parse().ok());
        let seed = seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |duration| duration.as_nanos() as u64)
        });
        Self {
            sheet,
            profile: std::env::var_os("ISOCOSM_PROFILE").is_some(),
            net_intent: parse_net_intent(),
            campaign_arg: following("--campaign"),
            last_viewport: (0.0, 0.0),
            family_scenes: Default::default(),
            editor: Default::default(),
            family_table: None,
            family_request_pumps: Vec::new(),
            family_wake: None,
            family_host_net: None,
            family_guest: None,
            sharing: Default::default(),
            devices: Default::default(),
            pack_appearance: Rc::new(pack_appearance),
            generation_tape: EntropyTape::from_seed(seed),
        }
    }
}

fn pack_appearance(roots: &[std::path::PathBuf]) -> isocosm_views::appearance::Library {
    let mut library = isocosm_views::appearance::Library::core();
    let core = roots.first().and_then(|path| path.canonicalize().ok());
    let mut packs = Vec::new();
    for root in roots {
        if root.join("appearance.toml").is_file() {
            packs.push(root.clone());
        } else if let Ok(entries) = std::fs::read_dir(root) {
            let mut children: Vec<_> = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.join("appearance.toml").is_file())
                .collect();
            children.sort();
            packs.extend(children);
        }
    }
    for pack in packs {
        if pack.canonicalize().ok() == core {
            continue;
        }
        let path = pack.join("appearance.toml");
        let read = |file: &str| {
            std::fs::read(pack.join(file)).map_err(|error| format!("{file}: {error}"))
        };
        let result = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| library.overlay(&text, &read));
        if let Err(error) = result {
            eprintln!("[isocosm] appearance {}: {error}", path.display());
        }
    }
    library
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_empty_relative_and_unset_fall_back_to_home() {
        let absolute = std::env::temp_dir();
        for xdg in [None, Some(PathBuf::new()), Some(PathBuf::from("relative"))] {
            assert_eq!(xdg_root(xdg, Some(absolute.clone())), Some(absolute.join(".config")));
        }
        assert_eq!(xdg_root(Some(absolute.clone()), None), Some(absolute));
        assert_eq!(xdg_root(None, None), None);
        assert_eq!(xdg_root(None, Some(PathBuf::from("relative"))), None);
    }
}
