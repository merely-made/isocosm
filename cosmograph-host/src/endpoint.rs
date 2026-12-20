mod cards;
pub mod disclosure;
pub mod graph;
mod graph_world;
pub mod timeline;

use std::path::PathBuf;

use chirograph::{
    CarrierNotice, EndpointDescriptor, IntentInvocation, IntentResult, ProjectionOffer,
    ProjectionRequest, ProjectionSnapshot, ResourceRequest, ResourceResponse,
};
use graphshell_endpoint::{
    IntentSink, PresentationSource, ProjectionCatalog, ProjectionNoticeSource, ProjectionSource,
};

use crate::world::World;
use disclosure::{Disclosure, rejected};

pub const SESSION: &str = "cosmograph:world";
pub const EXAMINE: &str = "cosmograph.examine-site";
pub const INSPECT: &str = "cosmograph.inspect-group";
pub const STEP: &str = "cosmograph.step";
pub const SAVE: &str = "cosmograph.save";
const ADAPTER: &str = "cosmograph.world";
pub use graph_world::{BIRTH, BRANCH, DEATH, FILTER, GRAPH, LINE, SCRUB};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Curation {
    pub site: Option<u64>,
    pub group: Option<u64>,
}

pub struct SimEndpoint {
    world: World,
    save_to: Option<PathBuf>,
    curation: Curation,
    disclosure: Disclosure,
    graph: graph_world::GraphSession,
}

impl SimEndpoint {
    pub fn new(world: World, save_to: Option<PathBuf>) -> Self {
        let disclosure = Disclosure::new(SESSION, &world);
        let graph = graph_world::GraphSession::new(&world);
        Self { world, save_to, curation: Curation::default(), disclosure, graph }
    }

    pub fn world(&self) -> &World { &self.world }
    pub fn curation(&self) -> Curation { self.curation }
    pub fn graph(&self) -> &graph_world::GraphSession { &self.graph }
}

fn ticks(payload: &[u8]) -> Result<u64, String> {
    if payload.is_empty() { return Ok(1); }
    let value: serde_json::Value = chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
    match value.get("ticks").and_then(serde_json::Value::as_u64) {
        Some(n) if n > 0 => Ok(n),
        _ => Err("a step names a positive number of ticks".into()),
    }
}

impl ProjectionCatalog for SimEndpoint {
    fn describe(&self) -> EndpointDescriptor {
        EndpointDescriptor {
            label: "Cosmograph".into(),
            projections: vec![
                ProjectionOffer { label: "World".into(), request: disclosure::request(SESSION) },
                ProjectionOffer { label: "World graph".into(), request: disclosure::request(GRAPH) },
            ],
        }
    }
}

impl ProjectionSource for SimEndpoint {
    type Error = String;

    fn snapshot(&mut self, request: ProjectionRequest) -> Result<ProjectionSnapshot, Self::Error> {
        if request.session.0 == GRAPH { return self.graph.snapshot(request); }
        let curation = self.curation;
        let (items, links) = self.world.read(|s| (cards::items(s, curation), cards::links(s, curation)))?;
        self.disclosure.snapshot(request, ADAPTER, &items, &links)
    }
}

impl PresentationSource for SimEndpoint {
    type Error = String;

    fn resource(&mut self, request: ResourceRequest) -> Result<ResourceResponse, Self::Error> {
        if request.session.0 == GRAPH { return self.graph.resource(request); }
        self.disclosure.resource(request)
    }
}

impl IntentSink for SimEndpoint {
    type Error = String;

    fn invoke(&mut self, intent: IntentInvocation) -> Result<IntentResult, Self::Error> {
        if intent.session.0 == GRAPH { return self.graph.invoke(intent); }
        let source = match self.disclosure.admit(&intent)? {
            Ok(source) => source,
            Err(refused) => return Ok(refused),
        };
        let id = |prefix: &str| source.strip_prefix(prefix).and_then(|n| n.parse::<u64>().ok());
        Ok(match intent.intent.as_str() {
            EXAMINE => match id("site:") {
                Some(site) => {
                    self.curation = Curation { site: Some(site), group: None };
                    self.disclosure.accepted()
                },
                None => rejected("only a site is examined"),
            },
            INSPECT => match id("group:") {
                Some(group) => {
                    self.curation.group = Some(group);
                    self.disclosure.accepted()
                },
                None => rejected("only a stored group is inspected"),
            },
            STEP => match ticks(&intent.payload).and_then(|n| self.world.advance(n)) {
                Ok(()) => self.disclosure.accepted(),
                Err(why) => rejected(why),
            },
            SAVE => match &self.save_to {
                None => rejected("this endpoint was opened without a save path"),
                Some(path) => match self.world.save().and_then(|save| save.encode())
                    .and_then(|bytes| crate::file_save::replace(path, &bytes).map_err(|e| e.to_string())) {
                    Ok(()) => IntentResult::Accepted,
                    Err(why) => rejected(why),
                },
            },
            _ => rejected("unknown Cosmograph endpoint intent"),
        })
    }
}

impl ProjectionNoticeSource for SimEndpoint {
    type Error = String;

    fn poll_notice(&mut self) -> Result<Option<CarrierNotice>, Self::Error> { Ok(None) }
}
