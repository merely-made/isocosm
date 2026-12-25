use super::character::{bindings, bonds, called, locate, remembered};
use super::*;
use crate::endpoint::story::journal::{Held, Journal, Record};
use crate::native::{self, NewCharacter, OPEN_TAG, handoff::{Handoffs, holders}};
use crate::ruleset::{self, State};
use cosmograph::{
    Command,
    anatomy::living_cells,
    asserted::{Assertion, HistoryLine},
    schema::Entity,
};

const AWAY: &str = "away";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyCharacter {
    pub body: Id,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettleCopy {
    pub copy: Id,
    pub keep: bool,
}

type Sections = BTreeMap<String, Vec<u8>>;

fn unique(game: &GameBindings, state: &State, token: TokenId) -> BTreeSet<ItemId> {
    let Some(held) = state.inventories.get(&token) else { return BTreeSet::new() };
    let common = native::items::unmarked_inventory(game, held);
    held.items.keys().filter(|id| !common.items.contains_key(*id)).cloned().collect()
}

struct Spot {
    site: Id,
    at: [i64; 3],
    quarter: Option<u8>,
}

fn spot(session: &Session, game: &GameBindings, key: &str) -> Option<Spot> {
    let held = game.positions().get(key)?;
    Some(Spot {
        site: held.placement.site,
        at: held.current(session).ok()?,
        quarter: held.spatial.as_ref().map(|spatial| spatial.yaw as u8),
    })
}

fn away(session: &mut Session, campaign: &[u8], key: &Key, copy: Id, words: String) -> Result<(), String> {
    let tick = session.sim.state().tick;
    session.command(Command::Assert(Assertion::History(HistoryLine {
        key: format!("{AWAY}:{}", cosmograph::digest(&(campaign, copy))),
        time: i64::try_from(tick).unwrap_or(i64::MAX),
        kind: AWAY.into(),
        text: words,
        participants: vec![key.clone()],
        place: None,
        tags: BTreeSet::new(),
    })))?;
    Ok(())
}

fn carry_wounds(session: &mut Session, from: Id, to: Id) -> Result<(), String> {
    let population = &session.sim.state().population;
    let (Some(source), Some(target)) = (population.get(from), population.get(to)) else {
        return Ok(());
    };
    let cells = |body: &Entity, part| match body.lives(part) {
        true => body.parts.get(&part).map_or(0, |held| living_cells(body.extent(part), held)),
        false => 0,
    };
    let losses: Vec<_> = target
        .living()
        .map(|(part, _)| part)
        .filter(|part| source.parts.contains_key(part) || source.body_revision > target.body_revision)
        .map(|part| {
            let whole = cells(target, part);
            (part, whole.saturating_sub(cells(source, part).max(1)))
        })
        .filter(|(_, lost)| *lost > 0)
        .collect();
    for (part, cells) in losses {
        session.command(Command::Wound { entity: to, part: Some(part), cells })?;
    }
    Ok(())
}

pub(super) fn copy(cx: &Ctx, session: &mut Session, sections: &mut Sections, input: &CopyCharacter)
    -> Result<(), String> {
    if !cx.gm() {
        return Err("only a GM may play on with a copy".into());
    }
    let body = input.body;
    let handoffs = Handoffs::read(session)?;
    if handoffs.copy(body).is_some() {
        return Err("that is already a copy".into());
    }
    if handoffs.copy_of(body).is_some() {
        return Err("a copy of that character is already playing".into());
    }
    if native::handoff::gm_may_play(session, cx.me(), body) {
        return Err("you can already play that character".into());
    }
    let person = session.sim.state().population.get(body).filter(|held| held.alive);
    let person = person.ok_or("that character is dead")?;
    let mut tags = person.authored.as_ref().map(|held| held.tags.clone()).unwrap_or_default();
    tags.remove(OPEN_TAG);
    let mut game = bindings(sections)?;
    let (key, recipe) = locate(&game, body)?;
    let own = remembered(cx, sections, &key, &recipe)?;
    let name = called(session, body).unwrap_or_else(|| "Unnamed".into());
    let lines = history::lines(cx, session, &key, body, &own.id, &name);
    let stood = spot(session, &game, &key);
    if stood.is_some() {
        native::lift(session, &mut game, &key, body)?;
        sections.insert(MODE.into(), game.encode()?);
    }
    let (site, spots) = match &stood {
        Some(stood) => {
            let beside = native::arrivals(session, &game, Some(stood.site))?.1;
            (stood.site, [vec![stood.at], beside].concat())
        },
        None => native::arrivals(session, &game, None)?,
    };
    let appearance = native::Appearances::read(session)?.of(body).cloned();
    let mut made = Err("there is no open ground for the copy to stand on".to_owned());
    for at in spots {
        let new = NewCharacter {
            name: name.clone(),
            tags: tags.clone(),
            site,
            at,
            player: None,
            appearance: appearance.clone(),
        };
        let shape = Some((recipe.lineage.clone(), recipe.seed));
        made = native::create_character_as(session, game.encode()?, cx.access, &new, shape);
        if made.is_ok() {
            break;
        }
    }
    let (copy_key, copy, next) = made?;
    let mut game = GameBindings::decode(&next)?;
    if let Some(Spot { site, at, quarter }) = stood {
        native::stand(session, &mut game, &copy_key, site, at, quarter)?;
    }
    sections.insert(MODE.into(), game.encode()?);
    carry_wounds(session, body, copy)?;
    let id = cosmograph::digest(&(&own.id, &copy_key, cx.campaign));
    history::remember(session, &copy_key, &id, &lines)?;
    let mut ledger = Ledger::read(sections)?;
    ledger.characters.insert(copy_key, Kept { id, ..own });
    ledger.write(sections)?;
    let mut effects = 0;
    if let Some(mut state) = State::read(sections)? {
        let token = ruleset::token(body)?;
        let unique = unique(&game, &state, token);
        effects = state.copy_person(token, ruleset::token(copy)?, &unique)?;
        state.store(sections)?;
    }
    Handoffs::read(session)?.copied(session, body, copy, cx.me(), effects)
}

fn repoint(session: &mut Session, copy: Id, to: Option<Id>) -> Result<(), String> {
    let about: Vec<Record> = Journal::read(session)?
        .entries()
        .filter(|(_, entry)| entry.body == Some(copy))
        .map(|(record, _)| record.clone())
        .collect();
    for mut record in about {
        if let Some(Held::Entry(entry)) = record.held.as_mut() {
            entry.body = to;
        }
        Journal::read(session)?.write(session, &record)?;
    }
    Ok(())
}

pub(super) fn settle(cx: &Ctx, session: &mut Session, sections: &mut Sections, input: &SettleCopy)
    -> Result<(), String> {
    let SettleCopy { copy, keep: kept } = *input;
    let held = Handoffs::read(session)?.copy(copy).filter(|held| !held.settled)
        .ok_or("that copy has already been settled")?;
    let body = held.of;
    let unplayed = holders(session, body).next().is_none();
    let mine = session.sim.plays_body(cx.me(), body);
    if !(mine || cx.gm() && unplayed) {
        return Err("only the player of that character may decide this".into());
    }
    let game = bindings(sections)?;
    let (key, recipe) = locate(&game, body)?;
    let (copy_key, copy_recipe) = locate(&game, copy)?;
    let name = called(session, body).unwrap_or_else(|| "that character".into());
    let died = !session.sim.state().population.get(copy).is_some_and(|held| held.alive);
    if kept {
        let table = Ctx { access: OrdinaryAccess { seat: Seat::Dm, ..cx.access }, ..*cx };
        let theirs = remembered(cx, sections, &copy_key, &copy_recipe)?;
        let mut own = remembered(cx, sections, &key, &recipe)?;
        let lines = history::lines(&table, session, &copy_key, copy, &theirs.id, &name);
        history::remember(session, &key, &own.id, &lines)?;
        let deeds = theirs.deeds.into_iter().filter(|deed| !own.deeds.contains(deed));
        let deeds: Vec<_> = deeds.collect();
        own.deeds.extend(deeds);
        own.sheet = theirs.sheet.or(own.sheet);
        if !cx.gm() {
            own.bonds = bonds(cx, session, copy, &own.bonds);
        }
        let mut ledger = Ledger::read(sections)?;
        ledger.characters.insert(key.clone(), own);
        ledger.write(sections)?;
        if !died {
            carry_wounds(session, copy, body)?;
        }
    }
    repoint(session, copy, kept.then_some(body))?;
    if kept {
        let mut looks = native::Appearances::read(session)?;
        let worn = looks.of(copy).cloned().unwrap_or_default();
        looks.set(session, body, cx.me(), &worn)?;
    }
    let mut game = bindings(sections)?;
    let stood = spot(session, &game, &copy_key);
    let players: Vec<Id> = holders(session, copy).collect();
    for player in players {
        native::handoff::put_down(session, &mut game, player, copy)?;
    }
    native::lift(session, &mut game, &copy_key, copy)?;
    if let Some(mut state) = State::read(sections)? {
        let (from, to) = (ruleset::token(copy)?, ruleset::token(body)?);
        let unique = unique(&game, &state, to);
        state.settle_copy(from, to, held.effects, kept, &unique)?;
        state.store(sections)?;
    }
    let lives = session.sim.state().population.get(body).is_some_and(|held| held.alive);
    if let Some(Spot { site, at, quarter }) = stood
        && lives
    {
        native::settle_in(session, body, site)?;
        native::stand(session, &mut game, &key, site, at, quarter)?;
    }
    sections.insert(MODE.into(), game.encode()?);
    let words = match kept {
        true => format!("The table played {name} while their player was away."),
        false => format!("{name}'s player was away. For {name} that time was downtime."),
    };
    away(session, cx.campaign, &key, copy, words)?;
    if kept && died && lives {
        session.command(Command::Kill { entity: body })?;
    }
    let mut ledger = Ledger::read(sections)?;
    ledger.characters.remove(&copy_key);
    ledger.waiting.remove(&copy);
    ledger.write(sections)?;
    Handoffs::read(session)?.settled(session, copy, cx.me(), kept)
}
