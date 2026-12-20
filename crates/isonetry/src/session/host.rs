use super::*;

pub struct HostSession {
    pub(super) state: GameSnapshot,
    pub(super) campaign: CampaignStore,
    pub(super) history: Journal<GameEvent>,
    pub(super) seq: u64,
    pub(super) log_hash: u64,
    pub(super) peer_names: HashMap<PeerId, String>,
    pub(super) peer_endpoints: HashMap<PeerId, [u8; 32]>,
    pub(super) negotiated: std::collections::HashSet<PeerId>,
    pub(super) connections: HashMap<PeerId, u64>,
    pub(super) next_connection: u64,
    pub(super) pending_actions: Vec<ActionIntent>,
    pub(super) refused: HashMap<PeerId, u16>,
}

impl HostSession {
    pub fn new(state: GameSnapshot) -> Self {
        Self::with_campaign(state, CampaignStore::new())
    }

    pub fn with_campaign(state: GameSnapshot, campaign: CampaignStore) -> Self {
        Self::with_history(state, campaign, Journal::new())
    }

    pub fn with_history(
        state: GameSnapshot,
        campaign: CampaignStore,
        history: Journal<GameEvent>,
    ) -> Self {
        let mut log_hash = FNV_OFFSET;
        for (index, event) in history.entries().iter().enumerate() {
            log_hash = fold_event(log_hash, index as u64 + 1, event);
        }
        Self {
            state,
            campaign,
            seq: history.len() as u64,
            log_hash,
            history,
            peer_names: HashMap::new(),
            peer_endpoints: HashMap::new(),
            negotiated: std::collections::HashSet::new(),
            connections: HashMap::new(),
            next_connection: 0,
            pending_actions: Vec::new(),
            refused: HashMap::new(),
        }
    }

    pub fn refused_version(&self, peer: PeerId) -> Option<u16> {
        self.refused.get(&peer).copied()
    }

    pub fn take_action_intents(&mut self) -> Vec<ActionIntent> {
        std::mem::take(&mut self.pending_actions)
    }

    pub fn state(&self) -> &GameSnapshot {
        &self.state
    }

    pub fn campaign(&self) -> &CampaignStore {
        &self.campaign
    }

    pub fn campaign_mut(&mut self) -> &mut CampaignStore {
        &mut self.campaign
    }

    pub fn history(&self) -> &Journal<GameEvent> {
        &self.history
    }

    pub fn seq(&self) -> u64 {
        self.seq
    }

    pub fn log_hash(&self) -> u64 {
        self.log_hash
    }

    pub fn on_connect(&self, peer: PeerId) -> Vec<Outbound> {
        vec![(
            Recipient::One(peer),
            NetMessage::Snapshot {
                version: PROTOCOL_VERSION,
                seq: self.seq,
                log_hash: self.log_hash,
                state: self.state.clone(),
            },
        )]
    }

    pub fn local_event(&mut self, event: GameEvent) -> Vec<Outbound> {
        self.try_local_event(event).unwrap_or_default()
    }

