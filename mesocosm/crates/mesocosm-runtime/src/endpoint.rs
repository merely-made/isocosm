use std::collections::BTreeMap;

use chirograph::{
    CarrierNotice, EndpointDescriptor, IntentEffect, IntentInvocation, IntentResult, ProjectionOffer,
    ProjectionRequest, ProjectionSnapshot, ResourceRequest, ResourceResponse,
};
use graphshell_endpoint::{
    IntentSink, PresentationSource, ProjectionCatalog, ProjectionNoticeSource, ProjectionSource,
};
use cosmograph::directing::interim::Happening;
use cosmograph_host::{
    binding::Binding,
    endpoint::disclosure::{self, Disclosure, Item, NULL, action, card, rejected, value},
    window::Window,
    world::World,
};
use cosmograph_overlay::{
    AttentionSet, CandidateHandle, EntityHandle, ParticipantHandle, Seat, Tick,
    mesocosm::{BirthAnswer, CheckpointAnswer, CheckpointAnswerKind, DeathAnswer, RevisionAnswer},
};

use crate::Occasion;
use crate::continuation::{LoopAction, LoopAnswer, LoopCut, LoopInput, LoopPhase, LoopReading,
    LoopSettings, PersonalQuestion};
use crate::spatial::{Game, Input};

pub const SESSION: &str = "mesocosm:played-turn";
pub const MODE: &str = crate::runtime::MODE;
pub const CONFIGURE: &str = "mesocosm.configure";
pub const STEP: &str = "mesocosm.step";
pub const ANSWER: &str = "mesocosm.answer";
const ADAPTER: &str = "mesocosm.played-turn";

type Sections = BTreeMap<String, Vec<u8>>;

fn game(sections: &Sections) -> Result<Game, String> {
    match sections.get(MODE) {
        Some(bytes) if !bytes.is_empty() => serde_json::from_slice(bytes).map_err(|e| e.to_string()),
        _ => Ok(Game::default()),
    }
}

fn with_game(sections: &Sections, game: &Game) -> Result<Sections, String> {
    let mut next = sections.clone();
    next.insert(MODE.into(), serde_json::to_vec(game).map_err(|e| e.to_string())?);
    Ok(next)
}

fn phase(phase: LoopPhase) -> &'static str {
    match phase {
        LoopPhase::Running => "Playing",
        LoopPhase::Held => "Waiting for your answer",
        LoopPhase::LineageEnded => "Your lineage has ended",
        LoopPhase::Watching => "Watching",
        LoopPhase::NewWorldRequested => "New world requested",
        LoopPhase::WorldEnded => "This world has ended",
    }
}

fn happening(happening: &Happening) -> String {
    use cosmograph::{directing::readings::Raised, spread::Surfaced};
    match happening {
        Happening::Born { .. } => "An offspring was born.".into(),
        Happening::Died { next, .. } => if next.is_some() {
            "A member died. A successor has taken over."
        } else { "A member died without a successor." }.into(),
        Happening::Boundary { tick, .. } => format!("Epoch boundary at tick {tick}"),
        Happening::Collapsed { moved_to, .. } => if moved_to.is_some() {
            "A region collapsed. The lineage continues elsewhere."
        } else { "A region collapsed." }.into(),
        Happening::LineageEnded { .. } => "A lineage ended.".into(),
        Happening::WorldEnded { tick } => format!("This world ended at tick {tick}"),
        Happening::SpanPassed { tick } => format!("Time passed to tick {tick}"),
        Happening::ConditionMet { held, par, .. } => format!("Target reached: {held} of {par}"),
        Happening::Surfaced(event) => match event {
            Surfaced::Reached { .. } => "Reached a new habitat.",
            Surfaced::Left { .. } => "Left a habitat.",
            Surfaced::Brimmed { .. } => "Filled a habitat.",
            Surfaced::HostDied { .. } => "A host died.",
            Surfaced::Met { .. } => "Two populations met.",
        }.into(),
        Happening::Raised(event) => match event {
            Raised::Extinct { .. } => "A lineage became extinct.".into(),
            Raised::Fell { sites } => format!("A decline affected {} sites.", sites.len()),
            Raised::Barren { .. } => "A site became barren.".into(),
            Raised::Bloomed { .. } => "A lineage flourished.".into(),
            Raised::Turned { rising } => if *rising { "Growth resumed." } else { "Decline began." }.into(),
        },
    }
}

