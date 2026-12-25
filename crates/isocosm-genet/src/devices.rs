use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use campaign_sharing::{Kept, Sharing, Shelf, Shown, Standing, View};
use cosmograph_host::world::ReplicationSnapshot;
use isocosm_core::table_files::{WORLD_FILE, file_stem};
use isocosm_views::{CampaignVersion, SharedCampaign, StartRequest, StartScreen};

use crate::boot::{campaign_folder, device_folder};
use crate::family_table::FamilyTable;
use crate::start::{AWAY, campaigns_in, since};
use crate::{App, Ctx};

const SETTINGS: &str = "devices.json";
const UNREADY: &str = "Djinn is not ready to keep campaigns level with your other devices. \
     Open it, unlock it, and say yes if it asks about Isocosm. Play goes on here meanwhile.";

type Wake = Arc<dyn Fn() + Send + Sync>;

pub(crate) struct Folder(pub PathBuf);

impl Folder {
    fn at(&self, name: &str, away: bool) -> PathBuf {
        let folder = if away { self.0.join(AWAY) } else { self.0.clone() };
        folder.join(format!("{name}.{WORLD_FILE}"))
    }
}

impl Shelf for Folder {
    fn campaigns(&self) -> Vec<Kept> {
        let near = campaigns_in(&self.0, false);
        let away = campaigns_in(&self.0.join(AWAY), true);
        let held = near.into_iter().chain(away).map(|held| Kept {
            path: held.file.into(),
            name: held.name,
            away: held.away,
        });
        held.filter(|held| held.path.extension().is_some_and(|kind| kind == WORLD_FILE)).collect()
    }

    fn place(&self, from: Option<&Path>, name: &str, away: bool) -> Result<PathBuf, String> {
        let name = file_stem(name);
        let mut tries = (1..=999).map(|nth| match nth {
            1 => self.at(&name, away),
            nth => self.at(&format!("{name} ({nth})"), away),
        });
        let to = tries.find(|path| !path.exists() || from == Some(path));
        let to = to.ok_or_else(|| format!("there are too many campaigns called {name}"))?;
        if let Some(from) = from.filter(|from| *from != to) {
            crate::exchange::move_campaign(from, &to)?;
        }
        Ok(to)
    }

    fn found(&self, world: ReplicationSnapshot, name: &str) -> Result<PathBuf, String> {
        let path = self.place(None, name, false)?;
        FamilyTable::found_apart(&path, world)?;
        Ok(path)
    }
}

/// A person's campaigns on their other devices, as the application holds it.
#[derive(Default)]
pub(crate) struct Devices {
    sharing: Option<Sharing>,
    told: View,
    open: Option<PathBuf>,
    failed: Option<String>,
}

fn device_name() -> String {
    let name = gethostname::gethostname().to_string_lossy().into_owned();
    if name.is_empty() { "Another device".into() } else { name }
}

impl Devices {
    pub(crate) fn start(&mut self, wake: Wake) {
        let folder = campaign_folder();
        let settings = device_folder().join(SETTINGS);
        #[cfg(feature = "rehearsal")]
        let open = || Ok((crate::scenario::elsewhere::mere(), "rehearsal".to_owned()));
        #[cfg(not(feature = "rehearsal"))]
        let open = || {
            let declared = crate::peer_session::custody::for_devices();
            let used = campaign_sharing::used("isocosm", declared);
            let endpoint = domain_store::Resident::configured().endpoint;
            let mere = domain_store::Attached::open(&used, endpoint, None, None);
            let mere = mere.map_err(|error| {
                eprintln!("[isocosm] campaigns on other devices: {error}");
                UNREADY.to_owned()
            })?;
            let persona = mere.persona().to_owned();
            Ok((mere, persona))
        };
        match Sharing::start(settings, device_name(), Folder(folder), wake, open) {
            Ok(sharing) => self.sharing = Some(sharing),
            Err(error) => {
                self.failed = Some(format!("Campaigns stay on this device: {error}."));
            },
        }
    }

    pub(crate) fn stop(&mut self) {
        self.sharing = None;
    }

    fn view(&self) -> View {
        self.sharing.as_ref().map(Sharing::view).unwrap_or_default()
    }

    pub(crate) fn changed(&self) -> bool {
        self.view() != self.told
    }