    pub fn try_local_event(&mut self, event: GameEvent) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() {
            if let GameEvent::Map(isocosm_core::SessionEvent::TokenMoved { id, to }) = &event {
                return self.native_move(crate::native_table::TableSender::Host, *id, *to);
            }
        }
        self.try_commit(event)
    }

    pub fn reveal_secret(&mut self, id: &str) -> Result<Vec<Outbound>, String> {
        let fact = self
            .campaign
            .begin_reveal(id)
            .ok_or_else(|| format!("unknown or pending campaign secret: {id}"))?;
        let result = if self.state.native.is_some() { self.commit_reveal_fact(&fact) }
            else { self.try_commit(GameEvent::Fact(fact)) };
        match result {
            Ok(out) => {
                self.campaign.finish_reveal(id);
                Ok(out)
            },
            Err(error) => {
                self.campaign.abort_reveal(id);
                Err(error)
            },
        }
    }

    pub fn reveal_item_modifier(&mut self, id: &str) -> Result<Vec<Outbound>, String> {
        let reveal = self
            .campaign
            .begin_item_modifier_reveal(id)
            .ok_or_else(|| format!("unknown or pending item modifier: {id}"))?;
        match self.try_commit(GameEvent::ItemModifierRevealed(reveal)) {
            Ok(out) => {
                self.campaign.finish_item_modifier_reveal(id);
                Ok(out)
            },
            Err(error) => {
                self.campaign.abort_item_modifier_reveal(id);
                Err(error)
            },
        }
    }

    pub fn commit_generation(&mut self, record: GenerationRecord) -> Result<Vec<Outbound>, String> {
        self.try_commit(GameEvent::Generation(record))
    }

    pub fn commit_assertion(
        &mut self,
        assertion: &cosmograph_overlay::vtt::Assertion,
    ) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() {
            return self.commit_native_assertions(std::slice::from_ref(assertion));
        }
        let event = isocosm_native::contract::translate(&self.state.world, assertion)
            .map_err(|refusal| format!("assertion refused: {refusal:?}"))?;
        self.try_commit(GameEvent::World(event))
    }

    pub fn commit_storylet(
        &mut self,
        key: &str,
        item_owner: Option<TokenId>,
    ) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() { return self.commit_native_storylet(key, item_owner); }
        let storylet = self
            .state
            .world
            .storylets
            .get(key)
            .cloned()
            .ok_or_else(|| format!("unknown storylet: {key}"))?;
        let resolved = self
            .state
            .world
            .resolve_storylet(&storylet, self.campaign.secret_ids())
            .map_err(|error| format!("storylet does not match: {error:?}"))?;
        let mut events = Vec::new();
        for (index, effect) in resolved.effects.into_iter().enumerate() {
            match effect {
                StoryletEffect::Fact { fact } => events.push(GameEvent::Fact(fact)),
                StoryletEffect::History { event } => events.push(GameEvent::World(
                    WorldEvent::Assert(cosmograph::asserted::Assertion::History(event)),
                )),
                StoryletEffect::LocalMap { map } => {
                    let map = map
                        .lower(MapScale::Local)
                        .map_err(|error| format!("storylet map is invalid: {error}"))?;
                    events.push(GameEvent::MapStored(map));
                },
                StoryletEffect::Item { item } => {
                    let owner = item_owner
                        .ok_or_else(|| "storylet item effect needs an owner".to_owned())?;
                    let mut inventory = self
                        .state
                        .inventories
                        .get(&owner)
                        .cloned()
                        .unwrap_or_default();
                    let mut id = ItemId::new(format!("storylet.{key}.{index}"));
                    let mut nonce = 1;
                    while inventory.items.contains_key(&id) {
                        id = ItemId::new(format!("storylet.{key}.{index}.{nonce}"));
                        nonce += 1;
                    }
                    inventory
                        .insert(ItemInstance {
                            id,
                            template: item.template,
                            name: item.name,
                            quantity: 1,
                            tags: item.tags,
                            modifiers: Vec::new(),
                            appearance_layers: Vec::new(), material: None, make: None, condition: None,
                        })
                        .map_err(|error| format!("storylet item is invalid: {error:?}"))?;
                    events.push(GameEvent::InventorySet {
                        token: owner,
                        inventory,
                    });
                },
            }
        }
        let mut preview = self.state.clone();
        for event in &events {
            apply_game(&mut preview, event)
                .map_err(|error| format!("storylet effect rejected: {error:?}"))?;
        }
        let mut out = Vec::new();
        for event in events {
            out.extend(self.try_commit(event)?);
        }
        Ok(out)
    }

    pub fn commit_radiant_quests(
        &mut self,
        quests: Vec<StoryletProposal>,
    ) -> Result<Vec<Outbound>, String> {
        let events: Vec<GameEvent> = quests
            .into_iter()
            .map(|quest| GameEvent::World(WorldEvent::Storylet(quest)))
            .collect();
        let mut preview = self.state.clone();
        for event in &events {
            apply_game(&mut preview, event)
                .map_err(|error| format!("radiant quest rejected: {error:?}"))?;
        }
        let mut out = Vec::new();
        for event in events {
            out.extend(self.try_commit(event)?);
        }
        Ok(out)
    }

    pub fn commit_campaign(
        &mut self,
        record: GenerationRecord,
        item_owner: Option<TokenId>,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_campaign_inner(record, item_owner, None)
    }

    pub fn commit_campaign_for_party(
        &mut self,
        record: GenerationRecord,
        item_owner: Option<TokenId>,
        party: &str,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_campaign_inner(record, item_owner, Some(party))
    }

    pub fn commit_transition_for_party(
        &mut self,
        token: TokenId,
        request: RequestId,
        party: &str,
    ) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() {
            return Err("native doorway travel requires an admitted journey and arrival".into());
        }
        let events =
            super::travel::resolve_transition_for_party(&self.state, token, request, party)
                .map_err(|error| format!("doorway transition rejected: {error:?}"))?;
        let mut out = Vec::new();
        for event in events {
            out.extend(self.try_commit(event)?);
        }
        Ok(out)
    }

    fn commit_campaign_inner(
        &mut self,
        record: GenerationRecord,
        item_owner: Option<TokenId>,
        party: Option<&str>,
    ) -> Result<Vec<Outbound>, String> {
        let isocosm_campaign::GenValue::Campaign { campaign: draft } =
            record.proposal.clone()
        else {
            return Err("generation record is not a campaign draft".to_owned());
        };
        draft
            .validate()
            .map_err(|error| format!("invalid campaign draft: {error:?}"))?;

        let start_party = party
            .map(|party| {
                if party.trim().is_empty() {
                    return Err("campaign start party is required".to_owned());
                }
                let places: Vec<_> = draft
                    .world
                    .places()
                    .values()
                    .filter(|place| place.map.as_deref() == Some(draft.starting_map.as_str()))
                    .collect();
                match places.as_slice() {
                    [place] => Ok((party.to_owned(), place.key.clone())),
                    [] => Err(format!(
                        "campaign starting map {} has no world place",
                        draft.starting_map
                    )),
                    _ => Err(format!(
                        "campaign starting map {} has more than one world place",
                        draft.starting_map
                    )),
                }
            })
            .transpose()?;

        let mut private = self.campaign.clone();
        for secret in &draft.secrets {
            if let Some(existing) = private.secret(&secret.id) {
                if existing != secret {
                    return Err(format!(
                        "conflicting private campaign secret: {}",
                        secret.id
                    ));
                }
            } else {
                private.insert_secret(secret.clone());
            }
        }

        let mut public_record = record;
        if let isocosm_campaign::GenValue::Campaign { campaign } =
            &mut public_record.proposal
        {
            campaign.secrets.clear();
        }
        let mut events = vec![GameEvent::Generation(public_record)];
        events.extend(
            draft
                .public_world_events()
                .into_iter()
                .map(GameEvent::World),
        );
        for draft_map in &draft.maps {
            let map = draft_map
                .lower()
                .map_err(|error| format!("campaign map is invalid: {error}"))?;
            events.push(GameEvent::MapStored(map));
        }
        if !draft.rewards.is_empty() {
            let owner =
                item_owner.ok_or_else(|| "campaign reward needs a character owner".to_owned())?;
            let mut inventory = self
                .state
                .inventories
                .get(&owner)
                .cloned()
                .unwrap_or_default();
            for (index, item) in draft.rewards.iter().enumerate() {
                inventory
                    .insert(ItemInstance {
                        id: ItemId::new(format!("campaign.{}.reward.{index}", draft.id)),
                        template: item.template.clone(),
                        name: item.name.clone(),
                        quantity: 1,
                        tags: item.tags.clone(),
                        modifiers: Vec::new(),
                        appearance_layers: Vec::new(), material: None, make: None, condition: None,
                    })
                    .map_err(|error| format!("campaign reward is invalid: {error:?}"))?;
            }
            events.push(GameEvent::InventorySet {
                token: owner,
                inventory,
            });
        }
        events.push(GameEvent::MapActivated {
            id: draft.starting_map.clone(),
        });
        if let Some((party, node)) = start_party {
            events.push(GameEvent::World(WorldEvent::PartyMoved { party, node }));
        }

        let mut preview = self.state.clone();
        for event in &events {
            apply_game(&mut preview, event)
                .map_err(|error| format!("campaign draft rejected: {error:?}"))?;
        }
        let mut out = Vec::new();
        for event in events {
            out.extend(self.try_commit(event)?);
        }
        self.campaign = private;
        Ok(out)
    }
}
