use super::{
    GameBindings, eye,
    footing::{Footing, cells_per_foot},
    handoff::Handoffs,
    map_people::{arrivals, facing, governs, in_region, key_of, lift, stand, standing, taken},
};
use cosmograph::{
    Command, Session,
    schema::{Id, Key},
};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::table_map::EDGE_REACH;
use isometer_space::{Atlas, border::across_cell};
use serde::{Deserialize, Serialize};

const LANDING: i64 = 2;
const NUDGE: i64 = 3;
const ASIDE: [i64; 9] = [0, 3, -3, 6, -6, 9, -9, 12, -12];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveCharacter {
    pub body: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[i64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quarter: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<u8>,
}

struct Landing {
    site: Id,
    at: [i64; 3],
    quarter: Option<u8>,
}

fn over_the_edge(
    session: &Session,
    bindings: &GameBindings,
    key: &Key,
    site: Id,
    from: [i64; 3],
    side: u8,
    walks: bool,
) -> Result<Landing, String> {
    let atlas = session.sim.atlas()?;
    let length = atlas.footprint.side as i64;
    let (axis, lip, out) = match side {
        0 => (2, 0, -1),
        1 => (0, length - 1, 1),
        2 => (2, length - 1, 1),
        3 => (0, 0, -1),
        _ => return Err("a region has four sides".into()),
    };
    if (from[axis] - lip).abs() > EDGE_REACH * cells_per_foot(session) {
        return Err("walk up to the edge first".into());
    }
    let (to, border) = atlas.border(site, side).ok_or("the world ends here")?;
    let beyond = |steps: i64, aside: i64| {
        let mut cell = from;
        cell[axis] = lip + out * steps;
        cell[2 - axis] += aside;
        cell
    };
    let column = |[x, _, z]: [i64; 3]| [x, z];
    let across = |steps: i64, aside: i64| across_cell(beyond(steps, aside), border, length);
    let near = Footing::around(session, site, column(from))?;
    let far = Footing::around(session, to, column(across(1, 0)))?;
    let mut refused = None;
    let feet = cells_per_foot(session);
    for aside in ASIDE.map(|aside| aside * feet) {
        if !(0..length).contains(&(from[2 - axis] + aside)) {
            continue;
        }
        let (entry, landing) = (across(1, aside), column(across(LANDING * feet, aside)));
        let walked = near.walk(from, column(beyond(0, aside))).and_then(|lip| {
            let first = far.step(column(entry), lip[1])?;
            far.walk([entry[0], first, entry[2]], landing)
        });
        let at = match walked {
            Some(at) => at,
            None if walks => {
                refused.get_or_insert("something is in the way");
                continue;
            },
            None => match standing(session, to, landing) {
                Ok(at) => at,
                Err(_) => continue,
            },
        };
        let closed = bindings.blocked(site, from, beyond(1, aside));
        if closed || bindings.blocked(to, entry, at) {
            refused.get_or_insert("a closed passage blocks that move");
        } else if taken(session, bindings, Some(key), to, at) {
            refused.get_or_insert("someone is standing there");
        } else {
            return Ok(Landing { site: to, at, quarter: facing(entry, at) });
        }
    }
    Err(refused.unwrap_or("there is no open ground on the other side").into())
}

fn back_again(
    session: &Session,
    bindings: &GameBindings,
    key: &Key,
    site: Id,
    left: [i64; 3],
) -> Result<Vec<[i64; 3]>, String> {
    let ground = Footing::around(session, site, [left[0], left[2]])?;
    let nudge = NUDGE * cells_per_foot(session);
    if !ground.open(left) {
        return Ok(Vec::new());
    }
    let mut offsets: Vec<[i64; 2]> =
        (-2..=2).flat_map(|x| (-2..=2).map(move |z| [x * nudge, z * nudge])).collect();
    offsets.sort_by_key(|[x, z]| x * x + z * z);
    let spots = offsets.into_iter().filter_map(|[x, z]| ground.walk(left, [left[0] + x, left[2] + z]));
    Ok(spots
        .filter(|at| !bindings.blocked(site, left, *at))
        .filter(|at| !taken(session, bindings, Some(key), site, *at))
        .collect())
}

pub(crate) fn settle_in(session: &mut Session, body: Id, site: Id) -> Result<(), String> {
    let home = session.sim.state().population.get(body).and_then(|held| held.resident_site());
    if home != Some(site) {
        session.command(Command::Relocate { entity: body, to: site })?;
    }
    Ok(())
}

pub fn move_character(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    input: &MoveCharacter,
) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(&game, access)?;
    governs(session, access, input.body)?;
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let key = key_of(&bindings, input.body)?;
    if Handoffs::read(session)?.copy_of(input.body).is_some() {
        return Err("a copy of that character is playing; their player must settle it first".into());
    }
    let home = session
        .sim
        .state()
        .population
        .get(input.body)
        .and_then(|body| body.resident_site())
        .ok_or("that character is not in any region")?;
    let held = bindings.positions().get(&key);
    let origin = held.and_then(|held| held.current(session).ok());
    if input.site.is_some_and(|site| site != home) && access.seat != Seat::Dm {
        return Err("only a GM sends someone straight to another region".into());
    }
    let landing = match (input.over, input.at, origin) {
        (Some(side), _, Some(origin)) => {
            let walks = access.seat != Seat::Dm;
            over_the_edge(session, &bindings, &key, home, origin, side, walks)?
        },
        (Some(_), ..) => {
            return Err(match held.map(|held| held.current(session)) {
                Some(Err(why)) if access.seat == Seat::Dm => format!("their place on the map no longer holds: {why}"),
                _ => "put that character on the map first".into(),
            });
        },
        (None, Some(at), Some(origin)) if access.seat == Seat::Player => {
            in_region(session, at)?;
            if bindings.blocked(home, origin, at) {
                return Err("a closed passage blocks that move".into());
            }
            if !eye::current(session, &bindings, input.body, home)?.sees(at, None)? {
                return Err("that character cannot see the way there".into());
            }
            Landing { site: home, at, quarter: input.quarter.or_else(|| facing(origin, at)) }
        },
        (None, Some(at), _) if access.seat == Seat::Dm => {
            in_region(session, at)?;
            let site = input.site.unwrap_or(home);
            let from = origin.filter(|_| site == home);
            let quarter = input.quarter.or_else(|| from.and_then(|from| facing(from, at)));
            Landing { site, at, quarter }
        },
        (None, _, None) => {
            let within = (access.seat != Seat::Dm).then_some(home);
            return beside(session, bindings, &key, input.body, within);
        },
        _ => return Err("choose where they go".into()),
    };
    let Landing { site, at, quarter } = landing;
    let stays = site == home && origin == Some(at);
    if !stays && taken(session, &bindings, Some(&key), site, at) {
        return Err("someone is standing there".into());
    }
    let mut candidate = session.clone();
    settle_in(&mut candidate, input.body, site)?;
    stand(&mut candidate, &mut bindings, &key, site, at, quarter)?;
    bindings.validate(&candidate)?;
    let game = bindings.encode()?;
    *session = candidate;
    Ok((format!("{key} at {at:?}"), game))
}

