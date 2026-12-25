use super::{GameBindings, map_people::taken, placement::place_character};
use cosmograph::Session;
use cosmograph_overlay::{Intent, OrdinaryAccess, Seat,
    vtt::{TableActKind, VttIntent, VttIntentEnvelope}};
use isometer_space::places::Places;

pub(crate) fn current_access(session: &Session, access: OrdinaryAccess) -> Result<(), String> {
    if !session.sim.state().population.get(access.participant.0)
        .is_some_and(cosmograph::directing::is_participant)
    { return Err("table caller is not a native participant".into()); }
    if access.seat == Seat::CreativeObserver {
        return Err("creative observation admits no table movement or authoring".into());
    }
    let subject = access.subject.map(|s| s.0);
    if session.sim.observer(access.participant.0, subject).ok() != Some(subject) {
        return Err("table access names a stale native subject".into());
    }
    Ok(())
}

pub fn seat_controls(session: &Session, access: OrdinaryAccess, actor: u64) -> Result<(), String> {
    match access.seat {
        Seat::Player if !session.sim.plays_body(access.participant.0, actor) =>
            Err("a player window acts only for the characters its participant plays".into()),
        Seat::Dm if !super::handoff::gm_may_play(session, access.participant.0, actor) =>
            Err("a GM window acts only for a character no one else plays".into()),
        Seat::CreativeObserver => Err("creative observation admits no table action".into()),
        _ => Ok(()),
    }
}

pub fn submit_table(session: &mut Session, game: Vec<u8>, access: OrdinaryAccess,
    envelope: &VttIntentEnvelope) -> Result<(String, Vec<u8>), String> {
    current_access(session, access)?;
    if envelope.tick.0 != session.sim.state().tick || envelope.participant != access.participant {
        return Err("table batch names another native participant or tick".into());
    }
    let Intent::Game(VttIntent::Table(batch)) = &envelope.intent else {
        return Err("this play input requires an explicit native table batch".into());
    };
    if batch.acts.iter().any(|act| matches!(&act.kind, TableActKind::Act { .. })) {
        return Err("table acts require an explicit ruleset-to-native resolution mapping".into());
    }
    if batch.acts.is_empty() { return Ok(("moved: 0".into(), game)); }
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let mut candidate = session.clone();
    let mut accepted = Vec::new();
    for (index, act) in batch.acts.iter().enumerate() {
        let actor = act.actor.0;
        seat_controls(&candidate, access, actor).map_err(|reason| format!("move {index}: {reason}"))?;
        let (character, recipe) = bindings.characters().iter().find(|(_, recipe)| recipe.entity == actor)
            .ok_or_else(|| format!("move {index}: actor has no admitted character binding"))?;
        let character = character.clone();
        let recipe = recipe.clone();
        let previous = bindings.positions().get(&character)
            .ok_or_else(|| format!("move {index}: character has no explicit native position"))?;
        let origin = previous.current(&candidate)?;
        let TableActKind::Move { to } = &act.kind else {
            return Err("unsupported table action".into());
        };
        if to.site.0 != previous.placement.site {
            return Err(format!("move {index}: a table move cannot cross a native site"));
        }
        let mut placement = previous.placement.clone();
        placement.at = to.at.0.map(i64::from);
        if bindings.blocked(placement.site, origin, placement.at) {
            return Err("a closed passage blocks that move".into());
        }
        let (site, at) = (placement.site, placement.at);
        if at != origin && taken(&candidate, &bindings, Some(&character), site, at) {
            return Err("someone is standing there".into());
        }
        let window = &placement.window;
        let volume = candidate.sim.volume(placement.site, window.min, window.max, window.depth)?;
        placement.patch = Places::derive(&volume, placement.places)?.place_at(placement.at)
            .ok_or_else(|| format!("move {index}: destination has no derived native patch"))?;
        let position = match &previous.spatial {
            Some(spatial)=>super::placement::place_spatial_character(&mut candidate,
                &super::placement::CharacterSpatialPlacement {placement,spatial:spatial.clone()},&recipe),
            None=>place_character(&mut candidate,&placement,&recipe),
        }
            .map_err(|reason| format!("move {index} ({character}): {reason}"))?;
        accepted.push(format!("{character} at {:?}",position.placement.at));
        bindings.record_position(character.clone(), position);
    }
    bindings.validate(&candidate)?;
    let next = bindings.encode()?;
    *session = candidate;
    Ok((format!("moved: {}", accepted.join(", ")), next))
}
