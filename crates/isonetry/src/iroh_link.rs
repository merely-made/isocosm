mod native;
mod composed_storylet;
mod peers;

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use iroh::endpoint::{Connection, RecvStream, SendStream, presets};
use iroh::{Endpoint, EndpointAddr};
use iroh_tickets::endpoint::EndpointTicket;
use tokio::io::AsyncReadExt;
use tokio::sync::{Mutex, mpsc};

use crate::protocol::{
    FNV_OFFSET, GameEvent, GameSnapshot, NetMessage, Outbound, PeerId, Recipient, fnv1a,
};
use crate::session::{ClientSession, HostSession};
use isocosm_campaign::CampaignStore;
use muniment::Journal;

pub const ALPN: &[u8] = b"isocosm/session/v26";

const FRAME_RESERVE: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionLimits {
    pub join_timeout: Duration,
    pub peer_queue: usize,
}

impl Default for SessionLimits {
    fn default() -> Self {
        Self {
            join_timeout: Duration::from_secs(30),
            peer_queue: 1024,
        }
    }
}

struct PeerLink {
    queue: mpsc::Sender<NetMessage>,
    conn: Connection,
}

impl PeerLink {
    fn deliver(&self, msg: NetMessage) -> bool {
        let queued = self.queue.try_send(msg).is_ok();
        if !queued {
            self.conn.close(0u32.into(), b"too far behind the session");
        }
        queued
    }
}

type PeerMap = Arc<Mutex<HashMap<PeerId, PeerLink>>>;

fn peer_of(conn: &Connection) -> PeerId {
    let hash = fnv1a(FNV_OFFSET, conn.remote_id().as_bytes());
    PeerId(hash.clamp(PeerId::HOST.0 + 1, PeerId::UNATTRIBUTED.0 - 1))
}

async fn write_frame(send: &mut SendStream, msg: &NetMessage) -> Result<(), String> {
    let body = postcard::to_allocvec(msg).map_err(|e| format!("encode: {e}"))?;
    let len = (body.len() as u32).to_le_bytes();
    send.write_all(&len)
        .await
        .map_err(|e| format!("write len: {e}"))?;
    send.write_all(&body)
        .await
        .map_err(|e| format!("write body: {e}"))?;
    Ok(())
}

async fn read_frame(recv: &mut RecvStream, limit: Option<usize>) -> Result<NetMessage, String> {
    let mut len_buf = [0u8; 4];
    recv.read_exact(&mut len_buf)
        .await
        .map_err(|e| format!("read len: {e}"))?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if limit.is_some_and(|limit| len > limit) {
        return Err(format!("frame of {len} bytes is over the limit"));
    }
    let mut body = Vec::with_capacity(len.min(FRAME_RESERVE));
    recv.take(len as u64)
        .read_to_end(&mut body)
        .await
        .map_err(|e| format!("read body: {e}"))?;
    if body.len() < len {
        return Err(format!(
            "read body: ended after {} of {len} bytes",
            body.len()
        ));
    }
    postcard::from_bytes(&body).map_err(|e| format!("decode: {e}"))
}

async fn dispatch(peers: &PeerMap, out: Vec<Outbound>) {
    if out.is_empty() {
        return;
    }
    let mut map = peers.lock().await;
    for (to, msg) in out {
        match to {
            Recipient::All => map.retain(|_, link| link.deliver(msg.clone())),
            Recipient::One(peer) => {
                if map.get(&peer).is_some_and(|link| !link.deliver(msg)) {
                    map.remove(&peer);
                }
            },
            Recipient::Host => {},
        }
    }
}

