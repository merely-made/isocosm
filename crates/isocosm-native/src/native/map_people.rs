use super::{
    AdmissionBatch, CharacterAdmission, CharacterControl, CharacterPlacement,
    CharacterSpatialPlacement, GameBindings, ParticipantInput, PlacementWindow, SpatialSense, eye,
    footing::cells_per_foot, placement::place_spatial_character, submit_game_as,
};
use cosmograph::{
    Command, Session,
    asserted::{Assertion, Character},
    custody::Yaw,
    schema::{Id, Key, Method},
    spatial::embodiment::site_window,
};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::{TokenAppearance, table_story::NAME_LIMIT};
use isometer_space::places::PlaceId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const EYE_HEIGHT: i64 = 4;
pub const SIGHT: u64 = 120;
pub const OPEN_TAG: &str = "player-character";
const ARRIVAL_STEP: i64 = 3;
const ARRIVAL_TRIES: usize = 12;
const MOST_ADDED: usize = 8;
const LOOK_TAG: &str = "look:";
const LOOK_LIMIT: usize = 32;
pub(crate) const HIGHEST: i64 = 1024;

pub(crate) fn in_region(session: &Session, at: [i64; 3]) -> Result<(), String> {
    let side = session.sim.atlas()?.footprint.side as i64;
    let across = [at[0], at[2]].iter().all(|v| (0..side).contains(v));
    if !across || !(-HIGHEST..HIGHEST).contains(&at[1]) {
        return Err("that spot is outside the region".into());
    }
    Ok(())
}

