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

async fn limited(limits: SessionLimits) -> HostNet {
    let host = HostNet::bind(snapshot())
        .await
        .expect("host bind")
        .with_limits(limits);
    host.spawn_accept();
    host
}

async fn raw_peer(streams: u32) -> Endpoint {
    raw_peer_reading(streams, 1_048_576).await
}

async fn raw_peer_reading(streams: u32, window: u32) -> Endpoint {
    let transport = QuicTransportConfig::builder()
        .max_concurrent_bidi_streams(streams.into())
        .stream_receive_window(window.into())
        .build();
    Endpoint::builder(presets::Minimal)
        .transport_config(transport)
        .bind()
        .await
        .expect("peer bind")
}

async fn assert_dropped(conn: &Connection) {
    tokio::time::timeout(DEADLINE, conn.closed())
        .await
        .expect("the host kept a peer it should have dropped");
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

#[tokio::test]
async fn a_peer_that_never_finishes_joining_is_dropped() {
    let host = limited(SessionLimits {
        join_timeout: Duration::from_millis(250),
        ..SessionLimits::default()
    })
    .await;
    for streams in [0, 1] {
        let peer = raw_peer(streams).await;
        let conn = peer
            .connect(dialable_addr(&host.endpoint).await, ALPN)
            .await
            .expect("connect");
        assert_dropped(&conn).await;
    }
    wait_until("the peers' places to be free", || async {
        host.peers.lock().await.is_empty()
    })
    .await;
}

#[tokio::test]
async fn a_host_that_never_opens_the_session_fails_the_join() {
    let silent = Endpoint::builder(presets::Minimal)
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await
        .expect("host bind");
    let ticket = EndpointTicket::from(dialable_addr(&silent).await).to_string();
    tokio::spawn(async move {
        let conn = silent.accept().await.expect("incoming").await;
        conn.expect("connection").closed().await;
    });

    let limit = Duration::from_secs(2);
    let joined = tokio::time::timeout(DEADLINE, ClientNet::join_within(&ticket, "tester", limit))
        .await
        .expect("the join never gave up");
    assert_eq!(
        joined.err().as_deref(),
        Some("the host did not answer within 2s")
    );
}

#[tokio::test]
async fn a_peer_that_stops_reading_is_dropped_when_its_queue_is_full() {
    let host = limited(SessionLimits {
        peer_queue: 4,
        ..SessionLimits::default()
    })
    .await;
    let peer = raw_peer_reading(1, 64).await;
    let conn = peer
        .connect(dialable_addr(&host.endpoint).await, ALPN)
        .await
        .expect("connect");
    let (mut send, _unread) = conn.accept_bi().await.expect("session stream");
    let (_, hello) = ClientSession::new().hello("tester");
    write_frame(&mut send, &hello).await.expect("hello");
    wait_until("the peer to join", || async {
        host.player_names().await == ["tester"]
    })
    .await;

    for column in 0..8 {
        host.local_event(GameEvent::Map(SessionEvent::TokenMoved {
            id: TokenId(1),
            to: (column, 1),
        }))
        .await;
    }

    assert_dropped(&conn).await;
    wait_until("the player's place to be free", || async {
        host.player_names().await.is_empty()
    })
    .await;
}
