use super::shelf::Shelf;
use super::{View, ground};
use crate::native::{self, GameBindings};
use crate::ruleset::{State, fight};
use cosmograph::{Session, schema::Id};
use cosmograph_overlay::Seat;
use isocosm_core::table_map::{MapAsk, MapCopy, MapObject, MapPerson, MapPlayer, MapRegion, OPEN_VALUE, OpenCharacters};
use cosmograph_host::endpoint::disclosure::{card, value};
use isometer_core::hunk::Rest;
use isometer_space::volume::Volume;
use std::sync::OnceLock;

pub(super) fn waiting(
    session: &Session,
    game: &GameBindings,
    me: Id,
) -> Result<chirograph::PortableCardV1, String> {
    let wait = "You have no character on the map yet. Make one, or take one left open.";
    let relations = &session.sim.state().relations;
    let taken = |body: Id| {
        let mut plays = relations.iter().filter(|r| r.kind == cosmograph::directing::PLAYS);
        plays.any(|r| r.object == body)
    };
    let people = game
        .characters()
        .iter()
        .filter(|(_, held)| native::open_to_players(session, held.entity) && !taken(held.entity))
        .map(|(key, held)| (held.entity, named(session, held.entity).unwrap_or_else(|| key.clone())))
        .collect();
    let open = serde_json::to_string(&OpenCharacters { me, people }).map_err(|e| e.to_string())?;
    Ok(card("Map", vec![value("Waiting", wait), value(OPEN_VALUE, open)], &[]))
}

pub(super) fn groundless() -> chirograph::PortableCardV1 {
    let why = "This world was made without ground, so there is no map to show. The other screens still work.";
    card("Map", vec![value("Waiting", why)], &[])
}

pub(super) fn named(session: &Session, body: Id) -> Option<String> {
    let name = session.sim.name_of(body)?.trim().to_owned();
    (!name.is_empty()).then_some(name)
}

pub(super) fn builds(
    session: &Session,
    game: &GameBindings,
    participant: Id,
    gm: bool,
    site: Option<Id>,
) -> bool {
    let hand = native::Hand::of(session, game, participant, gm, true);
    let covers = |scope: &native::Scope| match scope {
        native::Scope::Site(held) => site.is_none_or(|site| site == *held),
        native::Scope::Owned => false,
        _ => true,
    };
    hand.gm
        || hand
            .rights
            .iter()
            .any(|right| (right.ops.fill || right.ops.carve) && covers(&right.scope))
}

fn region_of(session: &Session, game: &GameBindings, participant: Id) -> Option<Id> {
    let hand = native::Hand::of(session, game, participant, false, true);
    let everywhere = hand.rights.iter().any(|right| right.scope == native::Scope::Everywhere);
    hand.rights
        .iter()
        .find_map(|right| match right.scope {
            native::Scope::Site(site) => Some(site),
            _ => None,
        })
        .filter(|_| !everywhere)
}

pub(super) fn neighbours(session: &Session, cx: &super::super::Cx, site: Id) -> [Option<u64>; 4] {
    let mut out = [None; 4];
    let routes = session.sim.state().sites.get(&site).into_iter().flat_map(|held| &held.routes);
    for route in routes {
        let shown = cx.cut.access.seat == Seat::Dm || cx.cut.visible.sites.contains(&route.to);
        if let Some(border) = route.border.filter(|_| shown)
            && let Some(slot) = out.get_mut(usize::from(border.side))
        {
            *slot = Some(route.to);
        }
    }
    out
}

pub(super) fn catalog(edition: &str) -> &'static [String] {
    static DND: OnceLock<Vec<String>> = OnceLock::new();
    static PATHFINDER: OnceLock<Vec<String>> = OnceLock::new();
    match edition {
        "5e-srd" => DND.get_or_init(|| {
            isocosm_system::srd_items().into_iter().map(|item| item.name).collect()
        }),
        "pf2e-srd" => PATHFINDER.get_or_init(|| {
            let records = isocosm_system::pf2e::records::builtin();
            records.items.values().map(|item| item.name.clone()).collect()
        }),
        _ => &[],
    }
}

