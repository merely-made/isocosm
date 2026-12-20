use super::*;

pub struct ClientSession {
    state: Option<GameSnapshot>,
    applied: u64,
    log_hash: u64,
    pending: Vec<(u64, GameEvent)>,
    inbox: Vec<(String, String)>,
    rejections: Vec<String>,
    next_request: u64,
    refused: Option<u16>,
}

impl Default for ClientSession {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientSession {
    pub fn new() -> Self {
        Self {
            state: None,
            applied: 0,
            log_hash: FNV_OFFSET,
            pending: Vec::new(),
            inbox: Vec::new(),
            rejections: Vec::new(),
            next_request: 0,
            refused: None,
        }
    }

    pub fn hello(&self, name: &str) -> Outbound {
        (
            Recipient::Host,
            NetMessage::Hello {
                version: PROTOCOL_VERSION,
                name: name.to_owned(),
            },
        )
    }

    pub fn refused(&self) -> Option<u16> {
        self.refused
    }

    pub fn inbox(&self) -> &[(String, String)] {
        &self.inbox
    }

    pub fn drain_inbox(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.inbox)
    }

    pub fn drain_rejections(&mut self) -> Vec<String> { std::mem::take(&mut self.rejections) }

    pub fn state(&self) -> Option<&GameSnapshot> {
        self.state.as_ref()
    }

    pub fn applied(&self) -> u64 {
        self.applied
    }

    pub fn log_hash(&self) -> u64 {
        self.log_hash
    }

    pub fn intent(&self, event: GameEvent) -> Outbound {
        (Recipient::Host, NetMessage::Intent { event })
    }

    pub fn native_time(&self, envelope: cosmograph_overlay::vtt::VttIntentEnvelope) -> Outbound {
        (Recipient::Host, NetMessage::NativeTime(envelope))
    }

    pub fn native_party(&self, envelope: cosmograph_overlay::vtt::VttIntentEnvelope) -> Outbound {
        (Recipient::Host, NetMessage::NativeParty(envelope))
    }

    pub fn native_journey(&self, input: isocosm_native::native::joint_journey::JourneyEnvelope) -> Outbound {
        (Recipient::Host, NetMessage::NativeJourney(input))
    }

    pub fn native_edit(&self, input: isocosm_native::native::EditInput) -> Outbound {
        (Recipient::Host, NetMessage::NativeEdit(input))
    }

    pub fn action(&mut self, mut intent: ActionIntent) -> Outbound {
        self.next_request += 1;
        intent.request = RequestId {
            peer: PeerId::UNATTRIBUTED,
            nonce: self.next_request,
        };
        (Recipient::Host, NetMessage::Action(intent))
    }

    pub fn on_message(&mut self, msg: NetMessage) -> Vec<Outbound> {
        if self.refused.is_some() {
            return Vec::new();
        }
        match msg {
            NetMessage::Snapshot {
                version,
                seq,
                log_hash,
                state,
            } => {
                if version != PROTOCOL_VERSION {
                    self.refused = Some(version);
                    return vec![(
                        Recipient::Host,
                        NetMessage::VersionRefused {
                            offered: version,
                            supported: PROTOCOL_VERSION,
                        },
                    )];
                }
                self.state = Some(state);
                self.applied = seq;
                self.log_hash = log_hash;
                self.drain_pending();
            }
            NetMessage::Applied { seq, event } => {
                self.pending.push((seq, event));
                self.drain_pending();
            }
            NetMessage::Whisper { from, text } => {
                self.inbox.push((from, text));
            }
            NetMessage::Rejected { reason } => self.rejections.push(reason),
            NetMessage::VersionRefused { supported, .. } => {
                self.refused = Some(supported);
            }
            NetMessage::Intent { .. }
            | NetMessage::Hello { .. }
            | NetMessage::Action(_)
            | NetMessage::NativeTime(_)
            | NetMessage::NativeParty(_)
            | NetMessage::NativeJourney(_)
            | NetMessage::NativeItem(_)
            | NetMessage::NativeInstitution(_)
            | NetMessage::NativeEdit(_) => {}
        }
        Vec::new()
    }

    pub(crate) fn drain_pending(&mut self) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        loop {
            let Some(idx) = self
                .pending
                .iter()
                .position(|(seq, _)| *seq == self.applied + 1)
            else {
                break;
            };
            let (seq, event) = self.pending.swap_remove(idx);
            if apply_game(state, &event).is_ok() {
                self.applied = seq;
                self.log_hash = fold_event(self.log_hash, seq, &event);
            } else {
                debug_assert!(false, "host-ordered event failed to apply on client");
            }
        }
    }
}
