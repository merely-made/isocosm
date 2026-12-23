use super::*;
use iroh::endpoint::Incoming;
use tokio::time::timeout;

const CLIENT_FRAME_LIMIT: usize = 16 * 1024 * 1024;

pub(super) fn spawn_accept(host: &HostNet) {
    let endpoint = host.endpoint.clone();
    let session = host.session.clone();
    let peers = host.peers.clone();
    let limits = host.limits;
    tokio::spawn(async move {
        while let Some(connecting) = endpoint.accept().await {
            tokio::spawn(admit(connecting,session.clone(),peers.clone(),limits));
        }
    });
}

async fn open_session(connecting: Incoming) -> Option<(Connection,SendStream,RecvStream)> {
    let conn = connecting.await.ok()?;
    let (send,recv) = conn.open_bi().await.ok()?;
    Some((conn,send,recv))
}

async fn admit(connecting: Incoming, session: Arc<Mutex<HostSession>>, peers: PeerMap,
    limits: SessionLimits) {
    let opened = timeout(limits.join_timeout,open_session(connecting)).await;
    let Ok(Some((conn,send,mut recv))) = opened else { return };
    let peer = peer_of(&conn);
    let mut authority = session.lock().await;
    let (connection,out) = match authority.begin_authenticated_connection(peer,*conn.remote_id().as_bytes()) {
        Ok(result) => result,Err(_) => return,
    };
    let (queue,rx) = mpsc::channel(limits.peer_queue.max(1));
    peers.lock().await.insert(peer,PeerLink { queue,conn:conn.clone() });
    tokio::spawn(writer_task(send,rx));
    dispatch(&peers,out).await;
    drop(authority);
    let hello = timeout(limits.join_timeout,read_frame(&mut recv,Some(CLIENT_FRAME_LIMIT))).await;
    if let Ok(Ok(hello)) = hello {
        reader(hello,&mut recv,peer,connection,&session,&peers).await;
    }
    conn.close(0u32.into(),b"left the session");
    let mut authority = session.lock().await;
    if authority.disconnect_connection(peer,connection) {
        peers.lock().await.remove(&peer);
    }
}

async fn reader(first: NetMessage, recv: &mut RecvStream, peer: PeerId, connection: u64,
    session: &Mutex<HostSession>, peers: &PeerMap) {
    let mut message = first;
    loop {
        let mut authority = session.lock().await;
        if !authority.current_connection(peer,connection) { return; }
        let out = authority.on_connection_message(peer,connection,message);
        dispatch(peers,out).await;
        drop(authority);
        let Ok(next) = read_frame(recv,Some(CLIENT_FRAME_LIMIT)).await else { return };
        message = next;
    }
}
