use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameError {
    Core(EventError),
    ConflictingFact(String),
    Inventory(InventoryError),
    UnknownItem(ItemId),
    DuplicateItem(ItemId),
    SameInventoryTransfer(TokenId),
    UnsheetedTarget(TokenId),
    NotOnTransition(TokenId),
    ConflictingGeneration(String),
    InvalidGeneration(GenerationRecordError),
    UnknownMap(String),
    ConflictingMap(String),
    World(WorldError),
    Native(String),
}

const MAX_GENERATION_VALUE_DEPTH: usize = 16;

pub(crate) fn play_beats(state: &mut GameSnapshot, beats: Vec<isocosm_core::Beat>) {
    state.last_beats = beats;
    state.beat_seq = state.beat_seq.wrapping_add(1);
}

pub(crate) fn push_roll(state: &mut GameSnapshot, record: &isocosm_core::RollRecord) {
    state.roll_log.push(record.clone());
    let overflow = state
        .roll_log
        .len()
        .saturating_sub(crate::protocol::ROLL_LOG_CAP);
    if overflow > 0 {
        state.roll_log.drain(0..overflow);
    }
}

pub fn apply_game(state: &mut GameSnapshot, event: &GameEvent) -> Result<(), GameError> {
    if state.native.is_some()
        && matches!(event, GameEvent::World(_) | GameEvent::TravelResolved { .. } | GameEvent::TimeAdvanced { .. }
            | GameEvent::ActionResolved(_) | GameEvent::TransitionResolved(_)
            | GameEvent::Map(isocosm_core::SessionEvent::TokenFaced { .. }))
    {
        return Err(GameError::Native("legacy world mutation on a native campaign".into()));
    }
    match event {
        GameEvent::NativePublished(publication) => super::native::apply_publication(state, publication),
        GameEvent::NativeTravelResolved(result) => super::native::apply_native_travel(state, result),
        GameEvent::NativeTableResolved(result) => super::native_table::apply_native_table(state, result),
        GameEvent::NativeTimeResolved(result) => super::native_time::apply_native_time(state, result),
        GameEvent::NativePartyResolved(result) => super::native_party::apply_native_party(state, result),
        GameEvent::NativeJourneyResolved(result) => super::native_journey::apply_native_journey(state, result),
        GameEvent::NativeHookResolved(result) => super::native_hook::apply_native_hook(state, result),
        GameEvent::NativePackResolved(result) => super::native_pack::apply_native_pack(state, result),
        GameEvent::NativePhysicalResolved(result) => super::native_physical::apply_native_physical(state, result),
        GameEvent::NativeItemsResolved(result) => super::native_items::apply_native_items(state, result),
        GameEvent::NativeEditResolved(result) => super::native_edit::apply_native_edit(state, result),
        GameEvent::NativeInstitutionsResolved(result) => super::native_institutions::apply_native_institutions(state, result),
        GameEvent::NativeSecretResolved(result) => super::native_secret::apply_native_secret(state, result),
        GameEvent::NativeComposedStoryletResolved(result) => super::native_composed_storylet::apply_native_composed_storylet(state, result),
        GameEvent::Map(e) => {
            apply(&mut state.map, e).map_err(GameError::Core)?;
            sync_active_map(state);
            Ok(())
        },
        GameEvent::TurnAdd(id) => {
            require_token(state, *id)?;
            state.turns.add(*id);
            Ok(())
        },
        GameEvent::TurnRemove(id) => {
            state.turns.remove(*id);
            Ok(())
        },
        GameEvent::TurnAdvance => {
            let before = state.turns.round();
            let map = &state.map;
            state.turns.advance_skipping(|id| map.is_defeated(id));
            if let Some(active) = state.turns.active() {
                state.map.clear_turn_counters(active);
            }
            let elapsed = state.turns.round().saturating_sub(before);
            if elapsed > 0 && state.native.is_none() {
                if let Some(active) = state.active_map.clone() {
                    *state.clocks.entry(active).or_insert(0) += elapsed;
                }
            }
            Ok(())
        },
        GameEvent::TurnSetOrder(order) => {
            state.turns.set_order(order.clone());
            Ok(())
        },
        GameEvent::Rolled(record) => {
            push_roll(state, record);
            Ok(())
        },
        GameEvent::ActionResolved(res) => {
            if state.applied_actions.contains(&res.request) {
                return Ok(());
            }
            require_token(state, res.actor)?;
            require_token(state, res.target)?;
            if res
                .deltas
                .iter()
                .any(|d| state.map.sheet(d.token).is_none())
            {
                return Err(GameError::UnsheetedTarget(res.target));
            }
            for delta in &res.deltas {
                state.map.apply_delta(delta);
            }
            for (token, to) in &res.displaced {
                if let Some(t) = state.map.tokens.iter_mut().find(|t| t.id == *token) {
                    t.at = *to;
                }
            }
            for token in &res.defeated {
                state.map.set_defeated(*token, true);
            }
            for (token, name, value) in &res.conditions {
                state.map.set_condition(*token, name, *value);
            }
            for (token, mobility) in &res.mobility {
                state.map.set_mobility(*token, *mobility);
            }
            for (token, owner) in &res.owner_changes {
                if let Some(t) = state.map.tokens.iter_mut().find(|t| t.id == *token) {
                    t.owner = owner.clone();
                }
            }
            for (token, key, delta) in &res.turn_counters {
                state.map.bump_turn_counter(*token, key, *delta);
            }
            push_roll(state, &res.attack);
            if let Some(damage) = &res.damage {
                push_roll(state, damage);
            }
            play_beats(state, res.beats.clone());
            state.applied_actions.insert(res.request);
            sync_active_map(state);
            Ok(())
        },
        GameEvent::Emoted { token, beat } => {
            require_token(state, *token)?;
            play_beats(state, vec![isocosm_core::Beat::new(*token, beat.clone())]);
            Ok(())
        },
        GameEvent::StanceSet { token, stance } => {
            require_token(state, *token)?;
            state.map.set_stance(*token, stance);
            sync_active_map(state);
            Ok(())
        },
        GameEvent::ConditionSet {
            token,
            condition,
            value,
            mobility,
        } => {
            require_token(state, *token)?;
            state.map.set_condition(*token, condition, *value);
            state.map.set_mobility(*token, *mobility);
            sync_active_map(state);
            Ok(())
        },
        GameEvent::AppearanceSet { token, sprite, appearance } => {
            state
                .map
                .set_appearance(*token, sprite, appearance.clone())
                .map_err(GameError::Core)?;
            sync_active_map(state);
            Ok(())
        },
        GameEvent::SheetSet { token, sheet } => {
            state.map.set_sheet(*token, sheet.clone());
            sync_active_map(state);
            Ok(())
        },
        GameEvent::CharacterCreated { token, sheet } => {
            apply(
                &mut state.map,
                &isocosm_core::SessionEvent::TokenPlaced(token.clone()),
            )
            .map_err(GameError::Core)?;
            state.map.set_sheet(token.id, sheet.clone());
            sync_active_map(state);
            Ok(())
        },
        GameEvent::Fact(fact) => {
            if !fact.id.is_empty() {
                if let Some(existing) = state.journal.iter().find(|entry| entry.id == fact.id) {
                    return if existing == fact {
                        Ok(())
                    } else {
                        Err(GameError::ConflictingFact(fact.id.clone()))
                    };
                }
            }
            state.journal.push(fact.clone());
            Ok(())
        },
        GameEvent::InventorySet { token, inventory } => {
            super::native_item_metadata::inventory(state,*token,inventory)?;
            require_token(state, *token)?;
            inventory.validate().map_err(GameError::Inventory)?;
            for (owner, other) in &state.inventories {
                if owner != token {
                    if let Some(id) = inventory
                        .items
                        .keys()
                        .find(|id| other.items.contains_key(*id))
                    {
                        return Err(GameError::DuplicateItem(id.clone()));
                    }
                }
            }
            state.inventories.insert(*token, inventory.clone());
            Ok(())
        },
        GameEvent::ItemTransfer { from, to, item } => {
            super::native_item_metadata::transfer(state,item)?;
            transfer_item(state,*from,*to,item)
        },
        GameEvent::ItemModifierRevealed(reveal) => {
            apply_item_modifier_reveal(state, reveal)?;
            Ok(())
        },
        GameEvent::Generation(record) => {
            record
                .validate(MAX_GENERATION_VALUE_DEPTH)
                .map_err(GameError::InvalidGeneration)?;
            if let Some(existing) = state.generations.iter().find(|entry| entry.id == record.id) {
                return if existing == record {
                    Ok(())
                } else {
                    Err(GameError::ConflictingGeneration(record.id.clone()))
                };
            }
            state.generations.push(record.clone());
            Ok(())
        },
        GameEvent::MapStored(map) => {
            if map.id.trim().is_empty() {
                return Err(GameError::UnknownMap(map.id.clone()));
            }
            if let Some(existing) = state.maps.get(&map.id) {
                return if existing == map {
                    Ok(())
                } else {
                    Err(GameError::ConflictingMap(map.id.clone()))
                };
            }
            state.maps.insert(map.id.clone(), map.clone());
            Ok(())
        },
        GameEvent::MapActivated { id } => {
            let map = state
                .maps
                .get(id)
                .ok_or_else(|| GameError::UnknownMap(id.clone()))?;
            state.map = map.document.clone();
            state.active_map = Some(id.clone());
            state.turns = isocosm_core::TurnList::new();
            for token in &state.map.tokens {
                state.turns.add(token.id);
            }
            Ok(())
        },
        GameEvent::World(event) => state.world.apply(event).map_err(GameError::World),
        GameEvent::TransitionResolved(res) => super::travel::apply_transition(state, res),
        GameEvent::TimeAdvanced { ticks } => {
            let active = state
                .active_map
                .clone()
                .ok_or_else(|| GameError::UnknownMap("<no active map>".to_owned()))?;
            *state.clocks.entry(active).or_insert(0) += ticks;
            Ok(())
        },
        GameEvent::TravelResolved {
            party,
            to,
            ticks,
            roll,
            lost: _,
            exhaustion,
            encounter,
            forage,
        } => {
            state.world.party_node.insert(party.clone(), to.clone());
            state.world.discover_around(party, to);
            if let Some(map) = state.world.places().get(to).and_then(|p| p.map.clone()) {
                *state.clocks.entry(map).or_insert(0) += ticks;
            }
            if *exhaustion > 0 {
                let members: Vec<_> = state
                    .map
                    .tokens
                    .iter()
                    .filter(|t| t.owner.as_deref() == Some(party.as_str()))
                    .map(|t| t.id)
                    .collect();
                for id in members {
                    if state.map.condition_value(id, "exhaustion") < *exhaustion {
                        state.map.set_condition(id, "exhaustion", *exhaustion);
                    }
                }
            }
            if *forage != 0 {
                state.world.add_party_resource(party, "food", *forage);
            }
            if *encounter {
                if let Some(map) = state.world.places().get(to).and_then(|p| p.map.clone()) {
                    if state.maps.contains_key(&map) {
                        state.active_map = Some(map);
                    }
                }
            }
            push_roll(state, roll);
            sync_active_map(state);
            Ok(())
        },
    }
}

