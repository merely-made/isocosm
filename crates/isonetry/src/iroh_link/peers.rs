use super::*;
use iroh::endpoint::Incoming;

const CLIENT_FRAME_LIMIT: usize = 16 * 1024 * 1024;

pub(super) fn spawn_accept(host: &HostNet) {
    let endpoint = host.endpoint.clone();
    let session = host.session.clone();
    let peers = host.peers.clone();
    tokio::spawn(async move {
        while let Some(connecting) = endpoint.accept().await {
            tokio::spawn(admit(connecting,session.clone(),peers.clone()));
        }
    });
}

async fn admit(connecting: Incoming, session: Arc<Mutex<HostSession>>, peers: PeerMap) {
    let Ok(conn) = connecting.await else { return };
    let peer = peer_of(&conn);
    let Ok((send,recv)) = conn.open_bi().await else { return };
    let mut authority = session.lock().await;
    let (connection,out) = match authority.begin_authenticated_connection(peer,*conn.remote_id().as_bytes()) {
        Ok(result) => result,Err(_) => return,
    };
    let (tx,rx) = mpsc::unbounded_channel();
    peers.lock().await.insert(peer,tx);
    tokio::spawn(writer_task(send,rx));
    dispatch(&peers,out).await;
    drop(authority);
    reader(conn,recv,peer,connection,session,peers).await;
}

async fn reader(_conn: Connection, mut recv: RecvStream, peer: PeerId, connection: u64,
    session: Arc<Mutex<HostSession>>, peers: PeerMap) {
    loop {
        let Ok(message) = read_frame(&mut recv,Some(CLIENT_FRAME_LIMIT)).await else { break };
        let mut authority = session.lock().await;
        if !authority.current_connection(peer,connection) { break; }
        let out = authority.on_connection_message(peer,connection,message);
        dispatch(&peers,out).await;
    }
    let mut authority = session.lock().await;
    if authority.disconnect_connection(peer,connection) {
        peers.lock().await.remove(&peer);
    }
}
