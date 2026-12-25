use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use campaign_records::Chain;
use cosmograph::{Command, Execution, Founding, Session};
use cosmograph_host::world::World;
use domain_store::test_support::SyntheticMere;
use isonetry::family::{
    FamilyHost, FamilyLedgerLimits, FamilyLimits, HostAdmission, KeptPlay, SessionId,
};

use super::*;
use crate::settings::Settings;

mod resident;

const AWAY: &str = "put away";

#[derive(Clone)]
struct Folder(PathBuf);

impl Folder {
    fn at(&self, name: &str, away: bool) -> PathBuf {
        let folder = if away {
            self.0.join(AWAY)
        } else {
            self.0.clone()
        };
        folder.join(format!("{name}.cosm"))
    }

    fn found(path: &Path, seed: u64, world: World) -> FamilyHost {
        let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
        let id = SessionId([u8::try_from(seed).unwrap(); 16]);
        FamilyHost::create_file(path, id, world, limits.0, limits.1).unwrap()
    }
}

impl Shelf for Folder {
    fn campaigns(&self) -> Vec<Kept> {
        let mut kept = Vec::new();
        for (folder, away) in [(self.0.clone(), false), (self.0.join(AWAY), true)] {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|kind| kind == "cosm") {
                    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                    kept.push(Kept { path, name, away });
                }
            }
        }
        kept
    }

    fn place(&self, from: Option<&Path>, name: &str, away: bool) -> Result<PathBuf, String> {
        let free = (1..).map(|n| match n {
            1 => self.at(name, away),
            n => self.at(&format!("{name} ({n})"), away),
        });
        let to = { free }
            .find(|path| !path.exists() || from == Some(path))
            .unwrap();
        if let Some(from) = from.filter(|from| *from != to) {
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::rename(from, &to).map_err(told)?;
        }
        Ok(to)
    }

    fn found(&self, world: ReplicationSnapshot, name: &str) -> Result<PathBuf, String> {
        let session = Session::load(world.save.native, Execution::Grouped)?;
        let path = self.place(None, name, false)?;
        Self::found(
            &path,
            99,
            World::with_sections(session, world.save.sections),
        );
        Ok(path)
    }
}

struct Device {
    name: &'static str,
    root: PathBuf,
    _kept: Option<tempfile::TempDir>,
    mere: SyntheticMere,
    running: Arc<AtomicBool>,
    sharing: Option<Sharing>,
}

impl Device {
    fn new(name: &'static str, mere: &SyntheticMere) -> Self {
        let kept = tempfile::tempdir().unwrap();
        let root = kept.path().to_path_buf();
        Self {
            _kept: Some(kept),
            ..Self::at(root, name, mere)
        }
    }

    fn at(root: PathBuf, name: &'static str, mere: &SyntheticMere) -> Self {
        Self {
            name,
            root,
            _kept: None,
            mere: mere.clone(),
            running: Arc::new(AtomicBool::new(true)),
            sharing: None,
        }
    }

    fn on(name: &'static str, mere: &SyntheticMere) -> Self {
        let mut device = Self::new(name, mere);
        device.start();
        device.sharing().turn(true);
        device
    }

    fn folder(&self) -> Folder {
        Folder(self.root.clone())
    }

    fn file(&self, name: &str) -> PathBuf {
        self.folder().at(name, false)
    }

    fn start(&mut self) {
        let (mere, running) = (self.mere.clone(), self.running.clone());
        let open = move || match running.load(Ordering::Acquire) {
            true => Ok((mere.clone(), "me".to_owned())),
            false => Err("Djinn is not running".to_owned()),
        };
        self.begin(open);
    }

