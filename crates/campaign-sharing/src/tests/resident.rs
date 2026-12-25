use std::process::Command as Process;

use domain_store::{Attached, Embedded, Resident, SESSION};
use dramatis_resident::custody_host::ResidentCustody;
use eidetic::pack::{PackHeader, Part, SignedPack, WASM_COMPONENT};
use mere_resident::authority_guest::{AuthorityReview, GuestStore, POWER};
use mere_resident::embedded_reservoir::{ReservoirAttachment, ReservoirAttachmentOptions};
use mere_resident::pairing::{PairOutcome, pair_device_with_prekey, pairing_facts};
use mere_resident::personal_sync::personal_graph_id;
use mere_resident::settings::{default_app_dir, settings_path};
use mere_resident::sync::listed_device::ListedCustody;
use mere_resident::test_custody;
use ostiary::app_admission::AppId;
use ostiary::declaration::NamePattern;
use personae::{Ed25519Keypair, InMemoryProvider, PersonaId, ProfileId};

use super::*;

const ROOT: &str = "ISOCOSM_SHARED_TEST_ROOT";
const APP: &str = "isocosm";
const GRAPH: &str = "campaigns-test";
const GUEST: &str = "isocosm-campaigns-authority";
const PERSON: [u8; 32] = [0x57; 32];
const KEYED: Duration = Duration::from_secs(20);
const PATIENCE: Duration = Duration::from_secs(180);

fn declared() -> AppDeclaration {
    AppDeclaration {
        routes: ["reservoir", "mere/worlds"].map(NamePattern::exact).into(),
        ..Default::default()
    }
}

fn component() -> Vec<u8> {
    let guest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../campaign-records/authority-guest");
    let mut cargo = Process::new("cargo");
    cargo
        .current_dir(&guest)
        .args(["build", "--release", "--target", "wasm32-wasip2"]);
    for (key, _) in std::env::vars() {
        let kept = ["CARGO_HOME", "CARGO_BUILD_JOBS"].contains(&key.as_str());
        let set = ["CARGO", "RUSTC", "RUSTUP", "RUSTFLAGS", "RUSTDOCFLAGS"];
        if !kept && set.iter().any(|prefix| key.starts_with(prefix)) {
            cargo.env_remove(key);
        }
    }
    let target = guest.join("target");
    cargo.env("CARGO_TARGET_DIR", &target);
    assert!(cargo.status().unwrap().success(), "the guest did not build");
    let built = "wasm32-wasip2/release/campaign_authority_guest.wasm";
    std::fs::read(target.join(built)).unwrap()
}

fn install(shared_root: &Path, persona: PersonaId) {
    let component = component();
    let author = InMemoryProvider::from_seed([0x58; 32]);
    let id = format!("https://example.test/packs/{GUEST}");
    let mut header = PackHeader::participant(&id, "1.0.0", "MPL-2.0", GUEST);
    header.scopes = vec![POWER.into()];
    header.parts = vec![Part::of(
        &format!("{GUEST}.wasm"),
        WASM_COMPONENT,
        "application/wasm",
        &component,
    )];
    let pack = SignedPack::seal(&header, author.master_keypair()).unwrap();
    let hash = SignedPack::open(&pack).unwrap().address.to_hex();
    let review = AuthorityReview::prepare(&pack, &hash, &component).unwrap();
    assert_eq!(review.domain, DOMAIN);
    let store = GuestStore::at(shared_root, persona);
    review.approve(&store, AppId::new(APP), false).unwrap();
}

fn resident(own: &Path, name: &str) -> Resident {
    let run = own.parent().unwrap().file_name().unwrap().to_string_lossy();
    let label = format!("{name}{}", run.replace('.', "-"));
    Resident {
        endpoint: if cfg!(windows) {
            format!(r"\\.\pipe\isocosm-{label}")
        } else {
            format!("/tmp/isocosm-{label}.sock")
        },
        shared_root: own.join("shared"),
        vault_dir: own.join("vault"),
    }
}

fn custody(name: &'static str) -> Arc<dyn ResidentCustody> {
    let custody = test_custody::in_memory(name, "Synthetic reader", PERSON);
    custody.name_device(Some(name.into()));
    custody
}

/// Djinn's folder within `settings`, for every resident opened after this. A
/// resident asks the platform where it is once, as it opens.
fn app_dir(settings: &Path) -> PathBuf {
    for variable in ["LOCALAPPDATA", "XDG_DATA_HOME"] {
        // SAFETY: only `two_devices_child` and `campaigns_are_timed` come here,
        // each alone in its process, and nothing else there sets a variable.
        unsafe { std::env::set_var(variable, settings) };
    }
    default_app_dir()
}

