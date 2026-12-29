#[path = "adventure.rs"] mod adventure;
#[path = "authoring.rs"] mod authoring;
#[path = "ars_rule_editor.rs"] mod ars_rule_editor;
#[path = "book_browser.rs"] mod book_browser;
#[path = "journeys.rs"] mod journeys;
#[path = "knowledge.rs"] mod knowledge;
#[path = "overmap.rs"] mod overmap;
#[path = "map.rs"] pub mod map;
#[path = "story.rs"] pub(crate) mod story;
#[path = "table.rs"] mod table;
#[path = "edition_controls.rs"] pub(crate) mod edition_controls;
#[path = "board_hunks.rs"] pub(crate) mod board_hunks;
#[path = "encounter_board.rs"] mod encounter_board;
#[path = "encounter_roster.rs"] mod encounter_roster;
#[path = "table_seats.rs"] mod table_seats;
#[path = "sheets.rs"] mod sheets;
#[path = "sheets_pf2e.rs"] mod sheets_pf2e;
#[path = "sheets_ars.rs"] mod sheets_ars;

use std::collections::BTreeMap;

use chirograph::{
    CarrierNotice, EndpointDescriptor, IntentInvocation, IntentResult, ProjectionOffer,
    ProjectionRequest, ProjectionSnapshot, ResourceRequest, ResourceResponse,
};
use graphshell_endpoint::{
    IntentSink, PresentationSource, ProjectionCatalog, ProjectionNoticeSource, ProjectionSource,
};
use cosmograph_host::{
    binding::Binding,
    endpoint::disclosure::{self, Disclosure, Item, rejected},
    window::{Projection, Window},
    world::World,
};
use cosmograph_overlay::{
    AttentionChange, AttentionSet, Intent, ParticipantHandle, PlaceHandle, Seat, Tick,
    vtt::{Assertion, HookIntent, VttIntent, VttIntentEnvelope},
};
use crate::native::{joint_journey::{JourneyEnvelope, JourneyInput}, overmap::ViewSettings,
    pack::{PackEnvelope, PackInput}};

pub const MODE: &str = "vtt";
pub const MAP: &str = "vtt:map";
pub const TABLE: &str = "vtt:table";
pub const JOURNEYS: &str = "vtt:journeys";
pub const OVERMAP: &str = "vtt:overmap";
pub const KNOWLEDGE: &str = "vtt:knowledge";
pub const ADVENTURE: &str = "vtt:adventure";
pub const AUTHORING: &str = "vtt:authoring";
pub const SHEETS: &str = "vtt:sheets";
pub const STORY: &str = "vtt:story";
const SESSIONS: [(&str, &str); 9] = [(MAP, "Map"), (TABLE, "Table"), (JOURNEYS, "Journeys"),
    (OVERMAP, "Overmap"), (KNOWLEDGE, "Knowledge"),
    (ADVENTURE, "Adventures"), (AUTHORING, "World tools"),
    (SHEETS, "Characters"),
    (STORY, "Story")];

#[derive(Clone, Debug)]
pub(crate) enum Act {
    Submit(Vec<u8>),
    Send(VttIntent),
    Journey(JourneyInput),
    Pack(PackInput),
    Hook(HookIntent),
    Reshape { arc: cosmograph_overlay::EventHandle, goal: String },
    Roster(Option<u64>),
    Disclose { party: String, member: u64 },
    SelectParty(String),
    Overmap(Option<ViewSettings>),
    Quote(u8),
    EncounterRoster(encounter_roster::Edit),
    EditRules(ars_rule_editor::Edit),
    BrowseBook { key: String, section: Option<String> },
    Books(book_browser::Ask),
    KeepBookReference { key: String, section: String },
    Examine(Option<u64>),
    Assert,
    Ruleset(crate::ruleset::Action),
    Edition(edition_controls::Edit),
    Seat(crate::native::SeatAction),
    ViewAs(u64),
    Leave(u64),
    Map(map::Edit),
    Story(story::Edit),
    File(crate::portable::Edit),
    Tell { teller: u64, hearer: u64, topic: cosmograph::knowing::telling::Topic },
}

