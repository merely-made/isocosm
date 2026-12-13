//! Hosting the table for invited peers (isocosm case 1060).
//!
//! The transport is this device's carrier under the table's label, and the
//! record key signs in the owner's custody (dramatis persona document D92,
//! D94). The owner publishes a family card into a handoff folder; a guest's
//! contact file dropped there is invited (one accepted record joins and
//! binds its participant) and its invitation written back beside it, so the
//! files can be carried to another machine. Admitted sessions are served
//! through the owner thread's request pump. A separately selected replica
//! contact may also receive the signed full-world checkpoint and record log.

use super::*;
use crate::campaign_authoring::{AuthoringOptions, AuthoringPort};
use super::invite::{RECORD_SALT, REPLICA_TERMS, ReplicaOffer, TERMS, now_ms};
use graphshell_host::invitation::{Card, Contact, Invitation, Signer};
use isonetry::family_network::{
    FamilyRecordAccess, FamilyHostNetwork, FamilyRecordBatch, FamilyRecordOutbox,
    MAX_FAMILY_RECORD_BATCH_BYTES,
    invited::{self, FamilyCard},
    handoff::{HandoffHead, HandoffRequest, SignedHandoff},
    stream::{carrier, lifecycle},
};
use std::io::Read;
use std::path::PathBuf;

type Stream = transport::IrohStream;
type PendingPeer = (notochord::AdmittedSession<Stream>, tokio::sync::OwnedSemaphorePermit);

pub(crate) const CARD_FILE: &str = "table.card.json";
const CONTACT_SUFFIX: &str = ".contact.json";
const INVITATION_SUFFIX: &str = ".invitation.json";
pub(crate) const INVITATION_LIFETIME_MS: u64 = 7 * 24 * 60 * 60 * 1000;
const MAX_HANDOFF_BYTES: u64 = 65_536;

/// The owner's hosting of one table.
pub(crate) struct HostNet {
    runtime: tokio::runtime::Runtime,
    signer: Arc<dyn Signer + Send + Sync>,
    transport: Arc<murm_sync::IrohOverlay>,
    handoff: PathBuf,
    handoff_dirty: Arc<std::sync::atomic::AtomicBool>,
    admitted: std::sync::mpsc::Receiver<PendingPeer>,
    outbox: Option<FamilyRecordOutbox>,
    record_topic: Option<([u8; 32], FamilyRecordAccess)>,
    published_handoff: Option<chirograph::ContentHash>,
    transfer_to: Option<PathBuf>,
    can_invite: bool,
    authoring: Option<AuthoringPort>,
}

pub(crate) fn replica_file(contact: &Contact) -> String {
    let key: String = contact.peer().iter().map(|byte| format!("{byte:02x}")).collect();
    format!("guest-{key}.replica.json")
}

pub(crate) fn successor_request_file(contact: &Contact) -> String {
    replica_file(contact).replace(".replica.json", ".successor-request.json")
}

