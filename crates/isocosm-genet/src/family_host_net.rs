use super::invite::{RECORD_SALT, REPLICA_TERMS, ReplicaOffer, TERMS, now_ms};
use super::*;
use crate::campaign_authoring::{AuthoringOptions, AuthoringPort};
use graphshell_host::invitation::{Card, Contact, Invitation, Signer};
use isonetry::family_network::{
    FamilyHostNetwork, FamilyRecordAccess, FamilyRecordOutbox,
    MAX_FAMILY_RECORD_BATCH_BYTES,
    handoff::{HandoffHead, HandoffRequest, SignedHandoff},
    invited::{self, FamilyCard},
    reach::{self, Reach, Replayed, TableCarrier, TablePolicies, TableStream},
    stream::{carrier, lifecycle},
};
use std::io::Read;
use std::path::PathBuf;
use transport::Transport;

type Stream = Replayed<TableStream>;
type PendingPeer = (
    notochord::AdmittedSession<Stream>,
    tokio::sync::OwnedSemaphorePermit,
);

pub(crate) const CARD_FILE: &str = "table.card.json";
const CONTACT_SUFFIX: &str = ".contact.json";
const INVITATION_SUFFIX: &str = ".invitation.json";
pub(crate) const INVITATION_LIFETIME_MS: u64 = 7 * 24 * 60 * 60 * 1000;
const MAX_HANDOFF_BYTES: u64 = 65_536;
const INTRODUCTION_DEADLINE_MS: u32 = 30_000;

#[path = "family_host_net/serve.rs"]
mod serve;

pub(crate) struct HostNet {
    runtime: tokio::runtime::Runtime,
    signer: Arc<dyn Signer + Send + Sync>,
    transport: TableCarrier,
    serving: BTreeMap<[u8; 32], tokio::sync::oneshot::Sender<()>>,
    handoff: PathBuf,
    handoff_dirty: Arc<std::sync::atomic::AtomicBool>,
    admitted: std::sync::mpsc::Receiver<PendingPeer>,
    outbox: Option<FamilyRecordOutbox>,
    record_topic: Option<([u8; 32], FamilyRecordAccess)>,
    published_handoff: Option<chirograph::ContentHash>,
    transfer_to: Option<PathBuf>,
    can_invite: bool,
    renews_expired: bool,
    authoring: Option<AuthoringPort>,
}

pub(crate) struct Bound {
    runtime: tokio::runtime::Runtime,
    transport: TableCarrier,
    ticket: String,
}

impl Bound {
    pub(crate) fn close(self) {
        self.runtime.block_on(self.transport.close());
    }
}

pub(crate) fn bind(
    reach: &Reach,
    signer: &Arc<dyn Signer + Send + Sync>,
    records: bool,
) -> Result<Bound, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let (transport, ticket) =
        runtime.block_on(reach::host(reach, &**signer, &TERMS, records))?;
    Ok(Bound { runtime, transport, ticket })
}

pub(crate) fn replica_file(contact: &Contact) -> String {
    let key: String = contact
        .peer()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("guest-{key}.replica.json")
}

pub(crate) fn successor_request_file(contact: &Contact) -> String {
    replica_file(contact).replace(".replica.json", ".successor-request.json")
}