pub(super) fn regions(session: &Session, cx: &super::super::Cx) -> Vec<MapRegion> {
    let sites = session.sim.state().sites.iter();
    sites
        .filter(|(id, _)| cx.cut.access.seat == Seat::Dm || cx.cut.visible.sites.contains(*id))
        .map(|(id, site)| {
            let address = session.sim.genesis().address(*id).map(|a| a.to_string());
            let name = site.authored.as_ref().map(|a| a.name.clone())
                .filter(|name| !name.trim().is_empty())
                .or_else(|| address.clone())
                .unwrap_or_else(|| format!("Region {}", id + 1));
            MapRegion { site: *id, name, address }
        })
        .collect()
}

pub(super) fn players(session: &Session, game: &GameBindings, me: Id) -> Vec<MapPlayer> {
    let everyone = session.sim.state().population.groups.iter();
    everyone
        .filter(|(_, group)| cosmograph::directing::is_participant(&group.entity))
        .flat_map(|(first, group)| *first..*first + group.count)
        .filter(|participant| native::at_the_table(game, me, *participant))
        .map(|participant| {
            let gm = game.seats().is_some_and(|seats| seats.holds_gm(participant));
            MapPlayer {
                participant,
                name: player_name(session, game, participant),
                gm,
                builds: builds(session, game, participant, false, None),
                region: region_of(session, game, participant),
            }
        })
        .collect()
}

fn player_name(session: &Session, game: &GameBindings, participant: Id) -> String {
    let seated = game.seats().and_then(|seats| seats.names.get(&participant).cloned());
    seated
        .or_else(|| named(session, participant))
        .unwrap_or_else(|| format!("Player {participant}"))
}

/// Compare the developed trunk to standing height. Branch span includes
/// arms and accessories and is a poor measure of someone's build.
fn physique(doc: &isometer_core::BodyDocument) -> Option<&'static str> {
    let root = doc.part(doc.root)?;
    let height = i64::from(doc.aabb().extent()[1]);
    let breadth = 2 * i64::from(root.half_extent[0]);
    if root.severed || breadth <= 0 || height <= breadth { return None; }
    Some(if breadth * 5 < height {
        "frame:slight"
    } else if breadth * 4 > height {
        "frame:stocky"
    } else {
        "frame:regular"
    })
}

#[cfg(test)]
mod looks {
    use super::*;
    use isocosm_core::SheetData;
    use isocosm_system::pf2e::{self, draft::Draft};

    #[test]
    fn only_a_finished_character_adds_an_edition_suggestion() {
        let id = crate::ruleset::token(7).unwrap();
        let mut state = State::new(5);
        let mut draft = Draft::default();
        draft.choose(pf2e::records::builtin(), "ancestry", "dwarf").unwrap();
        state.drafts.insert(id, draft);
        assert_eq!(state.suggested_frame(7), None);
        state.sheets.insert(id, SheetData::new(pf2e::SYSTEM));
        assert_eq!(state.suggested_frame(7), Some("frame:stocky"));
        let mut sheet = SheetData::new("5e-srd");
        sheet.set_text("creature", "wolf");
        state.sheets.insert(id, sheet);
        assert_eq!(state.suggested_frame(7), Some("frame:wolf"));
        assert_eq!(state.suggested_frame(8), None);
    }

    #[test]
    fn trunk_proportions_not_class_or_ability_scores_suggest_a_build() {
        let session = cosmograph::quickstart::session("mill-ford", 7, cosmograph::Execution::Individuals).unwrap();
        let mut doc = session.sim.authored_entity("ada").unwrap().1.body.clone().unwrap();
        assert_eq!(physique(&doc), Some("frame:regular"));
        doc.parts[doc.root.0 as usize].half_extent[0] = 1;
        assert_eq!(physique(&doc), Some("frame:slight"));
        doc.parts[doc.root.0 as usize].half_extent[0] = 3;
        assert_eq!(physique(&doc), Some("frame:stocky"));
    }
}

