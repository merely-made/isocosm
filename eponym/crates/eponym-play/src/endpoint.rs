use std::collections::BTreeMap;

use chirograph::{
    CarrierNotice, EndpointDescriptor, IntentEffect, IntentInvocation, IntentResult, ProjectionOffer,
    ProjectionRequest, ProjectionSnapshot, ResourceRequest, ResourceResponse,
};
use graphshell_endpoint::{
    IntentSink, PresentationSource, ProjectionCatalog, ProjectionNoticeSource, ProjectionSource,
};
use cosmograph::{Command, Session};
use cosmograph_host::{
    binding::Binding,
    endpoint::disclosure::{self, Disclosure, Item, NULL, action, card, rejected, value},
    window::Window,
    world::World,
};
use cosmograph_overlay::{AttentionSet, OrdinaryAccess, ParticipantHandle, Seat};

use crate::contract::{Reading, mode::{self, ModeState, actions, clock, life}};

pub const SESSION: &str = "eponym:next-life";
pub const MODE: &str = "eponym";
pub const STEP: &str = "eponym.step";
pub const REST: &str = "eponym.rest";
pub const TAKE: &str = "eponym.take-life";
const ADAPTER: &str = "eponym.next-life";

type Sections = BTreeMap<String, Vec<u8>>;

fn game(sections: &Sections) -> Vec<u8> { sections.get(MODE).cloned().unwrap_or_default() }

fn with_game(sections: &Sections, game: Vec<u8>) -> Sections {
    let mut next = sections.clone();
    next.insert(MODE.into(), game);
    next
}

fn awaiting(session: &Session, participant: u64) -> bool {
    life::previous_take(session, participant).and_then(|entry| match &entry.command {
        Command::Take { critter, .. } => session.sim.state().population.get(*critter).map(|body| !body.alive),
        _ => None,
    }).unwrap_or(false)
}

fn advance(session: &mut Session, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let Some(mut mode) = ModeState::decode(&bytes)? else { session.advance(1)?; return Ok(bytes) };
    mode.validate_native(session)?;
    if mode.clock.is_none() { session.advance(1)?; return Ok(bytes); }
    let mut actions = mode.actions.take().ok_or("Eponym clock requires its configured action profiles")?;
    clock::advance(session, &mut mode, &mut actions)?;
    mode.actions = Some(actions);
    mode.validate()?;
    serde_json::to_vec(&mode).map_err(|e| e.to_string())
}

fn rest_binding<'a>(session: &Session, mode: &'a ModeState, access: OrdinaryAccess) -> Option<&'a mode::PoseBinding> {
    let body = access.subject?.0;
    let participant = access.participant.0;
    let native = session.sim.state().population.get(body)?;
    if !native.alive || native.method != cosmograph::schema::Method::Normative
        || mode.actions.is_none() || !session.sim.genesis().rules.processes.contains_key(crate::founding::RESTS)
        || session.sim.played(participant).as_slice() != [body]
        || life::played_by_another(&session.sim, body, Some(participant)) {
        return None;
    }
    mode.bindings.iter().find(|binding| binding.entity == body)
}

pub struct EponymEndpoint {
    world: World,
    window: Window,
    disclosure: Disclosure,
    lives: BTreeMap<String, life::Input>,
}

impl EponymEndpoint {
    pub fn open(world: &World, participant: ParticipantHandle) -> Result<Self, String> {
        Self::bind(world, participant, true)
    }

    /// Reuse the seated participant's existing attention. Reading the panel
    /// must not issue another Window command or create a new native observer.
    pub fn seated(world:&World,participant:ParticipantHandle)->Result<Self,String>{
        Self::bind(world,participant,false)
    }

    fn bind(world: &World, participant: ParticipantHandle, attach: bool) -> Result<Self, String> {
        let binding = Binding { mode: MODE.into(), controls: vec!["Next life".into()],
            view_defaults: Vec::new(), attention: AttentionSet::default() };
        let window = if attach { Window::attach(world, participant, Seat::Player, binding)? }
            else { Window::new(world, participant, Seat::Player, binding)? };
        Ok(Self { world: world.share(), window, disclosure: Disclosure::new(SESSION, world), lives: BTreeMap::new() })
    }

    pub fn world(&self) -> &World { &self.world }

