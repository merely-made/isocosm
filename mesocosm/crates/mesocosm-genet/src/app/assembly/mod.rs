use super::{Host, HostConfig};
use crate::borrowed_section::{Presentation, SceneHandle, producer::SectionProducer};
use isomere::host::{
    Assembly, CloseDisposition, CloseRequest, Ctx, HostOptions, Init, KeyPress, Product, Runner,
};
use mesocosm_runtime::{Button, Pick, Pointed};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use winit::keyboard::{Key, NamedKey};

mod presentation;
mod probe;
#[cfg(test)]
mod tests;
mod view;

const LEAF: u64 = 0x4d45_534f;
const MAP: u64 = 0x4d45_4d50;

pub(super) struct State {
    host: Host,
    picture: SceneHandle,
    producer: Rc<RefCell<SectionProducer>>,
    error: Option<String>,
    notice: Option<String>,
    last_point: Option<Pick>,
    vitals: mesocosm_views::Vitals,
    insides: mesocosm_views::Insides,
    insides_shown: bool,
    insides_offered: bool,
    board: mesocosm_views::Board,
    question: mesocosm_views::Succession,
    dev: mesocosm_views::Dev,
    question_open: bool,
    can_watch: bool,
    watching: bool,
    tick_reading: u64,
    review_open: bool,
    committed: Option<super::reading::CommittedSubject>,
    source_lifetime: u64,
    presentation: presentation::Publication,
    frame_us: Vec<u64>,
    commands: isomere::host::WindowCommands,
    observations: String,
    map_key: Option<(cosmograph_host::world::NativeRevision, Option<u64>)>,
    minimap: Option<mesocosm_views::MinimapLeaf>,
    refreshed_revision: Option<u64>,
    refresh_required: bool,
}

impl State {
    fn new(config: HostConfig) -> Self {
        let picture = SceneHandle::default();
        let mut producer = SectionProducer::new(picture.clone());
        producer.set_render_scale(config.render_scale);
        let producer = Rc::new(RefCell::new(producer));
        Self {
            host: Host::new(config),
            picture,
            producer,
            error: None,
            notice: None,
            last_point: None,
            vitals: Default::default(),
            insides: Default::default(),
            insides_shown: false,
            insides_offered: false,
            board: Default::default(),
            question: empty_question(),
            dev: Default::default(),
            question_open: false,
            can_watch: false,
            watching: false,
            tick_reading: 0,
            review_open: false,
            committed: None,
            source_lifetime: 0,
            presentation: Default::default(),
            frame_us: Vec::new(),
            commands: Default::default(),
            observations: String::new(),
            map_key: None,
            minimap: None,
            refreshed_revision: None,
            refresh_required: true,
        }
    }