pub(crate) fn sync_active_map(state: &mut GameSnapshot) {
    if let Some(id) = &state.active_map {
        if let Some(map) = state.maps.get_mut(id) {
            map.document = state.map.clone();
        }
    }
}

pub(crate) fn transfer_item(
    state: &mut GameSnapshot,
    from: TokenId,
    to: TokenId,
    item: &ItemId,
) -> Result<(), GameError> {
    require_token(state, from)?;
    require_token(state, to)?;
    if from == to {
        return Err(GameError::SameInventoryTransfer(from));
    }
    let source = state
        .inventories
        .get(&from)
        .ok_or_else(|| GameError::UnknownItem(item.clone()))?;
    if !source.items.contains_key(item) {
        return Err(GameError::UnknownItem(item.clone()));
    }
    if state
        .inventories
        .get(&to)
        .is_some_and(|target| target.items.contains_key(item))
    {
        return Err(GameError::DuplicateItem(item.clone()));
    }
    let moved = state
        .inventories
        .get_mut(&from)
        .expect("source inventory was checked")
        .take(item)
        .map_err(GameError::Inventory)?;
    state
        .inventories
        .entry(to)
        .or_default()
        .insert(moved)
        .map_err(GameError::Inventory)
}

pub(crate) fn apply_item_modifier_reveal(
    state: &mut GameSnapshot,
    reveal: &ItemModifierReveal,
) -> Result<(), GameError> {
    let item = state
        .inventories
        .values_mut()
        .find_map(|inventory| inventory.item_mut(&reveal.item))
        .ok_or_else(|| GameError::UnknownItem(reveal.item.clone()))?;
    item.attach_modifier(reveal.modifier.clone())
        .map_err(GameError::Inventory)
}

pub(crate) fn require_token(state: &GameSnapshot, id: TokenId) -> Result<(), GameError> {
    if state.map.token(id).is_some() {
        Ok(())
    } else {
        Err(GameError::Core(EventError::UnknownToken(id)))
    }
}