fn answers(reading: &LoopReading, subject: Option<EntityHandle>) -> (Vec<(String, LoopAnswer)>, Vec<String>) {
    let checkpoint = |entity: u64, kind| LoopAnswer::Checkpoint(CheckpointAnswer { entity: EntityHandle(entity), kind });
    let (mut offered, mut withheld) = (Vec::new(), Vec::new());
    if reading.phase == LoopPhase::Held {
        if reading.checkpoint.is_none() && let Some(PersonalQuestion::Birth { parent }) = &reading.personal {
            offered.push(("Keep parent".into(), checkpoint(*parent, CheckpointAnswerKind::Birth(BirthAnswer::KeepParent))));
        }
        if let Some(held) = &reading.checkpoint {
            match &held.occasion {
                Occasion::Birth(birth) => for (label, kind) in
                    [("Keep parent", BirthAnswer::KeepParent), ("Recruit and follow offspring", BirthAnswer::TakeOffspring)] {
                    offered.push((label.into(), checkpoint(birth.parent, CheckpointAnswerKind::Birth(kind))));
                },
                Occasion::Loss(loss) => for (index, &heir) in held.heirs.iter().enumerate() {
                    offered.push((format!("Choose heir {}", index + 1), checkpoint(loss.critter,
                        CheckpointAnswerKind::Death(DeathAnswer { next: EntityHandle(heir) }))));
                },
                Occasion::Epoch(_) => for offer in &reading.offers {
                    match (&offer.why_not, subject) {
                        (Some(reason), _) => withheld.push(format!("{}: {reason}", offer.name)),
                        (None, Some(subject)) => offered.push((format!("Choose {}", offer.name),
                            LoopAnswer::Checkpoint(CheckpointAnswer { entity: subject,
                                kind: CheckpointAnswerKind::EpochReview(RevisionAnswer {
                                    revision: CandidateHandle(offer.index as u64) }) }))),
                        (None, None) => {},
                    }
                },
            }
        }
    }
    if matches!(reading.phase, LoopPhase::LineageEnded | LoopPhase::Watching | LoopPhase::WorldEnded) {
        for (index, &member) in reading.lineages.iter().enumerate() {
            offered.push((format!("Play resident {}", index + 1), LoopAnswer::OtherLineage(member)));
        }
        if matches!(reading.phase, LoopPhase::LineageEnded | LoopPhase::WorldEnded) {
            offered.push(("Keep watching".into(), LoopAnswer::Watch));
        }
        offered.push(("Request a new world".into(), LoopAnswer::NewWorld));
    }
    if reading.phase == LoopPhase::NewWorldRequested {
        offered.push(("Keep watching this world".into(), LoopAnswer::Watch));
    }
    (offered, withheld)
}

pub struct MesocosmEndpoint {
    world: World,
    window: Window,
    disclosure: Disclosure,
    answers: BTreeMap<String, LoopAnswer>,
    cut: Option<LoopCut>,
}

impl MesocosmEndpoint {
    pub fn open(world: &World, participant: ParticipantHandle) -> Result<Self, String> {
        Self::bind(world, participant, true)
    }

    /// Reuse the seated participant's existing attention. Reading the panel
    /// must not issue another Window command or create a new native observer.
    pub fn seated(world:&World,participant:ParticipantHandle)->Result<Self,String>{
        Self::bind(world,participant,false)
    }

