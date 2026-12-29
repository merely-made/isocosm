use super::{Act, Built, VttEndpoint};
use crate::native::{
    self, AnswerAsk, AssignCharacter, CharacterAppearance, EditInput, GameBindings, JoinMap,
    LendCharacter, MoveCharacter, NewCharacter, TableEdit,
};
use std::rc::Rc;
use chirograph::IntentEffect;
use cosmograph::{
    Command, Session,
    schema::{EditBy, Id, Key},
    spatial::embodiment::site_window,
};
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::table_map::{
    CATALOG_VALUE, CHUNK_SIDE, CHUNK_VALUE, MAP_VALUE, MapChunk, OBJECTS_VALUE, Paint,
    STRUCTURES_VALUE, Structure, TableMap, VIEW_SIDE, WIDEST_VIEW,
};
use isometer_space::{places, table::Seen, table::TableAct, volume::Volume};
use shelf::Shelf;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "map/files.rs"]
mod files;
#[path = "map/chart.rs"]
mod chart;
#[path = "map/ground.rs"]
mod ground;
#[path = "map/living.rs"]
mod living;
#[path = "map/shelf.rs"]
mod shelf;
#[path = "map/view.rs"]
mod view;
#[path = "map/works.rs"]
mod works;

pub(crate) use files::{AREA_SIDE, Cells, glimpses, region, solid, stamp};
pub(crate) use ground::Cached;
pub use works::{Keep, Land, ObjectEdit, Place, Placing, Sculpt, ShareCopy, Water};