pub(crate) struct Built {
    pub items: Vec<Item>,
    pub acts: BTreeMap<(String, String), Act>,
    pub links: Vec<(String, String, &'static str)>,
}

impl Built {
    pub fn new() -> Self { Self { items: Vec::new(), acts: BTreeMap::new(), links: Vec::new() } }
    pub fn push(&mut self, item: Item, acts: Vec<Act>) {
        for (action, act) in item.actions.iter().zip(acts) {
            self.acts.insert((item.id.clone(), action.intent.0.clone()), act);
        }
        self.items.push(item);
    }
}

pub(crate) struct Cx<'a> {
    pub cut: Projection,
    pub party: Option<&'a str>,
    pub overmap: Option<&'a ViewSettings>,
    pub quote: Option<&'a str>,
    encounter_draft: Option<&'a encounter_roster::Draft>,
}

pub type PublishedTableReader = fn(&BTreeMap<String, Vec<u8>>) -> Result<Vec<Item>, String>;

pub struct VttEndpoint {
    pub(crate) desk: crate::portable::Desk,
    encounter_draft: Option<encounter_roster::Draft>,
    rules_draft: Option<ars_rule_editor::Draft>,
    book: Option<(String, Option<String>)>,
    pub(crate) world: World,
    pub(crate) window: Window,
    party: Option<String>,
    overmap: Option<ViewSettings>,
    quote: Option<String>,
    look: Option<map::Look>,
    ground_cache: std::cell::RefCell<Option<std::rc::Rc<map::Cached>>>,
    disclosures: BTreeMap<&'static str, Disclosure>,
    acts: BTreeMap<&'static str, BTreeMap<(String, String), Act>>,
    published: Option<PublishedTableReader>,
}

fn game(sections: &BTreeMap<String, Vec<u8>>) -> Vec<u8> { sections.get(MODE).cloned().unwrap_or_default() }

fn stand_again(session: &mut cosmograph::Session, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    stand_recorded(&mut cosmograph_host::world::Recorded::new(session), sections)
}

fn stand_recorded(session: &mut cosmograph_host::world::Recorded<'_>,
    sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let Some(game) = sections.get(MODE) else { return Ok(()) };
    let calibrated = crate::ruleset::State::read(sections)?.and_then(|state| state.cells_per_square);
    let next = crate::native::standing::restand_recorded(session, game.clone(), calibrated)?;
    if next != *game { sections.insert(MODE.into(), next); }
    Ok(())
}

impl VttEndpoint {
    fn binding() -> Binding {
        Binding { mode: MODE.into(), controls: SESSIONS.iter().map(|(_, label)| (*label).into()).collect(),
            view_defaults: Vec::new(), attention: AttentionSet::default() }
    }

    pub fn open(world: &World, participant: ParticipantHandle, seat: Seat) -> Result<Self, String> {
        let window = Window::attach(world, participant, seat, Self::binding())?;
        Ok(Self::with_window(world, window))
    }

    pub fn for_table(world: &World, participant: ParticipantHandle, seat: Seat) -> Result<Self, String> {
        let saved = world.read(|session| {
            session.sim.window_for(participant.0, MODE).map(|id| {
                let handle = cosmograph_overlay::WindowHandle(id.id());
                cosmograph_host::native_attention::restored(session, participant, handle, MODE)
                    .map(|attention| (handle, attention))
            }).transpose()
        })??;
        let Some((handle, attention)) = saved else { return Self::open(world, participant, seat); };
        let binding = Binding { attention, ..Self::binding() };
        let window = Window::restore(world, participant, seat, handle, binding)?;
        Ok(Self::with_window(world, window))
    }

    fn with_window(world: &World, window: Window) -> Self {
        Self { world: world.share(), window, party: None, overmap: None, quote: None, look: None, ground_cache: Default::default(), book: None, rules_draft: None, encounter_draft: None,
            disclosures: SESSIONS.iter().map(|(s, _)| (*s, Disclosure::new(s, world))).collect(), acts: BTreeMap::new(), published: None,
            desk: Default::default() }
    }

    pub fn move_character(&mut self, actor: u64, to: cosmograph_overlay::vtt::Cell) -> Result<(), String> {
        let paced = self.world.read_sections(|_, sections| Ok::<_, String>(
            crate::ruleset::State::read(sections)?.is_some_and(|state| state.encounter.is_some())
                && crate::ruleset::edition(sections)? == isocosm_system::pf2e::SYSTEM))??;
        if paced { return Err("initiative is running; spend an action with Stride on the table pages".into()); }
        self.act(Act::Send(VttIntent::Table(cosmograph_overlay::vtt::TableBatch { acts: vec![
            cosmograph_overlay::vtt::TableAct { actor: cosmograph_overlay::EntityHandle(actor),
                kind: cosmograph_overlay::vtt::TableActKind::Move { to } }] })), &[])?;
        for disclosure in self.disclosures.values_mut() { disclosure.accepted(); }
        Ok(())
    }

