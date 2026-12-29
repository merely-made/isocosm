use std::cell::Ref;

use cosmograph::directing::interim::{Ending, Handover, Happening, Interim, OnCollapse, Pace, Start};
use cosmograph::directing::readings::{Mode, View};
use cosmograph::schema::{Entity, Id, Tick};
use cosmograph::simulation::{Genesis, Simulation};
use cosmograph::{Execution, Session};
use cosmograph_host::drive::{Button, Context, Driver, InputRefusal, Pacing, Pick, Pointed, Press, Product};
use cosmograph_host::world::World;
use cosmograph_overlay::mesocosm::{MesocosmIntent, MesocosmIntentEnvelope};
use serde::{Deserialize, Serialize};

use crate::glyphs::{GlyphReading, GlyphRules};
use crate::readings::{FlowWindows, Trend};
use crate::review::{Authored, Proposed, Review};
use crate::succession::Checkpoint;

pub mod placing;
pub mod author_spread;
pub mod graft;
pub mod ecology;
mod founding;
pub use founding::LineageStart;
pub(crate) mod translate;
pub mod keymap;
mod pointing;
pub use pointing::PointOffers;
mod loop_state;
mod background;
mod passing;
pub use passing::{Need, Passing, Stops};
pub(crate) mod foreground;
pub(crate) mod frame;
pub use translate::Refusal;

pub const DEFAULT_MAX_STEPS_PER_ADVANCE: u64 = cosmograph_host::drive::DEFAULT_MAX_STEPS;

pub const MODE: &str = "mesocosm";

pub type Envelope = MesocosmIntentEnvelope;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Founded {
    pub genesis: Genesis,
    pub start: Start,
    pub mode: Mode,
    pub pace: Pace,
    pub on_collapse: OnCollapse,
}

impl Founded {
    pub fn starter(seed: u64) -> Result<Self, String> {
        Self::of(cosmograph::Founding::starter(seed))
    }

    pub fn of(draft: cosmograph::Founding) -> Result<Self, String> {
        let rules = crate::world_rules::WorldRules::generated();
        Self::configured(draft, rules, true, 7, 100)
    }

    pub fn configured(
        draft: cosmograph::Founding,
        mut rules: crate::world_rules::WorldRules,
        whole_site: bool,
        hour: u32,
        soil: u64,
    ) -> Result<Self, String> {
        if hour >= 24 || soil == 0 {
            return Err("Choose an hour from 0 to 23 and a positive soil percentage.".into());
        }
        rules.dormancy = draft.dormancy.is_some();
        rules.limits = draft.limits.is_some();
        rules.rot = draft.rot.is_some();
        rules.inherit = draft.inherit;
        rules.spoilage = draft.spoilage.is_some();
        rules.repertoire = draft.repertoire.is_some();
        rules.categories = draft.categories.is_some();
        rules.guard = draft.guard.is_some();
        rules.mutualism = draft.mutualism.is_some();
        rules.detritus = draft.detritus.is_some();
        rules.nutrients = draft.nutrients.is_some();
        let mut genesis = draft.generate()?;
        if draft.played.is_some() && genesis.founding.as_ref().is_some_and(|f| f.played.is_some()) {
            rules.apply(&mut genesis)?;
            if let Some(directing) = &mut genesis.rules.directing {
                directing.travel_through_decision = true;
                if !rules.learning { directing.learning = None; }
                if !rules.drift { directing.drift = false; }
                if !rules.draft { directing.draft = None; }
                if !rules.sheet { directing.sheet = false; }
            }
        }
        if genesis.rules.spatial_templates.is_some() {
            if whole_site {
                use cosmograph::spatial::embodiment;
                embodiment::declare_site(&mut genesis)?;
                if draft.played.is_some() && let Some(t) = &mut genesis.rules.spatial_templates
                    && t.version == embodiment::BANDS {
                    t.version = embodiment::RETRY_STANDS;
                }
            } else {
                cosmograph::spatial::embodiment::declare(&mut genesis)?;
            }
        }
        genesis.rules.sun.get_or_insert_with(Default::default).start_hour = hour;
        if soil != 100 {
            for site in genesis.sites.values_mut() {
                if let Some(stock) = site.accounts.get_mut("world:soil") {
                    *stock = (u128::from(*stock) * u128::from(soil) / 100)
                        .try_into().map_err(|_| "Starting soil exceeds the world's capacity.")?;
                }
            }
        }
        Ok(Self::from_genesis(genesis))
    }