pub(crate) const HEAD: &str = "map";
const DOMAIN: IntentEffect = IntentEffect::DomainTruth;
const OBJECT: &str = r#"{"type":"object"}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub site: Id,
    pub at: [i64; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub site: Id,
    pub act: TableAct,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<Seen>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Builder {
    pub player: Id,
    pub may: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    Look,
    Build,
    Paint,
    Undo,
    Redo,
    Add,
    Join,
    Move,
    SetAside,
    Assign,
    Answer,
    Lend,
    Appearance,
    Builder,
    Object,
    Place,
    Keep,
    Forget,
    Share,
    Land,
    Water,
}

const EDITS: [(Edit, &str, &str, &str); 21] = [
    (Edit::Look, "vtt.map-look", "Look elsewhere", OBJECT),
    (Edit::Build, "vtt.map-build", "Build", OBJECT),
    (Edit::Paint, "vtt.map-paint", "Paint", OBJECT),
    (Edit::Undo, "vtt.map-undo", "Undo", NULL),
    (Edit::Redo, "vtt.map-redo", "Redo", NULL),
    (Edit::Add, "vtt.map-add", "Add a character", OBJECT),
    (Edit::Join, "vtt.map-join", "Join the map", OBJECT),
    (Edit::Move, "vtt.map-move", "Move", OBJECT),
    (Edit::SetAside, "vtt.map-set-aside", "Set aside", OBJECT),
    (Edit::Assign, "vtt.map-assign", "Hand to a player", OBJECT),
    (Edit::Answer, "vtt.map-answer", "Answer a request for a character", OBJECT),
    (Edit::Lend, "vtt.map-lend", "Let a GM play your character", OBJECT),
    (Edit::Appearance, "vtt.map-appearance", "Change how a character looks", OBJECT),
    (Edit::Builder, "vtt.map-builder", "Let a player build", OBJECT),
    (Edit::Object, "vtt.map-object", "Change an object", OBJECT),
    (Edit::Place, "vtt.map-place", "Put something down", OBJECT),
    (Edit::Keep, "vtt.map-keep", "Save a copy", OBJECT),
    (Edit::Forget, "vtt.map-forget", "Forget a copy", OBJECT),
    (Edit::Share, "vtt.map-share-copy", "Share a copy", OBJECT),
    (Edit::Land, "vtt.map-land", "Shape the ground", OBJECT),
    (Edit::Water, "vtt.map-water", "Water", OBJECT),
];

pub(crate) fn payload(intent: &str, json: &[u8]) -> Option<Result<Vec<u8>, String>> {
    use crate::vtt_payload::typed;
    let (edit, ..) = EDITS.iter().find(|(_, id, ..)| *id == intent)?;
    Some(match edit {
        Edit::Look => typed::<Look>(json),
        Edit::Build => typed::<Build>(json),
        Edit::Paint => typed::<Paint>(json),
        Edit::Undo | Edit::Redo => Ok(Vec::new()),
        Edit::Add => typed::<NewCharacter>(json),
        Edit::Join => typed::<JoinMap>(json),
        Edit::Move => typed::<MoveCharacter>(json),
        Edit::SetAside => typed::<Id>(json),
        Edit::Assign => typed::<AssignCharacter>(json),
        Edit::Answer => typed::<AnswerAsk>(json),
        Edit::Lend => typed::<LendCharacter>(json),
        Edit::Appearance => typed::<CharacterAppearance>(json),
        Edit::Builder => typed::<Builder>(json),
        Edit::Object => typed::<ObjectEdit>(json),
        Edit::Place => typed::<Place>(json),
        Edit::Keep => typed::<Keep>(json),
        Edit::Forget => typed::<String>(json),
        Edit::Share => typed::<ShareCopy>(json),
        Edit::Land => typed::<Land>(json),
        Edit::Water => typed::<Water>(json),
    })
}

fn read<T: serde::de::DeserializeOwned>(payload: &[u8]) -> Result<T, String> {
    chirograph::wire::decode(payload).map_err(|error| error.to_string())
}

pub(crate) fn act(endpoint: &mut VttEndpoint, edit: Edit, payload: &[u8]) -> Result<(), String> {
    if edit == Edit::Look {
        let look: Look = read(payload)?;
        let cut = endpoint.window.projection()?;
        if cut.access.seat != Seat::Dm && !cut.visible.sites.contains(&look.site) {
            return Err("that region is outside this seat's view".into());
        }
        living::look(endpoint, cut.access, look.site)?;
        endpoint.look = Some(look);
        return Ok(());
    }
    if edit == Edit::Builder {
        return builder(endpoint, &read(payload)?);
    }
    let access = endpoint.window.projection()?.access;
    let before = endpoint.window.cut()?;
    let walked = endpoint.world.product_sections(before, |session, sections| {
        let mut walked = None;
        let state = crate::ruleset::State::read(sections)?;
        let fight = state.as_ref().is_some_and(|state| state.encounter.is_some());
        let bound = |body| access.seat != Seat::Dm && crate::ruleset::fight::holds(state.as_ref(), body);
        let mut shelf = Shelf::read(sections)?;
        let kept = sections.contains_key(shelf::SECTION);
        let mut hands = works::Hands {
            access,
            game: sections.get(super::MODE).cloned().unwrap_or_default(),
            fight,
        };
        let game = hands.game.clone();
        match edit {
            Edit::Build => {
                let build: Build = read(payload)?;
                let input = EditInput::new(build.site, TableEdit::Act(build.act), build.seen);
                hands.game = native::submit_edit(session, game, access, &input, fight)?.1;
            },
            Edit::Paint => {
                let paint: Paint = read(payload)?;
                let edit = ground::painted(session, &paint)?;
                hands.run(session, paint.site, vec![edit])?;
            },
            Edit::Undo | Edit::Redo => {
                let (undo, redo) = strokes(session, access.participant.0);
                let (entry, site) = if edit == Edit::Undo { undo } else { redo }
                    .ok_or("there is nothing of yours to take back")?;
                let stroke = shelf.stroke_of(&entry);
                let back = stroke
                    .into_iter()
                    .rev()
                    .map(|entry| TableEdit::Undo { entry })
                    .collect();
                let (made, _) = hands.run(session, site, back)?;
                shelf.together(made);
            },
            Edit::Place => works::place(session, &mut shelf, &mut hands, &read(payload)?)?,
            Edit::Land => works::land(session, &mut shelf, &mut hands, &read(payload)?)?,
            Edit::Water => works::water(session, &mut hands, &read(payload)?)?,
            Edit::Object => works::object(session, &mut hands, &read(payload)?)?,
            Edit::Keep => {
                let input: Keep = read(payload)?;
                keep(session, &mut shelf, access, &game, &input)?;
            },
            Edit::Forget => works::forget(&mut shelf, access, &read::<String>(payload)?)?,
            Edit::Share => shelf.share(access, &read(payload)?)?,
            Edit::Add => {
                hands.game = native::create_character(session, game, access, &read(payload)?)?.2;
            },
            Edit::Join => {
                hands.game = native::join_map(session, game, access, &read(payload)?)?.2;
            },
            Edit::Move => {
                let input: MoveCharacter = read(payload)?;
                if bound(input.body) {
                    return Err("a fight is on: move with the actions your turn offers".into());
                }
                hands.game = native::move_character(session, game, access, &input)?.1;
                if input.over.is_some() {
                    walked = living::whereabouts(&hands.game, input.body)?;
                }
            },
            Edit::SetAside => {
                let body = read(payload)?;
                if bound(body) {
                    return Err("a fight is on: ask a GM to take your character off the map".into());
                }
                hands.game = native::set_aside(session, game, access, body)?.1;
            },
            Edit::Assign => {
                hands.game =
                    native::assign_character(session, game, access, &read(payload)?)?.1;
            },
            Edit::Answer => {
                hands.game = native::answer_ask(session, game, access, &read(payload)?)?.1;
            },
            Edit::Lend => {
                native::lend_character(session, &game, access, &read(payload)?)?;
            },
            Edit::Appearance => {
                native::set_appearance(session, &game, access, &read(payload)?)?;
            },
            Edit::Look | Edit::Builder => return Err("unknown map action".into()),
        }
        let mut sections = sections.clone();
        living::follow(session, &hands.game, access, walked)?;
        sections.insert(super::MODE.into(), hands.game);
        if kept || !shelf.structures.is_empty() || !shelf.names.is_empty() || !shelf.strokes.is_empty()
        {
            shelf.write(&mut sections)?;
        }
        crate::ruleset::settle(session, &mut sections)?;
        Ok((walked, sections))
    })?;
    if walked.is_some() {
        endpoint.look = walked;
    }
    Ok(())
}

fn keep(
    session: &Session,
    shelf: &mut Shelf,
    access: OrdinaryAccess,
    game: &[u8],
    input: &Keep,
) -> Result<(), String> {
    let bindings = GameBindings::decode(game)?;
    let (me, gm) = (access.participant.0, access.seat == Seat::Dm);
    if !view::builds(session, &bindings, me, gm, Some(input.site)) {
        return Err("only someone who may build here can save a copy".into());
    }
    let viewer = View {
        session,
        game: &bindings,
        access,
        site: input.site,
        eye: eye_of(session, &bindings, access, input.site),
    };
    works::keep(session, shelf, access, input, |volume, at| {
        gm || ground::faces(at).into_iter().any(|face| viewer.sees(volume, face))
    })
}

fn eye_of(
    session: &Session,
    game: &GameBindings,
    access: OrdinaryAccess,
    site: Id,
) -> Option<([i64; 3], u64)> {
    let subject = access.subject.map(|body| body.0)?;
    let copy = native::handoff::Handoffs::read(session).ok()?.copy_of(subject);
    let subject = copy.map_or(subject, |(copy, _)| copy);
    let held = game.positions().values().find(|p| p.entity == subject)?;
    if access.seat == Seat::Dm || held.placement.site != site {
        return None;
    }
    held.current_eye(session).ok().flatten()
}

fn builder(endpoint: &mut VttEndpoint, input: &Builder) -> Result<(), String> {
    let (rostered, granted) = endpoint.read(|_, game| {
        let game = GameBindings::decode(game)?;
        Ok((
            game.shared_players().is_some_and(|players| players.contains(&input.player)),
            game.seats().is_some_and(|seats| seats.edits.contains_key(&input.player)),
        ))
    })?;
    if input.may && !rostered {
        endpoint.act(Act::Roster(Some(input.player)), &[])?;
    }
    if !input.may || granted {
        let revoke = native::SeatAction::RevokeEdits { from: input.player };
        endpoint.act(Act::Seat(revoke), &[])?;
    }
    if !input.may {
        return Ok(());
    }
    let grant = native::SeatAction::GrantEdit {
        to: input.player,
        right: native::EditRight {
            scope: input.site.map_or(native::Scope::Everywhere, native::Scope::Site),
            ops: native::Ops::all(),
            until: None,
        },
    };
    endpoint.act(Act::Seat(grant), &[])
}

type Stroke = Option<(Key, Id)>;

fn strokes(session: &Session, participant: Id) -> (Stroke, Stroke) {
    let by = EditBy::Seat(participant);
    let (mut undo, mut redo) = (Vec::<(Key, Id)>::new(), Vec::<(Key, Id)>::new());
    for entry in &session.entries {
        match &entry.command {
            Command::Table { site, by: who, .. } if *who == by => {
                undo.push((entry.id.clone(), *site));
                redo.clear();
            },
            Command::Undo { entry: of, by: who } if *who == by => {
                if undo.last().is_some_and(|(id, _)| id == of) {
                    let (_, site) = undo.pop().expect("checked above");
                    redo.push((entry.id.clone(), site));
                } else if redo.last().is_some_and(|(id, _)| id == of) {
                    let (_, site) = redo.pop().expect("checked above");
                    undo.push((entry.id.clone(), site));
                }
            },
            _ => {},
        }
    }
    (undo.pop(), redo.pop())
}

pub(crate) fn window(focus: [i64; 2], side: i64, feet: i64) -> ([i64; 2], [i64; 2]) {
    let span = (VIEW_SIDE * feet).min(WIDEST_VIEW).min(side);
    let min = focus.map(|v| {
        let start = (v - span / 2).div_euclid(CHUNK_SIDE) * CHUNK_SIDE;
        start.clamp(0, side - span)
    });
    (min, min.map(|v| v + span))
}

pub(super) struct View<'a> {
    pub session: &'a Session,
    pub game: &'a GameBindings,
    pub access: OrdinaryAccess,
    pub site: Id,
    pub eye: Option<([i64; 3], u64)>,
}

