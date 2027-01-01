//! A personal campaign shelf is a single opening. Its worlds, local files,
//! pending publications and device choices always move together. The
//! community list and invited tables are deliberately not opened here.
use super::*;
use domain_store::choices::{Location, offline, remember_offline};
use domain_store::places::{Action, Event, Panel};
use domain_store::{Attached, RecordMere, Resident};
use std::sync::mpsc::{self, Receiver, TryRecvError};

const KEY: &str = "personal-campaigns";
const CURRENT: &str = "campaign-workspace.json";
const LEGACY: &str = "personal-campaigns.json";

#[derive(Default)]
pub(super) struct Home {
    active: Option<Location>,
    blocked: bool,
    panel: Panel,
    choice: Option<Location>,
    opening: Option<Receiver<Result<Attached, String>>>,
    bound: Option<Receiver<Location>>,
}

fn owner(settings: &Path) -> Result<Option<Location>, String> {
    campaign_sharing::known_owner(settings)?
        .map(|id| {
            let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
            if uuid.is_nil() {
                return Err("Invalid campaign owner.".into());
            }
            Ok(Location::personal(personae::PersonaId::from_uuid(uuid)))
        })
        .transpose()
}

fn restore(device: &Path) -> Result<Option<Location>, String> {
    let active = offline(&device.join(CURRENT))?;
    let legacy = offline(&device.join(LEGACY))?;
    if legacy.is_some() != active.is_some() || (active.is_none() && device.join("meres").is_dir()) {
        return Err("The remembered campaign address is incomplete. Choose a Mere.".into());
    }
    if let Some(location) = legacy {
        if !location.is_personal()
            || owner(&device.join(SETTINGS))?.is_some_and(|old| old != location)
        {
            return Err("The original campaign shelf belongs to another persona.".into());
        }
    }
    if active.is_some() {
        return Ok(active);
    }
    // The pre-picker device settings already name the person who shared
    // these files. Never infer that address from the next Djinn login.
    owner(&device.join(SETTINGS))
}

fn roots(
    campaigns: PathBuf,
    device: PathBuf,
    selected: Option<Location>,
    admitted: bool,
) -> Result<(PathBuf, PathBuf), String> {
    let Some(here) = selected else {
        return Ok((campaigns, device.join(SETTINGS)));
    };
    let original = offline(&device.join(LEGACY))?.or(owner(&device.join(SETTINGS))?);
    let original = match original {
        Some(location) if location.is_personal() => location,
        None if admitted
            && !device.join("meres").exists()
            && offline(&device.join(CURRENT))?.is_none() =>
        {
            Location::personal(here.persona)
        },
        _ => return Err("The original campaign owner is unknown.".into()),
    };
    if admitted && offline(&device.join(LEGACY))?.is_none() {
        remember_offline(&device.join(LEGACY), original)?;
    }
    let paths = if here == original {
        (campaigns, device.join(SETTINGS))
    } else {
        let under = PathBuf::from("meres")
            .join(here.persona.as_uuid().to_string())
            .join(here.home.0.to_string());
        (campaigns.join(&under), device.join(under).join(SETTINGS))
    };
    let known = campaign_sharing::known_owner(&paths.1)?;
    if known.is_some_and(|p| p != here.persona.as_uuid().to_string()) {
        return Err("These campaign files belong to another persona.".into());
    }
    Ok(paths)
}

fn attach(selected: Option<Location>) -> Result<Attached, String> {
    let declared = crate::peer_session::custody::for_devices();
    let used = campaign_sharing::used("isocosm", declared);
    let endpoint = Resident::configured().endpoint;
    let client = Attached::open_workspace(
        &used,
        endpoint,
        selected.map(|h| h.persona),
        None,
        KEY,
        selected,
    )?;
    let here = client.location()?;
    if selected.is_some_and(|wanted| wanted != here) {
        return Err("Djinn opened another campaign workspace.".into());
    }
    client.lines()?;
    Ok(client)
}

impl Devices {
    pub(crate) fn folder(&self) -> Result<PathBuf, String> {
        if self.home.blocked || self.waiting() {
            return Err("Choose an available campaign Mere first.".into());
        }
        Ok(self.shelf.clone().unwrap_or_else(campaign_folder))
    }

    pub(crate) fn saved(&self) -> Vec<isocosm_views::SavedCampaign> {
        self.folder()
            .map(|folder| crate::start::saved_campaigns(&folder))
            .unwrap_or_default()
    }