    fn refresh(&mut self) {
        let start = std::time::Instant::now();
        let host = &mut self.host;
        if let Err(why) = host.runtime.synchronize_view() {
            self.picture.clear();
            self.error = Some(why);
            self.refresh_required = true;
            return;
        }
        let current_native = host
            .runtime
            .world()
            .native_revision()
            .expect("synchronized world retains native authority");
        if self
            .committed
            .as_ref()
            .is_some_and(|old| !old.native.same_source(&current_native))
        {
            self.picture.revoke_source();
            self.source_lifetime = self
                .source_lifetime
                .checked_add(1)
                .expect("source lifetime overflow");
            host.inspection.selected = None;
            host.inspection.notice = "Selection expired: world source changed. J/L selects again.";
            host.continuation = super::continuation::Pane::default();
            host.pointer = super::pointer::Pointer::default();
            host.board_row = 0;
            host.follow = None;
            host.follow_lost = None;
            self.last_point = None;
        }
        host.refresh_continuation();
        let continuation_us = start.elapsed().as_micros();
        host.refresh_directing();
        let directing_us = start.elapsed().as_micros();
        let owner = host.runtime.world().share();
        let session = match owner.session() {
            Ok(session) => session,
            Err(why) => {
                self.error = Some(why);
                return;
            },
        };
        let native = owner
            .native_revision()
            .expect("read guard retains native authority");
        let revision = owner.revision().expect("read guard retains world revision");
        host.refresh_scene();
        host.update_follow(&session.sim);
        let scene_us = start.elapsed().as_micros();
        let r = &host.runtime;
        let sim = &session.sim;
        let committed =
            super::reading::CommittedSubject::capture(host, sim, native.clone(), revision);
        self.tick_reading = sim.state().tick;
        self.can_watch = r.current_loop_phase() == Some(mesocosm_runtime::continuation::LoopPhase::Running)
            && r.critter().is_some_and(|id| sim.state().population.get(id).is_some_and(|e| e.alive));
        self.watching = r.current_loop_phase() == Some(mesocosm_runtime::continuation::LoopPhase::Watching);
        self.review_open = r.review().is_some();
        let surfaces = mesocosm_views::held_surfaces(sim, r.interim().participant);
        let map_key = (native, r.critter());
        if self.map_key.as_ref() != Some(&map_key) {
            self.minimap = Some(match r.managed_lineage() {
                Some(line) => mesocosm_views::minimap::lineage_map(sim, r.critter(), &surfaces, line),
                None => mesocosm_views::minimap::disclosed_map(sim, r.critter(), &surfaces, Some(&r.view().sites)),
            });
            self.observations = r.local_observations();
            self.map_key = Some(map_key);
        }
        self.vitals = mesocosm_views::vitals_of_with_terms(
            &sim,
            r.critter(),
            30,
            r.fault().map(str::to_owned).or_else(|| host.round_notice(sim.state().tick)),
            Some(&r.trend()),
            r.terms(),
        );
        (self.vitals.round, self.vitals.par) = host.round_state(sim);
        self.vitals.regard = mesocosm_views::regard_words(sim, r.interim().participant);
        self.vitals.map_key = mesocosm_views::hold_legend_words(&surfaces,
            &|key| sim.state().lineages.get(key).map(|line| line.kingdom.clone()).unwrap_or_default());
        if sim.genesis().rules.daily.is_some() {
            let tiers = mesocosm_views::held_map::TIER_KEY;
            self.vitals.map_key = Some(self.vitals.map_key.take().map_or_else(|| tiers.into(), |s| format!("{tiers}. {s}")));
        }
        self.insides_offered = sim.genesis().rules.genome.is_some() && host.followed().is_some();
        let insides = host.config.insides.then(|| host.followed()).flatten()
            .and_then(|id| mesocosm_views::insides_of(sim, id));
        self.insides_shown = insides.is_some();
        self.insides = insides.unwrap_or_default();
        self.board = r
            .review()
            .map(|review| crate::review::board_of(review, r.proposed(), &r.trend(), host.board_row))
            .unwrap_or_default();
        let question = host
            .continuation_reading()
            .or_else(|| host.directing_reading())
            .or_else(|| {
                r.checkpoint()
                    .filter(|_| r.review().is_none())
                    .and_then(|_| r.loop_reading().ok())
                    .and_then(|reading| crate::succession::ordinary_of_at(&sim, &reading, host.board_row))
            });
        self.question_open = question.is_some();
        self.question = question.unwrap_or_else(empty_question);
        if let Some(dev) = host.dev_reading(sim, committed.inspection.clone()) {
            self.dev = dev;
        }
        let readings_us = start.elapsed().as_micros();
        let half = crate::section::half_height_or_default(host.config.slab_half_height);
        let drawn = host.foreground_scene();
        let at = host.follow_at();
        self.error = None;
        if let Some(scene) = drawn.as_ref().or(host.scene.as_ref()) {
            if host.runtime.spatial().driver.is_some()
                && host
                    .runtime
                    .critter()
                    .is_some_and(|id| !scene.bodies.iter().any(|b| b.id == id))
            {
                self.error = Some(host.runtime.played().as_ref().and_then(|e| e.journey.as_ref()).map_or_else(
                    || "This body has no supported standing place here. The terrain remains visible.".into(),
                    |j| format!("Traveling from site {} to site {}, arriving at tick {}.", j.from, j.to, j.arrives)));
            }
            let presentation = Presentation {
                mode: host.config.camera,
                depth: host.config.view_depth,
                forward: host.config.camera.forward(),
                centre: host.view_centre(scene, at, half),
                half_height: half,
                bodies: host.config.body_mode,
                budget: host.config.body_budget,
                light: host.config.body_light,
                sky: crate::section::shadowed(
                    host.config.sun.block(&sim.genesis().rules, self.tick_reading),
                    host.config.shadows,
                ),
                ambient_occlusion: host.config.ambient_occlusion,
                terrain: host.config.terrain_style,
                terrain_y: at[1] as f32,
                focus: host.config.dev.then(|| host.followed()).flatten(),
                followed: host.followed(),
                light_step: host.config.light_step,
                body_display: host.config.body_display,
                selection: committed.selection,
                looking: host.looking(),
            };
            if let Err(why) = self
                .picture
                .present(scene, committed.revision, presentation)
            {
                self.error = Some(why);
            }
        } else {
            self.picture.clear();
            if host.runtime.spatial().driver.is_some() {
                self.error =
                    Some("This body has no current physical placement in the view.".into());
            }
        }
        self.refreshed_revision = Some(committed.revision);
        self.committed = Some(committed);
        self.refresh_required = false;
        if std::env::var_os("MESOCOSM_PROFILE_ACTIVE").is_some_and(|value| value == "1") {
            eprintln!(
                "[mesocosm-view] scene={}us continuation={}us directing={}us readings={}us picture={}us",
                scene_us - directing_us,
                continuation_us,
                directing_us - continuation_us,
                readings_us - scene_us,
                start.elapsed().as_micros() - readings_us
            );
        }
    }

