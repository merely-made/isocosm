use super::kept::{Table, WAITING_PROJECTION, sendable};
use super::worker::Settings;
use super::*;
use chirograph::{
    CarrierOutput, CarrierRequest, CarrierRequestBody, CarrierResponseBody, EndpointDescriptor,
    ProjectionOffer, ProjectionSnapshot, ResourceChunkRequest, ResourceRequest, ResumeReply,
    ResumeRequest,
};
use graphshell_client::pump::ItemPump;

const IDLE: Duration = Duration::from_millis(250);
const CARD_PART: u32 = 128 * 1024;
const MOST_CARD: u64 = 64 * 1_048_576;
const MOST_MISSED: u32 = 8;

mod link;
mod outbox;
mod replica;

use link::Link;

pub(super) enum Ended {
    Closed,
}

pub(super) struct Session<'a> {
    link: Link,
    table: &'a mut Table,
    settings: &'a Settings,
    descriptor: EndpointDescriptor,
    invitation: Invitation,
    successors: SuccessorCards,
    following: bool,
    missed: u32,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum SeatCard {
    Current(Card),
    Legacy(isonetry::family_network::invited::FamilyCard),
}

fn seat_card(
    settings: &Settings,
    invitation: &Invitation,
    successors: &SuccessorCards,
) -> Result<Card, String> {
    let saved = || {
        read_json(&settings.card_path).map(|card| match card {
            SeatCard::Current(card) => card,
            SeatCard::Legacy(old) => old.card,
        })
    };
    if let Some(successor) = successors.check(invitation, settings.peer, now_ms())? {
        return Ok(saved()
            .ok()
            .filter(|card| {
                card.session == successor.session
                    && card.version == successor.version
                    && card.owner.same_party(&successor.owner)
            })
            .unwrap_or_else(|| successor.clone()));
    }
    let card = saved()?;
    card.check(&TERMS, invitation)?;
    Ok(card)
}

fn connect(
    settings: &Settings,
    invitation: &Invitation,
    card: &Card,
) -> Result<(TableCarrier, transport::PeerID, TableStream), String> {
    let patience = settings.reach.patience();
    let held = settings
        .carrier
        .lock()
        .map_err(|_| "the table connection is unusable")?
        .clone();
    let carrier = match held.filter(|_| settings.reach.keeps_copies()) {
        Some(carrier) => carrier,
        None => {
            let address = CardAddress::parse(&card.ticket)?;
            let carrier = settings
                .handle
                .block_on(reach::guest(
                    &settings.reach,
                    &*settings.identity,
                    &TERMS,
                    settings.records,
                    &address,
                ))
                .map_err(|detail| {
                    eprintln!("[isocosm-guest] no connection was made: {detail}");
                    "This computer could not connect. Check your internet connection.".to_owned()
                })?;
            let previous = settings
                .carrier
                .lock()
                .map_err(|_| "the table connection is unusable")?
                .replace(carrier.clone());
            if let Some(previous) = previous {
                settings.handle.block_on(previous.close());
            }
            carrier
        },
    };
    let (owner, stream) = settings.handle.block_on(async {
        tokio::time::timeout(
            patience.connect,
            reach::dial(&carrier, &*settings.identity, &TERMS, invitation, card),
        )
        .await
        .map_err(|_| "table connection timed out".to_owned())?
    })?;
    Ok((carrier, owner, stream))
}

impl<'a> Session<'a> {
    pub(super) fn join(
        settings: &'a Settings,
        table: &'a mut Table,
        send: &dyn Fn(Event),
    ) -> Result<Self, String> {
        let invitation: Invitation = read_json(&settings.invitation_path)?;
        let successors = SuccessorCards::read(&settings.route_path)?;
        let card = seat_card(settings, &invitation, &successors)?;
        let (carrier, owner, stream) = connect(settings, &invitation, &card)?;
        #[cfg(test)]
        if let Ok(mut meters) = settings.meters.lock() {
            meters.push(stream.traffic());
        }
        let patience = settings.reach.patience();
        let mut link = Link {
            pump: ItemPump::new(stream),
            handle: settings.handle.clone(),
            next_id: 1,
            dirty: false,
            reply_within: patience.reply,
            last_heard: std::time::Instant::now(),
        };
        let opened = settings.handle.block_on(async {
            tokio::time::timeout(
                patience.reply,
                link.pump.open(chirograph::CapabilityProfile::default()),
            )
            .await
            .map_err(|_| "table open timed out".to_owned())?
            .map_err(|e| e.to_string())
        })?;
        if let Some(topic) = settings.author_topic {
            settings.handle.block_on(carrier.add_topic(owner, topic))?;
        }
        let mut session = Self {
            link,
            table,
            settings,
            descriptor: opened.descriptor,
            invitation,
            successors,
            following: false,
            missed: 0,
        };
        session.follow_redirect(false)?;
        session.refresh(send)?;
        send(Event::Connected(true));
        send(Event::Status(
            "Joined the table as an invited player".into(),
        ));
        session.bootstrap_replica(&carrier, owner, &card, send);
        outbox::send_waiting(&mut session, send)?;
        Ok(session)
    }