    fn from_genesis(genesis: Genesis) -> Self {
        Self {
            genesis,
            start: Start::default(),
            mode: Mode::Creative,
            pace: Pace { round: 1, scoring: 6 },
            on_collapse: OnCollapse::Stay,
        }
    }

    pub fn generated(seed: u64, population: u64) -> Result<Self, String> {
        Self::generated_with_affinity(seed, population, None)
    }
    pub fn generated_with_affinity(seed: u64, population: u64,
        affinity: Option<cosmograph::rules::Affinity>) -> Result<Self, String> {
        let grid = cosmograph::map::Grid::drawn_region(seed, 3, 2)?;
        let genesis = cosmograph::Founding {
            seed,
            affinity,
            population,
            sites: grid.width * grid.height,
            map: Some(cosmograph::map::Layout::Grid(grid)),
            ecology: true,
            bodies: Some(cosmograph::bodied::Bodies {
                rest: true,
                ..Default::default()
            }),
            place_memory: Some(Default::default()),
            played: Some(cosmograph::directing::Played {
                lineage: 1,
                region_sites: 2,
            }),
            ..Default::default()
        }
        .generate()?;
        Ok(Self::from_genesis(genesis))
    }
}

#[derive(Clone, Debug)]
pub struct Loop {
    pub participant: Id,
    pub mode: Mode,
    pub pace: Pace,
    pub on_collapse: OnCollapse,
    pub handover: Handover,
    pub habitable_at: Tick,
    pub ending: Ending,
}

impl Loop {
    fn split(interim: Interim) -> (Session, Self) {
        let Interim { session, participant, mode, pace, on_collapse, handover, habitable_at, ending } = interim;
        (session, Self { participant, mode, pace, on_collapse, handover, habitable_at, ending })
    }
}

pub(crate) struct Mesocosm {
    pub(crate) lp: Loop,
    pub(crate) founded: Founded,
    pub(crate) checkpoint: Option<Checkpoint>,
    pub(crate) review: Option<Review>,
    pub(crate) authored: Option<Authored>,
    pub(crate) terms: mesocosm_phenotype::TermTable,
    pub(crate) proposed: Vec<Proposed>,
    pub(crate) happenings: Vec<Happening>,
    pub(crate) windows: FlowWindows,
    pub(crate) glyphs: Option<GlyphReading>,
    pub(crate) dev_intents: u64,
    pub(crate) fault: Option<String>,
    pub(crate) spatial: crate::spatial::Game,
    verified_question: Option<crate::continuation::VerifiedQuestion>,
    geometry: crate::spatial::GeometryCache,
    foreground: foreground::Foreground,
    physical_revision: u64,
    passage: passing::Passage,
    background: bool,
    pending: Option<background::Pending>,
}

pub(crate) fn session(world: &World) -> Ref<'_, Session> {
    world.session().expect("the world is borrowed only between transactions")
}

pub(crate) fn commit<T>(world: &World, admit: impl FnOnce(&mut Session) -> Result<T, Refusal>)
    -> Result<T, Refusal> {
    let before = world.cut().map_err(Refusal::Sim)?;
    let mut refused = None;
    world.product(before, |session| admit(session).map_err(|refusal| { refused = Some(refusal); String::new() }))
        .map_err(|why| refused.unwrap_or(Refusal::Sim(why)))
}

impl Mesocosm {
    fn held(&self) -> bool {
        self.checkpoint.is_some() || self.spatial.continuation.as_ref()
            .is_some_and(|saved| matches!(saved.phase,
                crate::continuation::LoopPhase::NewWorldRequested | crate::continuation::LoopPhase::WorldEnded))
    }