    fn frame_step(&mut self) -> bool {
        let before = std::time::Instant::now();
        let pumping = self.host.pump.is_some();
        self.host.advance();
        self.host.note_outcomes();
        let revision = self.host.runtime.revision().ok();
        let native = self.host.runtime.world().native_revision().ok();
        let same_native = native
            .as_ref()
            .zip(self.committed.as_ref())
            .is_some_and(|(native, committed)| *native == committed.native);
        let held = self.host.runtime.checkpoint().is_some() || self.host.runtime.review().is_some();
        let refresh = self.refresh_required
            || !held
            || pumping
            || self.host.pump.is_some()
            || revision.is_none()
            || revision != self.refreshed_revision
            || !same_native
            || self.host.foreground_became_ready();
        if refresh {
            self.refresh();
        }
        if self.frame_us.len() < 10000 {
            self.frame_us.push(before.elapsed().as_micros() as u64);
        }
        refresh
    }

    fn presented(&mut self) {
        self.adopt_presentation();
    }

    fn press(&mut self, key: &Key) {
        if self.host.time_key(key) || self.host.try_continuation_key(key) || self.host.try_directing_key(key) {
            self.refresh();
            return;
        }
        if matches!(key, Key::Named(NamedKey::Escape)) && !self.host.directing_open() {
            self.commands.close();
            return;
        }
        if self.host.try_camera_key(key) {
            self.refresh();
            return;
        }
        let followed = self.host.followed();
        if !matches!(
            key,
            Key::Named(
                NamedKey::ArrowLeft
                    | NamedKey::ArrowRight
                    | NamedKey::ArrowUp
                    | NamedKey::ArrowDown
            )
        ) && self.host.inspection.key(
            key,
            self.host.config.dev,
            followed,
            |id, current, backwards| {
                self.producer
                    .borrow_mut()
                    .select_part(id, current, backwards)
            },
            |selection| self.producer.borrow_mut().validate_selection(selection),
        ) {
            self.refresh();
            return;
        }
        let pan_step = crate::section::PAN_STEP
            * crate::section::half_height_or_default(self.host.config.slab_half_height)
            / crate::section::SLAB_HALF_HEIGHT;
        match key {
            Key::Named(NamedKey::PageUp) => self.host.pan.y += pan_step,
            Key::Named(NamedKey::PageDown) => self.host.pan.y -= pan_step,
            Key::Named(NamedKey::ArrowLeft) => self.host.pan.x -= pan_step,
            Key::Named(NamedKey::ArrowRight) => self.host.pan.x += pan_step,
            Key::Named(NamedKey::ArrowUp)
                if !self.host.continuation_open() && !self.host.directing_open() =>
            {
                self.host.pan.y += pan_step
            },
            Key::Named(NamedKey::ArrowDown)
                if !self.host.continuation_open() && !self.host.directing_open() =>
            {
                self.host.pan.y -= pan_step
            },
            _ => self.host.press_key(key),
        }
        self.refresh();
    }

