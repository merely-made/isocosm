use super::GameBindings;
use cosmograph::{Session, schema::Id};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedRosterInput {
    pub version: u32,
    pub expected_roster_revision: u64,
    pub players: BTreeSet<Id>,
}

pub(crate) fn at_the_table(bindings: &GameBindings, me: Id, player: Id) -> bool {
    let Some(players) = bindings.shared_players() else { return true };
    let seated = |seats: &super::Seats| seats.holds_gm(player) || seats.owner == Some(player);
    player == me || players.contains(&player) || bindings.seats().is_some_and(seated)
}

pub(super) fn submit(session: &Session, game: Vec<u8>, access: OrdinaryAccess,
    input: &SharedRosterInput) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    if access.seat != Seat::Dm { return Err("only the actual DM seat may author the shared table roster".into()); }
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    if input.version != 1 || input.expected_roster_revision != bindings.roster_revision() {
        return Err("shared table roster input has another version or a stale accepted revision".into());
    }
    if input.players.iter().any(|id|
        !session.sim.state().population.get(*id).is_some_and(cosmograph::directing::is_participant)) {
        return Err("shared table players must be declared native participants".into());
    }
    if bindings.shared_players() == Some(&input.players) {
        return Ok(("shared table player roster unchanged".into(), game));
    }
    bindings.record_shared_players(input.players.clone())?;
    bindings.validate(session)?;
    Ok((format!("shared table player roster accepted at revision {}", bindings.roster_revision()), bindings.encode()?))
}

pub fn bind_shared_player(session: &Session, game: Vec<u8>, player: Id, bound: bool) -> Result<Vec<u8>, String> {
    if !session.sim.state().population.get(player).is_some_and(cosmograph::directing::is_participant) {
        return Err("shared table players must be declared native participants".into());
    }
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let mut players = bindings.shared_players().cloned().unwrap_or_default();
    let changed = if bound { players.insert(player) } else { players.remove(&player) };
    if !changed {
        return Ok(game);
    }
    bindings.record_shared_players(players)?;
    bindings.validate(session)?;
    bindings.encode()
}
