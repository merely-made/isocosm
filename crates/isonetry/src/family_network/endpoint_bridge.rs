use chirograph::{
    EndpointDescriptor, IntentInvocation, IntentResult, ProjectionRequest, ProjectionSnapshot,
    ResourceChunkRequest, ResourceChunkResponse, ResourceRequest, ResourceResponse, ResumeReply,
    ResumeRequest,
};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use notochord::AdmittedSession;
use serde::Serialize;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

pub const MAX_ENDPOINT_BRIDGE_QUEUE: usize = 16;
pub const MAX_ENDPOINT_MESSAGE_BYTES: usize = 4 * 1_048_576;
pub const MAX_ENDPOINT_RESPONSE_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuthenticatedPeerKey([u8; 32]);

impl AuthenticatedPeerKey {
    pub fn from_admitted_session<S>(
        session: &AdmittedSession<S>,
    ) -> Result<Self, MissingAuthenticatedPeer> {
        session
            .facts
            .authenticated_initiator
            .or_else(|| {
                session
                    .facts
                    .ingress
                    .shared_link
                    .map(|_| session.principal.subject)
            })
            .map(Self)
            .ok_or(MissingAuthenticatedPeer)
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingAuthenticatedPeer;

impl std::fmt::Display for MissingAuthenticatedPeer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("admitted carrier did not authenticate a peer key")
    }
}

impl std::error::Error for MissingAuthenticatedPeer {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndpointBridgeLimits {
    pub queue_capacity: usize,
    pub max_message_bytes: usize,
    pub response_timeout: Duration,
}

impl Default for EndpointBridgeLimits {
    fn default() -> Self {
        Self {
            queue_capacity: 8,
            max_message_bytes: MAX_ENDPOINT_MESSAGE_BYTES,
            response_timeout: Duration::from_secs(5),
        }
    }
}

impl EndpointBridgeLimits {
    fn validate(self) -> Result<Self, EndpointBridgeError> {
        if self.queue_capacity == 0 {
            return Err(EndpointBridgeError(
                "request queue capacity must be nonzero".into(),
            ));
        }
        if self.queue_capacity > MAX_ENDPOINT_BRIDGE_QUEUE {
            return Err(EndpointBridgeError(format!(
                "request queue capacity exceeds {MAX_ENDPOINT_BRIDGE_QUEUE}"
            )));
        }
        if self.max_message_bytes == 0 {
            return Err(EndpointBridgeError(
                "message byte limit must be nonzero".into(),
            ));
        }
        if self.max_message_bytes > MAX_ENDPOINT_MESSAGE_BYTES {
            return Err(EndpointBridgeError(format!(
                "message byte limit exceeds {MAX_ENDPOINT_MESSAGE_BYTES}"
            )));
        }
        if self.response_timeout.is_zero() {
            return Err(EndpointBridgeError(
                "response timeout must be nonzero".into(),
            ));
        }
        if self.response_timeout > MAX_ENDPOINT_RESPONSE_TIMEOUT {
            return Err(EndpointBridgeError(format!(
                "response timeout exceeds {} seconds",
                MAX_ENDPOINT_RESPONSE_TIMEOUT.as_secs()
            )));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointBridgeError(pub String);

impl std::fmt::Display for EndpointBridgeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for EndpointBridgeError {}

#[derive(Debug, Serialize)]
pub enum EndpointCall {
    Snapshot(ProjectionRequest),
    Resource(ResourceRequest),
    ResourceChunk(ResourceChunkRequest),
    Intent(IntentInvocation),
    Resume(ResumeRequest),
}

#[derive(Debug, Serialize)]
pub enum EndpointAnswer {
    Snapshot(ProjectionSnapshot),
    Resource(ResourceResponse),
    ResourceChunk(ResourceChunkResponse),
    Intent(IntentResult),
    Resume(ResumeReply),
}

pub struct AdmittedEndpointRequest {
    pub peer_key: AuthenticatedPeerKey,
    pub call: EndpointCall,
    reply: SyncSender<Result<EndpointAnswer, String>>,
    cancelled: Arc<AtomicBool>,
}

impl std::fmt::Debug for AdmittedEndpointRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AdmittedEndpointRequest")
            .field("peer_key", &self.peer_key)
            .field("call", &self.call)
            .field("cancelled", &self.is_cancelled())
            .finish_non_exhaustive()
    }
}

impl AdmittedEndpointRequest {
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    pub fn respond(
        self,
        answer: Result<EndpointAnswer, String>,
    ) -> Result<(), EndpointBridgeError> {
        if let Ok(answer) = &answer {
            if !matches_pair(&self.call, answer) {
                return Err(EndpointBridgeError(
                    "owner-thread answer variant does not match the request".into(),
                ));
            }
        }
        self.reply
            .send(answer)
            .map_err(|_| EndpointBridgeError("carrier stopped waiting for endpoint answer".into()))
    }
}

pub struct AdmittedRequestPump {
    requests: Receiver<AdmittedEndpointRequest>,
    peer_key: AuthenticatedPeerKey,
    expires_at_ms: Option<u64>,
    notice_tx: tokio::sync::watch::Sender<Option<chirograph::CarrierNotice>>,
    observed: std::cell::RefCell<Option<(u64, Vec<chirograph::CarrierNotice>)>>,
    limits: EndpointBridgeLimits,
}

impl AdmittedRequestPump {
    pub fn peer_key(&self) -> AuthenticatedPeerKey { self.peer_key }