    fn begin<M: domain_store::RecordMere + 'static>(
        &mut self,
        open: impl FnMut() -> Result<(M, String), String> + Send + 'static,
    ) {
        let settings = self.root.join("devices.json");
        let wake = Arc::new(|| {});
        let sharing = Sharing::start(settings, self.name.into(), self.folder(), wake, open);
        self.sharing = Some(sharing.unwrap());
    }

    fn stop(&mut self) {
        self.sharing = None;
    }

    fn sharing(&self) -> &Sharing {
        self.sharing.as_ref().unwrap()
    }

    fn make(&self, name: &str, seed: u64) {
        let founding = Founding {
            seed,
            sites: 2,
            population: 4,
            lineages: 2,
            ecology: false,
            ..Default::default()
        };
        let session = Session::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
        Folder::found(
            &self.file(name),
            seed,
            World::with_sections(session, BTreeMap::new()),
        );
    }

    fn play(&self, name: &str, words: &[&str]) {
        let path = self.file(name);
        if let Some(sharing) = &self.sharing {
            sharing.opening(&path);
        }
        let mut host = opened(&path);
        for word in words {
            say(&mut host, word);
        }
        drop(host);
        if let Some(sharing) = &self.sharing {
            sharing.closed(&path);
        }
    }

    fn story(&self, name: &str) -> Option<String> {
        self.file(name).exists().then(|| story(&self.file(name)))
    }

    fn shown(&self, name: &str) -> Option<Shown> {
        let mut campaigns = self.sharing().view().campaigns.into_iter();
        campaigns.find(|shown| shown.name == name)
    }

    fn versions(&self, name: &str) -> Vec<Version> {
        match self.shown(name).map(|shown| shown.standing) {
            Some(Standing::Apart(versions)) => versions,
            _ => Vec::new(),
        }
    }

    fn together(&self, name: &str) -> bool {
        self.shown(name)
            .is_some_and(|shown| shown.standing == Standing::Together)
    }
}

fn opened(path: &Path) -> FamilyHost {
    let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
    FamilyHost::resume_file(path, Execution::Grouped, limits.0, limits.1).unwrap()
}

fn say(host: &mut FamilyHost, word: &str) {
    set(host, "story", word.as_bytes().to_vec());
}

fn set(host: &mut FamilyHost, section: &str, bytes: Vec<u8>) {
    let update = BTreeMap::from([(section.to_owned(), Some(bytes))]);
    host.accept(|_, _| {
        Ok(HostAdmission {
            value: (),
            commands: vec![Command::Join],
            final_tick: None,
            section_updates: update,
        })
    })
    .unwrap();
}

fn story(path: &Path) -> String {
    let play = KeptPlay::read(path).unwrap();
    let records = play.after(play.start().sequence, usize::MAX / 2).unwrap().1;
    let world = isonetry::family::world_from(&play.start_bytes().unwrap(), &[records]).unwrap();
    let told = world
        .save
        .sections
        .get("story")
        .cloned()
        .unwrap_or_default();
    String::from_utf8(told).unwrap()
}

fn eventually(what: &str, done: impl FnMut() -> bool) {
    within(Duration::from_secs(60), what, done);
}