    /// Says which campaign file is open here.
    pub(crate) fn follow(&mut self, open: Option<&Path>) {
        if self.open.as_deref() == open {
            return;
        }
        let before = std::mem::replace(&mut self.open, open.map(Path::to_path_buf));
        let Some(sharing) = &self.sharing else { return };
        if let Some(open) = open {
            sharing.opening(open);
        }
        if let Some(before) = before {
            sharing.closed(&before);
        }
    }

    fn sharing(&self) -> Result<&Sharing, String> {
        let failed = || self.failed.clone().unwrap_or_else(|| "this window keeps to itself".into());
        self.sharing.as_ref().ok_or_else(failed)
    }

    pub(crate) fn keep(&self, campaign: &Path) -> Result<(), String> {
        let sharing = self.sharing()?;
        sharing.turn(true);
        sharing.share(campaign);
        Ok(())
    }

    pub(crate) fn answer(&self, asked: &StartRequest) -> Option<Result<String, String>> {
        let name = |file: &Path| crate::start::campaign_name(file);
        Some(match asked {
            StartRequest::KeepEverywhere(file) => {
                let kept = crate::exchange::adopted(Path::new(file));
                kept.and_then(|file| {
                    self.keep(&file)?;
                    Ok(format!("{} will be on all your devices.", name(&file)))
                })
            },
            StartRequest::GoOnWith { session, version } => self.sharing().map(|sharing| {
                sharing.choose(session, &version.digest);
                "That is the campaign now. The others are kept, set aside.".into()
            }),
            StartRequest::KeepApart { session, name, version } => self.sharing().map(|sharing| {
                let own = format!("{name} from {}", version.device);
                sharing.split(session, &version.digest, &own);
                format!("Making {own}…")
            }),
            StartRequest::Devices(on) => self.sharing().map(|sharing| {
                sharing.turn(*on);
                match on {
                    true => "Looking for campaigns on your other devices…".into(),
                    false => "Campaigns here no longer change with your other devices.".into(),
                }
            }),
            _ => return None,
        })
    }

    /// Puts what is known of the other devices on the start screen.
    pub(crate) fn tell(&self, start: &mut StartScreen) {
        let view = self.view();
        start.coming.clear();
        for shown in view.campaigns {
            let shared = said(&shown);
            let file = shown.file.as_deref();
            let held = start.campaigns.iter_mut().find(|held| Some(Path::new(&held.file)) == file);
            match held {
                Some(held) => held.shared = Some(shared),
                None if file.is_none() => start.coming.push((shown.name, shared)),
                None => {},
            }
        }
        start.devices_on = view.on;
        start.devices_trouble = view.trouble.or_else(|| self.failed.clone());
    }
}

fn said(shown: &Shown) -> SharedCampaign {
    let two = "Playing now as well makes two versions. Open it again if you want that.";
    let (mut note, mut warning, mut versions) = (String::new(), None, Vec::new());
    match &shown.standing {
        Standing::Together => note.push_str("On all your devices."),
        Standing::Waiting => note.push_str("Not on your other devices yet."),
        Standing::Arriving => {
            note.push_str("Newer play is arriving from another device.");
            warning = Some(format!("{note} {two}"));
        },
        Standing::Apart(apart) => {
            note.push_str("Played on in more than one place. Choose which to go on with. None is lost.");
            versions = apart
                .iter()
                .map(|version| {
                    let at = UNIX_EPOCH + Duration::from_millis(version.at_ms);
                    let device = if version.here { "This device" } else { &version.device };
                    CampaignVersion {
                        digest: version.digest.clone(),
                        device: version.device.clone(),
                        words: format!("{device}. {}", since(at)),
                    }
                })
                .collect();
        },
    }
    if let Some(device) = &shown.open_on {
        let open = format!("Open on {device}.");
        warning = Some(format!("{open} {two}"));
        note = format!("{open} {note}");
    }
    if let Some(trouble) = &shown.trouble {
        note = format!("{note} Waiting: {trouble}.");
    }
    SharedCampaign { session: shown.session.clone(), note, warning, versions }
}

impl App {
    pub(crate) fn pump_devices(&mut self, ctx: &mut Ctx<'_>) {
        let open = self.family_table.as_ref().and_then(FamilyTable::ledger).map(Path::to_path_buf);
        self.devices.follow(open.as_deref());
        if !self.devices.changed() {
            return;
        }
        self.devices.told = self.devices.view();
        ctx.runner.update(|ui| {
            if let Some(start) = &mut ui.start {
                start.campaigns = crate::start::saved_campaigns();
                self.devices.tell(start);
            }
        });
    }
}