    fn bind(world: &World, participant: ParticipantHandle, attach: bool) -> Result<Self, String> {
        let binding = Binding { mode: MODE.into(), controls: vec!["Played turn".into()],
            view_defaults: Vec::new(), attention: AttentionSet::default() };
        let window = if attach { Window::attach(world, participant, Seat::Player, binding)? }
            else { Window::new(world, participant, Seat::Player, binding)? };
        Ok(Self { world: world.share(), window, disclosure: Disclosure::new(SESSION, world),
            answers: BTreeMap::new(), cut: None })
    }

    pub fn world(&self) -> &World { &self.world }

    fn reading(&self) -> Result<LoopReading, String> {
        let cut = self.window.projection()?;
        self.world.read_sections(|session, sections| {
            let game = game(sections)?;
            if game.continuation.as_ref().is_some_and(|saved| !saved.queued.is_empty()) {
                return Err("This saved turn has pending standalone inputs. Resume it in the standalone host.".into());
            }
            crate::continuation::read_loop(session, &game, cut.access, &cut.visible)
        })?
    }

    fn items(&mut self, reading: &LoopReading) -> Result<Vec<Item>, String> {
        let mut values = vec![value("Phase", phase(reading.phase))];
        values.push(match &reading.settings {
            Some(s) => {
                let unit = if s.pace.round == 1 { "tick" } else { "ticks" };
                value("Settings", format!("{:?} · {} {unit} per round · {:?}", s.mode, s.pace.round, s.on_collapse))
            }
            None => value("Settings", "Choose a loop setup: mode, pace and collapse choice"),
        });
        if let Some(tick) = reading.world_ended_at {
            values.push(value("World ended", format!("at tick {tick}; its history remains watchable")));
        }
        values.extend(reading.happenings.iter().enumerate().map(|(n, h)| value(format!("Happening {}", n + 1), happening(h))));
        if let Some(sheet)=&reading.sheet {
            values.push(value("Body mass",format!("{} mg",sheet.mass)));
            values.push(value("Reach",format!("{} cells",sheet.reach)));
            if let Some(speed)=sheet.speed {
                values.push(value("Speed",format!("{:.2} cells per second",speed as f64/1000.)));
            }
            values.push(value("Clutch",sheet.clutch));
            for (key,count) in &sheet.functions {
                let label=key.split(':').next_back().unwrap_or(key).replace('-', " ");
                values.push(value(format!("Body · {label}"),*count));
            }
        }
        if !reading.held.is_empty() { values.push(value("Held lineages", reading.held.len())); }
        if !reading.starts.is_empty() {
            values.push(value("Available residents",reading.starts.len()));
            values.push(value("Travelling",reading.starts.iter().filter(|o|o.journey).count()));
        }
        let mut actions = Vec::new();
        if reading.settings.is_none() {
            actions.push(action(CONFIGURE, "Configure", "Set the loop's mode, pace and collapse choice.",
                r#"{"type":"object","required":["mode","pace","on_collapse"]}"#, IntentEffect::DomainTruth));
        } else if matches!(reading.phase, LoopPhase::Running | LoopPhase::Watching) {
            actions.push(action(STEP, "Step", "Advance the played loop one round.", NULL, IntentEffect::DomainTruth));
        }
        let mut items = vec![Item { id: "turn".into(), card: card("Played turn", values, &["turn"]), actions }];
        let subject = self.window.projection()?.access.subject;
        let (offered, withheld) = answers(reading, subject);
        self.answers.clear();
        for (n, (label, answer)) in offered.into_iter().enumerate() {
            let id = format!("answer:{n}");
            self.answers.insert(id.clone(), answer);
            items.push(Item { id, card: card(label.clone(), Vec::new(), &["answer"]),
                actions: vec![action(ANSWER, &label, "Answer the held turn.", NULL, IntentEffect::DomainTruth)] });
        }
        for (n, reason) in withheld.into_iter().enumerate() {
            items.push(Item { id: format!("withheld:{n}"), card: card(reason, Vec::new(), &["withheld"]),
                actions: Vec::new() });
        }
        Ok(items)
    }

    fn submit(&mut self, action: LoopAction) -> Result<IntentResult, String> {
        let expected = self.cut.clone().ok_or("no loop reading was disclosed")?;
        let access = self.window.projection()?.access;
        let before = self.window.cut()?;
        let input = Input::Loop(LoopInput { kind: "mesocosm:loop".into(), version: 1,
            participant: access.participant, tick: Tick(before.tick), expected, action });
        let result = self.world.product_sections(before, |session, sections| {
            let saved = game(sections)?;
            saved.version()?;
            let (_, saved) = crate::borrowed::submit_game(session, access, 0, &input, saved)
                .map_err(|e| format!("{e:?}"))?;
            Ok(((), with_game(sections, &saved)?))
        });
        Ok(match result { Ok(()) => self.disclosure.accepted(), Err(why) => rejected(why) })
    }

    fn step(&mut self) -> Result<IntentResult, String> {
        let access = self.window.projection()?.access;
        let before = self.window.cut()?;
        let result = self.world.product_sections(before, |session, sections| {
            let mut game = game(sections)?;
            game.validate(session)?;
            let watching = game.continuation.as_ref().is_some_and(|saved|
                saved.phase == LoopPhase::Watching && saved.participant == access.participant.0);
            if !watching && (access.subject.is_none()
                || session.sim.plays(access.participant.0) != access.subject.map(|subject| subject.0)) {
                return Err("played subject changed before this loop step".into());
            }
            crate::continuation::advance_loop(session, &mut game, access.participant.0)
                .map_err(|e| format!("{e:?}"))?;
            Ok(((), with_game(sections, &game)?))
        });
        Ok(match result { Ok(()) => self.disclosure.accepted(), Err(why) => rejected(why) })
    }
}

impl ProjectionCatalog for MesocosmEndpoint {
    fn describe(&self) -> EndpointDescriptor {
        EndpointDescriptor { label: "Mesocosm".into(),
            projections: vec![ProjectionOffer { label: "Played turn".into(), request: disclosure::request(SESSION) }] }
    }
}

impl ProjectionSource for MesocosmEndpoint {
    type Error = String;

    fn snapshot(&mut self, request: ProjectionRequest) -> Result<ProjectionSnapshot, Self::Error> {
        let reading = self.reading()?;
        let items = self.items(&reading)?;
        self.cut = Some(reading.cut);
        self.disclosure.snapshot(request, ADAPTER, &items, &[])
    }
}

impl PresentationSource for MesocosmEndpoint {
    type Error = String;

    fn resource(&mut self, request: ResourceRequest) -> Result<ResourceResponse, Self::Error> {
        self.disclosure.resource(request)
    }
}

impl IntentSink for MesocosmEndpoint {
    type Error = String;

    fn invoke(&mut self, intent: IntentInvocation) -> Result<IntentResult, Self::Error> {
        let source = match self.disclosure.admit(&intent)? {
            Ok(source) => source,
            Err(refused) => return Ok(refused),
        };
        match intent.intent.as_str() {
            CONFIGURE => match chirograph::wire::decode::<LoopSettings>(&intent.payload) {
                Ok(settings) => self.submit(LoopAction::Configure(settings)),
                Err(why) => Ok(rejected(format!("a loop setup names mode, pace and collapse choice: {why}"))),
            },
            STEP => self.step(),
            ANSWER => match self.answers.get(&source).cloned() {
                Some(answer) => self.submit(LoopAction::Answer(answer)),
                None => Ok(rejected("this answer is no longer offered")),
            },
            _ => Ok(rejected("unknown Mesocosm endpoint intent")),
        }
    }
}

impl ProjectionNoticeSource for MesocosmEndpoint {
    type Error = String;

    fn poll_notice(&mut self) -> Result<Option<CarrierNotice>, Self::Error> { Ok(None) }
}
