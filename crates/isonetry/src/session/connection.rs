use super::*;

impl HostSession {
    fn clear_live_peer(&mut self, peer: PeerId) {
        self.peer_names.remove(&peer);
        self.peer_endpoints.remove(&peer);
        self.negotiated.remove(&peer);
        self.refused.remove(&peer);
    }

    pub fn begin_connection(&mut self, peer: PeerId) -> Result<(u64,Vec<Outbound>),String> {
        if matches!(peer,PeerId::HOST | PeerId::UNATTRIBUTED) {
            return Err("connection uses a reserved routing identity".into());
        }
        let connection = self.next_connection.checked_add(1).ok_or("connection sequence exhausted")?;
        self.next_connection = connection;
        self.clear_live_peer(peer);
        self.connections.insert(peer,connection);
        Ok((connection,self.on_connect(peer)))
    }

    pub fn begin_authenticated_connection(&mut self, peer: PeerId, endpoint: [u8;32])
        -> Result<(u64,Vec<Outbound>),String> {
        if self.peer_endpoints.get(&peer).is_some_and(|held| *held != endpoint) {
            return Err("authenticated endpoint conflicts with an occupied routing identity".into());
        }
        let result = self.begin_connection(peer)?;
        self.peer_endpoints.insert(peer,endpoint);
        Ok(result)
    }

    pub fn current_connection(&self, peer: PeerId, connection: u64) -> bool {
        self.connections.get(&peer) == Some(&connection)
    }

    pub fn on_connection_message(&mut self, peer: PeerId, connection: u64, message: NetMessage) -> Vec<Outbound> {
        if !self.current_connection(peer,connection) { return Vec::new(); }
        self.on_message(peer,message)
    }

    pub fn disconnect_connection(&mut self, peer: PeerId, connection: u64) -> bool {
        if !self.current_connection(peer,connection) { return false; }
        self.connections.remove(&peer);
        self.clear_live_peer(peer);
        true
    }
}