impl View<'_> {
    pub fn sees(&self, volume: &Volume, at: [i64; 3]) -> bool {
        match self.eye {
            None => self.access.seat == Seat::Dm,
            Some((eye, range)) => {
                let far = (0..3).map(|k| eye[k].abs_diff(at[k])).max().unwrap_or(0);
                far <= range && places::ray(volume, eye, at)
            },
        }
    }
}

pub(crate) fn build(endpoint: &VttEndpoint, cx: &super::Cx) -> Result<Built, String> {
    let access = cx.cut.access;
    let looked = endpoint.look;
    endpoint.world.read_sections(|session, sections| {
        let bytes = sections.get(super::MODE).map_or(&[][..], Vec::as_slice);
        let game = GameBindings::decode(bytes)?;
        let state = crate::ruleset::State::read(sections)?;
        let shelf = Shelf::read(sections)?;
        let mut built = Built::new();
        let Some(template) = session.sim.genesis().rules.spatial_templates.as_ref() else {
            built.push(Item { id: HEAD.into(), card: view::groundless(), actions: Vec::new() }, Vec::new());
            return Ok(built);
        };
        let side = session.sim.atlas()?.footprint.side as i64;
        let subject = access.subject.map(|body| body.0);
        let standing = subject
            .and_then(|body| game.positions().values().find(|p| p.entity == body))
            .and_then(|p| Some((p, p.current(session).ok()?)));
        let gm = access.seat == Seat::Dm;
        let home = standing
            .as_ref()
            .map(|(p, at)| Look { site: p.placement.site, at: [at[0], at[2]] })
            .or_else(|| {
                let body = subject.and_then(|id| session.sim.state().population.get(id))?;
                Some(Look { site: body.resident_site()?, at: [side / 2; 2] })
            });
        let first = || {
            let mut settled = game.positions().values();
            let person = settled.find_map(|p| {
                let at = p.current(session).ok()?;
                Some(Look { site: p.placement.site, at: [at[0], at[2]] })
            });
            let site = *session.sim.state().sites.keys().next()?;
            Some(person.unwrap_or(Look { site, at: [side / 2; 2] }))
        };
        let look = looked
            .filter(|look| gm || home.is_some_and(|home| home.site == look.site))
            .or_else(|| living::examined(session, access, side))
            .or(home)
            .or_else(|| gm.then(first).flatten());
        let Some(look) = look else {
            let card = view::waiting(session, &game, access.participant.0)?;
            built.push(Item { id: HEAD.into(), card, actions: Vec::new() }, Vec::new());
            offer(&mut built, session, access, &game, None);
            return Ok(built);
        };
        let site = look.site;
        let focus = look.at.map(|v| v.clamp(0, side - 1));
        let (min, max) = window(focus, side, crate::native::cells_per_foot(session));
        let eye = eye_of(session, &game, access, site);
        let viewer = View { session, game: &game, access, site, eye };
        let key = ground::CacheKey {
            site,
            min,
            max,
            eye,
            revisions: ground::revisions(session, site),
        };
        let depth = site_window(template, [focus[0], 0, focus[1]]).depth;
        let held = endpoint.ground_cache.borrow().clone().filter(|held| held.key == key);
        let held = match held {
            Some(held) => held,
            None => {
                let made = Rc::new(lifted(&viewer, key, depth)?);
                *endpoint.ground_cache.borrow_mut() = Some(made.clone());
                made
            },
        };
        let volume = &held.volume;
        let turn = state
            .as_ref()
            .and_then(|state| state.encounter.as_ref())
            .and_then(|encounter| encounter.current())
            .map(|turn| u64::from(turn.token));
        let cells = state.as_ref().and_then(|state| state.cells_per_square);
        let me = access.participant.0;
        let may_build = view::builds(session, &game, me, gm, Some(site));
        let regions=view::regions(session,cx);
        let map = TableMap {
            site,
            side,
            min,
            max,
            datum: volume.datum,
            ceiling: volume.ceiling(),
            focus,
            chart: chart::preview(session,site,&regions,depth)?,
            regions,
            cells_per_square: cells.unwrap_or(1),
            materials: session.sim.genesis().world.materials.iter().map(|m| m.key.clone()).collect(),
            wildlife: living::wildlife(&viewer, volume, cx)?,
            people: view::people(&viewer, volume, cx, state.as_ref())?,
            players: if gm { view::players(session, &game, me) } else { Vec::new() },
            me,
            gm,
            build: may_build,
            turn,
            neighbours: view::neighbours(session, cx, site),
        };
        let title = map.regions.iter().find(|r| r.site == site).map_or("Map", |r| &r.name);
        let shown = value(MAP_VALUE, serde_json::to_string(&map).map_err(|e| e.to_string())?);
        built.push(
            Item { id: HEAD.into(), card: card(title, vec![shown], &[]), actions: Vec::new() },
            Vec::new(),
        );
        offer(&mut built, session, access, &game, Some(site));
        super::table::offer_time(&mut built, cx, session, sections, &game)?;
        let objects = view::objects(&viewer, volume, &shelf)?;
        if !objects.is_empty() {
            plain(&mut built, format!("objects:{site}"), "Objects", OBJECTS_VALUE, &objects)?;
        }
        if may_build {
            let saved: Vec<&Structure> = shelf.visible(access).collect();
            if !saved.is_empty() {
                plain(&mut built, "structures".into(), "Saved copies", STRUCTURES_VALUE, &saved)?;
            }
            let names = view::catalog(&crate::ruleset::edition(sections)?);
            if !names.is_empty() {
                plain(&mut built, "catalog".into(), "Items", CATALOG_VALUE, &names)?;
            }
        }
        for (at, text) in &held.chunks {
            built.push(
                Item {
                    id: format!("chunk:{site}:{}:{}", at[0], at[1]),
                    card: card("Ground", vec![value(CHUNK_VALUE, text.clone())], &[]),
                    actions: Vec::new(),
                },
                Vec::new(),
            );
        }
        Ok(built)
    })?
}

