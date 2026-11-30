// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! P2: one played Eponym session as a Cambium document.
//!
//! `session` is a working name. The real one is a naming round, not a session
//! default; the plan's open decisions record it that way.
//!
//! The window is `cambium_genet_winit_host::run`. The root view is a viewport
//! leaf whose producer is P1's [`SceneProducer`], plus a subject sheet, an
//! equipment panel and a status panel, all projections of the one
//! `eponym_play::Session` held inside [`SceneModel`]. Because
//! `TimedActionSession` owns its session by value and exposes no mutable
//! handle on it, the wrapper goes *inside* the model's slot
//! (`SceneModel::timed`) rather than beside it — see `producer::Held`.
//!
//! # Declared limits
//!
//! - **No key releases.** `cambium_rootstock` routes presses only; the winit
//!   event source keeps releases for exactly one thing (letting go of Tab).
//!   So a held movement key is modelled as a *latch* refreshed by the
//!   platform's auto-repeat: a fresh press holds [`LATCH_FIRST`] to outlast
//!   the repeat delay, each repeat holds [`LATCH_REPEAT`]. Releasing a key
//!   therefore coasts for up to `LATCH_REPEAT`, and a single tap walks for
//!   `LATCH_FIRST`. Charging is a toggle for the same reason: Space begins it,
//!   Space again releases the strike. The left mouse button *does* carry
//!   press and release, so holding it over the scene is the faithful verb.
//! - **No function keys.** `cambium_rootstock::NamedKey` has no `F5`/`F9`
//!   case and `key_from_winit` lowers every unlisted named key to
//!   `NamedKey::Other`, so the two arrive indistinguishable. Save and load are
//!   bound to Ctrl+S and Ctrl+L here, and to the Save/Load buttons.
//! - **Picking ignores terrain**, inherited from
//!   [`SceneModelSource::pick_body`].

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use cambium_genet_winit_host::{Key, NamedKey};
use isomere::host::{Assembly, Ctx, HostOptions, Init, KeyPress, Product, Runner};
use isomere::{Binding, Keymap};
use isometer::core::PartId;
use cosmograph_host::drive::{Speed, TickMode};
use eponym_client::producer::{SceneHandle, SceneModel, SceneModelSource, SceneProducer};
use eponym_play::identity::SubjectId;
use eponym_play::fixtures::session as session_fixture;
use eponym_play::glyphs::GlyphReading;
use eponym_play::timed_action::Direction;
use eponym_play::{CombatRules, ItemId};

#[path = "actions.rs"]
mod actions;
#[path = "round.rs"]
mod round;
#[path = "panels.rs"]
mod panels;
#[path = "projects.rs"]
mod projects;
#[path = "project_permissions.rs"]
mod project_permissions;
#[path = "stock.rs"]
mod stock;
#[path = "probe.rs"]
mod probe;
#[path = "smoke.rs"]
mod smoke;
#[path = "view.rs"]
mod view;
#[path = "founding.rs"]
mod founding;

/// The one custom-leaf key this document owns. "PARD".
pub(crate) const LEAF_KEY: u64 = 0x5041_5244;

pub(super) const MOTION_INTERVAL: Duration = Duration::from_nanos(16_666_667);
pub(super) const CHARGE_INTERVAL: Duration = Duration::from_millis(100);
/// How long a fresh movement press stays latched: long enough to outlast a
/// platform auto-repeat delay, so a held key does not stutter.
const LATCH_FIRST: Duration = Duration::from_millis(700);
/// How long each auto-repeat extends the latch. Short, so a released key stops
/// promptly once the repeats stop arriving.
const LATCH_REPEAT: Duration = Duration::from_millis(150);

/// One key press as the declaration below compares it: a character key,
/// lower-cased, with its Ctrl state, or a named key.
///
/// The one normalization this host does. Named keys carry no Ctrl state
/// because the handler never read one for them, and lowering happens here so
/// the declaration is written the way a person would read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    Char(String, bool),
    Named(NamedKey),
}

impl Press {
    /// A plain character key.
    fn character(key: &str) -> Self {
        Self::Char(key.to_owned(), false)
    }

    /// The same key held with Ctrl.
    fn with_ctrl(key: &str) -> Self {
        Self::Char(key.to_owned(), true)
    }

    /// What the platform reported, as the declaration compares it. `None` for
    /// an unidentified or dead key, which claims nothing.
    fn of(key: &Key, ctrl: bool) -> Option<Self> {
        match key {
            Key::Character(character) => Some(Self::Char(character.to_ascii_lowercase(), ctrl)),
            Key::Named(named) => Some(Self::Named(*named)),
            _ => None,
        }
    }
}