fn ordinary(tag: &str) -> bool {
    tag == OPEN_TAG
        || tag.strip_prefix(LOOK_TAG).is_some_and(|look| {
            (1..=LOOK_LIMIT).contains(&look.len())
                && look.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

fn named(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a character needs a name".into());
    }
    if name.chars().count() > NAME_LIMIT || name.chars().any(char::is_control) {
        return Err("that name is too long".into());
    }
    Ok(name)
}

fn may_add(
    session: &Session,
    bindings: &GameBindings,
    access: OrdinaryAccess,
    new: &NewCharacter,
) -> Result<(), String> {
    match access.seat {
        Seat::Dm => return Ok(()),
        Seat::CreativeObserver => return Err("this seat only watches".into()),
        Seat::Player => {},
    }
    let me = access.participant.0;
    if new.player != Some(me) {
        return Err("a player adds only characters they will play".into());
    }
    if !new.tags.iter().all(|tag| ordinary(tag)) {
        return Err("only a GM may mark a character that way".into());
    }
    let living = bindings
        .added_by(me)
        .filter(|body| session.sim.state().population.get(*body).is_some_and(|b| b.alive))
        .count();
    if living >= MOST_ADDED {
        return Err("you already have eight characters of your own".into());
    }
    Ok(())
}

fn standing_body(
    session: &Session,
    bindings: &GameBindings,
    access: OrdinaryAccess,
) -> Option<(Id, Id)> {
    let me = access.participant.0;
    let mine: Vec<(Id, Id)> = bindings
        .positions()
        .values()
        .filter(|held| session.sim.plays_body(me, held.entity) && held.current(session).is_ok())
        .map(|held| (held.entity, held.placement.site))
        .collect();
    let chosen = access
        .subject
        .and_then(|subject| mine.iter().find(|(body, _)| *body == subject.0));
    chosen.or(mine.first()).copied()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewCharacter {
    pub name: String,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<Key>,
    pub site: Id,
    pub at: [i64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<TokenAppearance>,
}

pub fn free_key(session: &Session, name: &str) -> Key {
    let mut slug = String::new();
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            slug.extend(c.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = match slug.trim_end_matches('-') {
        "" => "character",
        slug => slug,
    };
    (1..)
        .map(|n| match n {
            1 => slug.to_owned(),
            n => format!("{slug}-{n}"),
        })
        .find(|key| session.sim.authored_entity(key).is_none())
        .expect("an unused character key")
}

pub fn standing(session: &Session, site: Id, column: [i64; 2]) -> Result<[i64; 3], String> {
    let [x, z] = column;
    let rules = &session.sim.genesis().rules;
    let template = rules
        .spatial_templates
        .as_ref()
        .ok_or("this world has no voxel regions to stand in")?;
    let w = site_window(template, [x, 0, z]);
    let volume = session.sim.volume(site, w.min, w.max, w.depth)?;
    let floor = volume
        .surface(x, z)
        .ok_or("no ground under that column of the region")?;
    Ok([x, floor + 1, z])
}

pub(super) fn taken(
    session: &Session,
    bindings: &GameBindings,
    except: Option<&str>,
    site: Id,
    at: [i64; 3],
) -> bool {
    let population = &session.sim.state().population;
    bindings.positions().iter().any(|(other, held)| {
        Some(other.as_str()) != except
            && held.placement.site == site
            && population.get(held.entity).is_some_and(|body| body.alive)
            && held.current(session).is_ok_and(|there| there == at)
    })
}

fn placement(
    session: &Session,
    key: &str,
    entity: Id,
    site: Id,
    at: [i64; 3],
) -> Result<CharacterPlacement, String> {
    let rules = &session.sim.genesis().rules;
    let template = rules
        .spatial_templates
        .as_ref()
        .ok_or("this world has no voxel regions to stand in")?;
    let w = site_window(template, at);
    let body = session.sim.state().population.get(entity);
    let mut placement = CharacterPlacement {
        character: key.into(),
        site,
        patch: PlaceId { site, cell: at },
        body_revision: body.ok_or("the character is absent")?.body_revision,
        terrain_revision: session.sim.terrain_revision(),
        at,
        window: PlacementWindow {
            min: w.min,
            max: w.max,
            depth: w.depth,
        },
        places: template.places,
    };
    placement.patch = placement
        .geometry(session)?
        .places
        .place_at(at)
        .ok_or("nothing can stand there")?;
    Ok(placement)
}

fn sense(session: &Session, quarter: u8) -> SpatialSense {
    let feet = cells_per_foot(session);
    SpatialSense {
        yaw: [Yaw::Zero, Yaw::Quarter, Yaw::Half, Yaw::ThreeQuarter][usize::from(quarter % 4)],
        eye_offset: [0, EYE_HEIGHT * feet, 0],
        range: SIGHT * feet.unsigned_abs(),
    }
}

pub(super) fn facing(from: [i64; 3], to: [i64; 3]) -> Option<u8> {
    let [dx, dz] = [to[0] - from[0], to[2] - from[2]];
    match (dx.abs() >= dz.abs(), dx, dz) {
        (_, 0, 0) => None,
        (true, dx, _) => Some(if dx > 0 { 1 } else { 3 }),
        (false, _, dz) => Some(if dz > 0 { 0 } else { 2 }),
    }
}

pub fn person_lineage(session: &Session) -> Result<Key, String> {
    let lineages = &session.sim.state().lineages;
    let bodied = |kingdom: &str| {
        lineages
            .iter()
            .find(|(_, l)| l.development.is_some() && l.kingdom == kingdom)
    };
    bodied("kingdom:fauna")
        .or_else(|| lineages.iter().find(|(_, l)| l.development.is_some()))
        .map(|(key, _)| key.clone())
        .ok_or_else(|| "this world has no body for a character to take".into())
}

pub fn create_character(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    new: &NewCharacter,
) -> Result<(Key, Id, Vec<u8>), String> {
    if access.seat == Seat::Dm {
        return create_character_as(session, game, access, new, None);
    }
    let bindings = GameBindings::decode(&game)?;
    let Some((body, site)) = standing_body(session, &bindings, access) else {
        return arrive(session, game, access, new);
    };
    if new.site != site {
        return Err("add characters in the region where your own character is".into());
    }
    in_region(session, new.at)?;
    if !eye::current(session, &bindings, body, site)?.sees(new.at, None)? {
        return Err("your character cannot see that spot".into());
    }
    create_character_as(session, game, access, new, None)
}

fn arrive(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    new: &NewCharacter,
) -> Result<(Key, Id, Vec<u8>), String> {
    let (site, spots) = arrivals(session, &GameBindings::decode(&game)?, None)?;
    let mut refused = "there is no open ground to arrive on".to_owned();
    for at in spots {
        let new = NewCharacter { site, at, ..new.clone() };
        match create_character_as(session, game.clone(), access, &new, None) {
            Ok(joined) => return Ok(joined),
            Err(why) => refused = why,
        }
    }
    Err(refused)
}

pub fn create_character_as(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    new: &NewCharacter,
    body: Option<(Key, u64)>,
) -> Result<(Key, Id, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(&game, access)?;
    let name = named(&new.name)?;
    if let Some(appearance) = &new.appearance {
        appearance.check()?;
    }
    let held = GameBindings::decode(&game)?;
    may_add(session, &held, access, new)?;
    in_region(session, new.at)?;
    if taken(session, &held, None, new.site, new.at) {
        return Err("someone is standing there".into());
    }
    let mut candidate = session.clone();
    let key = free_key(&candidate, name);
    let (lineage, seed) = match body {
        Some(body) => body,
        None => (
            person_lineage(&candidate)?,
            cosmograph::draw(candidate.sim.genesis().seed, "table:character", &[
                candidate.entries.len() as u64,
            ]),
        ),
    };
    let admission = CharacterAdmission {
        character: key.clone(),
        lineage,
        seed,
        site: new.site,
        accounts: Default::default(),
        method: Method::Deliberative,
        traits: Default::default(),
        skills: Default::default(),
        disposition: [0; 5],
    };
    candidate.command(cosmograph::Command::Assert(Assertion::Character(
        Character {
            key: key.clone(),
            name: name.into(),
            tags: new.tags.clone(),
            faction: None,
            place: None,
            table: None,
        },
    )))?;
    let batch = AdmissionBatch {
        version: 1,
        assertions: vec![],
        characters: vec![admission],
        placements: vec![],
        controls: vec![],
        project_carry: None,
        spatial: vec![],
    };
    let bytes = serde_json::to_vec(&batch).map_err(|e| e.to_string())?;
    let (_, game) = submit_game_as(&mut candidate, game, &bytes, access.participant.0)?;
    let entity = candidate
        .sim
        .authored_entity(&key)
        .ok_or("the admitted character is absent")?
        .0;
    let batch = AdmissionBatch {
        version: 4,
        characters: vec![],
        controls: new
            .player
            .map(|player| CharacterControl {
                character: key.clone(),
                participant: ParticipantInput::Existing(player),
            })
            .into_iter()
            .collect(),
        spatial: vec![CharacterSpatialPlacement {
            placement: placement(&candidate, &key, entity, new.site, new.at)?,
            spatial: sense(session, 0),
        }],
        ..batch
    };
    let bytes = serde_json::to_vec(&batch).map_err(|e| e.to_string())?;
    let (_, game) = submit_game_as(&mut candidate, game, &bytes, access.participant.0)?;
    let mut bindings = GameBindings::decode(&game)?;
    if access.seat == Seat::Player {
        bindings.record_added(entity, access.participant.0);
    }
    bindings.validate(&candidate)?;
    let game = bindings.encode()?;
    if let Some(appearance) = &new.appearance {
        let by = access.participant.0;
        super::Appearances::read(&candidate)?.set(&mut candidate, entity, by, appearance)?;
    }
    *session = candidate;
    Ok((key, entity, game))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JoinMap {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Key>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<TokenAppearance>,
}

pub(crate) fn arrivals(
    session: &Session,
    bindings: &GameBindings,
    within: Option<Id>,
) -> Result<(Id, Vec<[i64; 3]>), String> {
    let side = session.sim.atlas()?.footprint.side as i64;
    let settled: Vec<(Id, [i64; 3])> = bindings
        .positions()
        .values()
        .filter(|held| within.is_none_or(|site| site == held.placement.site))
        .filter_map(|held| Some((held.placement.site, held.current(session).ok()?)))
        .collect();
    let mut near = bindings.positions().values();
    let played = near.find_map(|held| {
        if within.is_some_and(|site| site != held.placement.site) {
            return None;
        }
        let relations = session.sim.state().relations.iter();
        let mut plays = relations.filter(|r| r.kind == cosmograph::directing::PLAYS);
        let taken = plays.any(|r| r.object == held.entity);
        Some((held.placement.site, held.current(session).ok()?)).filter(|_| taken)
    });
    let first = session.sim.state().sites.keys().next().copied();
    let first = within.or(first).ok_or("this world has no regions")?;
    let (site, middle) = played
        .or_else(|| settled.first().copied())
        .map_or((first, [side / 2; 2]), |(site, at)| (site, [at[0], at[2]]));
    let apart = ARRIVAL_STEP * cells_per_foot(session);
    let mut offsets: Vec<[i64; 2]> = (-6..=6)
        .flat_map(|x| (-6..=6).map(move |z| [x * apart, z * apart]))
        .collect();
    offsets.sort_by_key(|[x, z]| x * x + z * z);
    let spots = offsets
        .into_iter()
        .map(|[x, z]| [middle[0] + x, middle[1] + z])
        .filter(|column| column.iter().all(|v| (0..side).contains(v)))
        .filter_map(|column| standing(session, site, column).ok())
        .filter(|at| {
            settled.iter().all(|(held, there)| {
                *held != site || (0..3).any(|k| at[k].abs_diff(there[k]) >= apart.unsigned_abs())
            })
        })
        .take(ARRIVAL_TRIES)
        .collect();
    Ok((site, spots))
}

pub fn join_map(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    input: &JoinMap,
) -> Result<(Key, Id, Vec<u8>), String> {
    if standing_body(session, &GameBindings::decode(&game)?, access).is_some() {
        return Err("you already have a character on the map".into());
    }
    let look = input.look.iter().map(|look| format!("{LOOK_TAG}{look}"));
    let new = NewCharacter {
        name: input.name.clone(),
        tags: look.chain([OPEN_TAG.to_owned()]).collect(),
        site: 0,
        at: [0; 3],
        player: Some(access.participant.0),
        appearance: input.appearance.clone(),
    };
    arrive(session, game, access, &new)
}

pub(super) fn key_of(bindings: &GameBindings, body: Id) -> Result<Key, String> {
    bindings
        .characters()
        .iter()
        .find(|(_, recipe)| recipe.entity == body)
        .map(|(key, _)| key.clone())
        .ok_or_else(|| "that is not a character of this campaign".into())
}

pub(super) fn governs(session: &Session, access: OrdinaryAccess, body: Id) -> Result<(), String> {
    match access.seat {
        Seat::Dm => Ok(()),
        Seat::Player if session.sim.plays_body(access.participant.0, body) => Ok(()),
        _ => Err("only a GM or the player of that character may do this".into()),
    }
}

pub(crate) fn stand(
    session: &mut Session,
    bindings: &mut GameBindings,
    key: &Key,
    site: Id,
    at: [i64; 3],
    quarter: Option<u8>,
) -> Result<(), String> {
    let recipe = bindings.characters()[key].clone();
    let held = bindings.positions().get(key);
    let mut spatial = held
        .and_then(|held| held.spatial.clone())
        .unwrap_or_else(|| sense(session, 0));
    if let Some(quarter) = quarter {
        spatial.yaw = sense(session, quarter).yaw;
    }
    let placed = CharacterSpatialPlacement {
        placement: placement(session, key, recipe.entity, site, at)?,
        spatial,
    };
    let position = place_spatial_character(session, &placed, &recipe)?;
    bindings.record_position(key.clone(), position);
    Ok(())
}

pub(crate) fn keep_standing(
    session: &mut Session,
    bindings: &mut GameBindings,
    standing: Vec<Key>,
) -> bool {
    let mut changed = bindings.recheck_positions(session, standing.clone());
    for key in standing {
        let Some(held) = bindings.positions().get(&key) else { continue };
        if held.current(session).is_ok() {
            continue;
        }
        let (site, at) = (held.placement.site, held.placement.at);
        let mut candidate = session.clone();
        if stand(&mut candidate, bindings, &key, site, at, None).is_ok() {
            *session = candidate;
            changed = true;
        }
    }
    changed
}

pub(crate) fn lift(
    session: &mut Session,
    bindings: &mut GameBindings,
    key: &Key,
    body: Id,
) -> Result<bool, String> {
    if !bindings.forget_position(key) {
        return Ok(false);
    }
    session.command(Command::Patch {
        entity: body,
        patch: None,
    })?;
    Ok(true)
}

pub fn open_to_players(session: &Session, body: Id) -> bool {
    session
        .sim
        .state()
        .population
        .get(body)
        .and_then(|body| body.authored.as_ref())
        .is_some_and(|authored| authored.tags.contains(OPEN_TAG))
}