    pub(crate) fn critter(&self, world: &World) -> Option<Id> { session(world).sim.plays(self.lp.participant) }

    fn round(&mut self, world: &World) -> Result<(), String> {
        if frame::FRAME_TIER { self.frame_attention(world); }
        if self.background { return self.begin_round(world); }
        let _span = crate::profile::Span::new("round.total");
        self.sync_loop(world);
        let participant = self.lp.participant;
        let mut game = self.spatial.clone();
        let minute = self.foreground.cached(&world.native_revision()?, participant);
        let first = match minute.as_deref() {
            Some(minute) => Some((minute, world.cut()?)),
            None => None,
        };
        let round =
            crate::profile::measure("round.transaction", || world.product_current(|session|
                crate::continuation::round::advance_with_flows_cached(
                    session, &mut game, participant, &mut self.geometry, first)
                    .map_err(|why| format!("{why:?}"))));
        match round {
            Ok((_, flows, verified)) => self.finish_round(world, game, flows, verified),
            Err(why) => self.refused(world, why),
        }
    }

    fn finish_round(&mut self, world: &World, game: crate::spatial::Game,
        flows: Vec<cosmograph::flows::Flow>, verified: Option<crate::continuation::VerifiedQuestion>) -> Result<(), String> {
        self.spatial = game;
        self.verified_question = verified;
        if let Err(why) = self.restore_loop(world) { self.fault = Some(why.clone()); return Err(why); }
        if let Some(glyphs) = &mut self.glyphs { glyphs.absorb(&session(world), &flows); }
        if self.spatial.driver.is_none() && self.spatial.members.is_empty()
            && self.spatial.sight.is_none() { self.place_members(world); }
        self.sync_loop(world);
        Ok(())
    }

    fn refused(&mut self, world: &World, why: String) -> Result<(), String> {
        self.fault = Some(why.clone());
        self.sync_loop(world);
        Err(why)
    }
}

impl Product for Mesocosm {
    type Envelope = Envelope;
    type Refusal = Refusal;
    fn apply(&mut self, world: &World, envelope: &Envelope) -> Result<String, Refusal> { self.apply_envelope(world, envelope) }
    fn held(&self, _: &World) -> bool { self.held() }
    fn answers(&self, _: &World, envelope: &Envelope) -> bool {
        self.checkpoint.as_ref().is_some_and(|c| c.answers(envelope))
    }
    fn round(&mut self, world: &World) -> Result<(), String> { self.round(world) }
    fn press(&self, world: &World, press: &Press, context: &Context) -> Option<Envelope> {
        self.keyed(world, press, context).map(|intent| self.envelope(world, intent))
    }
    fn point(&self, world: &World, pick: Pick, button: Button, _: &Context) -> Option<Envelope> {
        self.pointed(world, pick, button).map(|intent| self.envelope(world, intent))
    }
}

pub struct Runtime {
    driver: Driver<Mesocosm>,
    seen: Option<u64>,
    published_phase: Option<crate::continuation::LoopPhase>,
    banked_us: u64,
}

impl Runtime {
    pub fn generated(seed: u64, population: u64, ticks_per_second: u32) -> Result<Self, String> {
        Self::new(Founded::generated(seed, population)?, ticks_per_second)
    }
    pub fn generated_with_affinity(seed: u64, population: u64, ticks_per_second: u32,
        affinity: Option<cosmograph::rules::Affinity>) -> Result<Self, String> {
        Self::new(Founded::generated_with_affinity(seed, population, affinity)?, ticks_per_second)
    }

    fn over(interim: Interim, founded: Founded, ticks_per_second: u32) -> Self {
        let (session, lp) = Loop::split(interim);
        let world = World::new(session);
        Self::over_world(world, lp, founded, ticks_per_second)
    }