pub(crate) fn write_json(path: &std::path::Path, value: &impl serde::Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_HANDOFF_BYTES {
        return Err(format!("{} is too large for a handoff file", path.display()));
    }
    cosmograph_host::file_save::replace(path, &bytes).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn read_json<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Result<T, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?
        .take(MAX_HANDOFF_BYTES + 1).read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > MAX_HANDOFF_BYTES {
        return Err(format!("{} is too large for a handoff file", path.display()));
    }
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

impl FamilyTable {
    /// Publish the seat card and begin admission. An explicitly selected contact
    /// additionally receives its own signed replica offer and authenticated log lane.
    pub(crate) fn host_peers(&mut self, signer: Arc<dyn Signer + Send + Sync>, handoff: PathBuf,
        replica_contact: Option<Contact>, wake: Arc<dyn Fn() + Send + Sync>) -> Result<HostNet, String> {
        self.host_peers_with_authoring(signer, handoff, replica_contact, wake, None)
    }

    pub(crate) fn host_peers_with_authoring(&mut self, signer: Arc<dyn Signer + Send + Sync>, handoff: PathBuf,
        replica_contact: Option<Contact>, wake: Arc<dyn Fn() + Send + Sync>,
        authoring: Option<AuthoringOptions>) -> Result<HostNet, String> {
        std::fs::create_dir_all(&handoff).map_err(|e| format!("{}: {e}", handoff.display()))?;
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()
            .map_err(|e| e.to_string())?;
        let identity: &dyn personae::IdentityProvider = &*signer;
        let owner = signer.master_public_key().to_bytes();
        if self.owner_root(&*signer)? != owner { return Err("only the table's recorded owner can host it".into()); }
        let transport = Arc::new(runtime.block_on(invited::bind(&*signer, &TERMS, replica_contact.is_some() || authoring.is_some()))?);
        let session = self.invitation_session();
        let card = Card { version: graphshell_host::invitation::VERSION, session, owner: Contact::create(&*signer, &TERMS)?,
            ticket: runtime.block_on(transport.ticket()).map_err(|e| e.to_string())? };
        self.checkpoint = None;
        let mut record_topic = None;
        let outbox = if let Some(contact) = replica_contact {
            let now = now_ms();
            let (seat, _) = self.invite(&*signer, contact.clone(), now, now + INVITATION_LIFETIME_MS)?;
            let expires = seat.grant.certificate.expires_at_ms.ok_or("seat invitation has no expiry")?;
            let grant = Invitation::issue(&*signer, &REPLICA_TERMS, session, contact.clone(), false, now, expires)?;
            let access = FamilyRecordAccess::until(contact.peer(), expires);
            let topic = invited::topic(&TERMS, owner, session);
            let network = runtime.block_on(FamilyHostNetwork::join(&transport,
                murm_replication::MunimentStore::new(muniment::MemoryBackend::new()), self.host.session(), topic,
                invited::record_key(signer.clone(), RECORD_SALT.as_bytes())?, access, isonetry::family::WireLimits::default()))
                .map_err(|e| e.to_string())?;
            if self.durable {
                let batch = FamilyRecordBatch::persisted(self.host.persisted_suffix_after(0)?)?;
                runtime.block_on(network.publish_batch(&batch))?;
            }
            let (outbox, mut batches) = FamilyRecordOutbox::channel(8, MAX_FAMILY_RECORD_BATCH_BYTES)?;
            if outbox.try_forward(&self.host)? > 0 {
                let batch = batches.try_recv().map_err(|e| e.to_string())?;
                runtime.block_on(network.publish_batch(&batch))?;
            }
            let resource = runtime.block_on(network.signed_checkpoint(self.host.checkpoint()?,
                chirograph::ProjectionSession("isocosm-family-checkpoint".into())))?;
            let offer = ReplicaOffer { grant, card: FamilyCard { version: FamilyCard::VERSION, card: card.clone(),
                records: invited::record_attestation(identity, RECORD_SALT.as_bytes())?,
                checkpoint: resource.descriptor().clone() } };
            write_json(&handoff.join(replica_file(&contact)), &offer)?;
            self.checkpoint = Some((access, resource));
            record_topic = Some((topic, access));
            runtime.spawn(async move {
                let expiry = tokio::time::sleep(std::time::Duration::from_millis(expires.saturating_sub(now_ms())));
                tokio::pin!(expiry);
                loop {
                    tokio::select! {
                        biased;
                        _ = &mut expiry => break,
                        batch = batches.recv() => {
                            let Some(batch) = batch else { break; };
                            if let Err(error) = network.publish_batch(&batch).await {
                                eprintln!("[isocosm-family] record publication failed: {error}");
                                break;
                            }
                        }
                    }
                }
                let _ = network.leave_and_wait().await;
            });
            Some(outbox)
        } else { None };
        let mut network = self.open_admission(runtime, signer, transport, handoff, card, outbox, record_topic, true, wake.clone())?;
        network.attach_authoring(authoring, &self.host, self.founded_here, wake)?;
        Ok(network)
    }

    /// Keep the named replica's already bound carrier when becoming host.
    /// The old owner still issues invitations; becoming the sequencer is not
    /// permission to issue grants or automatically keep a full-record lane.
    pub(crate) fn successor_peers(&mut self, runtime: tokio::runtime::Runtime,
        signer: Arc<dyn Signer + Send + Sync>, transport: Arc<murm_sync::IrohOverlay>, handoff: PathBuf,
        card: Card, wake: Arc<dyn Fn() + Send + Sync>) -> Result<HostNet, String> {
        self.open_admission(runtime, signer, transport, handoff, card, None, None, false, wake)
    }

    /// Reopen the successor's own ledger with the original seat and the
    /// exact retained lease. The old owner's file remains frozen.
    pub(crate) fn resume_successor(path: &Path, signer: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf, wake: Arc<dyn Fn() + Send + Sync>, authoring: Option<AuthoringOptions>) -> Result<(Self, HostNet), String> {
        let host = FamilyHost::resume_file(path, Execution::Grouped, FamilyLimits::default(), FamilyLedgerLimits::default())?;
        let party = Contact::create(&*signer, &TERMS)?;
        let mut table = Self::successor(host, party.peer())?;
        let owner = &table.access.invitations.first().ok_or("the saved table has no invitation authority")?.owner;
        let cards = redirect::SuccessorCards::read(&handoff.join(redirect::FILE))?;
        let now = now_ms();
        cards.check_chain(table.host.session(), owner, now)?;
        let lease = cards.last().ok_or("the folder has no signed successor card")?;
        let previous = cards.predecessor();
        let predecessor = previous.map_or(owner, |prior| &prior.route.successor.owner);
        lease.take_host(&TERMS, &table.host, predecessor, previous, &*signer, now)?;
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()
            .map_err(|error| error.to_string())?;
        let transport = Arc::new(runtime.block_on(invited::bind(&*signer, &TERMS, authoring.is_some()))?);
        let mut card = lease.route.successor.clone();
        card.ticket = runtime.block_on(transport.ticket()).map_err(|error| error.to_string())?;
        let mut network = table.successor_peers(runtime, signer, transport, handoff, card, wake.clone())?;
        network.attach_authoring(authoring, &table.host, false, wake)?;
        Ok((table, network))
    }

    fn open_admission(&mut self, runtime: tokio::runtime::Runtime,
        signer: Arc<dyn Signer + Send + Sync>, transport: Arc<murm_sync::IrohOverlay>, handoff: PathBuf,
        card: Card, outbox: Option<FamilyRecordOutbox>, record_topic: Option<([u8; 32], FamilyRecordAccess)>,
        can_invite: bool, wake: Arc<dyn Fn() + Send + Sync>) -> Result<HostNet, String> {
        let owner = self.owner_root(&*signer)?;
        let session = self.invitation_session();
        write_json(&handoff.join(CARD_FILE), &card)?;
        // External handoffs can arrive while the window is asleep. All local writers
        // atomically replace files, and copied files can also change in place.
        let handoff_dirty = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let dirty = handoff_dirty.clone();
        let watched = handoff.clone();
        let handoff_wake = Arc::clone(&wake);
        runtime.spawn(async move {
            let mut previous = BTreeMap::new();
            loop {
                let current: BTreeMap<_, _> = std::fs::read_dir(&watched).into_iter().flatten().flatten()
                    .filter_map(|entry| {
                        let name = entry.file_name();
                        let text = name.to_str()?;
                        if !(text.ends_with(CONTACT_SUFFIX) || text.ends_with(INVITATION_SUFFIX)
                            || text.ends_with(".successor-request.json")) { return None; }
                        let metadata = entry.metadata().ok()?;
                        Some((name, (metadata.len(), metadata.modified().ok()?)))
                    }).collect();
                if current != previous {
                    dirty.store(true, std::sync::atomic::Ordering::Release);
                    handoff_wake();
                    previous = current;
                }
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        });
        self.publication_wake = Some(Arc::clone(&wake));
        let (admitted_tx, admitted) = std::sync::mpsc::sync_channel(MAX_ADMITTED_FAMILY_STREAMS);
        let slots = Arc::new(tokio::sync::Semaphore::new(MAX_ADMITTED_FAMILY_STREAMS));
        let accepting = Arc::clone(&transport);
        let policy = invited::policy(&TERMS, owner, session);
        runtime.spawn(async move {
            let check = move |principal: &notochord::AdmittedPrincipal, _: &[_]| invited::serves(&TERMS, session, principal);
            loop {
                let accepted = carrier::accept_projection_session_with(accepting.as_ref(), &policy,
                    &notochord::RevocationLedger::default(), now_ms(), 0, &check).await;
                match accepted {
                    Ok(Ok(session)) => {
                        let Ok(slot) = Arc::clone(&slots).try_acquire_owned() else {
                            eprintln!("[isocosm-family] admitted-stream limit reached");
                            continue;
                        };
                        match admitted_tx.try_send((session, slot)) {
                            Ok(()) => {},
                            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => break,
                            Err(std::sync::mpsc::TrySendError::Full(_)) => continue,
                        }
                        wake();
                    },
                    Ok(Err(refusal)) => eprintln!("[isocosm-family] peer refused: {refusal:?}"),
                    Err(error) => {
                        eprintln!("[isocosm-family] accept stopped: {error}");
                        break;
                    },
                }
            }
        });
        Ok(HostNet { runtime, signer, transport, handoff, handoff_dirty, admitted, outbox, record_topic,
            published_handoff: None, transfer_to: None, can_invite, authoring: None })
    }

    /// The signed checkpoint, served to an admitted peer that asks for exactly it.
    pub(crate) fn checkpoint_answer(&self, peer: [u8; 32], call: &EndpointCall) -> Option<Result<EndpointAnswer, String>> {
        let (access, resource) = self.checkpoint.as_ref()?;
        if !access.permits(peer, now_ms()) { return None; }
        match call {
            EndpointCall::Resource(request) => resource.respond(request).map(|r| Ok(EndpointAnswer::Resource(r))),
            EndpointCall::ResourceChunk(chunk) if chunk.session == resource.descriptor().projection_session
                && chunk.resource == resource.descriptor().resource => Some(Ok(EndpointAnswer::ResourceChunk(
                chirograph::ResourceChunkResponse::slice(resource.response(), chunk.offset, chunk.length)))),
            _ => None,
        }
    }
}

impl HostNet {
    pub(crate) fn attach_authoring(
        &mut self, options: Option<AuthoringOptions>, host: &FamilyHost, founded_here: bool,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(), String> {
        if let Some(options) = options {
            let mut port = self.runtime.block_on(options.attach(&self.transport, self.signer.clone()))?;
            self.runtime.block_on(port.confirm_pending_rule(host, founded_here))?;
            self.retain_authoring(port, wake);
        }
        Ok(())
    }

    pub(crate) fn retain_authoring(&mut self, port: AuthoringPort, wake: Arc<dyn Fn() + Send + Sync>) {
        self.authoring = Some(port);
        self.runtime.spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                wake();
            }
        });
    }

    pub(crate) fn take_drafts(&mut self) -> Option<Option<isocosm_views::DraftPane>> {
        self.authoring.as_mut().and_then(AuthoringPort::take_drafts)
    }

    pub(crate) fn publish_drafts(
        &mut self, table: &FamilyTable, request: isocosm_views::DraftPublish,
    ) -> Result<(), String> {
        let editor = self.authoring.as_mut().ok_or("This window has no authoring scope.")?;
        self.runtime.block_on(editor.publish(&table.host, request))
    }
    /// The owner thread's turn: invite new contacts, serve newly admitted
    /// sessions, and hand accepted records to the publisher. Returns the new
    /// sessions' request pumps and anything worth showing.
    pub(crate) fn tick(&mut self, table: &mut FamilyTable, wake: Arc<dyn Fn() + Send + Sync>)
    -> (Vec<AdmittedRequestPump>, Vec<String>) {
        let mut notes = Vec::new();
        if self.handoff_dirty.swap(false, std::sync::atomic::Ordering::AcqRel) {
            if self.can_invite {
                if let Err(error) = self.invite_contacts(table, &mut notes) { notes.push(error); }
            }
            if let Err(error) = self.try_transfer(table) { notes.push(error); }
        }
        if let Err(error) = self.publish_redirect(table) { notes.push(error); }
        let mut pumps = Vec::new();
        while let Ok((mut session, slot)) = self.admitted.try_recv() {
            match table.admitted_endpoint(&session, Arc::clone(&wake)) {
                Ok((mut bridge, pump)) => {
                    if let Some((topic, _)) = self.record_topic.filter(|(_, access)| access.permits(session.principal.subject, now_ms())) {
                        if let Ok(peer) = transport::PeerID::from_bytes(&session.principal.subject) {
                            let _ = self.runtime.block_on(self.transport.add_topics(peer, &[murm_sync::sync_overlay_topic(topic)]));
                        }
                    }
                    if let Some(port) = &self.authoring {
                        if let Ok(peer) = transport::PeerID::from_bytes(&session.principal.subject) {
                            let _ = self.runtime.block_on(self.transport.add_topics(peer, &[port.topic()]));
                        }
                    }
                    pumps.push(pump);
                    notes.push(format!("A peer joined as participant {}",
                        table.participant_for_peer(session.principal.subject).unwrap_or_default()));
                    let handle = self.runtime.handle().clone();
                    let expires = session.claims.delegations.iter().filter_map(|cert| cert.certificate.expires_at_ms).min();
                    let wake = Arc::clone(&wake);
                    std::thread::spawn(move || {
                        handle.block_on(async move {
                            let authority = lifecycle::SessionAuthority::retain_admitted(&session);
                            let mut resume = |bridge: &mut BridgeEndpoint, request| bridge.resume(request).map_err(|e| e.to_string());
                            let ledger = std::sync::RwLock::new(notochord::RevocationLedger::default());
                            if let Err(error) = graphshell_host::session_notices::serve_admitted_session_notifying_checked(&mut session, &authority, &ledger,
                                &mut bridge, &mut resume, now_ms, std::time::Duration::from_millis(100),
                                |_| expires.is_none_or(|end| now_ms() <= end)).await {
                                eprintln!("[isocosm-family] peer session ended: {error}");
                            }
                        });
                        drop(slot);
                        wake();
                    });
                },
                Err(error) => notes.push(format!("Peer refused: {error}")),
            }
        }
        if let Some(outbox) = self.outbox.as_ref().filter(|_| self.record_topic.is_some_and(|(_, access)| access.is_live(now_ms()))) {
            if let Err(error) = outbox.try_forward(&table.host) { notes.push(error); }
        } else {
            // Projection-only hosting consumes accepted publications locally. Durable history remains on the host.
            table.host.drain_records();
        }
        if let Some(port) = &mut self.authoring {
            match self.runtime.block_on(port.refresh(Some(&table.host))) {
                Ok(Some(count)) => notes.push(format!("Updated local campaign draft export ({count} records)")),
                Ok(None) => {},
                Err(error) => notes.push(format!("Campaign draft export refused: {error}")),
            }
            notes.extend(port.take_pending_note());
        }
        (pumps, notes)
    }

    pub(crate) fn request_transfer(&mut self, preferred: &Contact) -> Result<(), String> {
        if !self.record_topic.is_some_and(|(_, grant)| grant.permits(preferred.peer(), now_ms())) {
            return Err("the named successor needs this table's independent live replication grant".into());
        }
        self.transfer_to = Some(self.handoff.join(successor_request_file(preferred)));
        self.handoff_dirty.store(true, std::sync::atomic::Ordering::Release);
        Ok(())
    }

    fn try_transfer(&mut self, table: &mut FamilyTable) -> Result<(), String> {
        let Some(path) = self.transfer_to.as_ref().filter(|path| path.exists()) else { return Ok(()); };
        if !table.durable || self.outbox.is_none() {
            return Err("host transfer needs a durable table and its accepted-record publisher".into());
        }
        let request: HandoffRequest = read_json(path)?;
        let now = now_ms();
        let contact = &request.candidate.owner;
        let (_, access) = self.record_topic.ok_or("the successor needs a live replica grant")?;
        if !access.permits(contact.peer(), now) || table.participant_for_peer(contact.peer()).is_none() {
            return Err("the named successor has no independently admitted seat and replica grant".into());
        }
        request.check(&TERMS, table.invitation_session(), now)?;
        let checkpoint = table.host.checkpoint()?;
        let head = HandoffHead { sequence: checkpoint.sequence, digest: checkpoint.parent_digest };
        let cards = redirect::SuccessorCards::read(&self.handoff.join(redirect::FILE))?;
        let old = Contact::create(&*self.signer, &TERMS)?;
        let signed = SignedHandoff::issue(&*self.signer, &TERMS, cards.last(), request.candidate, head, now)?;
        signed.freeze_host(&TERMS, &table.host, &old, cards.last(), access, now)?;
        self.transfer_to = None;
        Ok(())
    }

    fn invite_contacts(&self, table: &mut FamilyTable, notes: &mut Vec<String>) -> Result<(), String> {
        let entries = std::fs::read_dir(&self.handoff).map_err(|e| format!("{}: {e}", self.handoff.display()))?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(stem) = name.strip_suffix(CONTACT_SUFFIX) else { continue };
            match self.invite_contact(table, &entry.path(), stem) {
                Ok(Some(participant)) => notes.push(format!("Invited {stem} as participant {participant}")),
                Ok(None) => {},
                Err(error) => notes.push(format!("Contact {stem} not invited: {error}")),
            }
        }
        Ok(())
    }

    fn publish_redirect(&mut self, table: &FamilyTable) -> Result<(), String> {
        let Some(route) = SignedHandoff::frozen_route(&table.host)? else { return Ok(()); };
        let address = route.id()?;
        if self.published_handoff != Some(address) {
            let path = self.handoff.join(redirect::FILE);
            redirect::SuccessorCards::read(&path)?.save_next(&path, route)?;
            self.published_handoff = Some(address);
        }
        Ok(())
    }

    fn invite_contact(&self, table: &mut FamilyTable, path: &std::path::Path, stem: &str)
    -> Result<Option<cosmograph::schema::Id>, String> {
        let contact: Contact = read_json(path)?;
        let now = now_ms();
        let (invitation, participant) = table.invite(&*self.signer, contact, now, now + INVITATION_LIFETIME_MS)?;
        let invitation_path = self.handoff.join(format!("{stem}{INVITATION_SUFFIX}"));
        if read_json::<Invitation>(&invitation_path).is_ok_and(|prior| prior == invitation) {
            return Ok(None);
        }
        write_json(&invitation_path, &invitation)?;
        Ok(Some(participant))
    }

    pub(crate) fn close(self) {
        let transport = Arc::clone(&self.transport);
        let _ = self.runtime.block_on(async move { transport.close().await });
    }
}
