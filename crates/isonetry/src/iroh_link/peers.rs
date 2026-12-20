use super::*;

pub(super) fn spawn_accept(host: &HostNet) {
    let endpoint = host.endpoint.clone();
    let session = host.session.clone();
    let peers = host.peers.clone();
    tokio::spawn(async move {
        while let Some(connecting) = endpoint.accept().await {
            let Ok(conn) = connecting.await else { continue };
            let peer = peer_of(&conn);
            let Ok((send,recv)) = conn.open_bi().await else { continue };
            let mut authority = session.lock().await;
            let (connection,out) = match authority.begin_authenticated_connection(peer,*conn.remote_id().as_bytes()) {
                Ok(result) => result,Err(_) => continue,
            };
            let (tx,rx) = mpsc::unbounded_channel();
            peers.lock().await.insert(peer,tx);
            tokio::spawn(writer_task(send,rx));
            dispatch(&peers,out).await;
            tokio::spawn(reader(conn,recv,peer,connection,session.clone(),peers.clone()));
        }
    });
}

async fn reader(_conn: Connection, mut recv: RecvStream, peer: PeerId, connection: u64,
    session: Arc<Mutex<HostSession>>, peers: PeerMap) {
    loop {
        let Ok(message) = read_frame(&mut recv).await else { break };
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