pub(super) fn people(view: &View, volume: &Volume, cx: &super::super::Cx, state: Option<&State>)
    -> Result<Vec<MapPerson>, String> {
    let handoffs = native::handoff::Handoffs::read(view.session)?;
    let appearances = native::Appearances::read(view.session)?;
    let sim = &view.session.sim;
    let (gm, me) = (view.access.seat == Seat::Dm, view.access.participant.0);
    let mut out = Vec::new();
    for (key, recipe) in view.game.characters() {
        let Some(body) = sim.state().population.get(recipe.entity) else { continue };
        if handoffs.retired(recipe.entity) {
            continue;
        }
        let mine = sim.plays_body(me, recipe.entity);
        let held = view.game.positions().get(key);
        let at = held
            .filter(|p| p.placement.site == view.site)
            .and_then(|p| p.current(view.session).ok());
        let apart = held.filter(|p| p.placement.site != view.site);
        if apart.is_some() && !mine && !gm {
            continue;
        }
        let shown = gm
            || mine
            || at.is_some_and(|at| cx.cut.visible.shows(recipe.entity) && view.sees(volume, at))
            || at.is_none() && native::open_to_players(view.session, recipe.entity);
        if !shown {
            continue;
        }
        let authored = body.authored.as_ref();
        let players: Vec<Id> = native::handoff::holders(view.session, recipe.entity).collect();
        let private = gm || mine;
        let ask = handoffs.ask(view.session, recipe.entity).filter(|_| private);
        let copy = handoffs.copy_of(recipe.entity).filter(|_| private);
        out.push(MapPerson {
            body: recipe.entity,
            key: key.clone(),
            name: named(view.session, recipe.entity).unwrap_or_else(|| key.clone()),
            at,
            elsewhere: apart.and_then(|p| {
                let [x, _, z] = p.current(view.session).ok()?;
                Some((p.placement.site, [x, z]))
            }),
            quarter: held.and_then(|p| p.spatial.as_ref()).map_or(0, |s| s.yaw as u8),
            lent: private && players.iter().any(|player| handoffs.lent_by(recipe.entity, *player)),
            ask: ask.map(|ask| MapAsk {
                by: player_name(view.session, view.game, ask.by),
                to: ask.to,
                to_name: ask.to.map(|to| player_name(view.session, view.game, to)),
            }),
            copy: copy.map(|(copy, _)| MapCopy {
                body: copy,
                alive: sim.state().population.get(copy).is_some_and(|held| held.alive),
            }),
            copy_of: handoffs.copy(recipe.entity).map(|held| held.of),
            players,
            tags: authored.map(|a| a.tags.iter().cloned().collect()).unwrap_or_default(),
            suggested_frame: state.and_then(|s| s.suggested_frame(recipe.entity))
                .or_else(|| body.body.as_ref().and_then(physique)).map(str::to_owned),
            appearance: appearances.of(recipe.entity).cloned(),
            movable: gm || mine && at.is_some(),
            fighting: fight::holds(state, recipe.entity),
        });
    }
    Ok(out)
}

pub(super) fn objects(
    view: &View,
    volume: &Volume,
    shelf: &Shelf,
) -> Result<Vec<MapObject>, String> {
    let atlas = view.session.sim.atlas()?;
    let Some(table) = view.session.sim.state().hunks.get(&view.site) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for hunk in table.all(&atlas, view.site)?.into_values() {
        if !matches!(hunk.rest, Rest::Resting { .. }) {
            continue;
        }
        let (Some(content), Some((rotation, origin))) =
            (table.content(&atlas, hunk.content), hunk.placement.on_grid(hunk.pivot))
        else {
            continue;
        };
        let cells: Vec<([i64; 3], u16)> = content
            .solid()
            .map(|(voxel, material)| {
                let local = rotation.cell(voxel.map(i64::from));
                ([0, 1, 2].map(|k| origin[k] + local[k]), u16::from(material))
            })
            .filter(|(at, _)| {
                volume.holds(at[0], at[2])
                    && ground::faces(*at).into_iter().any(|face| view.sees(volume, face))
            })
            .collect();
        if !cells.is_empty() {
            out.push(MapObject {
                id: hunk.id.0,
                cells,
                name: shelf.name_of(view.site, hunk.id.0),
            });
        }
    }
    Ok(out)
}
