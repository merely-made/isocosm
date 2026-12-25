use chirograph::{
    BoundsRelationship, CardValueV1, CarrierNotice, ContentHash, PortableCardV1,
    PresentationBinding, PresentationCapability, PresentationCodec, PresentationKey,
    PresentationManifest, PresentationOffer, PresentationSemantics, ProjectionOffer,
    ProjectionRequest, ProjectionSession, ProjectionSnapshot, ProtocolVersion, ResourceRequest,
    ResourceResponse, Revision, SceneEpoch, SceneSnapshot, SemanticRole,
};
use graphshell_host::invitation::{Card, Contact, Invitation};
use isonetry::{
    family::FamilyHost,
    family_network::{EndpointAnswer, EndpointCall, handoff::SignedHandoff},
};
use std::path::Path;

use super::{
    host_net::{read_json, write_json},
    invite::TERMS,
};

const ROUTE: &str = "isocosm-sequencer/v1";
pub(crate) const FILE: &str = "table.successor.json";

fn session() -> ProjectionSession {
    ProjectionSession(ROUTE.into())
}

pub(crate) fn offer() -> ProjectionOffer {
    ProjectionOffer {
        label: "Sequencer route".into(),
        request: ProjectionRequest {
            version: ProtocolVersion::V1,
            session: session(),
            score: sceno::Score::new(sceno::Arrangement::Spiral(Default::default())),
        },
    }
}

pub(crate) fn is_route(session: &ProjectionSession) -> bool {
    session.0 == ROUTE
}

pub(crate) fn frozen_notice(host: &FamilyHost) -> Result<Option<CarrierNotice>, String> {
    Ok(SignedHandoff::frozen_route(host)?.map(|_| CarrierNotice {
        session: session(),
        epoch: SceneEpoch(1),
        revision: Revision(host.sequence()),
    }))
}

pub(crate) fn answer(
    host: &FamilyHost,
    call: &EndpointCall,
) -> Result<Option<EndpointAnswer>, String> {
    match call {
        EndpointCall::Snapshot(request) if is_route(&request.session) => {
            Ok(Some(EndpointAnswer::Snapshot(snapshot(host)?)))
        },
        EndpointCall::Resource(request) if is_route(&request.session) => {
            let response = resource(host)?
                .filter(|response| response.matches_request(request))
                .ok_or("no disclosed successor card at that address")?;
            Ok(Some(EndpointAnswer::Resource(response)))
        },
        EndpointCall::Resume(request) if is_route(&request.session) => Ok(Some(
            EndpointAnswer::Resume(chirograph::ResumeReply::Snapshot(Box::new(snapshot(host)?))),
        )),
        _ => Ok(None),
    }
}

fn resource(host: &FamilyHost) -> Result<Option<ResourceResponse>, String> {
    let Some(card) = SignedHandoff::frozen_route(host)? else {
        return Ok(None);
    };
    let payload = PortableCardV1 {
        title: "New table sequencer".into(),
        values: vec![CardValueV1 {
            label: ROUTE.into(),
            value: serde_json::to_string(&card).map_err(|error| error.to_string())?,
        }],
        badges: Vec::new(),
        media: Vec::new(),
    };
    let bytes = serde_json::to_vec(&payload).map_err(|error| error.to_string())?;
    Ok(Some(ResourceResponse::new(session(), bytes)))
}

