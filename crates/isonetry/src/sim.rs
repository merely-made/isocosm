use std::collections::{BTreeMap, VecDeque};

use crate::protocol::{GameEvent, NetMessage, Outbound, PeerId, Recipient};
use crate::session::{ClientSession, HostSession};

enum Hop {
    ToHost { from: PeerId, connection: u64, msg: NetMessage },
    ToClient { to: PeerId, connection: u64, msg: NetMessage },
}

pub struct Sim {
    pub host: HostSession,
    pub clients: BTreeMap<PeerId, ClientSession>,
    connections: BTreeMap<PeerId,u64>,
    queue: VecDeque<Hop>,
}

impl Sim {
    pub fn new(host: HostSession) -> Self {
        Self {
            host,
            clients: BTreeMap::new(),
            connections: BTreeMap::new(),
            queue: VecDeque::new(),
        }
    }

    pub fn connect(&mut self, peer: PeerId) {
        let _ = self.try_connect(peer);
    }

    pub fn try_connect(&mut self, peer: PeerId) -> Result<(),String> {
        let (connection,out) = self.host.begin_connection(peer)?;
        self.clients.insert(peer, ClientSession::new());
        self.connections.insert(peer,connection);
        self.enqueue_from_host(out);
        self.settle();
        Ok(())
    }

    pub fn disconnect(&mut self, peer: PeerId) {
        if let Some(connection) = self.connections.remove(&peer) {
            self.host.disconnect_connection(peer,connection);
        }
        self.clients.remove(&peer);
    }

    pub fn host_event(&mut self, event: GameEvent) {
        let out = self.host.local_event(event);
        self.enqueue_from_host(out);
        self.settle();
    }

    pub fn host_reveal_secret(&mut self, id: &str) -> Result<(), String> {
        let out = self.host.reveal_secret(id)?;
        self.enqueue_from_host(out);
        self.settle();
        Ok(())
    }

    pub fn host_assertion(
        &mut self,
        assertion: &cosmograph_overlay::vtt::Assertion,
    ) -> Result<(), String> {
        let out = self.host.commit_assertion(assertion)?;
        self.enqueue_from_host(out);
        self.settle();
        Ok(())
    }

    pub fn host_reveal_item_modifier(&mut self, id: &str) -> Result<(), String> {
        let out = self.host.reveal_item_modifier(id)?;
        self.enqueue_from_host(out);
        self.settle();
        Ok(())
    }

    pub fn client_intent(&mut self, peer: PeerId, event: GameEvent) {
        if let Some(client) = self.clients.get(&peer) {
            let out = client.intent(event);
            self.enqueue_from_client(peer, vec![out]);
            self.settle();
        }
    }

    pub fn client_action(&mut self, peer: PeerId, intent: crate::protocol::ActionIntent) {
        if let Some(client) = self.clients.get_mut(&peer) {
            let out = client.action(intent);
            self.enqueue_from_client(peer, vec![out]);
            self.settle();
        }
    }

    pub fn client_hello(&mut self, peer: PeerId, name: &str) {
        if let Some(client) = self.clients.get(&peer) {
            let out = client.hello(name);
            self.enqueue_from_client(peer, vec![out]);
            self.settle();
        }
    }

    pub fn host_whisper(&mut self, from: &str, to: &str, text: &str) {
        let out = self.host.whisper(from, to, text);
        self.enqueue_from_host(out);
        self.settle();
    }

    fn enqueue_from_host(&mut self, out: Vec<Outbound>) {
        for (to, msg) in out {
            match to {
                Recipient::All => {
                    for &peer in self.clients.keys() {
                        if let Some(&connection) = self.connections.get(&peer) {
                            self.queue.push_back(Hop::ToClient { to:peer,connection,msg:msg.clone() });
                        }
                    }
                }
                Recipient::One(peer) => {
                    if let Some(&connection) = self.connections.get(&peer) {
                        self.queue.push_back(Hop::ToClient { to:peer,connection,msg });
                    }
                }
                Recipient::Host => {}
            }
        }
    }

    fn enqueue_from_client(&mut self, from: PeerId, out: Vec<Outbound>) {
        for (to, msg) in out {
            match to {
                Recipient::Host => {
                    if let Some(&connection) = self.connections.get(&from) {
                        self.queue.push_back(Hop::ToHost { from,connection,msg });
                    }
                },
                Recipient::All | Recipient::One(_) => {}
            }
        }
    }

    pub fn settle(&mut self) {
        while let Some(hop) = self.queue.pop_front() {
            match hop {
                Hop::ToHost { from, connection, msg } => {
                    if self.connections.get(&from) != Some(&connection) { continue; }
                    let out = self.host.on_connection_message(from,connection,msg);
                    self.enqueue_from_host(out);
                }
                Hop::ToClient { to, connection, msg } => {
                    if self.connections.get(&to) != Some(&connection)
                        || !self.host.current_connection(to,connection) { continue; }
                    if let Some(client) = self.clients.get_mut(&to) {
                        let out = client.on_message(msg);
                        self.enqueue_from_client(to, out);
                    }
                }
            }
        }
    }
}