    pub fn grant_is_live(&self, now_ms: u64) -> bool {
        self.expires_at_ms.is_none_or(|end| now_ms <= end)
    }

    pub fn update_notices(&self, sequence: u64,
        read: impl FnOnce() -> Result<Vec<chirograph::CarrierNotice>, String>) -> Result<(), String> {
        let mut observed = self.observed.borrow_mut();
        if observed.as_ref().is_some_and(|(last, _)| *last == sequence) { return Ok(()); }
        let clocks = read()?;
        if let Some(changed) = observed.as_ref().and_then(|(_, before)|
            clocks.iter().find(|clock| !before.contains(clock))) {
            self.notice_tx.send_replace(Some(changed.clone()));
        }
        *observed = Some((sequence, clocks));
        Ok(())
    }

    pub fn try_next(&self) -> Result<Option<AdmittedEndpointRequest>, EndpointBridgeError> {
        match self.requests.try_recv() {
            Ok(request) => Ok(Some(request)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(EndpointBridgeError(
                "admitted stream request bridge is closed".into(),
            )),
        }
    }

    pub const fn max_message_bytes(&self) -> usize {
        self.limits.max_message_bytes
    }
}

pub struct BridgeEndpoint {
    peer_key: AuthenticatedPeerKey,
    descriptor: EndpointDescriptor,
    requests: SyncSender<AdmittedEndpointRequest>,
    notices: tokio::sync::watch::Receiver<Option<chirograph::CarrierNotice>>,
    limits: EndpointBridgeLimits,
    wake: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl graphshell_endpoint::ProjectionNoticeSource for BridgeEndpoint {
    type Error = String;
    fn poll_notice(&mut self) -> Result<Option<chirograph::CarrierNotice>, Self::Error> {
        if self.notices.has_changed().unwrap_or(false) {
            Ok(self.notices.borrow_and_update().clone())
        } else { Ok(None) }
    }
}

impl BridgeEndpoint {
    pub fn new(
        peer_key: AuthenticatedPeerKey,
        descriptor: EndpointDescriptor,
        limits: EndpointBridgeLimits,
    ) -> Result<(Self, AdmittedRequestPump), EndpointBridgeError> {
        Self::new_with_wake_inner(peer_key, descriptor, limits, None)
    }