    pub(super) fn serve(
        &mut self,
        commands: &mut command::UnboundedReceiver<Command>,
        send: &dyn Fn(Event),
    ) -> Result<Ended, String> {
        enum Incoming {
            Action(Option<Command>),
            Item(Option<Vec<u8>>),
            Tick,
        }
        let heartbeat = self.settings.reach.patience().heartbeat;
        loop {
            if self.link.dirty {
                self.link.dirty = false;
                let willing = self.following && self.settings.request_path.is_some();
                if let Some(transfer) = self.follow_redirect(willing)? {
                    send(Event::Transfer(Box::new(transfer)));
                    return Ok(self.wait_for_handoff(commands, send));
                }
                self.refresh(send)?;
                continue;
            }
            if heartbeat.is_some_and(|every| self.link.last_heard.elapsed() >= every) {
                self.refresh(send)?;
                continue;
            }
            let ticking =
                self.following || self.settings.author_topic.is_some() || heartbeat.is_some();
            let link = &mut self.link;
            let incoming = self.settings.handle.block_on(async {
                tokio::select! {
                    action = commands.recv() => Ok::<_, String>(Incoming::Action(action)),
                    item = link.pump.recv() =>
                        Ok(Incoming::Item(item.map_err(|e| e.to_string())?)),
                    _ = tokio::time::sleep(IDLE), if ticking => Ok(Incoming::Tick),
                }
            })?;
            match incoming {
                Incoming::Action(None) => return Ok(Ended::Closed),
                Incoming::Action(Some(Command::Look(projection))) => self.table.look(projection),
                Incoming::Action(Some(Command::Invoke(action))) => self.act(action, send)?,
                #[cfg(test)]
                Incoming::Action(Some(Command::ReadResource(request, reply))) => {
                    let result = self
                        .link
                        .request(CarrierRequestBody::Resource(request))
                        .and_then(|body| match body {
                            CarrierResponseBody::Resource(resource) => Ok(resource),
                            _ => Err("the owner answered another request".into()),
                        });
                    let _ = reply.send(result);
                },
                Incoming::Item(Some(item)) => {
                    match chirograph::wire::decode::<CarrierOutput>(&item)
                        .map_err(|e| e.to_string())?
                    {
                        CarrierOutput::Notice(_) => self.link.dirty = true,
                        CarrierOutput::Response(_) => {
                            return Err("unexpected idle table response".into());
                        },
                    }
                },
                Incoming::Item(None) => return Err("owner disconnected".into()),
                Incoming::Tick => send(Event::Tick),
            }
        }
    }

    fn wait_for_handoff(
        &mut self,
        commands: &mut command::UnboundedReceiver<Command>,
        send: &dyn Fn(Event),
    ) -> Ended {
        while !commands.is_closed() {
            let next = self
                .settings
                .handle
                .block_on(async { tokio::time::timeout(IDLE, commands.recv()).await });
            match next {
                Ok(None) => break,
                Ok(Some(_)) => send(Event::Status(
                    "Wait for the accepted handoff before acting".into(),
                )),
                Err(_) => send(Event::Tick),
            }
        }
        Ended::Closed
    }

    fn act(&mut self, action: VttActionRequest, send: &dyn Fn(Event)) -> Result<(), String> {
        if action.projection == WAITING_PROJECTION {
            self.table.tidy(&action);
            send(Event::Projections(self.table.views(true)));
            return Ok(());
        }
        if let Err(words) = sendable(&action) {
            send(Event::Status(words));
            return Ok(());
        }
        let name = self.table.name_of(&action).unwrap_or_else(|| "that".into());
        let intent = match invocation(self.table.snapshots(), action) {
            Ok(intent) => intent,
            Err(error) => {
                send(Event::Outcome(Err(error)));
                return Ok(());
            },
        };
        let answer = match self.link.request_all(vec![CarrierRequestBody::Intent(intent)]) {
            Ok(mut answers) => answers.pop().ok_or("the owner sent no answer")?,
            Err(error) => {
                send(Event::Status(self.table.cut_off(&name)));
                return Err(error);
            },
        };
        let outcome = answer.and_then(|body| match body {
            CarrierResponseBody::Intent(result) => Ok(result),
            _ => Err("the owner answered another request".into()),
        });
        send(Event::Outcome(outcome));
        self.link.dirty = true;
        Ok(())
    }