    fn point(&mut self, event: cambium::PointerEvent) {
        if event.phase != cambium::PointerPhase::Down
            || self.host.runtime.checkpoint().is_some()
            || self.host.continuation_open()
        {
            return;
        }
        self.host.runtime.input_now();
        let button = match event.button {
            cambium::PointerButton::Primary => Button::Primary,
            cambium::PointerButton::Secondary => Button::Secondary,
            _ => return,
        };
        let result = self.producer.borrow_mut().pick_picture(
            (event.local.0 as f64, event.local.1 as f64),
            (event.size.0 as f64, event.size.1 as f64),
        );
        let result = result.and_then(|(pick, revision, site)| {
            let pick = match pick {
                Some(isometer::Pick::Body(body)) => Pick::Thing(body.address.subject.0),
                Some(isometer::Pick::Terrain(_)) => Pick::Place(site),
                None => return Ok(()),
            };
            let pointed = Pointed {
                pick,
                button,
                revision,
            };
            let target = match pick {
                Pick::Thing(id) => cosmograph_overlay::mesocosm::NudgeTarget::Thing(
                    cosmograph_overlay::EntityHandle(id),
                ),
                Pick::Place(id) => cosmograph_overlay::mesocosm::NudgeTarget::Place(
                    cosmograph_overlay::PlaceHandle(id),
                ),
                Pick::Nothing => return Ok(()),
            };
            if button == Button::Secondary {
                self.host.runtime.current(&pointed).map_err(|why| format!("{why:?}"))?;
                self.host.open_directing_in_view(target);
            } else {
                self.host.try_directing_key(&Key::Named(NamedKey::Escape));
                let context = self.host.input_context();
                let shown = self.presentation.accepted.as_ref()
                    .filter(|frame| self.picture.is_lifetime(frame.facts.lifetime))
                    .and_then(|frame| frame.facts.actions.as_ref())
                    .ok_or("The picture changed. Choose again.")?;
                if !self.host.runtime.point(shown, &pointed, &context)
                    .map_err(|why| format!("{why:?}"))? {
                    return Err("The selected action changed. Choose again.".into());
                }
            }
            self.last_point = Some(pick);
            Ok(())
        });
        if let Err(why) = result {
            self.notice = Some(why);
        } else {
            self.notice = None;
        }
        self.refresh();
    }
}

fn empty_question() -> mesocosm_views::Succession {
    mesocosm_views::Succession {
        headline: String::new(),
        facts: Vec::new(),
        stay: String::new(),
        take: None,
    }
}