/// What a press asks this session to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    /// W, S, A, D, by their latch index.
    Move(usize),
    Aim(Direction),
    Charge,
    Take,
    Rest,
    Injure,
    Join,
    Save,
    Load,
    Close,
    /// A round's speed (case 1097): world time against real time.
    Speed(Speed),
    /// The next camera: overview, over the shoulder, first person (case 1131).
    View,
    BodyQuality,
}

/// The session's keys, declared once (M3 of the isomere plan).
///
/// This list is both halves of what used to be two: [`SessionApp::key`]
/// dispatches through [`Keymap::command`], and the header's control-help line
/// is [`Keymap::help`] over the same entries. A binding cannot move without
/// the sentence moving with it, and a key that is not here cannot be handled.
/// The pointer verb is declared with no press of its own because the help line
/// still has to name it; the handler for it is on the scene card.
pub(crate) static KEYMAP: LazyLock<Keymap<'static, Press, Command>> = LazyLock::new(|| {
    Keymap::new(vec![
        Binding::group(
            "WASD",
            "move",
            vec![
                (Press::character("w"), Command::Move(0)),
                (Press::character("s"), Command::Move(1)),
                (Press::character("a"), Command::Move(2)),
                (Press::character("d"), Command::Move(3)),
            ],
        ),
        Binding::group(
            "arrows",
            "aim",
            vec![
                (
                    Press::Named(NamedKey::ArrowUp),
                    Command::Aim(Direction::Forward),
                ),
                (
                    Press::Named(NamedKey::ArrowDown),
                    Command::Aim(Direction::Backward),
                ),
                (
                    Press::Named(NamedKey::ArrowLeft),
                    Command::Aim(Direction::Left),
                ),
                (
                    Press::Named(NamedKey::ArrowRight),
                    Command::Aim(Direction::Right),
                ),
            ],
        ),
        Binding::one(
            "Space",
            "charge, Space again to strike",
            Press::Named(NamedKey::Space),
            Command::Charge,
        ),
        Binding::said("left mouse hold on the scene", "to charge"),
        Binding::one("E", "choose pickup in Items", Press::character("e"), Command::Take),
        Binding::one("R", "rest", Press::character("r"), Command::Rest),
        Binding::one("I", "injury", Press::character("i"), Command::Injure),
        Binding::one("J", "join part 2", Press::character("j"), Command::Join),
        Binding::group(
            "1 2 4 8",
            "round speed",
            Speed::ALL.iter().map(|s| (Press::character(&s.factor().to_string()), Command::Speed(*s))).collect(),
        ),
        Binding::one("V", "view", Press::character("v"), Command::View),
        Binding::one("B", "body image quality", Press::character("b"), Command::BodyQuality),
        Binding::one("Ctrl+S", "save", Press::with_ctrl("s"), Command::Save),
        Binding::one("Ctrl+L", "load", Press::with_ctrl("l"), Command::Load),
        Binding::one(
            "Esc",
            "close",
            Press::Named(NamedKey::Escape),
            Command::Close,
        ),
    ])
});

pub(crate) struct SessionApp {
    pub(super) window_commands: isomere::host::WindowCommands,
    /// The one session, plus the presentation policy the producer reads.
    pub(crate) model: SceneHandle,
    pub(crate) scene: Rc<RefCell<SceneProducer>>,
    pub(crate) target: SubjectId,
    pub(crate) target_item: ItemId,
    pub(crate) project_target: Option<ItemId>,
    pub(crate) project_lots: std::collections::BTreeSet<String>,
    pub(crate) stock_selection: Option<stock::Selection>,
    pub(crate) combat_rules: CombatRules,
    pub(crate) direction: Direction,
    pub(crate) charging: bool,
    /// W, S, A, D latch expiry. See the module's declared limits.
    pub(crate) latched: [Option<Instant>; 4],
    pub(crate) last_motion: Instant,
    pub(crate) last_charge: Instant,
    /// When the last round frame was paced.
    pub(crate) last_round: Instant,
    /// World acts waiting for the minute in flight (case 1121).
    pub(crate) queued: Vec<round::Queued>,
    /// The opt-in acquisition journal. `None` when the rules were refused, so
    /// a rejected canon costs the session nothing. Never in any save.
    pub(crate) glyphs: Option<GlyphReading>,
    pub(crate) status: Vec<String>,
    pub(crate) selected: Option<(SubjectId, PartId)>,
    pub(crate) published_error: Option<String>,
    pub(crate) save_path: PathBuf,
    /// Completed saves and loads. The scenario's `save-loaded` reading.
    pub(crate) saves: u32,
    pub(crate) loads: u32,
    pub(crate) closing: bool,
}

