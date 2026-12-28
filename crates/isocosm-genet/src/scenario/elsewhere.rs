use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use campaign_sharing::{Sharing, Shelf, Standing};
use cosmograph::{Command, Execution};
use domain_store::test_support::SyntheticMere;
use isocosm_native::founding::{Blank, Land, PackSet};
use isonetry::family::{
    FamilyHost, FamilyLedgerLimits, FamilyLimits, HostAdmission, KeptPlay,
};

use crate::devices::Folder;
use crate::family_table::FamilyTable;

const PATIENCE: Duration = Duration::from_secs(60);

pub(crate) fn mere() -> SyntheticMere {
    static MERE: OnceLock<SyntheticMere> = OnceLock::new();
    MERE.get_or_init(SyntheticMere::default).clone()
}

/// The person's other device: its own campaigns folder, and the same
/// stand-in for Djinn as this one.
struct Other {
    folder: PathBuf,
    sharing: Option<Sharing>,
    open: Option<(PathBuf, FamilyHost)>,
}

thread_local! {
    static OTHER: RefCell<Option<Other>> = const { RefCell::new(None) };
}

fn told(error: impl std::fmt::Display) -> String {
    error.to_string()
}

pub(super) fn step(words: &str) -> Result<(), String> {
    let (verb, name) = words.split_once(' ').unwrap_or((words, ""));
    OTHER.with_borrow_mut(|other| {
        if other.is_none() {
            let folder = std::env::temp_dir().join(format!("isocosm-other-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).map_err(told)?;
            *other = Some(Other { folder, sharing: None, open: None });
        }
        other.as_mut().expect("made above").step(verb, name)
    })
}

impl Other {
    fn step(&mut self, verb: &str, name: &str) -> Result<(), String> {
        match verb {
            "on" => self.start(),
            "off" => {
                self.sharing = None;
                Ok(())
            },
            "make" => self.make(name),
            "open" => self.open(name),
            "play" => self.play(name),
            "close" => {
                let (path, host) = self.open.take().ok_or("nothing is open there")?;
                drop(host);
                self.tell(|sharing| sharing.closed(&path));
                Ok(())
            },
            "level" => self.until(name, |other| other.level(name)),
            "apart" => self.until(name, |other| {
                let view = other.sharing.as_ref().map(Sharing::view).unwrap_or_default();
                let mut held = view.campaigns.into_iter().filter(|held| held.name == name);
                held.any(|held| matches!(held.standing, Standing::Apart(_)))
            }),
            _ => Err(format!("the other device cannot {verb}")),
        }
    }

    fn start(&mut self) -> Result<(), String> {
        let open = || Ok((mere(), "rehearsal".to_owned()));
        let settings = self.folder.join("devices.json");
        let shelf = Folder(self.folder.clone());
        let sharing = Sharing::start(settings, "Laptop".into(), shelf, Arc::new(|| {}), open)?;
        sharing.turn(true);
        self.sharing = Some(sharing);
        Ok(())
    }

    fn tell(&self, tell: impl FnOnce(&Sharing)) {
        if let Some(sharing) = &self.sharing {
            tell(sharing);
        }
    }

    fn file(&self, name: &str) -> Result<PathBuf, String> {
        let held = Folder(self.folder.clone()).campaigns();
        let held = held.into_iter().find(|held| held.name == name && !held.away);
        held.map(|held| held.path).ok_or_else(|| format!("the other device has no {name}"))
    }

    fn make(&mut self, name: &str) -> Result<(), String> {
        let edition = PackSet::bundled("5e-srd")?;
        let regions = isocosm_views::START_SIZES[0].1;
        let blank = Blank { living: false, name: name.into(), seed: 11, edition, regions, land: Land::Flat };
        let path = Folder(self.folder.clone()).place(None, name, false)?;
        drop(FamilyTable::create(&blank, &path)?);
        self.tell(|sharing| sharing.share(&path));
        Ok(())
    }

    fn open(&mut self, name: &str) -> Result<(), String> {
        let path = self.file(name)?;
        self.tell(|sharing| sharing.opening(&path));
        let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
        let host = FamilyHost::resume_file(&path, Execution::Grouped, limits.0, limits.1)?;
        self.open = Some((path, host));
        Ok(())
    }

    fn play(&mut self, name: &str) -> Result<(), String> {
        let here = self.open.is_some();
        if !here {
            self.open(name)?;
        }
        let (_, host) = self.open.as_mut().ok_or("nothing is open there")?;
        host.accept(|_, _| {
            Ok(HostAdmission {
                value: (),
                commands: vec![Command::Join],
                final_tick: None,
                section_updates: BTreeMap::new(),
            })
        })?;
        if here { Ok(()) } else { self.step("close", "") }
    }

    fn level(&self, name: &str) -> bool {
        let head = |path: &Path| KeptPlay::read(path).map(|play| play.head()).ok();
        let ours = Folder(crate::boot::campaign_folder()).campaigns();
        let ours = ours.into_iter().find(|held| held.name == name && !held.away);
        let (Some(ours), Ok(theirs)) = (ours, self.file(name)) else {
            return false;
        };
        head(&ours.path).is_some_and(|head_here| head(&theirs) == Some(head_here))
    }

    fn until(&self, name: &str, done: impl Fn(&Self) -> bool) -> Result<(), String> {
        let since = Instant::now();
        while !done(self) {
            if since.elapsed() > PATIENCE {
                return Err(format!("{name} never got there on the other device"));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }
}