    pub fn world(&self) -> &World { &self.world }

    pub fn with_published_table(mut self, reader: PublishedTableReader) -> Self {
        self.published = Some(reader);
        self
    }

    pub fn notices(&mut self) -> Result<Vec<CarrierNotice>, String> {
        self.disclosures.values_mut().map(Disclosure::notice).collect()
    }
    pub fn party(&self) -> Option<&str> { self.party.as_deref() }
    pub fn examined(&self) -> Option<u64> { self.window.binding().attention.examined.map(|place| place.0) }

    pub(crate) fn read<T>(&self, read: impl FnOnce(&cosmograph::Session, &[u8]) -> Result<T, String>) -> Result<T, String> {
        self.world.read_sections(|session, sections| read(session, &game(sections)))?
    }

    fn build(&self, session: &str) -> Result<Built, String> {
        let cut = self.window.projection()?;
        self.read(|_, game| crate::native::seats::require_held(game, cut.access))?;
        let cx = Cx { cut, party: self.party.as_deref(),
            overmap: self.overmap.as_ref(), quote: self.quote.as_deref(), encounter_draft: self.encounter_draft.as_ref() };
        match session {
            TABLE => {
                let mut built = table::build(self, &cx)?;
                if let Some(read) = self.published {
                    built.items.extend(self.world.read_sections(|_, sections| read(sections))??);
                }
                Ok(built)
            }
            MAP => {
                let mut built = map::build(self, &cx)?;
                crate::portable::offer(self, &mut built)?;
                Ok(built)
            }
            JOURNEYS => journeys::build(self, &cx),
            OVERMAP => overmap::build(self, &cx),
            KNOWLEDGE => knowledge::build(self, &cx),
            ADVENTURE => adventure::build(self, &cx),
            AUTHORING => authoring::build(self, &cx),
            SHEETS => sheets::build(self, &cx),
            STORY => story::build(self, &cx),
            _ => Err("the request names a page this table does not have".into()),
        }
    }

    fn submit(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.submit_input(serde_json::from_slice(bytes).map_err(|error| error.to_string())?)
    }

    fn submit_input(&mut self, input: crate::native::Input) -> Result<(), String> {
        let access = self.window.projection()?.access;
        let before = self.window.cut()?;
        if let crate::native::Input::Play(envelope) = &input
            && matches!(&envelope.intent, Intent::Game(VttIntent::Time(_)))
        {
            return self.world.recorded_sections(before, |session, sections| {
                let next = crate::native::submit_table_time(session, sections, access, envelope)?;
                let mut updated = sections.clone();
                updated.insert(MODE.into(), next);
                crate::ruleset::settle(session, &mut updated)?;
                stand_recorded(session, &mut updated)?;
                Ok(((), updated))
            });
        }
        self.world.product_sections(before, |session, sections| {
            let (_, next) = crate::native::submit_game_input(session, sections, input, access)?;
            let mut sections = sections.clone();
            sections.insert(MODE.into(), next);
            crate::ruleset::settle(session, &mut sections)?;
            stand_again(session, &mut sections)?;
            Ok(((), sections))
        })
    }

    fn envelope<T: serde::Serialize>(&self, make: impl FnOnce(u64, u64) -> T) -> Result<Vec<u8>, String> {
        let access = self.window.projection()?.access;
        let tick = self.window.cut()?.tick;
        serde_json::to_vec(&make(access.participant.0, tick)).map_err(|e| e.to_string())
    }