    fn over_world(world: World, lp: Loop, founded: Founded, ticks_per_second: u32) -> Self {
        let product = Mesocosm {
            lp,
            founded,
            checkpoint: None,
            review: None,
            authored: None,
            terms: Default::default(),
            proposed: Vec::new(),
            happenings: Vec::new(),
            windows: FlowWindows::new(),
            glyphs: None,
            dev_intents: 0,
            fault: None,
            spatial: crate::spatial::Game::default(),
            verified_question: None,
            geometry: crate::spatial::GeometryCache::default(),
            foreground: foreground::Foreground::default(),
            physical_revision: 0,
            passage: Default::default(),
            background: false,
            pending: None,
        };
        let driver = Driver::new(&world, product, Pacing::Clock { ticks_per_second });
        let mut runtime = Self { driver, seen: None, published_phase: None, banked_us: 0 };
        runtime.publish();
        runtime
    }

    pub fn world(&self) -> &World { self.driver.world() }

    fn product(&self) -> &Mesocosm { self.driver.product() }

    pub(crate) fn with_product<T>(&mut self, change: impl FnOnce(&mut Mesocosm, &World) -> T) -> T {
        self.refresh();
        let world = self.driver.world().share();
        let product = self.driver.product_mut();
        product.physical_revision = product.physical_revision.wrapping_add(1);
        let out = change(product, &world);
        self.publish();
        out
    }

    fn publish(&mut self) {
        let _span = crate::profile::Span::new("publish.total");
        self.seen = None;
        self.published_phase = None;
        let world = self.driver.world().share();
        let queued = self.driver.queued().cloned().collect();
        let game = crate::profile::measure("publish.loop_game", || self.driver.product().loop_game(&world, queued));
        if let Ok(bytes) = crate::profile::measure("publish.json", || serde_json::to_vec(&game)) {
            if crate::profile::measure("publish.section", || world.put_section(MODE, bytes)).is_ok() {
                self.seen = world.revision().ok();
                self.published_phase = game.continuation.as_ref().map(|saved| saved.phase);
            }
        }
    }

    fn refresh(&mut self) {
        let world = self.driver.world().share();
        if let Ok(now) = world.revision()
            && (self.seen == Some(now) || self.product().pending.as_ref().is_some_and(|p| p.staged == now))
        { return; }
        self.seen = None;
        self.published_phase = None;
        let Ok(Some(bytes)) = world.section(MODE) else { return };
        let Ok(game) = serde_json::from_slice::<crate::spatial::Game>(&bytes) else { return };
        let product = self.driver.product_mut();
        if product.pending.is_some() {
            let mut current = product.spatial.clone();
            if let (Some(local), Some(published)) = (&mut current.continuation, &game.continuation) {
                local.queued.clone_from(&published.queued);
            }
            if current != game {
                product.physical_revision = product.physical_revision.wrapping_add(1);
            }
        }
        product.spatial = game;
        if let Err(why) = product.restore_loop(&world) {
            product.fault = Some(why.clone());
            self.driver.restore_fault(Some(why));
            return;
        }
        self.seen = world.revision().ok();
        self.published_phase = self.product().spatial.continuation.as_ref().map(|saved| saved.phase);
    }

    pub fn with_max_steps(mut self, max_steps: u64) -> Self {
        self.driver.set_max_steps(max_steps);
        self
    }

    pub fn set_spatial(&mut self, placements: &[crate::spatial::Placement]) -> Result<(), String> {
        self.with_product(|product, world| {
            product.spatial.replace(&session(world).sim, placements)?;
            product.sync_loop(world);
            Ok(())
        })
    }

    pub fn setup_spatial(&mut self, setup: &crate::spatial::Setup) -> Result<(), String> {
        self.with_product(|product, world| {
            product.spatial.setup(&session(world), setup)?;
            product.sync_loop(world);
            Ok(())
        })
    }

    pub fn spatial(&self) -> &crate::spatial::Game { &self.product().spatial }

    pub fn queue(&mut self, envelope: Envelope) { self.input_now(); self.driver.queue(envelope); }