fn plain<T: Serialize + ?Sized>(
    built: &mut Built,
    id: String,
    title: &str,
    label: &str,
    held: &T,
) -> Result<(), String> {
    let text = serde_json::to_string(held).map_err(|e| e.to_string())?;
    built.push(
        Item { id, card: card(title, vec![value(label, text)], &[]), actions: Vec::new() },
        Vec::new(),
    );
    Ok(())
}

fn lifted(viewer: &View, key: ground::CacheKey, depth: i64) -> Result<Cached, String> {
    let volume = viewer.session.sim.volume(key.site, key.min, key.max, depth)?;
    let mut chunks: BTreeMap<[i64; 2], Vec<([i64; 3], u16)>> = BTreeMap::new();
    for (at, material) in ground::exposed(&volume, |cell| viewer.sees(&volume, cell)) {
        let corner = [at[0], at[2]].map(|v| v.div_euclid(CHUNK_SIDE) * CHUNK_SIDE);
        chunks.entry(corner).or_default().push((at, material));
    }
    let chunks = chunks
        .into_iter()
        .map(|(at, cells)| {
            let chunk = MapChunk::pack(key.site, at, cells);
            let text = serde_json::to_string(&chunk).map_err(|e| e.to_string())?;
            Ok((at, text))
        })
        .collect::<Result<_, String>>()?;
    Ok(Cached { key, volume, chunks })
}

