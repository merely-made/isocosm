use super::apply::{require_token, sync_active_map};
use super::*;
use crate::protocol::TransitionResolved;

pub fn resolve_transition(
    state: &GameSnapshot,
    token: TokenId,
    request: RequestId,
) -> Result<TransitionResolved, GameError> {
    if state.native.is_some() {
        return Err(GameError::Native("native doorway travel requires an admitted journey and arrival".into()));
    }
    require_token(state, token)?;
    let at = state.map.token(token).map(|t| t.at).unwrap_or_default();
    let from_map = state
        .active_map
        .clone()
        .ok_or_else(|| GameError::UnknownMap("<no active map>".to_owned()))?;
    let transition = state
        .maps
        .get(&from_map)
        .and_then(|m| {
            m.transitions
                .iter()
                .find(|t| (t.at.col as i32, t.at.row as i32) == at)
        })
        .cloned()
        .ok_or(GameError::NotOnTransition(token))?;
    let to_map = transition.target_map.clone();
    let target = state
        .maps
        .get(&to_map)
        .ok_or_else(|| GameError::UnknownMap(to_map.clone()))?;

    let anchor: TileCoord = transition
        .target_entry
        .as_ref()
        .and_then(|entry| target.transitions.iter().find(|t| &t.id == entry))
        .map(|t| (t.at.col as i32, t.at.row as i32))
        .or_else(|| {
            target
                .spawn_zones
                .first()
                .and_then(|z| z.cells.first())
                .map(|c| (c.col as i32, c.row as i32))
        })
        .unwrap_or((1, 1));
    let (w, h) = (
        target.document.ground.width(),
        target.document.ground.height(),
    );
    let occupied: Vec<TileCoord> = target.document.tokens.iter().map(|t| t.at).collect();
    let mut landing = anchor;
    for d in 0..64 {
        let cand = (anchor.0 + (d % 8), anchor.1 + (d / 8));
        if cand.0 >= 0
            && cand.1 >= 0
            && (cand.0 as u32) < w
            && (cand.1 as u32) < h
            && !occupied.contains(&cand)
        {
            landing = cand;
            break;
        }
    }

    let arrival = if target.document.tokens.iter().any(|t| t.id == token) {
        let max = state
            .maps
            .values()
            .flat_map(|m| m.document.tokens.iter())
            .chain(state.map.tokens.iter())
            .map(|t| t.id.0)
            .chain(state.inventories.keys().map(|id| id.0))
            .max()
            .unwrap_or(0);
        TokenId(max + 1)
    } else {
        token
    };
    let inventory_remaps = if arrival != token && state.inventories.contains_key(&token) {
        vec![(token, arrival)]
    } else {
        Vec::new()
    };

    let source_time = state.clocks.get(&from_map).copied().unwrap_or(0);
    let destination_clock = state
        .clocks
        .get(&to_map)
        .copied()
        .unwrap_or(0)
        .max(source_time);

    let others_remain = state.map.tokens.iter().any(|t| {
        t.id != token
            && t.owner.as_deref().is_some_and(|owner| {
                !state.world.factions().contains_key(owner)
                    || state.world.faction_controller(owner).is_some()
            })
    });
    let activated = (!others_remain).then(|| to_map.clone());

    Ok(TransitionResolved {
        request,
        token,
        from_map,
        to_map,
        landing,
        arrival,
        inventory_remaps,
        destination_clock,
        activated,
    })
}

pub fn resolve_transition_for_party(
    state: &GameSnapshot,
    token: TokenId,
    request: RequestId,
    party: &str,
) -> Result<Vec<GameEvent>, GameError> {
    if state.applied_actions.contains(&request) {
        return Ok(Vec::new());
    }

    let resolution = resolve_transition(state, token, request)?;
    let mut events = vec![GameEvent::TransitionResolved(resolution.clone())];

    let source_matches = state
        .world
        .party_at(party)
        .and_then(|node| state.world.places().get(node))
        .and_then(|place| place.map.as_deref())
        == Some(resolution.from_map.as_str());
    let target: Vec<_> = state
        .world
        .places()
        .values()
        .filter(|place| place.map.as_deref() == Some(resolution.to_map.as_str()))
        .collect();

    if resolution.activated.as_deref() == Some(resolution.to_map.as_str()) && source_matches {
        if let [target] = target.as_slice() {
            events.push(GameEvent::World(WorldEvent::PartyMoved {
                party: party.to_owned(),
                node: target.key.clone(),
            }));
        }
    }

    let mut preview = state.clone();
    for event in &events {
        apply_game(&mut preview, event)?;
    }
    Ok(events)
}

pub(crate) fn apply_transition(
    state: &mut GameSnapshot,
    res: &TransitionResolved,
) -> Result<(), GameError> {
    if state.applied_actions.contains(&res.request) {
        return Ok(());
    }
    require_token(state, res.token)?;
    if state.active_map.as_deref() != Some(res.from_map.as_str()) {
        return Err(GameError::UnknownMap(res.from_map.clone()));
    }
    if !state.maps.contains_key(&res.to_map) {
        return Err(GameError::UnknownMap(res.to_map.clone()));
    }

    let Some(pos) = state.map.tokens.iter().position(|t| t.id == res.token) else {
        return Err(GameError::Core(EventError::UnknownToken(res.token)));
    };
    let mut traveler = state.map.tokens.remove(pos);
    let sheet = state.map.sheets.remove(&res.token);
    let conditions = state.map.conditions.remove(&res.token);
    let mobility = state.map.mobility.remove(&res.token);
    let was_defeated = state.map.defeated.remove(&res.token);
    state.turns.remove(res.token);
    sync_active_map(state);

    traveler.id = res.arrival;
    traveler.at = res.landing;
    let target = state
        .maps
        .get_mut(&res.to_map)
        .expect("destination map was checked above");
    target.document.tokens.push(traveler);
    if let Some(sheet) = sheet {
        target.document.sheets.insert(res.arrival, sheet);
    }
    if let Some(conditions) = conditions {
        target.document.conditions.insert(res.arrival, conditions);
    }
    if let Some(mobility) = mobility {
        target.document.mobility.insert(res.arrival, mobility);
    }
    if was_defeated {
        target.document.defeated.insert(res.arrival);
    }
    for (from, to) in &res.inventory_remaps {
        if let Some(inventory) = state.inventories.remove(from) {
            state.inventories.insert(*to, inventory);
        }
    }

    state
        .clocks
        .insert(res.to_map.clone(), res.destination_clock);

    if let Some(id) = &res.activated {
        let document = state
            .maps
            .get(id)
            .ok_or_else(|| GameError::UnknownMap(id.clone()))?
            .document
            .clone();
        state.map = document;
        state.active_map = Some(id.clone());
        state.turns = isocosm_core::TurnList::new();
        for token in &state.map.tokens {
            state.turns.add(token.id);
        }
    }
    state.applied_actions.insert(res.request);
    Ok(())
}