impl SessionApp {
    /// One key press. Returns `true` when this host consumed it, so ordinary
    /// document keys (Tab, typing) still reach the tree.
    ///
    /// Every branch below answers a [`Command`] the declared [`KEYMAP`] handed
    /// back, so an unclaimed key falls through untouched and a claimed one
    /// that grew no arm here is a compile error rather than a dead binding in
    /// the help line.
    fn key(&mut self, key: &Key, ctrl: bool, repeat: bool) -> bool {
        let Some(press) = Press::of(key, ctrl) else {
            return false;
        };
        let Some(command) = KEYMAP.command(&press).copied() else {
            return false;
        };
        match command {
            // A held movement key refreshes the latch rather than repeating.
            Command::Move(index) => {
                let hold = if repeat { LATCH_REPEAT } else { LATCH_FIRST };
                if self.latched[index].is_none_or(|until| until <= Instant::now()) {
                    self.last_motion = Instant::now();
                }
                actions::latch(&mut self.latched[index], hold);
            },
            // Pacing, not a world act: it applies at once.
            Command::Speed(speed) => self.set_speed(speed),
            // A camera, not a world act: it writes nothing and waits for nothing.
            Command::View => self.cycle_view(),
            Command::BodyQuality if repeat => {},
            Command::BodyQuality => self.cycle_body_quality(),
            // Swallow the repeat: a held Space must not toggle sixty times.
            Command::Charge if repeat => {},
            Command::Close => self.closing = true,
            // The four world verbs are one press, one deed: an auto-repeat
            // falls through rather than queueing a dozen of them.
            Command::Take | Command::Rest | Command::Injure | Command::Join if repeat => return false,
            command => self.world(move |state| state.act(command)),
        }
        true
    }

    /// A world command, run when no minute is in flight.
    fn act(&mut self, command: Command) {
        match command {
            Command::Charge => {
                if self.charging {
                    self.release();
                } else {
                    self.begin_charge();
                }
            },
            Command::Aim(direction) => self.prepare(direction),
            Command::Save => self.save(),
            Command::Load => self.load(),
            Command::Take => self.take_dressing(),
            Command::Rest => self.rest(),
            Command::Injure => self.injure(),
            Command::Join => self.join_limb(PartId(2)),
            Command::Move(_) | Command::Close | Command::Speed(_) | Command::View
            | Command::BodyQuality => {},
        }
    }

    /// Whether accepted events are waiting for the journal to read them.
    pub(crate) fn glyphs_pending(&self) -> bool {
        let model = self.model.borrow();
        self.glyphs
            .as_ref()
            .is_some_and(|reading| reading.pending(model.game()))
    }

    /// Reads whatever the world accepted this frame. The reading changes no
    /// world fact, so this is safe to run after every dispatched intent.
    pub(crate) fn advance_glyphs(&mut self) {
        let Some(reading) = self.glyphs.as_mut() else {
            return;
        };
        reading.advance(self.model.borrow().game());
    }

    /// True while a frame is still owed to an animation.
    fn animating(&self) -> bool {
        // A round's minutes fall due whether or not anything moves.
        self.charging || self.motion_running() || self.in_rounds()
    }

    fn cycle_body_quality(&mut self) {
        let mut model = self.model.borrow_mut();
        let quality = model.body_quality().toggled();
        model.set_body_quality(quality);
        self.status = vec![format!("Body images: {}", quality.name())];
    }
}

/// This host's residue (M4 of the isomere plan).
///
/// [`isomere::host::Assembly`] fills the five things every wing host filled by
/// hand — registering the viewport producer, ticking the scenario lanes,
/// publishing the error line, arming captures, printing the frame profile.
/// What is left below is what is about *this* host: which key the leaf is,
/// where its scene error comes from, the two animations a frame owes, and the
/// keymap dispatch. The lane adapter in `probe.rs` is the same division one
/// tier down.
struct Session {
    profiling: bool,
    last_presented: Option<Instant>,
}

impl Product for Session {
    type State = SessionApp;
    type Logic = view::Logic;
    type View = view::Child;
    type Producer = Rc<RefCell<SceneProducer>>;

    const LOG_PREFIX: &'static str = "session";

    fn viewport_keys(&self, _ctx: &Ctx<'_, Self>, keys: &mut Vec<u64>) {
        keys.push(LEAF_KEY);
    }

    fn producer(&self, ctx: &Ctx<'_, Self>, _key: u64) -> Option<Self::Producer> {
        Some(ctx.runner.state().scene.clone())
    }

    /// The scene's own refusal outranks a producer error, because a scene that
    /// declined to draw knows why and the registry only knows that nothing
    /// arrived.
    fn product_error(&self, ctx: &Ctx<'_, Self>) -> Option<String> {
        ctx.runner
            .state()
            .scene
            .borrow()
            .last_error()
            .map(str::to_owned)
    }

    fn published_error(state: &SessionApp) -> Option<&str> {
        state.published_error.as_deref()
    }

    fn publish_error(state: &mut SessionApp, error: Option<String>) {
        state.published_error = error;
    }

    fn closing(state: &SessionApp) -> bool {
        state.closing
    }