/// One of a person's computers, with a data folder of its own for Djinn.
struct Machine {
    name: &'static str,
    settings: PathBuf,
    resident: Resident,
    persona: PersonaId,
    device: Device,
    embedded: Option<Embedded>,
}

impl Machine {
    fn new(root: &Path, name: &'static str) -> Self {
        let own = root.join(name);
        let resident = resident(&own, name);
        std::fs::create_dir_all(&resident.shared_root).unwrap();
        std::fs::create_dir_all(own.join("campaigns")).unwrap();
        let persona = test_custody::start_wallet(&resident.shared_root, PERSON, name).unwrap();
        install(&resident.shared_root, persona);
        let held = own.join("settings");
        let settings = settings_path(&app_dir(&held), &ProfileId(name.into()));
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        let written = serde_json::json!({
            "device_label": name,
            "sync": {
                "graph": GRAPH,
                "store_path": own.join("personal.redb"),
                "encrypted": name == "desk",
            },
        });
        std::fs::write(settings, written.to_string()).unwrap();
        let device = Device::at(own.join("campaigns"), name, &SyntheticMere::default());
        Self {
            name,
            settings: held,
            resident,
            persona,
            device,
            embedded: None,
        }
    }

    fn embed(&self) -> Embedded {
        let custody = test_custody::in_memory(self.name, "Synthetic reader", PERSON);
        let options = ReservoirAttachmentOptions {
            endpoint: self.resident.endpoint.clone(),
            application: AppId::new(APP),
            declaration: declared(),
            grants: Vec::new(),
            shared_root: self.resident.shared_root.clone(),
            persona: self.persona,
            domain: catchment::DomainId::new(DOMAIN).unwrap(),
            session_duration: SESSION,
        };
        Embedded::hold(APP, async move || {
            ReservoirAttachment::open(options, || async { Ok(custody) })
                .await
                .map_err(|error| error.to_string())
        })
        .unwrap()
    }

    fn enroll(&self, second: &Self) {
        let held = [self, second].map(|one| (custody(one.name), &one.resident.shared_root));
        let devices = [0, 1].map(|n| (&held[n].0, held[n].1.as_path()));
        let master = Ed25519Keypair::from_seed(PERSON);
        test_custody::enroll_second(&master, devices, personal_graph_id(GRAPH)).unwrap();
    }

    fn pair(&self, other: &Self) {
        let listed = ListedCustody {
            custody: custody(other.name),
            wallet: other.resident.shared_root.clone(),
        };
        let (app, there) = (app_dir(&self.settings), app_dir(&other.settings));
        let theirs = ProfileId(other.name.into());
        let facts = pairing_facts(&listed, &there, &theirs, Some(&there.join("data")))
            .unwrap()
            .unwrap();
        let paired = pair_device_with_prekey(
            &app,
            &ProfileId(self.name.into()),
            facts.node_id,
            Some(facts.root),
            other.name,
            1,
            Some(facts.prekey),
        );
        assert!(matches!(paired.unwrap(), PairOutcome::Added { .. }));
    }

    fn start(&mut self) {
        app_dir(&self.settings);
        self.embedded = Some(self.embed());
        let endpoint = self.resident.endpoint.clone();
        self.device.begin(move || {
            let mere = Attached::open(&used(APP, declared()), endpoint.clone(), None, None)?;
            let persona = mere.persona().to_owned();
            Ok((mere, persona))
        });
        self.device.sharing().turn(true);
    }

    fn stop(&mut self) {
        self.device.stop();
        self.embedded = None;
    }

    fn rest(&mut self) {
        self.stop();
        self.start();
    }

    /// Waits until this device's play is with Djinn.
    fn sent(&self, name: &str) {
        self.until(PATIENCE, name, "sent", |device| {
            let shown = device.shown(name);
            shown.is_some_and(|shown| {
                matches!(shown.standing, Standing::Together | Standing::Apart(_))
            })
        });
    }

    fn told(&self, patience: Duration, name: &str, story: &str) {
        self.until(patience, name, story, |device| {
            device.story(name).as_deref() == Some(story)
        });
    }