fn snapshot(host: &FamilyHost) -> Result<ProjectionSnapshot, String> {
    let mut scene = sceno::Scene::new();
    let mut presentation = PresentationManifest::default();
    if let Some(response) = resource(host)? {
        let source = scene.intern_source(sceno::SourceRef::new(ROUTE, "successor"));
        scene.items.push(sceno::ProjectedItem {
            source,
            space: sceno::Scene::WORLD,
            transform: Default::default(),
            footprint: sceno::Footprint::Rect {
                size: sceno::Size2::new(1., 1.),
            },
            representation: sceno::Representation::Card,
            layer: 0,
            visible: false,
            hit: None,
            channels: Vec::new(),
        });
        let key = PresentationKey(ROUTE.into());
        presentation.bindings.push(PresentationBinding {
            instance: sceno::InstanceId(0),
            key: key.clone(),
        });
        presentation.offers.insert(
            key,
            vec![PresentationOffer {
                codec: PresentationCodec::PortableCardV1,
                resource: response.resource,
                byte_size: response.bytes.len() as u64,
                requires: PresentationCapability::PortableCard,
                semantics: PresentationSemantics {
                    label: "New table sequencer".into(),
                    role: SemanticRole::Article,
                    bounds: BoundsRelationship::FitWithinFootprint,
                    actions: Vec::new(),
                },
            }],
        );
    }
    Ok(ProjectionSnapshot {
        version: ProtocolVersion::V1,
        session: session(),
        scene: SceneSnapshot::from_dense(SceneEpoch(1), Revision(host.sequence()), scene)
            .map_err(|error| format!("{error:?}"))?,
        presentation,
        cache_policy: Default::default(),
    })
}

pub(crate) fn fetch(
    snapshot: &ProjectionSnapshot,
    fetch: impl FnOnce(ResourceRequest) -> Result<ResourceResponse, String>,
) -> Result<Option<SignedHandoff>, String> {
    let key = PresentationKey(ROUTE.into());
    let Some(offers) = snapshot.presentation.offers.get(&key) else {
        return Ok(None);
    };
    let [offer] = offers.as_slice() else {
        return Err("ambiguous successor card".into());
    };
    if !is_route(&snapshot.session) || offer.codec != PresentationCodec::PortableCardV1 {
        return Err("unexpected successor resource".into());
    }
    let request = ResourceRequest {
        session: snapshot.session.clone(),
        resource: offer.resource,
    };
    let response = fetch(request.clone())?;
    if !response.matches_request(&request) || response.bytes.len() as u64 != offer.byte_size {
        return Err("successor resource does not match its advertised bytes".into());
    }
    let payload: PortableCardV1 =
        serde_json::from_slice(&response.bytes).map_err(|error| error.to_string())?;
    let [value] = payload.values.as_slice() else {
        return Err("missing signed successor card".into());
    };
    if value.label != ROUTE {
        return Err("unexpected successor card type".into());
    }
    serde_json::from_str(&value.value)
        .map(Some)
        .map_err(|error| error.to_string())
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct SuccessorCards(Vec<SignedHandoff>);

impl SuccessorCards {
    pub(crate) fn read(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        read_json(path)
    }

    pub(crate) fn check(
        &self,
        invitation: &Invitation,
        peer: [u8; 32],
        now: u64,
    ) -> Result<Option<&Card>, String> {
        let start = self
            .0
            .iter()
            .rposition(|card| card.route.successor.owner.same_party(&invitation.owner))
            .map_or(0, |index| index + 1);
        let mut previous = start.checked_sub(1).map(|index| &self.0[index]);
        for card in &self.0[start..] {
            card.check_seat(&TERMS, previous, invitation, peer, None, now)?;
            previous = Some(card);
        }
        Ok(previous
            .filter(|_| start < self.0.len())
            .map(|card| &card.route.successor))
    }

    pub(crate) fn last(&self) -> Option<&SignedHandoff> {
        self.0.last()
    }

    pub(crate) fn predecessor(&self) -> Option<&SignedHandoff> {
        self.0.iter().rev().nth(1)
    }

    pub(crate) fn check_chain(
        &self,
        session: isonetry::family::SessionId,
        owner: &Contact,
        now: u64,
    ) -> Result<(), String> {
        let mut previous: Option<&SignedHandoff> = None;
        for handoff in &self.0 {
            let holder = previous.map_or(owner, |prior| &prior.route.successor.owner);
            handoff.check(&TERMS, session, holder, previous, None, now)?;
            previous = Some(handoff);
        }
        Ok(())
    }

    pub(crate) fn save_next(&mut self, path: &Path, next: SignedHandoff) -> Result<(), String> {
        let last = self.last();
        if last == Some(&next) {
            return Ok(());
        }
        let parent: Option<ContentHash> = last.map(SignedHandoff::id).transpose()?;
        if next.route.previous != parent {
            return Err("successor card does not extend the saved route".into());
        }
        self.0.push(next);
        write_json(path, self)
    }
}