    pub fn queued_len(&self) -> usize { self.driver.queued_len() }

    pub fn press(&mut self, press: &Press, context: &Context) -> Result<bool, InputRefusal> {
        self.refresh();
        self.input_now();
        self.driver.press(press, context)
    }
    pub fn keyed(&self, press: &Press, context: &Context) -> Option<MesocosmIntent> {
        self.product().keyed(self.driver.world(), press, context)
    }
    pub fn current(&self, pointed: &Pointed) -> Result<Pick, InputRefusal> { self.driver.current(pointed) }
    pub fn offer(&mut self, intent: MesocosmIntent) -> Result<(), InputRefusal> {
        self.refresh();
        self.input_now();
        let envelope = self.envelope(intent);
        self.driver.offer(envelope)
    }
    pub fn envelope(&self, intent: MesocosmIntent) -> Envelope { self.product().envelope(self.driver.world(), intent) }
    pub fn revision(&self) -> Result<u64, String> { self.driver.world().revision() }
    pub fn set_max_backlog(&mut self, max_backlog: usize) { self.driver.set_max_backlog(max_backlog); }

    pub fn attach_foreground(&mut self) {
        if frame::FRAME_TIER { self.with_product(|product, world| product.frame_attention(world)); }
    }

    pub fn advance(&mut self, elapsed_us: u64) -> u64 {
        let _span = crate::profile::Span::new("advance.total");
        let product = self.driver.product_mut();
        product.passage.recent_us = product.passage.recent_us.saturating_sub(elapsed_us);
        if let Some(taken) = self.advance_pending(elapsed_us) { return taken; }
        let elapsed_us = elapsed_us.saturating_add(std::mem::take(&mut self.banked_us));
        if self.driver.product().held()
            && self.driver.queued_len() == 0
            && self.seen.is_some_and(|seen| self.driver.world().revision().is_ok_and(|now| now == seen))
        {
            return 0;
        }
        self.refresh();
        let queued = self.driver.queued_len();
        let taken = self.driver.advance(elapsed_us);
        if (self.product().pending.is_none() && taken > 0) || queued != self.driver.queued_len() || self.fault().is_some() {
            self.publish();
        }
        if self.driver.product().pending.is_some() { taken.saturating_sub(1) } else { taken }
    }

    pub fn step(&mut self, steps: u64) -> u64 {
        self.refresh();
        let product = self.driver.product_mut();
        product.interrupt_span();
        product.pending = None;
        let background = std::mem::replace(&mut product.background, false);
        let taken = self.driver.step(steps);
        self.driver.product_mut().background = background;
        self.publish();
        taken
    }

    pub fn read_glyphs(&mut self, rules: GlyphRules) -> Result<(), String> {
        self.with_product(|product, world| {
            product.glyphs = Some(GlyphReading::new(rules, &session(world))?);
            Ok(())
        })
    }

    pub fn glyphs(&self) -> Option<&GlyphReading> { self.product().glyphs.as_ref() }

    pub fn checkpoint(&self) -> Option<&Checkpoint> { self.product().checkpoint.as_ref() }

    pub fn with_authored(mut self, authored: Authored) -> Result<Self, String> {
        self.with_product(|product, world| {
            authored.validate_world(&product.founded.genesis)?;
            product.terms = authored.terms().clone();
            product.authored = Some(authored);
            product.sync_loop(world);
            Ok::<_, String>(())
        })?;
        Ok(self)
    }

    pub fn terms(&self) -> &mesocosm_phenotype::TermTable { &self.product().terms }

    pub fn proposed(&self) -> &[Proposed] { &self.product().proposed }

    pub fn review(&self) -> Option<&Review> { self.product().review.as_ref() }

    pub fn happenings(&self) -> &[Happening] { &self.product().happenings }

    pub fn interim(&self) -> &Loop { &self.product().lp }

    pub fn session(&self) -> Ref<'_, Session> { session(self.driver.world()) }