    pub(crate) fn waiting(&self) -> bool {
        self.home.opening.is_some()
    }

    fn focus(&self) -> Option<String> {
        let open = self.open.as_ref()?;
        self.view()
            .campaigns
            .iter()
            .find(|item| item.file.as_ref() == Some(open))
            .map(|item| campaign_sharing::campaign_node(&item.session))
    }

    pub(crate) fn start(&mut self, wake: Wake) {
        self.home.panel.set_wake(wake.clone());
        #[cfg(feature = "rehearsal")]
        let result = self.install(None, None, wake);
        #[cfg(not(feature = "rehearsal"))]
        let result = restore(&device_folder()).and_then(|here| {
            if here.is_none() && crate::start::saved_campaigns(&campaign_folder()).is_empty() {
                self.request(None, wake)
            } else {
                self.install(here, None, wake)
            }
        });
        if let Err(error) = result {
            self.home.blocked = true;
            self.failed = Some(error);
        }
    }

    fn request(&mut self, selected: Option<Location>, wake: Wake) -> Result<(), String> {
        if self.waiting() {
            return Err("A campaign shelf is already opening.".into());
        }
        let (send, receive) = mpsc::channel();
        std::thread::Builder::new()
            .name("isocosm-open-shelf".into())
            .spawn(move || {
                let _ = send.send(attach(selected));
                wake();
            })
            .map_err(|e| e.to_string())?;
        self.home.opening = Some(receive);
        Ok(())
    }

    fn install(
        &mut self,
        here: Option<Location>,
        lease: Option<Attached>,
        wake: Wake,
    ) -> Result<(), String> {
        let (folder, settings) = roots(campaign_folder(), device_folder(), here, lease.is_some())?;
        #[cfg(not(feature = "rehearsal"))]
        let (bound, receive) = mpsc::channel();
        #[cfg(feature = "rehearsal")]
        let open = || Ok((crate::scenario::elsewhere::mere(), "rehearsal".to_owned()));
        #[cfg(not(feature = "rehearsal"))]
        let open = {
            let mut staged = lease.clone();
            let notify = wake.clone();
            move || {
                let next = match staged.take() {
                    Some(lease) => lease,
                    None => match here {
                        Some(target) => attach(Some(target))?,
                        None => {
                            // Pre-picker local saves are personal. A new app default
                            // cannot redirect these files into a different Mere.
                            let used = campaign_sharing::used(
                                "isocosm",
                                crate::peer_session::custody::for_devices(),
                            );
                            let client =
                                Attached::open(&used, Resident::configured().endpoint, None, None)?;
                            let confirmed = client.location()?;
                            roots(campaign_folder(), device_folder(), Some(confirmed), true)?;
                            client.lines()?;
                            client.remember_workspace(KEY)?;
                            remember_offline(&device_folder().join(CURRENT), confirmed)?;
                            if bound.send(confirmed).is_ok() {
                                notify();
                            }
                            client
                        },
                    },
                };
                let persona = next.persona().to_owned();
                Ok((next, persona))
            }
        };
        let sharing = Sharing::start(settings, device_name(), Folder(folder.clone()), wake, open)?;
        if let Some(lease) = lease {
            lease.remember_workspace(KEY)?;
            remember_offline(&device_folder().join(CURRENT), lease.location()?)?;
        }
        self.sharing = Some(sharing);
        self.shelf = Some(folder);
        self.home.active = here;
        #[cfg(not(feature = "rehearsal"))]
        {
            self.home.bound = here.is_none().then_some(receive);
        }
        self.home.blocked = false;
        self.failed = None;
        self.told = View::default();
        Ok(())
    }
}

