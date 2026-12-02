use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};

use isocosm_campaign::{EditionPack, bundled_root};

use super::{AGREEMENT, NARROW, TARGET, WIDE};

struct Install(PathBuf);

impl Install {
    fn create() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("isocosm-ars-policy-{}-{timestamp}", process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir.canonicalize().unwrap())
    }
}

impl Drop for Install {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn install_edition(packs: &Path, id: &str) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packs")
        .join(id);
    let primary = EditionPack::load(&source).unwrap();
    let dest = packs.join(id);
    fs::create_dir(&dest).unwrap();
    for name in
        std::iter::once("isocosm-pack.toml").chain(primary.files().keys().map(String::as_str))
    {
        let target = dest.join(name);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(source.join(name), target).unwrap();
    }
}

fn install_options(packs: &Path, id: &str, options: &str) {
    let dir = packs.join(id);
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("isocosm-pack.toml"),
        format!(
            r#"
format = 1
id = "{id}"
name = "{id}"
version = "1"
[edition]
extends = "ars5"
[edition.records]
options = ["options.toml"]
"#
        ),
    )
    .unwrap();
    fs::write(dir.join("options.toml"), format!("version = 1\n{options}")).unwrap();
}

fn amendment(value: i64) -> String {
    format!(
        r#"
[[rule]]
id = "band"
name = "Authored wound band {value}"
source = "https://example.test/wound-band"
kind = "amendment"
target = "{TARGET}"
value = {value}
"#
    )
}

pub(super) fn run_child() {
    let installation = Install::create();
    let packs = installation.0.join("packs");
    fs::create_dir(&packs).unwrap();
    for edition in ["5e-srd", "ars5"] {
        install_edition(&packs, edition);
    }
    install_options(&packs, NARROW, &amendment(4));
    install_options(&packs, WIDE, &amendment(8));
    install_options(
        &packs,
        AGREEMENT,
        &format!(
            r#"
[[reconciliation]]
id = "shared-band"
name = "Authored wound-band reconciliation"
source = "https://example.test/reconciled-wound-band"
target = "{TARGET}"
contenders = ["{NARROW}:band", "{WIDE}:band"]
value = 14
"#
        ),
    );

    let current = env::current_exe().unwrap();
    let child = installation.0.join(current.file_name().unwrap());
    fs::copy(current, &child).unwrap();
    let output = Command::new(child)
        .current_dir(&installation.0)
        .args(["--ignored", "--exact", "installed_pack_worker"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{stderr}"
    );
}

pub(super) fn assert_isolated() {
    let root = env::current_dir().unwrap();
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("isocosm-ars-policy-")
    );
    assert_eq!(
        bundled_root().unwrap().canonicalize().unwrap(),
        root.join("packs").canonicalize().unwrap()
    );
}
