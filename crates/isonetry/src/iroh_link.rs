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

type PeerMap = Arc<Mutex<HashMap<PeerId, mpsc::UnboundedSender<NetMessage>>>>;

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
    let map = peers.lock().await;
    for (to, msg) in out {
        match to {
            Recipient::All => {
                for tx in map.values() {
                    let _ = tx.send(msg.clone());
                }
            },
            Recipient::One(peer) => {
                if let Some(tx) = map.get(&peer) {
                    let _ = tx.send(msg);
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
        })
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

async fn writer_task(mut send: SendStream, mut rx: mpsc::UnboundedReceiver<NetMessage>) {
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
mod tests {
    use super::*;
    use std::net::UdpSocket;

    use iroh::endpoint::QuicTransportConfig;
    use isocosm_core::{Facing, MapDocument, SessionEvent, Token, TokenId, TurnList};

    const DEADLINE: Duration = Duration::from_secs(5);

    fn snapshot() -> GameSnapshot {
        let mut map = MapDocument::new("iroh demo", 8, 8);
        let grass = map.intern_tile_kind("grass");
        for r in 0..8 {
            for c in 0..8 {
                map.ground.set(c, r, grass);
            }
        }
        map.tokens.push(Token {
            id: TokenId(1),
            at: (1, 1),
            facing: Facing::South,
            sprite: "knight".to_owned(),
            owner: None,
        });
        map.tokens.push(Token {
            id: TokenId(2),
            at: (6, 6),
            facing: Facing::North,
            sprite: "goblin".to_owned(),
            owner: Some("tester".to_owned()),
        });
        GameSnapshot {
            map,
            turns: TurnList::new(),
            roll_log: Vec::new(),
            journal: Vec::new(),
            inventories: Default::default(),
            generations: Vec::new(),
            maps: Default::default(),
            active_map: None,
            world: Default::default(),
            native: None,
            native_table: None,
            clocks: Default::default(),

            party_cap: crate::protocol::default_party_cap(),
            last_beats: Vec::new(),
            beat_seq: 0,
            applied_actions: Default::default(),
        }
    }

    async fn wait_until<F, Fut>(what: &str, mut cond: F)
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        for _ in 0..200 {
            if cond().await {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("timed out waiting for: {what}");
    }

    async fn hosting(state: GameSnapshot) -> HostNet {
        let host = HostNet::bind(state).await.expect("host bind");
        host.spawn_accept();
        host
    }

    async fn raw_peer(streams: u32) -> Endpoint {
        let transport = QuicTransportConfig::builder()
            .max_concurrent_bidi_streams(streams.into())
            .build();
        Endpoint::builder(presets::Minimal)
            .transport_config(transport)
            .bind()
            .await
            .expect("peer bind")
    }

    async fn assert_next_join(host: &HostNet) {
        let ticket = host.ticket().await;
        let client = tokio::time::timeout(DEADLINE, ClientNet::join(&ticket, "tester"))
            .await
            .expect("a stalled peer held up the next join")
            .expect("client join");
        wait_until("snapshot", || async { client.state().await.is_some() }).await;
    }

    #[tokio::test]
    async fn loopback_session_converges_over_quic() {
        let host = HostNet::bind(snapshot()).await.expect("host bind");
        host.spawn_accept();
        let ticket = host.ticket().await;

        let client = ClientNet::join(&ticket, "tester")
            .await
            .expect("client join");
        wait_until("snapshot", || async { client.state().await.is_some() }).await;

        host.local_event(GameEvent::Map(SessionEvent::TokenMoved {
            id: TokenId(1),
            to: (2, 1),
        }))
        .await;
        client
            .intent(GameEvent::Map(SessionEvent::TokenMoved {
                id: TokenId(2),
                to: (5, 6),
            }))
            .await
            .expect("intent");
        host.local_event(GameEvent::TurnAdd(TokenId(1))).await;

        wait_until("client caught up", || async {
            client.applied().await == host.seq().await && host.seq().await == 3
        })
        .await;

        assert_eq!(client.state().await.as_ref(), Some(&host.snapshot().await));
        assert_eq!(client.log_hash().await, host.log_hash().await);
    }

    #[tokio::test]
    async fn a_stalled_handshake_does_not_hold_up_the_next_join() {
        let host = hosting(snapshot()).await;
        let at = dialable_addr(&host.endpoint)
            .await
            .ip_addrs()
            .copied()
            .find(|addr| addr.ip() == Ipv4Addr::LOCALHOST)
            .expect("loopback address");

        let relay = Arc::new(UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("relay bind"));
        relay
            .set_read_timeout(Some(DEADLINE))
            .expect("relay timeout");
        let through = EndpointAddr::new(host.endpoint.id())
            .with_ip_addr(relay.local_addr().expect("relay address"));
        let one_way = relay.clone();
        let hello = tokio::task::spawn_blocking(move || {
            let mut packet = [0u8; 2048];
            let (len, _) = one_way.recv_from(&mut packet).expect("client hello");
            one_way
                .send_to(&packet[..len], at)
                .expect("pass on the hello");
        });
        let peer = raw_peer(1).await;
        tokio::spawn(async move { peer.connect(through, ALPN).await });
        hello.await.expect("relay");

        assert_next_join(&host).await;
    }

    #[tokio::test]
    async fn a_peer_that_allows_no_stream_does_not_hold_up_the_next_join() {
        let host = hosting(snapshot()).await;
        let peer = raw_peer(0).await;
        let _conn = peer
            .connect(dialable_addr(&host.endpoint).await, ALPN)
            .await
            .expect("connect");

        assert_next_join(&host).await;
    }

    #[tokio::test]
    async fn an_oversized_claim_is_refused_before_its_body_arrives() {
        let host = hosting(snapshot()).await;
        let peer = raw_peer(1).await;
        let conn = peer
            .connect(dialable_addr(&host.endpoint).await, ALPN)
            .await
            .expect("connect");
        let (mut send, _recv) = conn.accept_bi().await.expect("session stream");
        send.write_all(&(16 * 1_048_576u32 + 1).to_le_bytes())
            .await
            .expect("claim");

        tokio::time::timeout(DEADLINE, conn.closed())
            .await
            .expect("the host waited for a body it should have refused");
    }

    #[tokio::test]
    async fn long_frames_arrive_whole_in_both_directions() {
        let mut state = snapshot();
        state.map.name = "m".repeat(17 * 1_048_576);
        let host = hosting(state).await;
        let name = "n".repeat(1_048_576);
        let client = ClientNet::join(&host.ticket().await, &name)
            .await
            .expect("client join");

        tokio::time::timeout(Duration::from_secs(60), async {
            while host.player_names().await.is_empty() || client.state().await.is_none() {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .expect("timed out waiting for the long frames");
        assert!(host.player_names().await == [name]);
        assert!(client.state().await == Some(host.snapshot().await));
    }
}
