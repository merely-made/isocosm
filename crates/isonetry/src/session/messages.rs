use super::*;
use isocosm_core::SessionEvent;

impl HostSession {
    pub fn reconcile_pending_reveals(&mut self) -> Result<Vec<Outbound>, String> {
        let pending: Vec<WorldFact> = self.campaign.pending_world_facts().collect();
        let mut out = Vec::new();
        for fact in pending {
            if let Some(existing) = self.state.journal.iter().find(|entry| entry.id == fact.id) {
                if existing != &fact {
                    return Err(format!("conflicting public campaign fact: {}", fact.id));
                }
            }
            out.extend(self.commit_reveal_fact(&fact)?);
            self.campaign.finish_reveal(&fact.id);
        }
        let pending_modifiers: Vec<ItemModifierReveal> =
            self.campaign.pending_item_modifier_reveals().collect();
        for reveal in pending_modifiers {
            let item = self
                .state
                .inventories
                .values()
                .find_map(|inventory| inventory.items.get(&reveal.item))
                .ok_or_else(|| {
                    format!("missing public item for modifier reveal: {}", reveal.item.0)
                })?;
            if let Some(existing) = item
                .modifiers
                .iter()
                .find(|modifier| modifier.id == reveal.modifier.id)
            {
                if existing != &reveal.modifier {
                    return Err(format!(
                        "conflicting public item modifier: {}",
                        reveal.modifier.id
                    ));
                }
            } else {
                out.extend(self.try_commit(GameEvent::ItemModifierRevealed(reveal.clone()))?);
            }
            self.campaign.finish_item_modifier_reveal(&reveal.id);
        }
        Ok(out)
    }