pub(crate) fn write_json(
    path: &std::path::Path,
    value: &impl serde::Serialize,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_HANDOFF_BYTES {
        return Err(format!(
            "{} is too large for a handoff file",
            path.display()
        ));
    }
    cosmograph_host::file_save::replace(path, &bytes)
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn seated_besides(free: usize, holds_slot: bool) -> u32 {
    let taken = MAX_ADMITTED_FAMILY_STREAMS.saturating_sub(free);
    u32::try_from(taken.saturating_sub(usize::from(holds_slot))).unwrap_or(u32::MAX)
}

pub(crate) fn read_json<T: serde::de::DeserializeOwned>(
    path: &std::path::Path,
) -> Result<T, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .take(MAX_HANDOFF_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > MAX_HANDOFF_BYTES {
        return Err(format!(
            "{} is too large for a handoff file",
            path.display()
        ));
    }
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

impl FamilyTable {
    pub(crate) fn host_peers(
        &mut self,
        identity: Arc<dyn Signer + Send + Sync>,
        folder: PathBuf,
        replica: Option<Contact>,
        reach: Reach,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<HostNet, String> {
        self.host_peers_with_authoring(identity, folder, replica, reach, wake, None)
    }

    pub(crate) fn host_peers_with_authoring(
        &mut self,
        signer: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf,
        replica_contact: Option<Contact>,
        reach: Reach,
        wake: Arc<dyn Fn() + Send + Sync>,
        authoring: Option<AuthoringOptions>,
    ) -> Result<HostNet, String> {
        let records = replica_contact.is_some() || authoring.is_some();
        if records && !reach.keeps_copies() {
            return Err("A backup copy and campaign drafts need the internet or this network, not Reticulum.".into());
        }
        let bound = bind(&reach, &signer, records)?;
        self.host_bound(bound, signer, handoff, replica_contact, wake, authoring)
    }

    pub(crate) fn host_bound(
        &mut self,
        bound: Bound,
        signer: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf,
        replica_contact: Option<Contact>,
        wake: Arc<dyn Fn() + Send + Sync>,
        authoring: Option<AuthoringOptions>,
    ) -> Result<HostNet, String> {
        std::fs::create_dir_all(&handoff).map_err(|e| format!("{}: {e}", handoff.display()))?;
        let identity: &dyn personae::IdentityProvider = &*signer;
        let owner = signer.master_public_key().to_bytes();
        if self.owner_root(&*signer)? != owner {
            return Err("only the table's recorded owner can host it".into());
        }
        let Bound { runtime, transport, ticket } = bound;
        let session = self.invitation_session();
        let card = Card {
            version: graphshell_host::invitation::VERSION,
            session,
            owner: Contact::create(&*signer, &TERMS)?,
            ticket,
        };
        self.checkpoint = None;
        let mut record_topic = None;
        let outbox = if let Some(contact) = replica_contact {
            let now = now_ms();
            let (seat, _) =
                self.invite(&*signer, contact.clone(), now, now + INVITATION_LIFETIME_MS)?;
            let expires = seat
                .grant
                .certificate
                .expires_at_ms
                .ok_or("seat invitation has no expiry")?;
            let grant = Invitation::issue(
                &*signer,
                &REPLICA_TERMS,
                session,
                contact.clone(),
                false,
                now,
                expires,
            )?;
            let access = FamilyRecordAccess::until(contact.peer(), expires);
            let topic = invited::topic(&TERMS, owner, session);
            let overlay = transport
                .overlay()
                .ok_or("a backup copy needs the internet or this network")?;
            let network = runtime
                .block_on(FamilyHostNetwork::join(
                    overlay,
                    murm_replication::MunimentStore::new(muniment::MemoryBackend::new()),
                    self.host.session(),
                    topic,
                    invited::record_key(signer.clone(), RECORD_SALT.as_bytes())?,
                    access,
                    isonetry::family::WireLimits::default(),
                ))
                .map_err(|e| e.to_string())?;
            let (outbox, mut batches) =
                FamilyRecordOutbox::channel(8, MAX_FAMILY_RECORD_BATCH_BYTES)?;
            self.host.drain_records();
            let resource = runtime.block_on(network.signed_checkpoint(
                self.host.checkpoint()?,
                chirograph::ProjectionSession("isocosm-family-checkpoint".into()),
            ))?;
            let offer = ReplicaOffer {
                grant,
                card: FamilyCard {
                    version: FamilyCard::VERSION,
                    card: card.clone(),
                    records: invited::record_attestation(identity, RECORD_SALT.as_bytes())?,
                    checkpoint: resource.descriptor().clone(),
                },
            };
            write_json(&handoff.join(replica_file(&contact)), &offer)?;
            outbox.include_advances(&self.host);
            self.checkpoint = Some((access, resource));
            record_topic = Some((topic, access));
            runtime.spawn(async move {
                let expiry = tokio::time::sleep(std::time::Duration::from_millis(
                    expires.saturating_sub(now_ms()),
                ));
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
        } else {
            None
        };
        let mut network = self.open_admission(
            runtime,
            signer,
            transport,
            handoff,
            card,
            outbox,
            record_topic,
            true,
            wake.clone(),
        )?;
        network.attach_authoring(authoring, &self.host, self.founded_here, wake)?;
        Ok(network)
    }

    pub(crate) fn successor_peers(
        &mut self,
        runtime: tokio::runtime::Runtime,
        signer: Arc<dyn Signer + Send + Sync>,
        transport: TableCarrier,
        handoff: PathBuf,
        card: Card,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<HostNet, String> {
        self.sequencer = Some(signer.master_public_key().to_bytes());
        self.open_admission(
            runtime, signer, transport, handoff, card, None, None, true, wake,
        )
    }

    pub(crate) fn resume_successor(
        path: &Path,
        signer: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf,
        reach: Reach,
        wake: Arc<dyn Fn() + Send + Sync>,
        authoring: Option<AuthoringOptions>,
    ) -> Result<(Self, HostNet), String> {
        let host = FamilyHost::resume_file(
            path,
            Execution::Grouped,
            FamilyLimits::default(),
            FamilyLedgerLimits::default(),
        )?;
        let party = Contact::create(&*signer, &TERMS)?;
        let mut table = Self::successor(host, party.peer())?;
        let owner = &table
            .access
            .invitations
            .first()
            .ok_or("the saved table has no invitation authority")?
            .owner;
        let cards = redirect::SuccessorCards::read(&handoff.join(redirect::FILE))?;
        let now = now_ms();
        cards.check_chain(table.host.session(), owner, now)?;
        let lease = cards
            .last()
            .ok_or("the folder has no signed successor card")?;
        let previous = cards.predecessor();
        let predecessor = previous.map_or(owner, |prior| &prior.route.successor.owner);
        lease.take_host(&TERMS, &table.host, predecessor, previous, &*signer, now)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        let (transport, ticket) =
            runtime.block_on(reach::host(&reach, &*signer, &TERMS, authoring.is_some()))?;
        let mut card = lease.route.successor.clone();
        card.ticket = ticket;
        let mut network =
            table.successor_peers(runtime, signer, transport, handoff, card, wake.clone())?;
        network.attach_authoring(authoring, &table.host, false, wake)?;
        Ok((table, network))
    }

    fn open_admission(
        &mut self,
        runtime: tokio::runtime::Runtime,
        signer: Arc<dyn Signer + Send + Sync>,
        transport: TableCarrier,
        handoff: PathBuf,
        card: Card,
        outbox: Option<FamilyRecordOutbox>,
        record_topic: Option<([u8; 32], FamilyRecordAccess)>,
        can_invite: bool,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<HostNet, String> {
        let roots = self.network_roots(&*signer)?;
        let session = self.invitation_session();
        write_json(&handoff.join(CARD_FILE), &card)?;
        let handoff_dirty = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let dirty = handoff_dirty.clone();
        let watched = handoff.clone();
        let handoff_wake = Arc::clone(&wake);
        runtime.spawn(async move {
            let mut previous = BTreeMap::new();
            loop {
                let current: BTreeMap<_, _> = std::fs::read_dir(&watched)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter_map(|entry| {
                        let name = entry.file_name();
                        let text = name.to_str()?;
                        if !(text.ends_with(CONTACT_SUFFIX)
                            || text.ends_with(INVITATION_SUFFIX)
                            || text.ends_with(".successor-request.json"))
                        {
                            return None;
                        }
                        let metadata = entry.metadata().ok()?;
                        Some((name, (metadata.len(), metadata.modified().ok()?)))
                    })
                    .collect();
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
        let accepting = transport.clone();
        let policies = TablePolicies(
            roots
                .into_iter()
                .map(|root| {
                    let mut policy = invited::policy(&TERMS, root, session);
                    policy.limits.deadline_ms = INTRODUCTION_DEADLINE_MS;
                    policy
                })
                .collect(),
        );
        runtime.spawn(async move {
            while let Ok(accepted) = accepting.accept(carrier::projection_alpn()).await {
                let (policies, slots, admitted_tx, wake) = (
                    policies.clone(),
                    Arc::clone(&slots),
                    admitted_tx.clone(),
                    Arc::clone(&wake),
                );
                tokio::spawn(async move {
                    let check = move |principal: &notochord::AdmittedPrincipal, _: &[_]| {
                        invited::serves(&TERMS, session, principal)
                    };
                    let slot = Arc::clone(&slots).try_acquire_owned().ok();
                    let others = seated_besides(slots.available_permits(), slot.is_some());
                    match (reach::admit(accepted, &policies, now_ms(), others, &check).await, slot) {
                        (Ok(admitted), Some(slot)) => {
                            if admitted_tx.try_send((admitted, slot)).is_ok() {
                                wake();
                            }
                        },
                        (Ok(_), None) => eprintln!("[isocosm-family] peer refused: the table is full"),
                        (Err(error), _) => eprintln!("[isocosm-family] peer refused: {error}"),
                    }
                });
            }
        });
        Ok(HostNet {
            runtime,
            signer,
            transport,
            serving: BTreeMap::new(),
            handoff,
            handoff_dirty,
            admitted,
            outbox,
            record_topic,
            published_handoff: None,
            transfer_to: None,
            can_invite,
            renews_expired: true,
            authoring: None,
        })
    }

    pub(crate) fn checkpoint_answer(
        &self,
        peer: [u8; 32],
        call: &EndpointCall,
    ) -> Option<Result<EndpointAnswer, String>> {
        let (access, resource) = self.checkpoint.as_ref()?;
        if !access.permits(peer, now_ms()) {
            return None;
        }
        match call {
            EndpointCall::Resource(request) => resource
                .respond(request)
                .map(|r| Ok(EndpointAnswer::Resource(r))),
            EndpointCall::ResourceChunk(chunk)
                if chunk.session == resource.descriptor().projection_session
                    && chunk.resource == resource.descriptor().resource =>
            {
                Some(Ok(EndpointAnswer::ResourceChunk(
                    chirograph::ResourceChunkResponse::slice(
                        resource.response(),
                        chunk.offset,
                        chunk.length,
                    ),
                )))
            },
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "family_host_net/tests.rs"]
mod tests;