    fn act(&mut self, act: Act, payload: &[u8]) -> Result<(), String> {
        if !matches!(act, Act::File(_)) {
            self.desk.notice = None;
        }
        match act {
            Act::EncounterRoster(edit) => encounter_roster::edit(self, edit),
            Act::Edition(edit) => self.act(Act::Ruleset(edit.resolve(payload)?), &[]),
            Act::Ruleset(action) => {
                let access = self.window.projection()?.access;
                let before = self.window.cut()?;
                self.world.product_sections(before, |session, sections| {
                    let mut next = sections.clone();
                    crate::ruleset::apply(session, &mut next, access, &action, payload)?;
                    stand_again(session, &mut next)?;
                    Ok(((), next))
                })?;
                if matches!(action, crate::ruleset::Action::StartEncounterAt { .. }
                    | crate::ruleset::Action::JoinEncounterAt { .. } | crate::ruleset::Action::EndEncounter) { self.encounter_draft = None; }
                Ok(())
            },
            Act::Submit(bytes) if bytes.is_empty() => {
                let input = chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                self.submit_input(input)
            },
            Act::Submit(bytes) => self.submit(&bytes),
            Act::Send(intent) => {
                let bytes = self.envelope(|participant, tick| VttIntentEnvelope {
                    participant: ParticipantHandle(participant), tick: Tick(tick), intent: Intent::Game(intent) })?;
                self.submit(&bytes)
            },
            Act::Journey(intent) => {
                let bytes = self.envelope(|participant, tick| JourneyEnvelope { participant, tick, intent })?;
                self.submit(&bytes)
            },
            Act::Pack(intent) => {
                let bytes = self.envelope(|participant, tick| PackEnvelope { participant, tick, intent })?;
                self.submit(&bytes)
            },
            Act::Hook(intent) => self.act(Act::Send(VttIntent::Hook(intent)), payload),
            Act::Reshape { arc, goal } => {
                let note: String = chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                self.act(Act::Send(VttIntent::Hook(HookIntent::ReshapeGoal { arc, goal, note })), payload)
            },
            Act::Seat(action) => {
                let revision = self.read(|_, game| Ok(crate::native::GameBindings::decode(game)?
                    .seats().map_or(0, |seats| seats.revision)))?;
                let bytes = serde_json::to_vec(&crate::native::SeatInput::new(revision, action))
                    .map_err(|e| e.to_string())?;
                self.submit(&bytes)
            },
            Act::Roster(player) => {
                let bytes = table::roster(self, player)?;
                self.submit(&bytes)
            },
            Act::Disclose { party, member } => {
                let participant = self.window.projection()?.access.participant.0;
                let input = self.world.read(|session|
                    crate::native::party::disclose_known(session, participant, party, member))??;
                self.act(Act::Send(VttIntent::Party(input)), payload)
            },
            Act::Map(edit) => map::act(self, edit, payload),
            Act::Story(edit) => story::act(self, edit, payload),
            Act::File(edit) => crate::portable::act(self, edit, payload),
            Act::SelectParty(party) => { self.party = Some(party); Ok(()) },
            Act::ViewAs(body) => self.window.view_as(Some(cosmograph_overlay::EntityHandle(body))),
            Act::Tell { teller, hearer, topic } => {
                let access = self.window.projection()?.access;
                let before = self.window.cut()?;
                self.world.product_sections(before, |session, sections| {
                    crate::native::current_access(session, access)?;
                    crate::native::seat_controls(session, access, teller)?;
                    session.command(cosmograph::Command::Know(cosmograph::knowing::Knowing::Tell {
                        teller, hearer, topic }))?;
                    Ok(((), sections.clone()))
                })
            },
            Act::Leave(body) => {
                let access = self.window.projection()?.access;
                let before = self.window.cut()?;
                self.world.product_sections(before, |session, sections| {
                    crate::native::current_access(session, access)?;
                    if !session.sim.plays_body(access.participant.0, body) {
                        return Err("a window puts down only a body its participant plays".into());
                    }
                    let mut game = crate::native::GameBindings::decode(sections.get(MODE).map_or(&[][..], Vec::as_slice))?;
                    crate::native::handoff::put_down(session, &mut game, access.participant.0, body)?;
                    let mut sections = sections.clone();
                    if let Some(kept) = sections.get_mut(MODE) { *kept = game.encode()?; }
                    Ok(((), sections))
                })?;
                if access.subject == Some(cosmograph_overlay::EntityHandle(body)) { self.window.view_as(None)?; }
                Ok(())
            },
            Act::Overmap(settings) => { self.overmap = settings; Ok(()) },
            Act::EditRules(edit) => ars_rule_editor::edit(self, edit),
            Act::BrowseBook { key, section } => {
                self.book = Some((key, section));
                Ok(())
            }
            Act::KeepBookReference { key, section } => book_browser::keep(self, &key, &section),
            Act::Books(ask) => book_browser::ask(self, ask, payload),
            Act::Quote(kind) => { self.quote = Some(authoring::quote(self, kind, payload)?); Ok(()) },
            Act::Assert => {
                let access = self.window.projection()?.access;
                if access.seat != Seat::Dm {
                    return Err("table assertions require the GM seat".into());
                }
                self.read(|_, game| crate::native::seats::require_held(game, access))?;
                let assertions: Vec<Assertion> = chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                let before = self.window.cut()?;
                self.world.product_sections(before, |session, sections| {
                    crate::native::unforged(session, |session| {
                        crate::native::submit_contract_assertions(session, &assertions)
                            .map_err(|e| e.to_string())
                    })?;
                    let mut next = sections.clone();
                    stand_again(session, &mut next)?;
                    Ok(((), next))
                })
            },
            Act::Examine(site) => {
                if site.is_some_and(|site| !self.window.projection().is_ok_and(|cut| cut.visible.sites.contains(&site))) {
                    return Err("region is outside the seat cut".into());
                }
                let change = site.map_or(AttentionChange::StopExamining, |site| AttentionChange::Examine(PlaceHandle(site)));
                let request = self.window.window_attention_request(change)?;
                self.window.apply_attention(request)
            },
        }
    }
}

