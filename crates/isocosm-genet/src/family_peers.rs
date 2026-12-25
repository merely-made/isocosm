use super::*;
use chirograph::{
    CarrierNotice, DeltaRetention, ProjectionAck, ProjectionSession, ResumeReply, ResumeRequest,
};

const TABLE_HEAD: &str = "isocosm-table-head";

pub(super) struct PeerView {
    seat: Seat,
    endpoint: VttEndpoint,
    sent: BTreeMap<String, ProjectionSnapshot>,
}

pub(super) fn held_seat(
    world: &World,
    participant: cosmograph::schema::Id,
    host_participant: cosmograph::schema::Id,
) -> Result<Seat, String> {
    let game = world
        .section(VTT_SECTION)?
        .ok_or("VTT game section is absent")?;
    let bindings = isocosm_native::native::GameBindings::decode(&game)?;
    Ok(match bindings.seats() {
        Some(seats) if seats.holds_gm(participant) => Seat::Dm,
        Some(_) => Seat::Player,
        None if participant == host_participant => Seat::Dm,
        None => Seat::Player,
    })
}

impl FamilyTable {
    pub(super) fn follow_local_seat(&mut self) -> Result<(), String> {
        let (participant, shown) = self.local_seat;
        let held = held_seat(self.host.world(), participant, self.access.host_participant)?;
        if held != shown {
            self.endpoint =
                table_endpoint(self.host.world(), ParticipantHandle(participant), held)?;
            self.local_seat = (participant, held);
            self.snapshots.clear();
        }
        Ok(())
    }