struct WindowProduct;
impl Product for WindowProduct {
    type State = State;
    type Logic = view::Logic;
    type View = view::Child;
    type Producer = Rc<RefCell<SectionProducer>>;
    const LOG_PREFIX: &'static str = "mesocosm";
    fn viewport_keys(&self, _: &Ctx<'_, Self>, keys: &mut Vec<u64>) {
        keys.push(LEAF);
    }
    fn producer(&self, ctx: &Ctx<'_, Self>, _: u64) -> Option<Self::Producer> {
        Some(ctx.runner.state().producer.clone())
    }
    fn published_error(s: &State) -> Option<&str> {
        s.error.as_deref()
    }
    fn publish_error(s: &mut State, e: Option<String>) {
        s.error = e;
    }
    fn product_error(&self, ctx: &Ctx<'_, Self>) -> Option<String> {
        ctx.runner.state().picture.last_error()
    }
    fn frame(&mut self, ctx: &mut Ctx<'_, Self>) -> bool {
        let refresh = ctx.runner.update_deferred(State::frame_step);
        if refresh {
            ctx.runner.update(|_| {});
        }
        let minimap = ctx.runner.update_deferred(|s| s.minimap.take());
        if let Some(minimap) = minimap {
            ctx.leaves.insert(MAP, Box::new(minimap));
        }
        true
    }
    fn prepare_presentation(
        &mut self,
        ctx: &Ctx<'_, Self>,
        proposed: cambium_rootstock::PresentedFrame,
    ) -> Option<cambium_rootstock::PreparedPresentationObserver> {
        Some(ctx.runner.state().prepare_publication(proposed))
    }
    fn after_frame(&mut self, ctx: &mut Ctx<'_, Self>) {
        ctx.runner.update_deferred(State::presented);
    }
    fn key(
        &mut self,
        runner: &mut Runner<State, view::Logic, view::Child>,
        press: &KeyPress,
    ) -> bool {
        if press.repeat {
            use cambium_genet_winit_host::{Key as K, NamedKey as N};
            let host = &runner.state().host;
            let pan = matches!(press.key, K::Named(N::ArrowLeft | N::ArrowRight | N::PageUp | N::PageDown))
                || (press.modifiers.shift && matches!(press.key,K::Named(N::ArrowUp | N::ArrowDown)))
                || (matches!(press.key, K::Named(N::ArrowUp | N::ArrowDown))
                    && !host.continuation_open()
                    && !host.directing_open());
            if !pan {
                return true;
            }
        }
        let key = match &press.key {
            cambium_genet_winit_host::Key::Character(c) => Key::Character(c.clone().into()),
            cambium_genet_winit_host::Key::Named(n) => {
                use cambium_genet_winit_host::NamedKey as N;
                Key::Named(match n {
                    N::Space => NamedKey::Space,
                    N::Enter => NamedKey::Enter,
                    N::Tab => NamedKey::Tab,
                    N::Escape => NamedKey::Escape,
                    N::PageUp => NamedKey::PageUp,
                    N::PageDown => NamedKey::PageDown,
                    N::ArrowUp if press.modifiers.shift => NamedKey::PageUp,
                    N::ArrowDown if press.modifiers.shift => NamedKey::PageDown,
                    N::ArrowUp => NamedKey::ArrowUp,
                    N::ArrowDown => NamedKey::ArrowDown,
                    N::ArrowLeft => NamedKey::ArrowLeft,
                    N::ArrowRight => NamedKey::ArrowRight,
                    _ => return false,
                })
            },
            _ => return false,
        };
        presentation::profile_camera_key(&key, "received");
        runner.update(|s| s.press(&key));
        presentation::profile_camera_key(&key, "handled");
        true
    }
    fn close_request(&mut self, _: &mut Ctx<'_, Self>, _: CloseRequest) -> CloseDisposition {
        CloseDisposition::KeepVisible
    }
}

pub(super) fn run(config: HostConfig) -> i32 {
    let frames = config.frames;
    let capture = config.capture.clone();
    let receipt = config.receipt.clone();
    let options = HostOptions {
        window_frame: cambium_genet_winit_host::WindowFrame::App,
        title: if config.bench_world {
            "Mesocosm · Bench world"
        } else {
            "Mesocosm"
        }
        .into(),
        initial_logical_size: (config.width as f64, config.height as f64),
        ..Default::default()
    };
    let mut state = State::new(config);
    state.refresh();
    let scenario = state.host.scenario.take();
    let exit = Rc::new(Cell::new(0));
    let lane = mandrake::Lane::new(probe::Probe, scenario, receipt, capture, exit.clone())
        .with_frame_limit(frames);
    if let Err(why) =
        Assembly::new(WindowProduct)
            .with_lane(lane)
            .run(options, move |_, commands, _| {
                state.commands = commands.clone();
                Init {
                    state,
                    logic: view::root as view::Logic,
                    sheet: view::sheet(),
                    fonts: Vec::new(),
                    images: Vec::new(),
                }
            })
    {
        eprintln!("mesocosm: {why}");
        return 1;
    }
    exit.get()
}