fn within(patience: Duration, what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < patience, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_campaign_is_played_on_one_device_and_then_the_other() {
    let mere = SyntheticMere::default();
    let (desk, laptop) = (Device::on("Desk", &mere), Device::on("Laptop", &mere));
    desk.make("Vale", 1);
    desk.make("Only here", 2);
    desk.play("Vale", &["one", "two"]);
    desk.sharing().share(&desk.file("Vale"));
    eventually("the laptop has it", || {
        laptop.story("Vale").as_deref() == Some("two")
    });
    eventually("and says so", || {
        laptop.together("Vale") && desk.together("Vale")
    });

    laptop.play("Vale", &["three"]);
    eventually("the desk goes on", || {
        desk.story("Vale").as_deref() == Some("three")
    });
    desk.play("Vale", &["four"]);
    eventually("and back", || {
        laptop.story("Vale").as_deref() == Some("four")
    });
    assert!(!laptop.file("Only here").exists(), "it was never asked for");
    assert_eq!(desk.sharing().view().campaigns.len(), 1);
}

#[test]
fn nothing_is_joined_until_it_is_on_and_play_waits_while_djinn_is_away() {
    let mere = SyntheticMere::default();
    let mut desk = Device::new("Desk", &mere);
    desk.make("Vale", 1);
    desk.running.store(false, Ordering::Release);
    desk.start();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(desk.sharing().view(), View::default());

    desk.sharing().turn(true);
    desk.sharing().share(&desk.file("Vale"));
    let waiting = |desk: &Device| desk.shown("Vale").map(|shown| shown.standing);
    eventually("it waits", || waiting(&desk) == Some(Standing::Waiting));
    eventually("and says why", || {
        desk.sharing()
            .view()
            .trouble
            .is_some_and(|said| said.contains("Djinn"))
    });
    desk.play("Vale", &["alone"]);
    assert_eq!(desk.story("Vale").as_deref(), Some("alone"));
    desk.stop();
    desk.running.store(true, Ordering::Release);
    desk.start();
    eventually("it is sent later", || desk.together("Vale"));
    let laptop = Device::on("Laptop", &mere);
    eventually("the laptop has it", || {
        laptop.story("Vale").as_deref() == Some("alone")
    });
}

#[test]
fn an_open_campaign_is_sent_as_it_is_played_and_never_changed_from_outside() {
    let mere = SyntheticMere::default();
    let (desk, laptop) = (Device::on("Desk", &mere), Device::on("Laptop", &mere));
    desk.make("Vale", 1);
    desk.sharing().share(&desk.file("Vale"));
    eventually("the laptop has it", || laptop.together("Vale"));

    let path = desk.file("Vale");
    desk.sharing().opening(&path);
    let mut table = opened(&path);
    say(&mut table, "one");
    eventually("play arrives while the table is open", || {
        laptop.story("Vale").as_deref() == Some("one")
    });
    eventually("the laptop says who has it", || {
        laptop
            .shown("Vale")
            .and_then(|shown| shown.open_on)
            .as_deref()
            == Some("Desk")
    });
    laptop.play("Vale", &["from the laptop"]);
    eventually("the desk knows there is more", || {
        desk.shown("Vale")
            .is_some_and(|shown| shown.standing == Standing::Arriving)
    });
    assert_eq!(table.sequence(), 1);
    drop(table);
    assert_eq!(desk.story("Vale").as_deref(), Some("one"));
    desk.sharing().closed(&path);
    eventually("it comes in once closed", || {
        desk.story("Vale").as_deref() == Some("from the laptop")
    });
    eventually("and nobody has it open", || {
        laptop
            .shown("Vale")
            .is_some_and(|shown| shown.open_on.is_none())
    });
}

fn played_apart(mere: &SyntheticMere) -> (Device, Device) {
    let (mut desk, mut laptop) = (Device::on("Desk", mere), Device::on("Laptop", mere));
    desk.make("Vale", 1);
    desk.play("Vale", &["one"]);
    desk.sharing().share(&desk.file("Vale"));
    eventually("the laptop has it", || laptop.together("Vale"));
    desk.stop();
    laptop.stop();
    desk.play("Vale", &["desk two", "desk three"]);
    laptop.play("Vale", &["laptop two"]);
    desk.start();
    laptop.start();
    eventually("both show two versions", || {
        desk.versions("Vale").len() == 2 && laptop.versions("Vale").len() == 2
    });
    assert_eq!(desk.story("Vale").as_deref(), Some("desk three"));
    assert_eq!(laptop.story("Vale").as_deref(), Some("laptop two"));
    (desk, laptop)
}

#[test]
fn play_on_two_devices_apart_waits_for_a_choice_and_keeps_both() {
    let mere = SyntheticMere::default();
    let (desk, laptop) = played_apart(&mere);
    let versions = desk.versions("Vale");
    let theirs = versions.iter().find(|version| !version.here).unwrap();
    assert_eq!(theirs.device, "Laptop");
    let session = desk.shown("Vale").unwrap().session;
    desk.sharing().choose(&session, &theirs.digest);
    eventually("the desk goes on with the laptop's", || {
        desk.story("Vale").as_deref() == Some("laptop two")
    });
    eventually("both agree", || {
        desk.together("Vale") && laptop.together("Vale")
    });
    let history = std::fs::read(desk.root.join("Vale.cosm.history")).unwrap();
    assert!(
        !history.is_empty(),
        "what was set aside is still on the disk"
    );
    let chain = Chain::of(&mere.head(), &session).unwrap();
    let aside: Vec<_> = chain.ends().into_iter().filter(|end| end.aside).collect();
    assert_eq!(aside.len(), 1);
    assert!(
        chain.route(None, &aside[0].point).is_some(),
        "and among the records"
    );

    desk.play("Vale", &["together"]);
    eventually("they go on", || {
        laptop.story("Vale").as_deref() == Some("together")
    });
}

#[test]
fn a_version_becomes_a_campaign_of_its_own() {
    let mere = SyntheticMere::default();
    let (desk, laptop) = played_apart(&mere);
    let versions = laptop.versions("Vale");
    let ours = versions.iter().find(|version| version.here).unwrap();
    let session = laptop.shown("Vale").unwrap().session;
    laptop
        .sharing()
        .split(&session, &ours.digest, "Vale by train");
    for device in [&desk, &laptop] {
        eventually("both have both", || {
            device.story("Vale").as_deref() == Some("desk three")
                && device.story("Vale by train").as_deref() == Some("laptop two")
        });
    }
}

#[test]
fn a_new_name_and_putting_away_reach_the_other_device() {
    let mere = SyntheticMere::default();
    let (desk, laptop) = (Device::on("Desk", &mere), Device::on("Laptop", &mere));
    laptop.make("Harrow", 5);
    desk.make("Vale", 1);
    desk.sharing().share(&desk.file("Vale"));
    eventually("the laptop has it", || laptop.together("Vale"));
    let shelf = desk.folder();
    let renamed = shelf
        .place(Some(&desk.file("Vale")), "Harrow", false)
        .unwrap();
    // The laptop has another campaign called Harrow, and keeps both.
    eventually("the new name arrives", || {
        laptop.file("Harrow (2)").exists()
    });
    std::thread::sleep(Duration::from_secs(4));
    assert!(renamed.exists() && laptop.file("Harrow (2)").exists());
    assert_eq!(laptop.folder().campaigns().len(), 2);

    let laptops = laptop.folder();
    laptops
        .place(Some(&laptop.file("Harrow (2)")), "Harrow (2)", true)
        .unwrap();
    eventually("it is put away on the desk too", || {
        shelf.at("Harrow", true).exists()
    });
    assert!(!renamed.exists());
}

#[test]
fn a_long_campaign_stays_short_to_fetch() {
    let mere = SyntheticMere::default();
    let desk = Device::on("Desk", &mere);
    desk.make("Vale", 1);
    desk.sharing().share(&desk.file("Vale"));
    eventually("it is shared", || desk.together("Vale"));
    let session = desk.shown("Vale").unwrap().session;
    for turn in 0..40 {
        desk.play("Vale", &[&format!("turn {turn}")]);
        eventually("each is sent", || {
            let chain = Chain::of(&mere.head(), &session).unwrap();
            chain
                .ends()
                .iter()
                .any(|end| end.point.sequence == turn + 1)
        });
    }
    eventually("the parts are joined", || {
        Chain::of(&mere.head(), &session).unwrap().parts().count() <= 33
    });
    let laptop = Device::on("Laptop", &mere);
    eventually("a new device has it all", || {
        laptop.story("Vale").as_deref() == Some("turn 39")
    });
}

#[test]
fn another_identity_is_not_given_these_campaigns() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("devices.json");
    let mut settings = Settings::read(&path).unwrap();
    (settings.on, settings.persona) = (true, Some("someone else".into()));
    settings.write(&path).unwrap();
    assert_eq!(Settings::read(&path).unwrap(), settings);
    let shelf = Folder(folder.path().to_path_buf());
    let open = || Ok((SyntheticMere::default(), "me".to_owned()));
    let sharing = Sharing::start(path, "Desk".into(), shelf, Arc::new(|| {}), open).unwrap();
    eventually("it is refused", || {
        sharing
            .view()
            .trouble
            .is_some_and(|said| said.contains("another Djinn identity"))
    });
}