    pub fn sim(&self) -> Ref<'_, Simulation> { Ref::map(self.session(), |session| &session.sim) }

    pub fn founded(&self) -> &Founded { &self.product().founded }

    pub fn participant(&self) -> Id { self.product().lp.participant }
    pub fn critter(&self) -> Option<Id> { self.product().critter(self.driver.world()) }

    pub fn played(&self) -> Option<Ref<'_, Entity>> {
        let critter = self.critter()?;
        Ref::filter_map(self.sim(), |sim| sim.state().population.get(critter)).ok()
    }

    pub fn view(&self) -> View {
        let lp = &self.product().lp;
        let session = self.session();
        if let Some(watched) = self.watched_critter() {
            let mut view = crate::continuation::watch_view(&session.sim, watched);
            if let Some(line) = self.product().spatial.continuation.as_ref().and_then(|c| c.managed.as_ref()) {
                view.things.retain(|id, _| session.sim.state().population.get(*id).is_some_and(|e| &e.lineage == line));
            }
            return view;
        }
        if let Some(site) = self.founding_site() {
            let line = self.product();
            let managed = line.spatial.continuation.as_ref().and_then(|c| c.managed.as_deref());
            return crate::continuation::home_view(&session.sim, site, managed);
        }
        if self.managed_lineage().is_some() {
            return crate::continuation::admission::visible(&session, self.spatial(),
                self.product().loop_access(self.driver.world())).unwrap_or_default();
        }
        let critter = session.sim.plays(lp.participant).unwrap_or(cosmograph::directing::PLACELESS);
        cosmograph::directing::readings::view(&session.sim, critter, lp.mode)
    }

    pub fn sighted_view(&self, site: &crate::perception::InSite,
        sight: &crate::perception::Sight) -> Result<View, String> {
        if self.critter() != Some(sight.observer) {
            return Err("sight observer is not the currently played critter".into());
        }
        let mode = if self.managed_lineage().is_some() { Mode::Survival } else { self.product().lp.mode };
        site.refine(&self.sim(), mode, sight)
    }

    pub fn physical_view(&self) -> Result<View, String> {
        let spatial = &self.product().spatial;
        spatial.version()?;
        let visible = self.view();
        if self.watched_critter().is_some() || self.product().lp.mode == Mode::Creative
            || !spatial.has_sight_source() { return Ok(visible); }
        let observer = self.critter().ok_or("marked sight requires the actual played observer")?;
        self.product().refine_sight(&self.sim(), observer, visible)
    }

    pub fn in_site(&self) -> Result<crate::perception::InSite, String> {
        let site = self.played().and_then(|e| e.resident_site())
            .ok_or("played critter has no resident site")?;
        let sim = self.sim();
        let at = self.critter().and_then(|id| self.spatial().members.get(&id));
        let window = at.map(|p| p.window.clone()).map(Ok).unwrap_or_else(|| placing::window(&sim))?;
        crate::perception::InSite::cached(&sim, site, &window, at.and_then(|p| p.places).unwrap_or_default())
    }

    pub fn windows(&self) -> &FlowWindows { &self.product().windows }

    pub fn trend(&self) -> Trend { self.product().windows.trend() }

    pub fn trace(&self) -> &[(Envelope, Result<String, Refusal>)] { self.driver.trace() }

    pub fn fault(&self) -> Option<&str> { self.driver.fault() }

    pub fn dev_intents(&self) -> u64 { self.product().dev_intents }

    pub fn tick(&self) -> u64 { self.sim().state().tick }

    pub fn state_hash(&self) -> u64 {
        self.world().cut().expect("the world is read between transactions").state_hash
    }
}

mod replay;
mod world_save;
pub use replay::{GameSave, Receipt, Replayed};

#[cfg(test)]
#[path = "runtime/held_advance_tests.rs"]
mod held_advance_tests;

#[cfg(test)]
#[path = "runtime/active_profile.rs"]
mod active_profile;

#[cfg(test)]
#[path = "runtime/verified_question_tests.rs"]
mod verified_question_tests;
