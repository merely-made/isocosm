use crate::campaign_authoring::{AuthoringOptions, AuthoringPort};
use crate::family_table::{
    FamilyTable,
    host_net::{CARD_FILE, HostNet, read_json, replica_file, successor_request_file, write_json},
    invite::{ReplicaOffer, TERMS, now_ms},
    redirect::{self, SuccessorCards},
    view::{fingerprint, invocation, projection_view},
};
use chirograph::{IntentResult, ResourceResponse};
use graphshell_host::invitation::{Card, Contact, Invitation, Signer};
use isocosm_views::{VttActionRequest, VttProjectionView};
use isonetry::family::{FamilyReplica, WireLimits};
use isonetry::family_network::{
    FamilyCheckpointDescriptor, FamilyRecordAccess, FamilyReplicaNetwork,
    handoff::{HandoffRequest, SignedHandoff},
    invited,
    reach::{self, CardAddress, Reach, TableCarrier, TableStream},
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use tokio::sync::mpsc as command;

mod kept;
mod session;
mod worker;

type Records = FamilyReplicaNetwork<muniment::MemoryBackend>;
type CarrierSlot = Arc<Mutex<Option<TableCarrier>>>;
#[cfg(test)]
type Meters = Arc<Mutex<Vec<Arc<isonetry::family_network::reach::Traffic>>>>;

enum Command {
    Invoke(VttActionRequest),
    Look(String),
    #[cfg(test)]
    ReadResource(
        chirograph::ResourceRequest,
        mpsc::Sender<Result<ResourceResponse, String>>,
    ),
}

enum Event {
    Status(String),
    Connected(bool),
    Bootstrap {
        response: ResourceResponse,
        descriptor: FamilyCheckpointDescriptor,
        pinned: p2panda_core::VerifyingKey,
        records: Box<Records>,
    },
    Projections(Result<Vec<VttProjectionView>, String>),
    Outcome(Result<IntentResult, String>),
    Tick,
    Disconnected(mpsc::Sender<()>),
    Transfer(Box<PendingTransfer>),
}

pub(crate) struct FamilyGuest {
    runtime: tokio::runtime::Runtime,
    commands: command::UnboundedSender<Command>,
    carrier: CarrierSlot,
    #[cfg(test)]
    meters: Meters,
    #[cfg(test)]
    reach: Reach,
    peer: [u8; 32],
    looking_at: String,
    worker: std::thread::JoinHandle<()>,
    events: mpsc::Receiver<Event>,
    replica: Option<FamilyReplica>,
    records: Option<Box<Records>>,
    opt_in: Option<OptIn>,
    transfer: Option<Box<PendingTransfer>>,
    authoring: Option<AuthoringPort>,
}

#[derive(Clone)]
struct OptIn {
    signer: Arc<dyn Signer + Send + Sync>,
    handoff: PathBuf,
    ledger: PathBuf,
}

struct PendingTransfer {
    handoff: SignedHandoff,
    predecessor: Contact,
    previous: Option<SignedHandoff>,
}

#[derive(Default)]
pub(crate) struct GuestTurn {
    pub(crate) projections: Option<Vec<VttProjectionView>>,
    pub(crate) status: Option<String>,
    pub(crate) connected: Option<bool>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl FamilyGuest {
    pub(crate) fn start(
        identity: Arc<dyn Signer + Send + Sync>,
        folder: PathBuf,
        reach: Reach,
        replicate: bool,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(Self, PathBuf), String> {
        Self::start_with_transfer(identity, folder, reach, replicate, None, wake)
    }

    pub(crate) fn start_with_transfer(
        identity: Arc<dyn Signer + Send + Sync>,
        folder: PathBuf,
        reach: Reach,
        replicate: bool,
        ledger: Option<PathBuf>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(Self, PathBuf), String> {
        Self::start_with_authoring(identity, folder, reach, replicate, ledger, wake, None)
    }

    pub(crate) fn start_with_authoring(
        identity: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf,
        reach: Reach,
        replicate: bool,
        ledger: Option<PathBuf>,
        wake: Arc<dyn Fn() + Send + Sync>,
        options: Option<AuthoringOptions>,
    ) -> Result<(Self, PathBuf), String> {
        Self::launch(None, identity, handoff, reach, replicate, ledger, wake, options)
    }

    pub(crate) fn start_after(
        prior: Option<std::thread::JoinHandle<()>>,
        identity: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf,
        reach: Reach,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(Self, PathBuf), String> {
        Self::launch(prior, identity, handoff, reach, false, None, wake, None)
    }

    fn launch(
        prior: Option<std::thread::JoinHandle<()>>,
        identity: Arc<dyn Signer + Send + Sync>,
        handoff: PathBuf,
        reach: Reach,
        replicate: bool,
        ledger: Option<PathBuf>,
        wake: Arc<dyn Fn() + Send + Sync>,
        options: Option<AuthoringOptions>,
    ) -> Result<(Self, PathBuf), String> {
        if options
            .as_ref()
            .is_some_and(AuthoringOptions::has_rule_review)
        {
            return Err("The local table host confirms the campaign rule.".into());
        }
        if ledger
            .as_ref()
            .is_some_and(|path| !replicate || path.exists())
        {
            return Err(
                "accepting handoff needs --replicate and a new successor ledger path".into(),
            );
        }
        let records = replicate || options.is_some();
        if records && !reach.keeps_copies() {
            return Err(
                "A backup copy and campaign drafts need the internet or this network, not Reticulum."
                    .into(),
            );
        }
        let opt_in = ledger.map(|ledger| OptIn {
            signer: Arc::clone(&identity),
            handoff: handoff.clone(),
            ledger,
        });
        std::fs::create_dir_all(&handoff).map_err(|e| format!("{}: {e}", handoff.display()))?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let contact = Contact::create(&*identity, &TERMS)?;
        let root = contact.root();
        let name = [hex(&root), hex(&root[..4])]
            .into_iter()
            .map(|legacy| format!("guest-{legacy}"))
            .find(|legacy| {
                read_json::<Contact>(&handoff.join(format!("{legacy}.contact.json")))
                    .is_ok_and(|prior| prior.same_party(&contact))
            })
            .unwrap_or_else(|| format!("guest-{}", hex(&contact.peer())));
        let contact_path = handoff.join(format!("{name}.contact.json"));
        write_json(&contact_path, &contact)?;
        let carrier = if options.is_some() && reach.keeps_copies() {
            let card = CardAddress::Iroh(String::new());
            Some(runtime.block_on(reach::guest(&reach, &*identity, &TERMS, records, &card))?)
        } else {
            None
        };
        let authoring = match (options, carrier.as_ref().and_then(TableCarrier::overlay)) {
            (Some(options), Some(overlay)) => {
                Some(runtime.block_on(options.attach(overlay, identity.clone()))?)
            },
            _ => None,
        };
        let carrier: CarrierSlot = Arc::new(Mutex::new(carrier));
        #[cfg(test)]
        let meters = Meters::default();
        let (commands, command_rx) = command::unbounded_channel();
        let (event_tx, events) = mpsc::channel();
        #[cfg(test)]
        let reach_started = reach.clone();
        let settings = worker::Settings {
            handle: runtime.handle().clone(),
            identity,
            reach,
            records,
            invitation_path: handoff.join(format!("{name}.invitation.json")),
            card_path: handoff.join(CARD_FILE),
            route_path: handoff.join(redirect::FILE),
            offer_path: replicate.then(|| handoff.join(replica_file(&contact))),
            request_path: opt_in
                .as_ref()
                .map(|_| handoff.join(successor_request_file(&contact))),
            kept_path: handoff.join(format!("{name}.seen.json")),
            author_topic: authoring.as_ref().map(AuthoringPort::topic),
            peer: contact.peer(),
            carrier: Arc::clone(&carrier),
            #[cfg(test)]
            meters: Arc::clone(&meters),
        };
        let worker = std::thread::Builder::new()
            .name("isocosm-guest".into())
            .spawn(move || {
                if let Some(prior) = prior {
                    let _ = prior.join();
                }
                worker::run(settings, command_rx, &|event| {
                    let _ = event_tx.send(event);
                    wake();
                });
            })
            .map_err(|e| e.to_string())?;
        Ok((
            Self {
                runtime,
                commands,
                events,
                carrier,
                #[cfg(test)]
                meters,
                #[cfg(test)]
                reach: reach_started,
                peer: contact.peer(),
                looking_at: String::new(),
                worker,
                replica: None,
                records: None,
                opt_in,
                transfer: None,
                authoring,
            },
            contact_path,
        ))
    }

    pub(crate) fn invoke(&self, request: VttActionRequest) {
        let _ = self.commands.send(Command::Invoke(request));
    }

    pub(crate) fn look_at(&mut self, projection: &str) {
        if self.looking_at != projection {
            self.looking_at = projection.to_owned();
            let _ = self.commands.send(Command::Look(self.looking_at.clone()));
        }
    }

    #[cfg(test)]
    pub(crate) fn bytes_moved(&self) -> u64 {
        self.meters
            .lock()
            .map_or(0, |meters| meters.iter().map(|meter| meter.total()).sum())
    }

    pub(crate) fn tick(&mut self) -> GuestTurn {
        let mut turn = GuestTurn::default();
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Status(status) => turn.status = Some(status),
                Event::Connected(connected) => turn.connected = Some(connected),
                Event::Tick => {},
                Event::Transfer(transfer) => {
                    turn.status =
                        Some("Replaying the frozen record before taking over the table".into());
                    self.transfer = Some(transfer);
                },
                Event::Disconnected(released) => {
                    turn.connected = Some(false);
                    self.replica = None;
                    if let Some(records) = self.records.take() {
                        let _ = self.runtime.block_on(records.leave_and_wait());
                    }
                    let _ = released.send(());
                },
                Event::Bootstrap {
                    response,
                    descriptor,
                    pinned,
                    records,
                } => {
                    match Records::install_checkpoint(
                        &response,
                        &descriptor,
                        &pinned,
                        WireLimits::default(),
                        cosmograph::Execution::Grouped,
                    ) {
                        Ok(replica) => {
                            turn.status =
                                Some(format!("Joined the table at record {}", replica.sequence()));
                            self.replica = Some(replica);
                            self.records = Some(records);
                        },
                        Err(error) => {
                            turn.status =
                                Some(format!("The owner's checkpoint was refused: {error}"))
                        },
                    }
                },
                Event::Projections(Ok(views)) => turn.projections = Some(views),
                Event::Projections(Err(error)) => {
                    turn.status = Some(format!("Table view unavailable: {error}"))
                },
                Event::Outcome(outcome) => {
                    turn.status = Some(match outcome {
                        Ok(IntentResult::Accepted) => "Action accepted".into(),
                        Ok(IntentResult::Rejected { reason }) => {
                            format!("Action refused: {reason}")
                        },
                        Ok(IntentResult::Stale { .. }) => {
                            "That view changed first. Review the refreshed table.".into()
                        },
                        Err(error) => format!("Action failed: {error}"),
                    })
                },
            }
        }
        if let (Some(replica), Some(records)) = (self.replica.as_mut(), self.records.as_mut()) {
            match records.apply_ready(replica) {
                Ok(_) => {},
                Err(error) => turn.status = Some(format!("Replica stopped: {error}")),
            }
        }
        if let Some(port) = &mut self.authoring {
            match self.runtime.block_on(port.refresh(None)) {
                Ok(Some(count)) => {
                    turn.status = Some(format!(
                        "Updated local campaign draft export ({count} records)"
                    ))
                },
                Ok(None) => {},
                Err(error) => turn.status = Some(format!("Campaign draft export refused: {error}")),
            }
            if let Some(note) = port.take_pending_note() {
                turn.status = Some(note);
            }
        }
        turn
    }

    pub(crate) fn take_drafts(&mut self) -> Option<Option<isocosm_views::DraftPane>> {
        self.authoring.as_mut().and_then(AuthoringPort::take_drafts)
    }

    #[cfg(test)]
    pub(crate) fn sequence(&self) -> Option<u64> {
        self.replica.as_ref().map(FamilyReplica::sequence)
    }

    pub(crate) fn ready_to_host(&self) -> bool {
        self.transfer
            .as_ref()
            .zip(self.replica.as_ref())
            .is_some_and(|(transfer, replica)| {
                transfer.handoff.route.head.sequence.checked_add(1) == Some(replica.sequence())
            })
    }

    pub(crate) fn become_host(
        self,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(FamilyTable, HostNet), String> {
        let Self {
            runtime,
            commands,
            carrier,
            peer,
            worker,
            events,
            replica,
            records,
            opt_in,
            transfer,
            authoring,
            ..
        } = self;
        let opt_in = opt_in.ok_or("this replica did not opt into handoff")?;
        let transfer = transfer.ok_or("there is no accepted transfer to this replica")?;
        let host = transfer.handoff.save_successor(
            &TERMS,
            &opt_in.ledger,
            replica.ok_or("no verified replica to promote")?,
            &transfer.predecessor,
            transfer.previous.as_ref(),
            &*opt_in.signer,
            now_ms(),
        )?;
        drop(commands);
        drop(events);
        let _ = worker.join();
        if let Some(records) = records {
            let _ = runtime.block_on(records.leave_and_wait());
        }
        let carrier = carrier
            .lock()
            .map_err(|_| "the table connection is unusable")?
            .take()
            .ok_or("there is no open connection to host from")?;
        let mut table = FamilyTable::successor(host, peer)?;
        let mut net = table.successor_peers(
            runtime,
            opt_in.signer,
            carrier,
            opt_in.handoff,
            transfer.handoff.route.successor,
            wake.clone(),
        )?;
        if let Some(port) = authoring {
            net.retain_authoring(port, wake);
        }
        Ok((table, net))
    }

    #[cfg(test)]
    pub(crate) fn replica(&self) -> Option<&FamilyReplica> {
        self.replica.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn local_peer(&self) -> [u8; 32] {
        self.peer
    }

    #[cfg(test)]
    pub(crate) fn close(self) {
        self.stopping()();
    }

    pub(crate) fn retire(self) -> std::thread::JoinHandle<()> {
        std::thread::spawn(self.stopping())
    }

    fn stopping(self) -> impl FnOnce() + Send + 'static {
        let Self {
            runtime,
            commands,
            events,
            carrier,
            worker,
            records,
            ..
        } = self;
        drop(commands);
        drop(events);
        move || {
            let shut = |carrier: &CarrierSlot| {
                if let Some(open) = carrier.lock().ok().and_then(|mut slot| slot.take()) {
                    runtime.block_on(open.close());
                }
            };
            shut(&carrier);
            let _ = worker.join();
            shut(&carrier);
            if let Some(records) = records {
                let _ = runtime.block_on(records.leave_and_wait());
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn reach(&self) -> &Reach {
        &self.reach
    }

    #[cfg(test)]
    pub(crate) fn connected_carrier(&self) -> bool {
        self.carrier.lock().is_ok_and(|slot| slot.is_some())
    }
}

#[cfg(test)]
#[path = "family_guest_tests.rs"]
mod tests;