impl App {
    pub(crate) fn pump_places(&mut self, ctx: &mut Ctx<'_>) -> bool {
        if let Some(Ok(here)) = self.devices.home.bound.as_ref().map(Receiver::try_recv) {
            self.devices.home.active = Some(here);
            self.devices.home.bound = None;
        }
        if let Some(opening) = self.devices.home.opening.as_ref() {
            let result = match opening.try_recv() {
                Err(TryRecvError::Empty) => return ctx.runner.state().mere_waiting,
                Err(TryRecvError::Disconnected) => Err("Campaign opening stopped.".into()),
                Ok(result) => result,
            };
            self.devices.home.opening = None;
            let initial = self.devices.home.choice.take().is_none();
            let opened = match result {
                Ok(lease) => lease.location().and_then(|here| {
                    self.devices
                        .install(Some(here), Some(lease), ctx.wake.callback())
                }),
                // Only an entirely new, unbound installation can work locally
                // before it has a resident. Never remap an existing address.
                Err(reason) if initial => {
                    eprintln!("Isocosm could not open the campaign shelf: {reason}");
                    self.devices.failed = Some(
                        "Using local files only. Open Meres to reconnect.".into(),
                    );
                    Ok(())
                },
                Err(reason) => Err(reason),
            };
            ctx.runner.update(|ui| {
                if !ui.mere_waiting {
                    // An independent invitation is already running.
                    return;
                }
                ui.mere_waiting = false;
                match opened {
                    Ok(()) if initial => self.launch_table(ui),
                    Ok(()) if ui.start.is_some() => self.offer_start(ui),
                    Ok(()) => {},
                    Err(reason) => {
                        if initial {
                            self.devices.home.blocked = true;
                            self.offer_start(ui);
                        }
                        ui.status = reason;
                    },
                }
            });
            return true;
        }
        if ctx.runner.state().request_mere {
            let focus = self.devices.focus();
            let home = &mut self.devices.home;
            home.panel.open(
                "isocosm",
                crate::peer_session::custody::for_devices(),
                Resident::configured().endpoint,
                KEY,
                home.active,
                focus,
            );
            ctx.runner.update(|ui| {
                ui.request_mere = false;
                ui.mere = home.panel.model().clone();
            });
            return true;
        }
        if ctx.runner.state().mere_confirm {
            let Some(accept) = ctx.runner.state().mere_answer else {
                return true;
            };
            let choice = self.devices.home.choice;
            let result = if accept {
                self.devices.request(choice, ctx.wake.callback())
            } else {
                self.devices.home.choice = None;
                Ok(())
            };
            ctx.runner.update(|ui| {
                ui.mere_confirm = false;
                ui.mere_answer = None;
                ui.mere_waiting = self.devices.waiting();
                if let Err(error) = result {
                    ui.status = error;
                }
            });
            return true;
        }
        let home = &mut self.devices.home;
        if !home.panel.visible() {
            return false;
        }
        let changed = home.panel.poll();
        if ctx.runner.state().mere_action.is_none() && !changed {
            return true;
        }
        ctx.runner.update(|ui| {
            if let Some(action) = ui.mere_action.take() {
                if let Some(Event::Open(target)) = home.panel.act(action) {
                    home.panel.act(Action::Close);
                    if ui.start.is_none() {
                        ui.status = "Return to Campaigns before switching shelves.".into();
                    } else if Some(target) != home.active {
                        home.choice = Some(target);
                        ui.mere_confirm = true;
                    }
                }
            }
            ui.mere = home.panel.model().clone();
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_files_and_device_settings_reopen_only_in_their_own_home() {
        let dir = std::env::temp_dir().join(format!("isocosm-home-{}", uuid::Uuid::new_v4()));
        let campaigns = dir.join("documents");
        let device = dir.join("this-device");
        let primary = Location::personal(personae::PersonaId::new());
        let other = Location::personal(personae::PersonaId::new());
        let extra = Location {
            home: other.home,
            ..primary
        };
        let shelf = |here, admitted| roots(campaigns.clone(), device.clone(), Some(here), admitted);
        let first = shelf(primary, true).unwrap();
        assert_eq!(first, (campaigns.clone(), device.join(SETTINGS)));
        let second = shelf(extra, true).unwrap();
        assert_ne!(first.0, second.0);
        assert_ne!(first.1, second.1);
        assert_ne!(second, shelf(other, true).unwrap());
        std::fs::create_dir_all(&campaigns).unwrap();
        std::fs::write(campaigns.join(format!("visible.{WORLD_FILE}")), []).unwrap();
        assert_eq!(crate::start::saved_campaigns(&campaigns).len(), 1);
        assert!(crate::start::saved_campaigns(&second.0).is_empty());
        remember_offline(&device.join(CURRENT), extra).unwrap();
        let recalled = restore(&device).unwrap().unwrap();
        assert_eq!(recalled, extra);
        assert_eq!(shelf(recalled, false).unwrap(), second);
        std::fs::write(device.join(CURRENT), "damaged").unwrap();
        assert!(restore(&device).is_err());
        std::fs::create_dir_all(device.join("meres")).unwrap();
        std::fs::remove_file(device.join(CURRENT)).unwrap();
        std::fs::remove_file(device.join(LEGACY)).unwrap();
        assert!(restore(&device).is_err());
        assert!(shelf(other, true).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