    pub fn new_with_wake(
        peer_key: AuthenticatedPeerKey,
        descriptor: EndpointDescriptor,
        limits: EndpointBridgeLimits,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(Self, AdmittedRequestPump), EndpointBridgeError> {
        Self::new_with_wake_inner(peer_key, descriptor, limits, Some(wake))
    }

    fn new_with_wake_inner(
        peer_key: AuthenticatedPeerKey,
        descriptor: EndpointDescriptor,
        limits: EndpointBridgeLimits,
        wake: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Result<(Self, AdmittedRequestPump), EndpointBridgeError> {
        let limits = limits.validate()?;
        check_size(&descriptor, limits.max_message_bytes, "endpoint descriptor")?;
        let (requests, receiver) = mpsc::sync_channel(limits.queue_capacity);
        let (notice_tx, notices) = tokio::sync::watch::channel(None);
        Ok((
            Self {
                peer_key,
                descriptor,
                requests,
                notices,
                limits,
                wake,
            },
            AdmittedRequestPump {
                requests: receiver, peer_key, expires_at_ms: None, notice_tx, observed: Default::default(),
                limits,
            },
        ))
    }

    pub fn for_admitted_session<S>(
        session: &AdmittedSession<S>,
        descriptor: EndpointDescriptor,
        limits: EndpointBridgeLimits,
    ) -> Result<(Self, AdmittedRequestPump), EndpointBridgeError> {
        Self::admitted(session, descriptor, limits, None)
    }

    pub fn for_admitted_session_with_wake<S>(
        session: &AdmittedSession<S>,
        descriptor: EndpointDescriptor,
        limits: EndpointBridgeLimits,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(Self, AdmittedRequestPump), EndpointBridgeError> {
        Self::admitted(session, descriptor, limits, Some(wake))
    }

    fn admitted<S>(
        session: &AdmittedSession<S>,
        descriptor: EndpointDescriptor,
        limits: EndpointBridgeLimits,
        wake: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Result<(Self, AdmittedRequestPump), EndpointBridgeError> {
        let peer_key = AuthenticatedPeerKey::from_admitted_session(session)
            .map_err(|error| EndpointBridgeError(error.to_string()))?;
        let (bridge, mut pump) = Self::new_with_wake_inner(peer_key, descriptor, limits, wake)?;
        pump.expires_at_ms = session.claims.delegations.iter()
            .filter_map(|cert| cert.certificate.expires_at_ms).min();
        Ok((bridge, pump))
    }

    pub fn resume(&mut self, request: ResumeRequest) -> Result<ResumeReply, EndpointBridgeError> {
        match self.call(EndpointCall::Resume(request))? {
            EndpointAnswer::Resume(reply) => Ok(reply),
            _ => Err(EndpointBridgeError("invalid resume reply variant".into())),
        }
    }

    fn call(&self, call: EndpointCall) -> Result<EndpointAnswer, EndpointBridgeError> {
        check_size(&call, self.limits.max_message_bytes, "endpoint request")?;
        let expected = EndpointKind::of(&call);
        let (reply, response) = mpsc::sync_channel(1);
        let cancelled = Arc::new(AtomicBool::new(false));
        let request = AdmittedEndpointRequest {
            peer_key: self.peer_key,
            call,
            reply,
            cancelled: Arc::clone(&cancelled),
        };
        self.requests
            .try_send(request)
            .map_err(|error| match error {
                TrySendError::Full(_) => {
                    EndpointBridgeError("owner-thread request queue is full".into())
                },
                TrySendError::Disconnected(_) => {
                    EndpointBridgeError("owner-thread request pump is closed".into())
                },
            })?;
        if let Some(wake) = &self.wake {
            wake();
        }
        let answer = match response.recv_timeout(self.limits.response_timeout) {
            Ok(answer) => answer,
            Err(error) => {
                cancelled.store(true, Ordering::Release);
                return Err(EndpointBridgeError(format!(
                    "owner-thread endpoint reply: {error}"
                )));
            },
        }
        .map_err(EndpointBridgeError)?;
        if EndpointKind::of_answer(&answer) != expected {
            return Err(EndpointBridgeError("invalid endpoint answer".into()));
        }
        check_size(&answer, self.limits.max_message_bytes, "endpoint response")?;
        Ok(answer)
    }
}

impl ProjectionCatalog for BridgeEndpoint {
    fn describe(&self) -> EndpointDescriptor {
        self.descriptor.clone()
    }
}

impl ProjectionSource for BridgeEndpoint {
    type Error = EndpointBridgeError;

    fn snapshot(&mut self, request: ProjectionRequest) -> Result<ProjectionSnapshot, Self::Error> {
        match self.call(EndpointCall::Snapshot(request))? {
            EndpointAnswer::Snapshot(snapshot) => Ok(snapshot),
            _ => Err(EndpointBridgeError("invalid snapshot reply variant".into())),
        }
    }
}

impl PresentationSource for BridgeEndpoint {
    type Error = EndpointBridgeError;

    fn resource(&mut self, request: ResourceRequest) -> Result<ResourceResponse, Self::Error> {
        match self.call(EndpointCall::Resource(request))? {
            EndpointAnswer::Resource(resource) => Ok(resource),
            _ => Err(EndpointBridgeError("invalid resource reply variant".into())),
        }
    }

    fn resource_chunk(
        &mut self,
        request: ResourceChunkRequest,
    ) -> Result<ResourceChunkResponse, Self::Error> {
        match self.call(EndpointCall::ResourceChunk(request))? {
            EndpointAnswer::ResourceChunk(chunk) => Ok(chunk),
            _ => Err(EndpointBridgeError(
                "invalid resource-chunk reply variant".into(),
            )),
        }
    }
}

impl IntentSink for BridgeEndpoint {
    type Error = EndpointBridgeError;

    fn invoke(&mut self, intent: IntentInvocation) -> Result<IntentResult, Self::Error> {
        match self.call(EndpointCall::Intent(intent))? {
            EndpointAnswer::Intent(result) => Ok(result),
            _ => Err(EndpointBridgeError("invalid intent reply variant".into())),
        }
    }
}

fn matches_pair(call: &EndpointCall, answer: &EndpointAnswer) -> bool {
    matches!(
        (call, answer),
        (EndpointCall::Snapshot(_), EndpointAnswer::Snapshot(_))
            | (EndpointCall::Resource(_), EndpointAnswer::Resource(_))
            | (
                EndpointCall::ResourceChunk(_),
                EndpointAnswer::ResourceChunk(_)
            )
            | (EndpointCall::Intent(_), EndpointAnswer::Intent(_))
            | (EndpointCall::Resume(_), EndpointAnswer::Resume(_))
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EndpointKind {
    Snapshot,
    Resource,
    ResourceChunk,
    Intent,
    Resume,
}

impl EndpointKind {
    fn of(call: &EndpointCall) -> Self {
        match call {
            EndpointCall::Snapshot(_) => Self::Snapshot,
            EndpointCall::Resource(_) => Self::Resource,
            EndpointCall::ResourceChunk(_) => Self::ResourceChunk,
            EndpointCall::Intent(_) => Self::Intent,
            EndpointCall::Resume(_) => Self::Resume,
        }
    }

    fn of_answer(answer: &EndpointAnswer) -> Self {
        match answer {
            EndpointAnswer::Snapshot(_) => Self::Snapshot,
            EndpointAnswer::Resource(_) => Self::Resource,
            EndpointAnswer::ResourceChunk(_) => Self::ResourceChunk,
            EndpointAnswer::Intent(_) => Self::Intent,
            EndpointAnswer::Resume(_) => Self::Resume,
        }
    }
}

fn check_size(
    value: &impl Serialize,
    limit: usize,
    label: &str,
) -> Result<(), EndpointBridgeError> {
    let size = chirograph::wire::encode(value)
        .map_err(|error| EndpointBridgeError(format!("serialize {label}: {error}")))?
        .len();
    if size > limit {
        return Err(EndpointBridgeError(format!(
            "{label} is {size} bytes; bridge limit is {limit}"
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "endpoint_bridge_tests.rs"]
mod tests;