    fn refresh(&mut self, send: &dyn Fn(Event)) -> Result<(), String> {
        let offers: Vec<ProjectionOffer> = self
            .descriptor
            .projections
            .iter()
            .filter(|offer| !redirect::is_route(&offer.request.session))
            .cloned()
            .collect();
        self.table.offered(&offers);
        let (first, rest): (Vec<_>, Vec<_>) = offers
            .into_iter()
            .partition(|offer| self.table.wanted_first(&offer.request.session.0));
        for part in [first, rest] {
            if part.is_empty() {
                continue;
            }
            self.refresh_part(&part)?;
            send(Event::Projections(self.table.views(true)));
        }
        self.table.save();
        Ok(())
    }

    fn refresh_part(&mut self, offers: &[ProjectionOffer]) -> Result<(), String> {
        let mut asks = Vec::with_capacity(offers.len());
        for offer in offers {
            asks.push(match self.table.snapshot(&offer.request.session.0) {
                Some(held) => CarrierRequestBody::Resume(
                    ResumeRequest::new(held.session.clone(), held.scene.epoch, held.scene.revision)
                        .with_engine(Some(chirograph::EngineRevision {
                            session: held.session.0.clone(),
                            cursor: fingerprint(held)?,
                            digest: String::new(),
                        })),
                ),
                None => CarrierRequestBody::Snapshot(offer.request.clone()),
            });
        }
        let answers = self.link.request_all(asks)?;
        let mut fresh = Vec::with_capacity(offers.len());
        for (offer, answer) in offers.iter().zip(answers) {
            let id = &offer.request.session.0;
            let next = match answer? {
                CarrierResponseBody::Snapshot(snapshot) => Some(*snapshot),
                CarrierResponseBody::Resume(reply) => self.resumed(id, reply),
                _ => return Err("the owner answered another request".into()),
            };
            let next = match next {
                Some(snapshot) => snapshot,
                None => match self
                    .link
                    .request(CarrierRequestBody::Snapshot(offer.request.clone()))?
                {
                    CarrierResponseBody::Snapshot(snapshot) => *snapshot,
                    _ => return Err("the owner answered another request".into()),
                },
            };
            if next.session != offer.request.session {
                return Err("table snapshot belongs to another projection session".into());
            }
            fresh.push(next);
        }
        if self.fetch_missing(&fresh)? {
            self.missed = 0;
            fresh.into_iter().for_each(|snapshot| self.table.hold(snapshot));
        } else if self.missed < MOST_MISSED {
            self.missed += 1;
            self.link.dirty = true;
        } else {
            return Err("the table keeps changing faster than it arrives".into());
        }
        Ok(())
    }

    fn resumed(&self, id: &str, reply: ResumeReply) -> Option<ProjectionSnapshot> {
        match reply {
            ResumeReply::Snapshot(snapshot) => Some(*snapshot),
            ResumeReply::Current(ack) => {
                let mut held = self.table.snapshot(id)?.clone();
                held.scene.epoch = ack.epoch;
                held.scene.revision = ack.revision;
                Some(held)
            },
            ResumeReply::Diffs(diffs) => {
                let mut held = self.table.snapshot(id)?.clone();
                for diff in diffs {
                    held.scene.apply_diff_staged(&diff.scene).ok()?;
                    held.presentation.apply_changes(&diff.presentation);
                }
                Some(held)
            },
        }
    }

    fn fetch_missing(&mut self, fresh: &[ProjectionSnapshot]) -> Result<bool, String> {
        let missing = self.table.missing_cards(fresh).into_iter();
        let mut wanted: Vec<_> =
            missing.map(|request| (request, chirograph::ResourceAssembly::new())).collect();
        while !wanted.is_empty() {
            let asks = wanted
                .iter()
                .map(|(request, held)| {
                    CarrierRequestBody::ResourceChunk(ResourceChunkRequest {
                        session: request.session.clone(),
                        resource: request.resource,
                        offset: held.received(),
                        length: CARD_PART,
                    })
                })
                .collect();
            let answers = self.link.request_all(asks)?;
            let mut unfinished = Vec::new();
            for ((request, mut held), answer) in wanted.into_iter().zip(answers) {
                let part = match answer {
                    Ok(CarrierResponseBody::ResourceChunk(part)) => part,
                    Ok(_) => return Err("the owner answered another request".into()),
                    Err(_) => return Ok(false),
                };
                if part.session != request.session || part.resource != request.resource {
                    return Err("the owner sent a different card".into());
                }
                if part.total_len > MOST_CARD {
                    return Err("the owner sent a card that is too large".into());
                }
                let before = held.received();
                match held.accept(&part).map_err(|error| error.to_string())? {
                    Some(bytes) => {
                        self.table.keep_card(ResourceResponse::new(request.session, bytes));
                    },
                    None if held.received() == before => {
                        return Err("the owner stopped partway through a card".into());
                    },
                    None => unfinished.push((request, held)),
                }
            }
            wanted = unfinished;
        }
        Ok(true)
    }
}
