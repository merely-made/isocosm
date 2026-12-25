use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use campaign_records::Campaigns;
use domain_store::{Kept, RecordMere};

use crate::settings::Settings;
use crate::shared::{Shared, session_name, waits};
use crate::{Shelf, Shown, View, told};

const LOOK_EVERY: Duration = Duration::from_secs(3);
const REOPEN_EVERY: Duration = Duration::from_secs(30);

type Wake = Arc<dyn Fn() + Send + Sync>;

enum Ask {
    Look,
    Turn(bool),
    Share(PathBuf),
    Choose(String, String),
    Split(String, String, String),
    Stop,
}

/// What the window and the worker both hold.
pub(crate) struct Front {
    open: Mutex<BTreeSet<PathBuf>>,
    view: Mutex<View>,
    wake: Wake,
}

fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(|error| error.into_inner())
}

impl Front {
    /// The campaigns open here. Files are only written while this is held,
    /// so a campaign cannot be opened under a change to it.
    pub fn open(&self) -> MutexGuard<'_, BTreeSet<PathBuf>> {
        held(&self.open)
    }

    pub fn show(&self, campaigns: Vec<Shown>) {
        self.change(|view| view.campaigns = campaigns);
    }

    fn change(&self, change: impl FnOnce(&mut View)) {
        let mut view = held(&self.view);
        let before = view.clone();
        change(&mut view);
        if *view != before {
            drop(view);
            (self.wake)();
        }
    }
}

/// Keeps campaigns level with the person's other devices, on a thread of its
/// own. Nothing leaves the device, and Djinn is not asked, until it is on.
pub struct Sharing {
    asks: Sender<Ask>,
    front: Arc<Front>,
    joining: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Sharing {
    /// `open` joins the shared campaigns and names the identity they are
    /// under. It is tried again while Djinn is away.
    pub fn start<M: RecordMere + 'static>(
        settings: PathBuf,
        device: String,
        shelf: impl Shelf,
        wake: Wake,
        open: impl FnMut() -> Result<(M, String), String> + Send + 'static,
    ) -> Result<Self, String> {
        let front = Arc::new(Front {
            open: Mutex::default(),
            view: Mutex::default(),
            wake,
        });
        let held = Settings::read(&settings)?;
        front.change(|view| view.on = held.on);
        let joining = Arc::new(AtomicBool::new(false));
        let (asks, asked) = channel();
        let mut worker = Worker {
            path: settings,
            settings: held,
            device,
            front: front.clone(),
            joining: joining.clone(),
            shelf: Some(shelf),
            shared: None,
            tried: None,
            refused: String::new(),
            open,
        };
        let thread = std::thread::Builder::new()
            .name("isocosm-campaigns".into())
            .spawn(move || {
                loop {
                    let ask = match asked.recv_timeout(LOOK_EVERY) {
                        Ok(Ask::Stop) | Err(RecvTimeoutError::Disconnected) => break,
                        Ok(ask) => ask,
                        Err(RecvTimeoutError::Timeout) => Ask::Look,
                    };
                    worker.answer(ask);
                }
                // What was played last goes out before the window is gone.
                worker.leave();
            })
            .map_err(told)?;
        let sharing = Self {
            asks,
            front,
            joining,
            thread: Some(thread),
        };
        sharing.ask(Ask::Look);
        Ok(sharing)
    }

    fn ask(&self, ask: Ask) {
        let _ = self.asks.send(ask);
    }

    pub fn view(&self) -> View {
        held(&self.front.view).clone()
    }

    pub fn turn(&self, on: bool) {
        self.ask(Ask::Turn(on));
    }

    /// Keeps a campaign on all the person's devices from now on.
    pub fn share(&self, campaign: &Path) {
        self.ask(Ask::Share(campaign.to_path_buf()));
    }

    /// Leaves a campaign's file alone until it is closed. Waits while the
    /// file is being brought up to date.
    pub fn opening(&self, campaign: &Path) {
        self.front.open().insert(campaign.to_path_buf());
        self.ask(Ask::Look);
    }

    pub fn closed(&self, campaign: &Path) {
        self.front.open().remove(campaign);
        self.ask(Ask::Look);
    }

    pub fn choose(&self, session: &str, digest: &str) {
        self.ask(Ask::Choose(session.into(), digest.into()));
    }