    pub fn on_message(&mut self, from: PeerId, msg: NetMessage) -> Vec<Outbound> {
        if let Some(&offered) = self.refused.get(&from) {
            return vec![(Recipient::One(from), Self::version_receipt(offered))];
        }
        if !self.negotiated.contains(&from)
            && !matches!(&msg,NetMessage::Hello { .. } | NetMessage::VersionRefused { .. }) {
            return vec![(Recipient::One(from),NetMessage::Rejected {
                reason:"send an accepted current-version Hello before session input".into(),
            })];
        }
        match msg {
            NetMessage::Hello { version, name } => {
                if version != PROTOCOL_VERSION {
                    self.negotiated.remove(&from);
                    self.peer_names.remove(&from);
                    self.refused.insert(from, version);
                    return vec![(Recipient::One(from), Self::version_receipt(version))];
                }
                self.negotiated.insert(from);
                self.peer_names.insert(from, name);
                Vec::new()
            }
            NetMessage::VersionRefused { supported, .. } => {
                self.refused.insert(from, supported);
                self.negotiated.remove(&from);
                self.peer_names.remove(&from);
                Vec::new()
            }
            NetMessage::Action(mut intent) => {
                if self.state.native.is_some() {
                    return vec![(Recipient::One(from), NetMessage::Rejected {
                        reason: "native campaigns require an admitted native action".into(),
                    })];
                }
                if !self.peer_owns(from, intent.actor) {
                    return vec![(
                        Recipient::One(from),
                        NetMessage::Rejected {
                            reason: "you can only act with your own tokens".to_owned(),
                        },
                    )];
                }
                intent.request = RequestId {
                    peer: from,
                    nonce: intent.request.nonce,
                };
                self.pending_actions.push(intent);
                Vec::new()
            }
            NetMessage::NativeTime(envelope) => {
                let accepted = self.peer_endpoints.get(&from).copied()
                    .ok_or_else(|| "native time request arrived without an authenticated endpoint".to_string())
                    .and_then(|endpoint| self.native_time(crate::native_table::TableSender::Endpoint(endpoint), &envelope));
                match accepted {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            NetMessage::NativeParty(envelope) => {
                let accepted = self.peer_endpoints.get(&from).copied()
                    .ok_or_else(|| "native party request arrived without an authenticated endpoint".to_string())
                    .and_then(|endpoint| self.native_party(crate::native_table::TableSender::Endpoint(endpoint), &envelope));
                match accepted {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            NetMessage::NativeJourney(input) => {
                let accepted = self.peer_endpoints.get(&from).copied()
                    .ok_or_else(|| "native journey request arrived without an authenticated endpoint".to_string())
                    .and_then(|endpoint| self.native_journey(crate::native_table::TableSender::Endpoint(endpoint), &input));
                match accepted {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            NetMessage::NativeItem(input) => {
                let accepted = self.peer_endpoints.get(&from).copied()
                    .ok_or_else(|| "native item request arrived without an authenticated endpoint".to_string())
                    .and_then(|endpoint| self.native_items(crate::native_table::TableSender::Endpoint(endpoint), &input));
                match accepted {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            NetMessage::NativeEdit(input) => {
                let accepted = self.peer_endpoints.get(&from).copied()
                    .ok_or_else(|| "native edit request arrived without an authenticated endpoint".to_string())
                    .and_then(|endpoint| self.native_edit(crate::native_table::TableSender::Endpoint(endpoint), &input));
                match accepted {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            NetMessage::NativeInstitution(input) => {
                let accepted = self.peer_endpoints.get(&from).copied()
                    .ok_or_else(|| "institution request arrived without an authenticated endpoint".to_string())
                    .and_then(|endpoint| self.native_institution(crate::native_table::TableSender::Endpoint(endpoint), &input));
                match accepted {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            NetMessage::Intent { event } => {
                if self.state.native.is_some() {
                    if let GameEvent::Map(SessionEvent::TokenMoved { id, to }) = &event {
                        let accepted = self.peer_endpoints.get(&from).copied()
                            .ok_or_else(|| "native move arrived without an authenticated endpoint".to_string())
                            .and_then(|endpoint| self.native_move(crate::native_table::TableSender::Endpoint(endpoint), *id, *to));
                        return match accepted {
                            Ok(out) => out,
                            Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                        };
                    }
                }
                if let Some(reason) = self.intent_refusal(from, &event) {
                    return vec![(Recipient::One(from), NetMessage::Rejected { reason })];
                }
                match self.try_commit(event) {
                    Ok(out) => out,
                    Err(reason) => vec![(Recipient::One(from), NetMessage::Rejected { reason })],
                }
            }
            _ => Vec::new(),
        }
    }

    fn version_receipt(offered: u16) -> NetMessage {
        NetMessage::VersionRefused {
            offered,
            supported: PROTOCOL_VERSION,
        }
    }

    fn intent_refusal(&self, from: PeerId, event: &GameEvent) -> Option<String> {
        if self.state.native.is_some() && matches!(event, GameEvent::TurnAdvance
            | GameEvent::Map(SessionEvent::TokenFaced { .. })) {
            return Some("native campaigns require admitted time or physical actions".into());
        }
        match event {
            GameEvent::ActionResolved(_) => Some("actions are adjudicated by the host".to_owned()),
            GameEvent::NativePublished(_) | GameEvent::NativeTravelResolved(_)
                | GameEvent::NativeTableResolved(_) | GameEvent::NativeTimeResolved(_)
                | GameEvent::NativePartyResolved(_) | GameEvent::NativeJourneyResolved(_)
                | GameEvent::NativeHookResolved(_) | GameEvent::NativePackResolved(_)
                | GameEvent::NativePhysicalResolved(_) | GameEvent::NativeItemsResolved(_)
                | GameEvent::NativeInstitutionsResolved(_) | GameEvent::NativeSecretResolved(_)
                | GameEvent::NativeComposedStoryletResolved(_) | GameEvent::NativeEditResolved(_) => {
                Some("native results are admitted by the host".to_owned())
            },
            GameEvent::TravelResolved { .. } => {
                Some("travel is adjudicated by the host".to_owned())
            }
            GameEvent::ConditionSet { .. } => Some("conditions are ruled by the host".to_owned()),
            GameEvent::TransitionResolved(_) => Some("travel is ruled by the host".to_owned()),
            GameEvent::TimeAdvanced { .. } => Some("the DM keeps the clock".to_owned()),

            GameEvent::Fact(_)
            | GameEvent::InventorySet { .. }
            | GameEvent::ItemTransfer { .. }
            | GameEvent::ItemModifierRevealed(_)
            | GameEvent::Generation(_)
            | GameEvent::MapStored(_)
            | GameEvent::MapActivated { .. }
            | GameEvent::World(_) => Some("campaign authoring is committed by the DM".to_owned()),

            GameEvent::SheetSet { .. } | GameEvent::CharacterCreated { .. } => {
                Some("sheets are edited by the DM; damage arrives as a resolution".to_owned())
            }

            GameEvent::TurnAdd(_) | GameEvent::TurnRemove(_) | GameEvent::TurnSetOrder(_) => {
                Some("the turn order is set by the DM".to_owned())
            }

            GameEvent::TurnAdvance => match self.state.turns.active() {
                Some(active) if self.peer_owns(from, active) => None,
                _ => Some("you can only end your own turn".to_owned()),
            },

            GameEvent::Map(map_event) => match map_event {
                SessionEvent::TokenMoved { id, .. } | SessionEvent::TokenFaced { id, .. } => {
                    (!self.peer_owns(from, *id))
                        .then(|| "you can only move your own tokens".to_owned())
                }
                SessionEvent::TilePlaced { .. }
                | SessionEvent::ElevationSet { .. }
                | SessionEvent::TokenPlaced(_)
                | SessionEvent::TokenRemoved { .. } => {
                    Some("the board is edited by the DM".to_owned())
                }
            },

            GameEvent::Emoted { token, .. } => (!self.peer_owns(from, *token))
                .then(|| "you can only emote your own tokens".to_owned()),
            GameEvent::AppearanceSet { token, .. } => (!self.peer_owns(from, *token))
                .then(|| "you can only change the look of your own tokens".to_owned()),
            GameEvent::StanceSet { token, .. } => (!self.peer_owns(from, *token))
                .then(|| "you can only set the stance of your own tokens".to_owned()),

            GameEvent::Rolled(_) => None,
        }
    }

    pub(crate) fn peer_owns(&self, peer: PeerId, token: TokenId) -> bool {
        let Some(name) = self.peer_names.get(&peer).map(String::as_str) else {
            return false;
        };
        let Some(owner) = self.state.map.token(token).and_then(|t| t.owner.as_deref()) else {
            return false;
        };
        owner == name || self.state.world.faction_controller(owner) == Some(name)
    }

    pub fn whisper(&self, from: &str, to: &str, text: &str) -> Vec<Outbound> {
        self.peer_names
            .iter()
            .find(|(_, name)| name.as_str() == to)
            .map(|(&peer, _)| {
                vec![(
                    Recipient::One(peer),
                    NetMessage::Whisper {
                        from: from.to_owned(),
                        text: text.to_owned(),
                    },
                )]
            })
            .unwrap_or_default()
    }

    pub fn peer_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.peer_names.values().cloned().collect();
        names.sort();
        names.dedup();
        names
    }

    pub(crate) fn commit(&mut self, event: GameEvent) -> Vec<Outbound> {
        self.try_commit(event).unwrap_or_default()
    }

    pub(crate) fn try_commit(&mut self, event: GameEvent) -> Result<Vec<Outbound>, String> {
        let unsettled = super::native_table::unsettles(&self.state, &event);
        let mut out = self.commit_one(event)?;
        if unsettled {
            match self.follow_world() {
                Ok(more) => out.extend(more),
                Err(why) => eprintln!("[isonetry] the board did not follow the world: {why}"),
            }
        }
        Ok(out)
    }

    pub(super) fn commit_one(&mut self, event: GameEvent) -> Result<Vec<Outbound>, String> {
        apply_game(&mut self.state, &event).map_err(|e| format!("{e:?}"))?;
        let appended = self.history.append(event.clone());
        self.seq = appended.0 + 1;
        self.log_hash = fold_event(self.log_hash, self.seq, &event);
        Ok(vec![(
            Recipient::All,
            NetMessage::Applied {
                seq: self.seq,
                event,
            },
        )])
    }
}
