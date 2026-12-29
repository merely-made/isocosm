use std::collections::BTreeMap;
use std::path::Path;

use chirograph::{
    IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest, Revision,
    SceneEpoch,
};
use cosmograph::{Execution, Session};
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_native::VttEndpoint;
use isocosm_native::founding::{Content, GenerationOrigin};
use isocosm_views::{
    VttActionRequest, VttActionView, VttCardValue, VttCardView, VttProjectionView,
};
use isonetry::family::{FamilyHost, FamilyLedgerLimits, FamilyLimits, SessionId};
use isonetry::family_network::{
    AdmittedEndpointRequest, AdmittedRequestPump, AuthenticatedPeerKey, BridgeEndpoint,
    EndpointAnswer, EndpointBridgeLimits, EndpointCall,
};
use notochord::AdmittedSession;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const MAX_ADMITTED_FAMILY_STREAMS: usize = isonetry::family_network::invited::MAX_SESSIONS as usize;

use isocosm_native::{MODE as VTT_SECTION, founding::CAMPAIGN_SECTION};
const ACCESS_SECTION: &str = "isocosm-native:table-access";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CampaignMetadata {
    content: Content,
    origin: Option<GenerationOrigin>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PeerParticipant {
    pub(crate) endpoint: [u8; 32],
    pub(crate) participant: cosmograph::schema::Id,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TableAccess {
    host_participant: cosmograph::schema::Id,
    peers: Vec<PeerParticipant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    invitations: Vec<graphshell_host::invitation::Invitation>,
}

#[path = "family_friends.rs"]
pub(crate) mod friends;
#[path = "family_host_net.rs"]
pub(crate) mod host_net;
#[path = "family_invite.rs"]
pub(crate) mod invite;
#[path = "family_peers.rs"]
mod peers;
#[path = "family_redirect.rs"]
pub(crate) mod redirect;
#[path = "family_view.rs"]
pub(crate) mod view;
#[path="seat_modes.rs"]
mod modes;

pub(crate) struct FamilyTable {
    ledger: Option<std::path::PathBuf>,
    host: FamilyHost,
    endpoint: VttEndpoint,
    modes: modes::Modes,
    local_invited_peer: Option<[u8; 32]>,
    access: TableAccess,
    durable: bool,
    founded_here: bool,
    snapshots: BTreeMap<String, ProjectionSnapshot>,
    peer_endpoints: BTreeMap<[u8; 32], peers::PeerView>,
    local_seat: (cosmograph::schema::Id, Seat),
    sequencer: Option<[u8; 32]>,
    publication_wake: Option<Arc<dyn Fn() + Send + Sync>>,
    checkpoint: Option<(
        isonetry::family_network::FamilyRecordAccess,
        isonetry::family_network::FamilyCheckpointResource,
    )>,
}

impl FamilyTable {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Err("no campaign is saved there".into());
        }
        let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
        let host = FamilyHost::resume_file(path, Execution::Grouped, limits.0, limits.1)?;
        let mut table = Self::from_host(host, true, true, None)?;
        table.ledger = Some(path.to_path_buf());
        Ok(table)
    }

    #[cfg(test)]
    pub(crate) fn seated(
        initial: &isocosm_native::founding::NativeWorld,
        game: Vec<u8>,
        host_participant: cosmograph::schema::Id,
        peers: Vec<PeerParticipant>,
        ledger_path: Option<&Path>,
    ) -> Result<Self, String> {
        if let Some(path) = ledger_path.filter(|path| path.exists()) {
            return Self::open(path);
        }
        let campaign = initial.load(Execution::Grouped).map_err(|error| error.to_string())?;
        let saved = campaign.save();
        let metadata = CampaignMetadata { content: saved.content, origin: saved.origin };
        let access = TableAccess { host_participant, peers, invitations: Vec::new() };
        let mut sections = BTreeMap::new();
        sections.insert(VTT_SECTION.to_owned(), game);
        sections.insert(ACCESS_SECTION.to_owned(), serde_json::to_vec(&access).unwrap());
        sections.insert(CAMPAIGN_SECTION.to_owned(), serde_json::to_vec(&metadata).unwrap());
        let world = World::with_sections(Session::load(saved.native, Execution::Grouped)?, sections);
        let session = family_session_id(&campaign.save().native)?;
        let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
        let host = match ledger_path {
            Some(path) => FamilyHost::create_file(path, session, world, limits.0, limits.1)?,
            None => FamilyHost::new(session, world)?,
        };
        let mut table = Self::from_host(host, ledger_path.is_some(), false, None)?;
        table.ledger = ledger_path.map(Path::to_path_buf);
        Ok(table)
    }

    pub(crate) fn create(
        blank: &isocosm_native::founding::Blank,
        path: &Path,
    ) -> Result<Self, String> {
        Self::found(path, || blank.found())
    }

    pub(crate) fn found(
        path: &Path,
        found: impl FnOnce() -> Result<isocosm_native::founding::BlankTable, String>,
    ) -> Result<Self, String> {
        if path.exists() {
            return Err("a campaign with that name is already saved here".into());
        }
        let mut founded = found()?;
        let access = TableAccess {
            host_participant: founded.host,
            peers: Vec::new(),
            invitations: Vec::new(),
        };
        let access = serde_json::to_vec(&access).map_err(|error| error.to_string())?;
        founded.sections.insert(ACCESS_SECTION.to_owned(), access);
        let session = family_session_id(&founded.session.save())?;
        let world = World::with_sections(founded.session, founded.sections);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
        let host = FamilyHost::create_file(path, session, world, limits.0, limits.1)?;
        let mut table = Self::from_host(host, true, false, None)?;
        table.ledger = Some(path.to_path_buf());
        Ok(table)
    }

    /// Founds a campaign of its own at `path` from where another one stands.
    /// Friends and invitations stay with the one that went on.
    pub(crate) fn found_apart(
        path: &Path,
        world: cosmograph_host::world::ReplicationSnapshot,
    ) -> Result<(), String> {
        let mut sections = world.save.sections;
        let access = sections.get(ACCESS_SECTION).ok_or("the campaign does not say who sits at it")?;
        let mut access: TableAccess =
            serde_json::from_slice(access).map_err(|error| error.to_string())?;
        access.peers.clear();
        access.invitations.clear();
        let access = serde_json::to_vec(&access).map_err(|error| error.to_string())?;
        sections.insert(ACCESS_SECTION.to_owned(), access);
        let session = Session::load(world.save.native, Execution::Grouped)?;
        let world = World::with_sections(session, sections);
        let session = SessionId(*uuid::Uuid::new_v4().as_bytes());
        let limits = (FamilyLimits::default(), FamilyLedgerLimits::default());
        let host = FamilyHost::create_file(path, session, world, limits.0, limits.1)?;
        Self::from_host(host, true, false, None).map(drop)
    }

    pub(crate) fn ledger(&self) -> Option<&Path> {
        self.ledger.as_deref()
    }

    pub(super) fn successor(host: FamilyHost, peer: [u8; 32]) -> Result<Self, String> {
        Self::from_host(host, true, true, Some(peer))
    }

    fn from_host(
        host: FamilyHost,
        durable: bool,
        resumed: bool,
        successor: Option<[u8; 32]>,
    ) -> Result<Self, String> {
        let access = host.read(|session, sections| {
            sections
                .get(CAMPAIGN_SECTION)
                .ok_or_else(|| "family ledger has no VTT campaign content section".to_owned())
                .and_then(|bytes| {
                    serde_json::from_slice::<CampaignMetadata>(bytes)
                        .map_err(|error| error.to_string())
                })?;
            let table = sections
                .get(VTT_SECTION)
                .ok_or_else(|| "family ledger has no VTT game section".to_owned())?;
            let bindings = isocosm_native::native::GameBindings::decode(table)?;
            bindings.validate(session)?;
            let access = sections
                .get(ACCESS_SECTION)
                .ok_or_else(|| "this campaign file does not say who sits at its table".to_owned())
                .and_then(|access| {
                    serde_json::from_slice::<TableAccess>(access).map_err(|error| error.to_string())
                })?;
            Ok::<_, String>(access)
        })??;
        let session = host.world().session()?;
        let access_game = host
            .world()
            .section(VTT_SECTION)?
            .ok_or("family ledger has no VTT game section")?;
        isocosm_native::native::GameBindings::decode(&access_game)?.validate(&session)?;
        if !session
            .sim
            .state()
            .population
            .get(access.host_participant)
            .is_some_and(cosmograph::directing::is_participant)
        {
            return Err("family table host binding is not a native participant".into());
        }
        let mut endpoints = std::collections::BTreeSet::new();
        for peer in &access.peers {
            if !endpoints.insert(peer.endpoint)
                || !session
                    .sim
                    .state()
                    .population
                    .get(peer.participant)
                    .is_some_and(cosmograph::directing::is_participant)
            {
                return Err(
                    "family peer bindings contain a duplicate endpoint or absent participant"
                        .into(),
                );
            }
        }
        drop(session);
        if std::env::var_os("ISOCOSM_PROFILE").is_some() {
            eprintln!(
                "[isocosm-family] {} sequence={} revision={} native={}",
                if resumed { "resumed" } else { "created" },
                host.sequence(),
                host.revision()?,
                host.read(|session, _| cosmograph::digest(&session.save()))?,
            );
        }
        let participant = match successor {
            None => access.host_participant,
            Some(peer) => {
                access
                    .peers
                    .iter()
                    .find(|binding| binding.endpoint == peer)
                    .ok_or("the successor's local window needs its own saved participant binding")?
                    .participant
            },
        };
        let seat = peers::held_seat(host.world(), participant, access.host_participant)?;
        let endpoint = table_endpoint(host.world(), ParticipantHandle(participant), seat)?;
        Ok(Self {
            ledger: None,
            host,
            endpoint,
            modes: modes::Modes::default(),
            local_invited_peer: successor,
            access,
            durable,
            founded_here: !resumed,
            snapshots: BTreeMap::new(),
            peer_endpoints: BTreeMap::new(),
            local_seat: (participant, seat),
            sequencer: None,
            publication_wake: None,
            checkpoint: None,
        })
    }

    pub(crate) fn projections(&mut self) -> Result<Vec<VttProjectionView>, String> {
        self.host.ensure_confirmed()?;
        if !self.local_seat_live() {
            self.snapshots.clear();
            return Ok(Vec::new());
        }
        self.follow_local_seat()?;
        let offers = self.endpoint.describe().projections;
        let mut views = Vec::with_capacity(offers.len());
        let mut snapshots = BTreeMap::new();
        for offer in offers {
            let id = offer.request.session.0.clone();
            let snapshot = self.endpoint.snapshot(offer.request)?;
            let endpoint = &mut self.endpoint;
            views.push(view::projection_view(
                &mut |request| endpoint.resource(request),
                &offer.label,
                &id,
                &snapshot,
            )?);
            snapshots.insert(id, snapshot);
        }
        let participant=ParticipantHandle(self.local_seat.0);
        self.modes.project(self.host.world(),participant,&mut views,&mut snapshots)?;
        self.snapshots = snapshots;
        Ok(views)
    }

    pub(crate) fn invoke(&mut self, request: VttActionRequest) -> Result<IntentResult, String> {
        self.host.ensure_confirmed()?;
        if !self.local_seat_live() {
            return Err("the successor's local seat invitation expired".into());
        }
        let invocation = view::invocation(&self.snapshots, request)?;
        let result=if modes::module(&invocation.session.0) {
            self.modes.invoke(ParticipantHandle(self.local_seat.0),invocation)?
        } else {self.endpoint.invoke(invocation)?};
        if result == IntentResult::Accepted {
            if let Some(wake) = &self.publication_wake {
                wake();
            }
        }
        Ok(result)
    }

    fn local_seat_live(&self) -> bool {
        let now = invite::now_ms();
        self.local_invited_peer.is_none_or(|peer| {
            self.access.invitations.iter().any(|grant| {
                grant.guest.peer() == peer
                    && grant.grant.certificate.not_before_ms <= now
                    && grant.check(&invite::TERMS).is_ok()
                    && grant.guest_access(peer, false, false, now).is_ok()
            })
        })
    }

    pub(crate) fn sequence(&self) -> u64 {
        self.host.sequence()
    }

    #[cfg(test)]
    pub(crate) fn persisted_suffix_after(
        &self,
        sequence: u64,
    ) -> Result<Vec<isonetry::family::AcceptedRecord>, String> {
        self.host.persisted_suffix_after(sequence)
    }

    #[cfg(test)]
    pub(crate) fn revision(&self) -> Result<u64, String> {
        self.host.revision()
    }

    pub(crate) fn may_edit_world(&self)->Result<bool,String>{
        if !self.local_seat_live(){return Ok(false)}
        let game=isocosm_native::native::GameBindings::decode(&self.vtt_section()?)?;
        Ok(game.seats().is_some_and(|seats|seats.holds_gm(self.local_seat.0)))
    }

    pub(crate) fn editor_projection(&self)->Result<cosmograph::Session,String>{
        self.host.ensure_confirmed()?;
        if !self.may_edit_world()? {return Err("Only a seated GM can open the world editor.".into())}
        let saved=self.host.world().save()?;
        cosmograph::Session::load(saved.native,Execution::Grouped)
    }

    pub(crate) fn vtt_section(&self) -> Result<Vec<u8>, String> {
        self.host
            .world()
            .section(VTT_SECTION)?
            .ok_or_else(|| "VTT game section is absent".into())
    }

    #[cfg(test)]
    pub(crate) fn edition_state(&self) -> Result<Option<isocosm_native::ruleset::State>, String> {
        self.host
            .read(|_, sections| isocosm_native::ruleset::State::read(sections))?
    }

    #[cfg(test)]
    pub(crate) fn test_player_endpoint(
        &self,
        participant: ParticipantHandle,
    ) -> Result<VttEndpoint, String> {
        table_endpoint(self.host.world(), participant, Seat::Player)
    }

    #[cfg(test)]
    pub(crate) fn test_host_snapshot(&self, projection: &str) -> Option<&ProjectionSnapshot> {
        self.snapshots.get(projection)
    }

    pub(crate) fn participant_for_peer(&self, key: [u8; 32]) -> Option<cosmograph::schema::Id> {
        self.access
            .peers
            .iter()
            .find(|peer| peer.endpoint == key)
            .map(|peer| peer.participant)
    }

}

fn table_endpoint(
    world: &cosmograph_host::world::World,
    participant: ParticipantHandle,
    seat: Seat,
) -> Result<VttEndpoint, String> {
    VttEndpoint::for_table(world, participant, seat).map(|endpoint| {
        endpoint.with_published_table(crate::campaign_authoring::published_table_cards)
    })
}

fn family_session_id(saved: &cosmograph::history::Saved) -> Result<SessionId, String> {
    let digest = cosmograph::digest(saved);
    let mut id = [0; 16];
    for (index, byte) in id.iter_mut().enumerate() {
        let start = index * 2;
        *byte =
            u8::from_str_radix(&digest[start..start + 2], 16).map_err(|error| error.to_string())?;
    }
    Ok(SessionId(id))
}