    pub(crate) fn admitted_endpoint<S>(
        &mut self,
        session: &AdmittedSession<S>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(BridgeEndpoint, AdmittedRequestPump), String> {
        self.host.ensure_confirmed()?;
        let peer_key = AuthenticatedPeerKey::from_admitted_session(session)
            .map_err(|error| error.to_string())?;
        if session.principal.subject != *peer_key.as_bytes() {
            return Err("the admitted subject is not the authenticated transport key".into());
        }
        let participant = self.admits(
            &session.principal,
            &session.claims.delegations,
            invite::now_ms(),
        )?;
        let mut descriptor = self
            .peer_view(*peer_key.as_bytes(), participant)?
            .endpoint
            .describe();
        descriptor.projections.push(redirect::offer());
        BridgeEndpoint::for_admitted_session_with_wake(
            session,
            descriptor,
            EndpointBridgeLimits::default(),
            wake,
        )
        .map_err(|error| error.to_string())
    }

    pub(crate) fn pump_admitted_requests(
        &mut self,
        pump: &AdmittedRequestPump,
        budget: usize,
    ) -> Result<usize, String> {
        let mut consumed = 0;
        while consumed < budget {
            self.host.ensure_confirmed()?;
            if !pump.grant_is_live(invite::now_ms()) {
                return Err("the admitted table grant expired".into());
            }
            if !self.invited(*pump.peer_key().as_bytes()) {
                return Err("this friend was removed from the table".into());
            }
            let Some(request) = pump.try_next().map_err(|error| error.to_string())? else {
                break;
            };
            consumed += 1;
            if request.is_cancelled() {
                continue;
            }
            let answer = self.answer_admitted_request(&request);
            let _ = request.respond(answer);
        }
        let sequence = self.sequence();
        let route_notice = redirect::frozen_notice(&self.host)?;
        let peer = *pump.peer_key().as_bytes();
        if let Some(participant) = self.participant_for_peer(peer) {
            let view = self.peer_view(peer, participant)?;
            pump.update_notices(sequence, || {
                let mut notices = vec![CarrierNotice {
                    session: ProjectionSession(TABLE_HEAD.into()),
                    epoch: SceneEpoch(1),
                    revision: Revision(sequence),
                }];
                notices.extend(view.endpoint.notices()?);
                notices.extend(route_notice);
                Ok(notices)
            })?;
        }
        Ok(consumed)
    }

    fn peer_view(
        &mut self,
        peer: [u8; 32],
        participant: cosmograph::schema::Id,
    ) -> Result<&mut PeerView, String> {
        use std::collections::btree_map::Entry;
        let seat = held_seat(self.host.world(), participant, self.access.host_participant)?;
        let open = || -> Result<PeerView, String> {
            Ok(PeerView {
                seat,
                endpoint: table_endpoint(self.host.world(), ParticipantHandle(participant), seat)?,
                sent: BTreeMap::new(),
            })
        };
        Ok(match self.peer_endpoints.entry(peer) {
            Entry::Occupied(entry) => {
                let view = entry.into_mut();
                if view.seat != seat {
                    *view = open()?;
                }
                view
            },
            Entry::Vacant(entry) => entry.insert(open()?),
        })
    }

    fn answer_admitted_request(
        &mut self,
        request: &AdmittedEndpointRequest,
    ) -> Result<EndpointAnswer, String> {
        let peer_key = *request.peer_key.as_bytes();
        let participant = self
            .participant_for_peer(peer_key)
            .ok_or_else(|| "admitted peer has no native table participant binding".to_owned())?;
        if let Some(answer) = redirect::answer(&self.host, &request.call)? {
            return Ok(answer);
        }
        if let Some(answer) = self.checkpoint_answer(peer_key, &request.call) {
            return answer;
        }
        let wake = self.publication_wake.clone();
        let view = self.peer_view(peer_key, participant)?;
        match &request.call {
            EndpointCall::Snapshot(projection) => {
                let snapshot = view.endpoint.snapshot(projection.clone())?;
                view.sent
                    .insert(snapshot.session.0.clone(), snapshot.clone());
                Ok(EndpointAnswer::Snapshot(snapshot))
            },
            EndpointCall::Resource(resource) => view
                .endpoint
                .resource(resource.clone())
                .map(EndpointAnswer::Resource),
            EndpointCall::ResourceChunk(chunk) => {
                let whole = view.endpoint.resource(ResourceRequest {
                    session: chunk.session.clone(),
                    resource: chunk.resource,
                })?;
                Ok(EndpointAnswer::ResourceChunk(
                    chirograph::ResourceChunkResponse::slice(&whole, chunk.offset, chunk.length),
                ))
            },
            EndpointCall::Intent(intent) => {
                let result = view.endpoint.invoke(intent.clone())?;
                if result == IntentResult::Accepted {
                    if let Some(wake) = &wake {
                        wake();
                    }
                }
                Ok(EndpointAnswer::Intent(result))
            },
            EndpointCall::Resume(resume) => view.resume(resume).map(EndpointAnswer::Resume),
        }
    }
}

impl PeerView {
    fn resume(&mut self, request: &ResumeRequest) -> Result<ResumeReply, String> {
        let offer = self
            .endpoint
            .describe()
            .projections
            .into_iter()
            .find(|offer| offer.request.session == request.session)
            .ok_or_else(|| "resume names a page this table does not have".to_owned())?;
        let built = self.endpoint.snapshot(offer.request)?;
        let shown = request.engine_revision.as_ref().map(|shown| shown.cursor);
        let held = self.sent.insert(built.session.0.clone(), built.clone());
        if shown == Some(view::fingerprint(&built)?) {
            return Ok(ResumeReply::Current(ProjectionAck {
                session: built.session,
                epoch: built.scene.epoch,
                revision: built.scene.revision,
            }));
        }
        if let Some(held) = held {
            if held.scene.revision == request.revision
                && built.scene.revision > held.scene.revision
                && shown == Some(view::fingerprint(&held)?)
            {
                let from =
                    ResumeRequest::new(held.session.clone(), held.scene.epoch, held.scene.revision)
                        .with_engine(held.scene.engine_revision.clone());
                let mut retention = DeltaRetention::default();
                retention.advance(held);
                retention.advance(built.clone());
                if let Some(reply) = retention.resume(&from) {
                    return Ok(reply);
                }
            }
        }
        Ok(ResumeReply::Snapshot(Box::new(built)))
    }
}