fn offer(
    built: &mut Built,
    session: &Session,
    access: OrdinaryAccess,
    game: &GameBindings,
    site: Option<Id>,
) {
    let (gm, me) = (access.seat == Seat::Dm, access.participant.0);
    let waiting = site.is_none();
    let build = view::builds(session, game, me, gm, site);
    let (undo, redo) = strokes(session, me);
    let observer = access.seat == Seat::CreativeObserver;
    let Some(item) = built.items.last_mut() else { return };
    for (edit, id, label, schema) in EDITS {
        let open = match edit {
            Edit::Look => !waiting,
            Edit::Join => waiting && !observer,
            Edit::Build
            | Edit::Paint
            | Edit::Place
            | Edit::Keep
            | Edit::Forget
            | Edit::Land
            | Edit::Water => build,
            Edit::Undo => build && undo.is_some(),
            Edit::Redo => build && redo.is_some(),
            Edit::Builder | Edit::Share => gm,
            Edit::Add | Edit::Move | Edit::SetAside | Edit::Assign | Edit::Answer | Edit::Lend
            | Edit::Appearance | Edit::Object => !observer,
        };
        if open {
            item.actions.push(action(id, label, "", schema, DOMAIN));
            built.acts.insert((HEAD.into(), id.into()), Act::Map(edit));
        }
    }
}