impl ProjectionCatalog for VttEndpoint {
    fn describe(&self) -> EndpointDescriptor {
        EndpointDescriptor { label: "Isocosm".into(), projections: SESSIONS.iter()
            .map(|(session, label)| ProjectionOffer { label: (*label).into(), request: disclosure::request(session) })
            .collect() }
    }
}

impl ProjectionSource for VttEndpoint {
    type Error = String;

    fn snapshot(&mut self, request: ProjectionRequest) -> Result<ProjectionSnapshot, Self::Error> {
        let (&session, _) = self.disclosures.get_key_value(request.session.0.as_str())
            .ok_or("the request names a page this table does not have")?;
        let built = self.build(session)?;
        self.acts.insert(session, built.acts);
        let adapter = format!("isocosm-native.{session}");
        let disclosure = self.disclosures.get_mut(session).expect("known session");
        let snapshot = disclosure.snapshot(request, &adapter, &built.items, &built.links)?;
        disclosure.retain_snapshot_resources(&snapshot);
        Ok(snapshot)
    }
}

impl PresentationSource for VttEndpoint {
    type Error = String;

    fn resource(&mut self, request: ResourceRequest) -> Result<ResourceResponse, Self::Error> {
        self.disclosures.get(request.session.0.as_str()).ok_or("resource names an unknown VTT session")?
            .resource(request)
    }
}

impl IntentSink for VttEndpoint {
    type Error = String;

    fn invoke(&mut self, intent: IntentInvocation) -> Result<IntentResult, Self::Error> {
        let (&session, _) = self.disclosures.get_key_value(intent.session.0.as_str())
            .ok_or("intent names an unknown VTT session")?;
        let disclosure = self.disclosures.get_mut(session).expect("known session");
        let source = match disclosure.admit(&intent)? {
            Ok(source) => source,
            Err(IntentResult::Stale { .. }) if (session == MAP || session == STORY) && intent.target.0 == 0 => {
                let current = self.build(session)?;
                self.acts.insert(session, current.acts);
                if session == MAP { map::HEAD } else { story::HEAD }.to_owned()
            },
            Err(refused) => return Ok(refused),
        };
        let Some(act) = self.acts.get(session).and_then(|acts| acts.get(&(source.clone(), intent.intent.clone()))).cloned()
        else { return Ok(rejected("unknown VTT endpoint intent")) };
        if matches!(act, Act::Edition(edition_controls::Edit::Cast { .. })
            | Act::Ruleset(crate::ruleset::Action::CastNative { .. })) {
            let current = self.build(session)?;
            let Some(fresh) = current.acts.get(&(source, intent.intent.clone())) else {
                return Ok(rejected("the cast is no longer offered on this board"));
            };
            if let (Act::Edition(old), Act::Edition(new)) = (&act, fresh)
                && (old.clone().resolve(&intent.payload).is_err() || new.clone().resolve(&intent.payload).is_err())
            {
                return Ok(rejected("choose a disclosed, settled target on the current board"));
            }
        }
        Ok(match self.act(act, &intent.payload) {
            Ok(()) => {
                for disclosure in self.disclosures.values_mut() { disclosure.accepted(); }
                IntentResult::Accepted
            },
            Err(why) => rejected(why),
        })
    }
}

impl ProjectionNoticeSource for VttEndpoint {
    type Error = String;

    fn poll_notice(&mut self) -> Result<Option<CarrierNotice>, Self::Error> { Ok(None) }
}