    fn items(&mut self) -> Result<Vec<Item>, String> {
        let cut = self.window.projection()?;
        let access = cut.access;
        let (bodies, waiting, choices, resting) = self.world.read_sections(|session, sections| {
            let bodies = Reading::new(session, &cut.visible).bodies();
            let waiting = awaiting(session, access.participant.0);
            let bytes = sections.get(MODE).map_or(&[][..], Vec::as_slice);
            let choices = waiting.then(|| life::death_choices(session, bytes, access, &cut.visible));
            let resting = ModeState::decode(bytes).ok().flatten()
                .and_then(|mode| rest_binding(session, &mode, access)
                    .filter(|binding| binding.current(session).is_ok()).map(|binding| binding.entity));
            (bodies, waiting, choices, resting)
        })?;
        let state = if waiting { "Awaiting a next life" } else { "Living" };
        let mut items = vec![Item { id: "eponym".into(),
            card: card("Eponym", vec![value("Life", state), value("Visible bodies", bodies.len())], &["eponym"]),
            actions: vec![action(STEP, "Step", "Advance the world, keeping a configured Eponym clock.",
                NULL, IntentEffect::DomainTruth)] }];
        for (id, name, parts) in &bodies {
            items.push(Item { id: format!("body:{id}"),
                card: card(name.clone(), vec![value("Body", id), value("Parts", parts)], &["body"]), actions: if resting == Some(*id) {
                    vec![action(REST, "Rest", "Rest this life and recover energy.", NULL, IntentEffect::DomainTruth)]
                } else { Vec::new() } });
        }
        self.lives.clear();
        match choices {
            None => {},
            Some(Err(reason)) => items.push(Item { id: "next-life".into(),
                card: card("Next life", vec![value("Refused", reason)], &["next-life"]), actions: Vec::new() }),
            Some(Ok(choices)) if choices.is_empty() => items.push(Item { id: "next-life".into(),
                card: card("Next life", vec![value("Choices", "No eligible next life is visible in this window.")],
                    &["next-life"]), actions: Vec::new() }),
            Some(Ok(choices)) => for (index,input) in choices.into_iter().enumerate() {
                let id = format!("life:{}", input.subject.0);
                let name = bodies.iter().find(|(id, ..)| *id == input.subject.0)
                    .map_or("resident", |(_, name, _)| name.as_str());
                let label = format!("Choose {name} ({})", index + 1);
                items.push(Item { id: id.clone(), card: card(label.clone(), Vec::new(), &["next-life"]),
                    actions: vec![action(TAKE, &label, "Take this subject as your next life.", NULL,
                        IntentEffect::DomainTruth)] });
                self.lives.insert(id, input);
            },
        }
        Ok(items)
    }

    fn rest(&mut self, source: &str) -> Result<IntentResult, String> {
        let cut = self.window.projection()?;
        let before = self.window.cut()?;
        let result = self.world.product_sections(before, |session, sections| {
            let bytes = game(sections);
            let mode = ModeState::decode(&bytes)?.ok_or("Eponym has no configured lives")?;
            let binding = rest_binding(session, &mode, cut.access)
                .ok_or("this player has no available living body")?;
            if source != format!("body:{}", binding.entity) {
                return Err("this body belongs to another life".into());
            }
            let input = actions::ActionInput {
                kind: "eponym:actions".into(), version: 1, expected_native: mode::source(session),
                expected_game: actions::game_source(&bytes), subject: binding.subject,
                action: actions::Action::Act { process: crate::founding::RESTS.into(), target: None, selections: Vec::new() },
            };
            let (_, next) = actions::submit(session, bytes, &input, cut.access, &cut.visible, crate::MotionSolver::STILL)?;
            Ok(((), with_game(sections, next)))
        });
        Ok(match result { Ok(()) => self.disclosure.accepted(), Err(why) => rejected(why) })
    }

    fn take(&mut self, input: life::Input) -> Result<IntentResult, String> {
        let access = self.window.projection()?.access;
        let before = self.window.cut()?;
        let bytes = serde_json::to_vec(&input).map_err(|e| e.to_string())?;
        let result = self.world.product_sections(before, |session, sections| {
            let (_, next) = life::submit_bytes(session, game(sections), &bytes, access)?;
            Ok(((), with_game(sections, next)))
        });
        Ok(match result { Ok(()) => self.disclosure.accepted(), Err(why) => rejected(why) })
    }

    fn step(&mut self) -> Result<IntentResult, String> {
        let before = self.window.cut()?;
        let result = self.world.product_sections(before, |session, sections| {
            let next = advance(session, game(sections))?;
            Ok(((), with_game(sections, next)))
        });
        Ok(match result { Ok(()) => self.disclosure.accepted(), Err(why) => rejected(why) })
    }
}

impl ProjectionCatalog for EponymEndpoint {
    fn describe(&self) -> EndpointDescriptor {
        EndpointDescriptor { label: "Eponym".into(),
            projections: vec![ProjectionOffer { label: "Next life".into(), request: disclosure::request(SESSION) }] }
    }
}

impl ProjectionSource for EponymEndpoint {
    type Error = String;

    fn snapshot(&mut self, request: ProjectionRequest) -> Result<ProjectionSnapshot, Self::Error> {
        let items = self.items()?;
        self.disclosure.snapshot(request, ADAPTER, &items, &[])
    }
}

impl PresentationSource for EponymEndpoint {
    type Error = String;

    fn resource(&mut self, request: ResourceRequest) -> Result<ResourceResponse, Self::Error> {
        self.disclosure.resource(request)
    }
}

impl IntentSink for EponymEndpoint {
    type Error = String;

    fn invoke(&mut self, intent: IntentInvocation) -> Result<IntentResult, Self::Error> {
        let source = match self.disclosure.admit(&intent)? {
            Ok(source) => source,
            Err(refused) => return Ok(refused),
        };
        match intent.intent.as_str() {
            STEP => self.step(),
            REST => self.rest(&source),
            TAKE => match self.lives.get(&source).cloned() {
                Some(input) => self.take(input),
                None => Ok(rejected("this next life is no longer offered")),
            },
            _ => Ok(rejected("unknown Eponym endpoint intent")),
        }
    }
}

impl ProjectionNoticeSource for EponymEndpoint {
    type Error = String;

    fn poll_notice(&mut self) -> Result<Option<CarrierNotice>, Self::Error> { Ok(None) }
}