fn beside(
    session: &mut Session,
    mut bindings: GameBindings,
    key: &Key,
    body: Id,
    within: Option<Id>,
) -> Result<(String, Vec<u8>), String> {
    let left = bindings.aside(key).filter(|(site, _)| within == Some(*site));
    let (site, spots) = match left {
        Some((site, at)) => (site, back_again(session, &bindings, key, site, at)?),
        None => arrivals(session, &bindings, within)?,
    };
    let mut candidate = session.clone();
    settle_in(&mut candidate, body, site)?;
    for at in spots {
        if stand(&mut candidate, &mut bindings, key, site, at, None).is_ok() {
            bindings.validate(&candidate)?;
            let game = bindings.encode()?;
            *session = candidate;
            return Ok((format!("{key} at {at:?}"), game));
        }
    }
    Err(match left {
        Some(_) => "there is no open ground where they were; ask a GM to place them",
        None => "there is no open ground beside the others",
    }
    .into())
}

pub fn set_aside(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    body: Id,
) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(&game, access)?;
    governs(session, access, body)?;
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let key = key_of(&bindings, body)?;
    let held = bindings.positions().get(&key);
    let left = held.and_then(|held| Some((held.placement.site, held.current(session).ok()?)));
    let mut candidate = session.clone();
    if !lift(&mut candidate, &mut bindings, &key, body)? {
        return Err("that character is not on the map".into());
    }
    if let Some((site, at)) = left {
        bindings.record_aside(key.clone(), site, at);
    }
    bindings.validate(&candidate)?;
    let game = bindings.encode()?;
    *session = candidate;
    Ok((format!("{key} set aside"), game))
}