    fn frame(&mut self, ctx: &mut Ctx<'_, Self>) -> bool {
        if ctx.runner.state().animating() {
            ctx.runner.update(|state| {
                state.tick_motion();
                state.tick_charge();
            });
        }
        if ctx.runner.state().glyphs_pending() {
            ctx.runner.update(SessionApp::advance_glyphs);
        }
        ctx.runner.state().animating()
    }

    /// A dispatched intent changes the world the producer draws, so the frame
    /// that shows it has to be asked for.
    fn after_dispatch(&mut self, ctx: &mut Ctx<'_, Self>) {
        if let Some(window) = ctx.window {
            window.request_redraw();
        }
    }

    fn after_frame(&mut self, ctx: &mut Ctx<'_, Self>) {
        if self.profiling
            && ctx.presentation.is_some()
            && let Some(profile) = ctx.frame_profile
        {
            let now = Instant::now();
            let interval = self
                .last_presented
                .replace(now)
                .map_or(0, |last| now.duration_since(last).as_micros());
            let renders = ctx.runner.state().scene.borrow().renders();
            eprintln!("[pacing] interval_us={interval} host_us={} renders={renders}", profile.total_us);
        }

        if ctx.runner.state().model.borrow().hybrid_needs_frame()
            && let Some(window) = ctx.window
        {
            window.request_redraw();
        }
    }

    fn profiling(&self) -> bool {
        self.profiling
    }

    fn key(
        &mut self,
        runner: &mut Runner<SessionApp, view::Logic, view::Child>,
        press: &KeyPress,
    ) -> bool {
        let (key, ctrl, repeat) = (press.key.clone(), press.modifiers.ctrl, press.repeat);
        let mut consumed = false;
        runner.update(|state| consumed = state.key(&key, ctrl, repeat));
        consumed
    }
}

/// Opens an explicitly authored material world or the historical demo profile.
pub fn run() -> i32 {
    let Some(options) = probe::options() else {
        return 0;
    };
    let founding::Start { model, target, target_item, combat_rules, glyphs } = match founding::start() {
        Ok(start) => start,
        Err(why) => { eprintln!("session: founding refused: {why}"); return 1; },
    };
    let smoking = std::env::var_os("PAREDROS_SESSION_SMOKE").is_some();
    // A driven or smoke run takes its minutes in step, so a scenario reads the
    // same world every run; play takes them on a worker (case 1121).
    let mode = if options.driven || smoking { TickMode::InStep } else { TickMode::Worker };
    model.borrow_mut().start_rounds(Speed::X1, mode);
    let mut scene = SceneProducer::new(SceneModelSource::new(model.clone()));
    scene.set_render_scale(options.render_scale);
    let scene = Rc::new(RefCell::new(scene));
    let saves = std::env::var_os("PAREDROS_SESSION_SAVES")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("paredros-session"));
    let mut state = SessionApp {
        window_commands: Default::default(),
        model,
        scene,
        target,
        target_item,
        project_target: None,
        project_lots: Default::default(),
        stock_selection: None,
        combat_rules,
        direction: Direction::Right,
        charging: false,
        latched: [None; 4],
        glyphs,
        last_motion: Instant::now(),
        last_charge: Instant::now(),
        last_round: Instant::now(),
        queued: Vec::new(),
        status: vec!["Ready: aim with the arrows, then charge and strike.".into()],
        selected: None,
        published_error: None,
        save_path: saves.join("session.save"),
        saves: 0,
        loads: 0,
        closing: false,
    };
    let exit = Rc::new(Cell::new(0));
    let lanes = (
        (smoking && !options.driven).then(|| smoke::Lane::new(saves, exit.clone())),
        options.driven.then(|| {
            probe::lane(
                options.scenario,
                options.receipt,
                options.capture,
                exit.clone(),
                options.frames,
            )
        }),
    );
    // The smoke lane first and the driven lane second, the order the two
    // `after_frame` calls were written in. They are mutually exclusive anyway.
    let host = Assembly::new(Session {
        profiling: std::env::var_os("EPONYM_PROFILE").is_some(),
        last_presented: None,
    })
        .with_optional_lane(lanes.0)
        .with_optional_lane(lanes.1);
    let options = HostOptions {
        window_frame: cambium_genet_winit_host::WindowFrame::App,
        title: "Eponym \u{b7} Session".into(),
        initial_logical_size: options.size,
        ..Default::default()
    };
    if let Err(why) = host.run(options, move |_, commands, _| {
        state.window_commands = commands.clone();
        Init {
        state,
        logic: view::root as view::Logic,
        sheet: view::SHEET.clone(),
        fonts: Vec::new(),
        images: Vec::new(),
        }
    }) {
        eprintln!("session: event loop failed: {why}");
        return 1;
    }
    exit.get()
}