    fn until(&self, patience: Duration, name: &str, what: &str, done: impl Fn(&Device) -> bool) {
        let since = Instant::now();
        while !done(&self.device) {
            let shown = self.device.shown(name);
            assert!(
                since.elapsed() < patience,
                "{}, {what}: {shown:?}",
                self.name
            );
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

#[test]
fn a_campaign_follows_a_person_between_two_devices() {
    let root = tempfile::tempdir().unwrap();
    let output = Process::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "--nocapture",
            "tests::resident::two_devices_child",
        ])
        .env(ROOT, root.path())
        .output()
        .unwrap();
    let said = [output.stdout, output.stderr].concat();
    let said = String::from_utf8_lossy(&said);
    assert!(output.status.success(), "{said}");
    assert!(said.contains("1 passed"), "{said}");
}

fn paired(root: &Path) -> (Machine, Machine) {
    let (mut desk, mut laptop) = (Machine::new(root, "desk"), Machine::new(root, "laptop"));
    desk.enroll(&laptop);
    desk.start();
    desk.device.make("Vale", 1);
    desk.device.play("Vale", &["one"]);
    desk.device.sharing().share(&desk.device.file("Vale"));
    desk.sent("Vale");
    // Djinn gives a new device its key only when it is running as they pair.
    desk.pair(&laptop);
    laptop.pair(&desk);
    laptop.start();
    std::thread::sleep(KEYED);
    laptop.rest();
    laptop.told(PATIENCE, "Vale", "one");
    (desk, laptop)
}

#[test]
#[ignore = "launched in its own process with its own directories by the test above"]
fn two_devices_child() {
    let root = PathBuf::from(std::env::var_os(ROOT).expect("the parent's directory"));
    let shown = tracing_subscriber::EnvFilter::from_default_env();
    let told = tracing_subscriber::fmt().with_env_filter(shown);
    told.with_writer(std::io::stderr).init();
    let (mut desk, mut laptop) = paired(&root);
    laptop.device.play("Vale", &["two"]);
    laptop.sent("Vale");
    desk.told(PATIENCE, "Vale", "two");

    desk.stop();
    laptop.stop();
    desk.device.play("Vale", &["desk three"]);
    laptop.device.play("Vale", &["laptop three", "laptop four"]);
    for machine in [&mut desk, &mut laptop] {
        machine.start();
        machine.sent("Vale");
    }
    let apart = |device: &Device| device.versions("Vale").len() == 2;
    desk.until(PATIENCE, "Vale", "two versions", apart);
    laptop.until(PATIENCE, "Vale", "two versions", apart);
    assert_eq!(desk.device.story("Vale").as_deref(), Some("desk three"));

    let versions = desk.device.versions("Vale");
    let ours = versions.iter().find(|version| version.here).unwrap();
    let theirs = versions.iter().find(|version| !version.here).unwrap();
    assert_eq!(theirs.device, "laptop");
    let session = desk.device.shown("Vale").unwrap().session;
    desk.device
        .sharing()
        .split(&session, &ours.digest, "Vale from desk");
    desk.told(PATIENCE, "Vale", "laptop four");
    desk.told(PATIENCE, "Vale from desk", "desk three");
    desk.sent("Vale from desk");
    laptop.told(PATIENCE, "Vale from desk", "desk three");
    laptop.told(PATIENCE, "Vale", "laptop four");
}

/// Bytes that do not compress, as a drawn map's do not.
fn noise(seed: u64, bytes: usize) -> Vec<u8> {
    let mut state = seed + 1;
    let next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state.to_le_bytes()[3]
    };
    std::iter::repeat_with(next).take(bytes).collect()
}

/// Times a long campaign and a large one between two devices.
/// `ISOCOSM_SHARED_TEST_ROOT` names an empty folder.
#[test]
#[ignore = "a measurement, run by hand with its own directories"]
fn campaigns_are_timed() {
    let root = PathBuf::from(std::env::var_os(ROOT).expect("an empty folder"));
    let (desk, laptop) = paired(&root);
    let patience = Duration::from_secs(3_000);
    let turns: Vec<String> = (0..4_000).map(|turn| format!("turn {turn}")).collect();
    let turns: Vec<&str> = turns.iter().map(String::as_str).collect();
    for (name, seed) in [("Long", 2), ("Large", 3)] {
        let timed = |what: &str, since: Instant| eprintln!("{name}, {what}: {:?}", since.elapsed());
        desk.device.make(name, seed);
        let since = Instant::now();
        if name == "Long" {
            desk.device.play(name, &turns);
        } else {
            let mut host = opened(&desk.device.file(name));
            for part in 0..4 {
                set(&mut host, &format!("map {part}"), noise(part, 11_000_000));
            }
        }
        timed("played", since);
        let since = Instant::now();
        desk.device.sharing().share(&desk.device.file(name));
        desk.until(patience, name, "sent", |device| device.together(name));
        timed("first sent", since);
        let since = Instant::now();
        laptop.until(patience, name, "arrived", |device| device.together(name));
        timed("first arrived after that", since);
        let since = Instant::now();
        desk.device.play(name, &["one more"]);
        desk.until(patience, name, "sent", |device| device.together(name));
        timed("one more sent", since);
        let since = Instant::now();
        laptop.told(patience, name, "one more");
        timed("one more arrived after that", since);
    }
}