    pub fn split(&self, session: &str, digest: &str, name: &str) {
        self.ask(Ask::Split(session.into(), digest.into(), name.into()));
    }
}

impl Drop for Sharing {
    fn drop(&mut self) {
        self.front.open().clear();
        self.ask(Ask::Stop);
        // Djinn may be waiting for a person to answer it.
        let waits = self.joining.load(Ordering::Acquire);
        if let Some(thread) = self.thread.take().filter(|_| !waits) {
            let _ = thread.join();
        }
    }
}

struct Worker<M, S, O> {
    path: PathBuf,
    settings: Settings,
    device: String,
    front: Arc<Front>,
    joining: Arc<AtomicBool>,
    shelf: Option<S>,
    shared: Option<Shared<M, S>>,
    tried: Option<Instant>,
    refused: String,
    open: O,
}

impl<M: RecordMere, S: Shelf, O: FnMut() -> Result<(M, String), String>> Worker<M, S, O> {
    fn answer(&mut self, ask: Ask) {
        let before = self.settings.clone();
        let done = self.act(ask);
        let kept = match self.settings == before {
            true => Ok(()),
            false => self.settings.write(&self.path),
        };
        let trouble = done.and(kept).err();
        if self.shared.is_none() {
            self.show_waiting();
        }
        let on = self.settings.on;
        self.front
            .change(|view| (view.on, view.trouble) = (on, trouble));
    }

    fn act(&mut self, ask: Ask) -> Result<(), String> {
        match &ask {
            Ask::Turn(on) => {
                self.settings.on = *on;
                self.tried = None;
            },
            Ask::Share(campaign) => {
                self.settings.waiting.insert(session_name(campaign)?);
            },
            _ => {},
        }
        if !self.settings.on {
            self.shelf = self
                .shared
                .take()
                .map(Shared::into_shelf)
                .or(self.shelf.take());
            return Ok(());
        }
        self.join()?;
        let Some(shared) = &mut self.shared else {
            return Err(self.refused.clone());
        };
        let asked = match &ask {
            Ask::Choose(session, digest) => shared.choose(session, digest),
            Ask::Split(session, digest, name) => {
                shared.split(session, digest, name, &mut self.settings)
            },
            _ => Ok(()),
        };
        let settled = shared.settle(&mut self.settings, &self.front);
        if settled.is_err() {
            self.shelf = self.shared.take().map(Shared::into_shelf);
            self.tried = Some(Instant::now());
            self.refused = settled.clone().unwrap_err();
        }
        asked.and(settled)
    }

    fn join(&mut self) -> Result<(), String> {
        let lately = self
            .tried
            .is_some_and(|tried| tried.elapsed() < REOPEN_EVERY);
        if self.shared.is_some() || lately {
            return Ok(());
        }
        self.tried = Some(Instant::now());
        self.joining.store(true, Ordering::Release);
        let opened = (self.open)();
        self.joining.store(false, Ordering::Release);
        let (mere, persona) = opened.inspect_err(|reason| self.refused.clone_from(reason))?;
        if *self.settings.persona.get_or_insert_with(|| persona.clone()) != persona {
            self.refused = "These campaigns are shared under another Djinn identity.".into();
            return Err(self.refused.clone());
        }
        let records = Kept::open(mere, Campaigns, None)?;
        let shelf = self.shelf.take().ok_or("the campaigns are in use")?;
        self.shared = Some(Shared::new(records, shelf, self.device.clone()));
        Ok(())
    }

    fn show_waiting(&self) {
        let Some(shelf) = &self.shelf else { return };
        let mut shown = Vec::new();
        if self.settings.on {
            for kept in shelf.campaigns() {
                let Ok(session) = session_name(&kept.path) else {
                    continue;
                };
                let known = self.settings.named.contains_key(&session);
                if known || self.settings.waiting.contains(&session) {
                    shown.push(waits(&session, &kept, None));
                }
            }
        }
        self.front.show(shown);
    }

    fn leave(&mut self) {
        if let Some(shared) = &mut self.shared {
            if let Err(error) = shared.settle(&mut self.settings, &self.front) {
                eprintln!("[isocosm] the last play waits for next time: {error}");
            }
            let _ = self.settings.write(&self.path);
        }
    }
}