async fn dialable_addr(endpoint: &Endpoint) -> EndpointAddr {
    let mut addr = endpoint.addr();
    for _ in 0..40 {
        if addr.ip_addrs().any(|a| !a.ip().is_loopback()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
        addr = endpoint.addr();
    }
    for sock in endpoint.bound_sockets() {
        let dial = if sock.ip().is_unspecified() {
            let ip = if sock.is_ipv4() {
                IpAddr::V4(Ipv4Addr::LOCALHOST)
            } else {
                IpAddr::V6(Ipv6Addr::LOCALHOST)
            };
            SocketAddr::new(ip, sock.port())
        } else {
            sock
        };
        addr = addr.with_ip_addr(dial);
    }
    addr
}

pub struct HostNet {
    endpoint: Endpoint,
    session: Arc<Mutex<HostSession>>,
    peers: PeerMap,
    limits: SessionLimits,
}

impl HostNet {
    pub async fn bind(state: GameSnapshot) -> Result<Self, String> {
        Self::bind_with_campaign(state, CampaignStore::new()).await
    }

    pub async fn bind_with_campaign(
        state: GameSnapshot,
        campaign: CampaignStore,
    ) -> Result<Self, String> {
        Self::bind_with_history(state, campaign, Journal::new()).await
    }

    pub async fn bind_with_history(
        state: GameSnapshot,
        campaign: CampaignStore,
        history: Journal<GameEvent>,
    ) -> Result<Self, String> {
        let endpoint = Endpoint::builder(presets::N0)
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await
            .map_err(|e| format!("host bind: {e}"))?;
        let mut session = HostSession::with_history(state, campaign, history);
        session.reconcile_pending_reveals()?;
        Ok(Self {
            endpoint,
            session: Arc::new(Mutex::new(session)),
            peers: Arc::new(Mutex::new(HashMap::new())),
            limits: SessionLimits::default(),
        })
    }

    pub fn with_limits(mut self, limits: SessionLimits) -> Self {
        self.limits = limits;
        self
    }

    pub async fn ticket(&self) -> String {
        let addr = dialable_addr(&self.endpoint).await;
        EndpointTicket::from(addr).to_string()
    }

    pub fn spawn_accept(&self) {
        peers::spawn_accept(self);
    }

    pub async fn local_event(&self, event: GameEvent) {
        let out = self.session.lock().await.local_event(event);
        dispatch(&self.peers, out).await;
    }

    pub async fn submit_event(&self, event: GameEvent) -> Result<(), String> {
        let out = self.session.lock().await.try_local_event(event)?;
        dispatch(&self.peers, out).await;
        Ok(())
    }

    pub async fn commit_campaign(
        &self,
        record: isocosm_campaign::GenerationRecord,
        item_owner: Option<isocosm_core::TokenId>,
    ) -> Result<(), String> {
        let out = self
            .session
            .lock()
            .await
            .commit_campaign(record, item_owner)?;
        dispatch(&self.peers, out).await;
        Ok(())
    }

    pub async fn commit_campaign_for_party(
        &self,
        record: isocosm_campaign::GenerationRecord,
        item_owner: Option<isocosm_core::TokenId>,
        party: &str,
    ) -> Result<(), String> {
        let out = self
            .session
            .lock()
            .await
            .commit_campaign_for_party(record, item_owner, party)?;
        dispatch(&self.peers, out).await;
        Ok(())
    }

    pub async fn commit_transition_for_party(
        &self,
        token: isocosm_core::TokenId,
        request: crate::protocol::RequestId,
        party: &str,
    ) -> Result<(), String> {
        let out = self
            .session
            .lock()
            .await
            .commit_transition_for_party(token, request, party)?;
        dispatch(&self.peers, out).await;
        Ok(())
    }

    pub async fn commit_storylet(
        &self,
        key: &str,
        item_owner: Option<isocosm_core::TokenId>,
    ) -> Result<(), String> {
        let out = self.session.lock().await.commit_storylet(key, item_owner)?;
        dispatch(&self.peers, out).await;
        Ok(())
    }

    pub async fn whisper(&self, from: &str, to: &str, text: &str) {
        let out = self.session.lock().await.whisper(from, to, text);
        dispatch(&self.peers, out).await;
    }

    pub async fn player_names(&self) -> Vec<String> {
        self.session.lock().await.peer_names()
    }

    pub async fn snapshot(&self) -> GameSnapshot {
        self.session.lock().await.state().clone()
    }

    pub async fn take_action_intents(&self) -> Vec<crate::protocol::ActionIntent> {
        self.session.lock().await.take_action_intents()
    }

    pub async fn campaign(&self) -> CampaignStore {
        self.session.lock().await.campaign().clone()
    }

    pub async fn history(&self) -> Journal<GameEvent> {
        self.session.lock().await.history().clone()
    }

    pub async fn seq(&self) -> u64 {
        self.session.lock().await.seq()
    }

    pub async fn log_hash(&self) -> u64 {
        self.session.lock().await.log_hash()
    }
}

async fn writer_task(mut send: SendStream, mut rx: mpsc::Receiver<NetMessage>) {
    while let Some(msg) = rx.recv().await {
        if write_frame(&mut send, &msg).await.is_err() {
            break;
        }
    }
    let _ = send.finish();
}

pub struct ClientNet {
    session: Arc<Mutex<ClientSession>>,
    send: Arc<Mutex<SendStream>>,
    _conn: Connection,
    _endpoint: Endpoint,
}

impl ClientNet {
    pub async fn join(ticket: &str, name: &str) -> Result<Self, String> {
        Self::join_within(ticket, name, SessionLimits::default().join_timeout).await
    }

    pub async fn join_within(ticket: &str, name: &str, limit: Duration) -> Result<Self, String> {
        tokio::time::timeout(limit, Self::connect(ticket, name))
            .await
            .unwrap_or_else(|_| Err(format!("the host did not answer within {limit:?}")))
    }

    async fn connect(ticket: &str, name: &str) -> Result<Self, String> {
        let endpoint = Endpoint::bind(presets::N0)
            .await
            .map_err(|e| format!("client bind: {e}"))?;
        let ticket: EndpointTicket = ticket
            .trim()
            .parse()
            .map_err(|e| format!("parse ticket: {e}"))?;
        let addr = EndpointAddr::from(ticket);
        let conn = endpoint
            .connect(addr, ALPN)
            .await
            .map_err(|e| format!("connect: {e}"))?;
        let (mut send, mut recv) = conn
            .accept_bi()
            .await
            .map_err(|e| format!("accept_bi: {e}"))?;
        let session = Arc::new(Mutex::new(ClientSession::new()));
        let hello = session.lock().await.hello(name).1;
        let _ = write_frame(&mut send, &hello).await;
        let reader_session = session.clone();
        tokio::spawn(async move {
            loop {
                match read_frame(&mut recv, None).await {
                    Ok(msg) => {
                        reader_session.lock().await.on_message(msg);
                    },
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            session,
            send: Arc::new(Mutex::new(send)),
            _conn: conn,
            _endpoint: endpoint,
        })
    }

    pub async fn intent(&self, event: GameEvent) -> Result<(), String> {
        let (_, msg) = self.session.lock().await.intent(event);
        let mut send = self.send.lock().await;
        write_frame(&mut send, &msg).await
    }

    pub async fn native_time(&self, envelope: cosmograph_overlay::vtt::VttIntentEnvelope) -> Result<(), String> {
        let (_, msg) = self.session.lock().await.native_time(envelope);
        write_frame(&mut *self.send.lock().await, &msg).await
    }

    pub async fn native_party(&self, envelope: cosmograph_overlay::vtt::VttIntentEnvelope) -> Result<(), String> {
        let (_, msg) = self.session.lock().await.native_party(envelope);
        write_frame(&mut *self.send.lock().await, &msg).await
    }

    pub async fn native_journey(&self, input: isocosm_native::native::joint_journey::JourneyEnvelope) -> Result<(), String> {
        let (_, msg) = self.session.lock().await.native_journey(input);
        write_frame(&mut *self.send.lock().await, &msg).await
    }

    pub fn endpoint_key(&self) -> [u8; 32] { *self._endpoint.id().as_bytes() }
    pub fn connection_closed(&self) -> bool { self._conn.close_reason().is_some() }

    pub async fn action(&self, intent: crate::protocol::ActionIntent) -> Result<(), String> {
        let (_, msg) = self.session.lock().await.action(intent);
        let mut send = self.send.lock().await;
        write_frame(&mut send, &msg).await
    }

    pub async fn state(&self) -> Option<GameSnapshot> {
        self.session.lock().await.state().cloned()
    }

    pub async fn applied(&self) -> u64 {
        self.session.lock().await.applied()
    }

    pub async fn log_hash(&self) -> u64 {
        self.session.lock().await.log_hash()
    }

    pub async fn take_whispers(&self) -> Vec<(String, String)> {
        self.session.lock().await.drain_inbox()
    }

    pub async fn take_rejections(&self) -> Vec<String> { self.session.lock().await.drain_rejections() }
}

#[cfg(test)]
mod tests;
