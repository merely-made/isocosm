use super::*;
use cosmograph::Command;
use cosmograph::asserted::{Assertion, HistoryLine};
use isocosm_system::active_effects::{CastContext, Target, cast, Cast};
use isocosm_system::ars::{self, draft, records, rules};
use std::{collections::BTreeSet, sync::{Arc, Mutex}};

mod charter;
mod combat;
mod deed;
mod library;
mod magic;
mod params;
mod people;
mod seasons;
pub use charter::{Charter, FOUNDING_YEAR, Work};
pub use deed::{Deed, Verb, soak_of};
use deed::{Table, perform};
pub(crate) use params::Params;
pub use library::{Covenant, Study, Summa};

const KEPT_CATALOGS: usize = 3;

pub(crate) fn catalog(set: &PackSet) -> Result<Arc<records::Catalog>, String> {
    static KEPT: Mutex<Vec<(PackSet, Arc<records::Catalog>)>> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, catalog)) = kept.iter().find(|(previous, _)| previous == set) {
        return Ok(Arc::clone(catalog));
    }
    let catalog = Arc::new(records::Catalog::configured(&set.resolve()?, &set.rules.enabled, &set.rules.resolutions)?);
    if kept.len() >= KEPT_CATALOGS {
        kept.remove(0);
    }
    kept.push((set.clone(), Arc::clone(&catalog)));
    Ok(catalog)
}

pub(crate) const BOOKS: &str = "isocosm-native:ars-books";

pub fn supplements() -> Result<Vec<&'static isocosm_campaign::EditionPack>, String> {
    let mut packs: Vec<_> = isocosm_campaign::bundled()?.iter()
        .filter(|p| p.edition().extends.as_deref() == Some(ars::SYSTEM)).collect();
    packs.sort_by(|a, b| a.id().cmp(b.id()));
    Ok(packs)
}

pub fn every_book() -> Result<PackSet, String> {
    let ids = supplements()?.into_iter().map(|p| p.id().to_owned()).collect();
    PackSet::with_supplements(ars::SYSTEM, &ids)
}

pub(crate) fn added_books(sections: &BTreeMap<String, Vec<u8>>) -> Result<BTreeSet<String>, String> {
    sections.get(BOOKS).map_or_else(|| Ok(BTreeSet::new()),
        |bytes| serde_json::from_slice(bytes).map_err(|e| format!("campaign books: {e}")))
}

pub(super) fn add_books(set: &mut PackSet, sections: &BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let added = added_books(sections)?;
    if added.is_empty() {
        return Ok(());
    }
    if set.edition != ars::SYSTEM {
        return Err("only an Ars Magica campaign takes Ars books".into());
    }
    if set.packs.is_empty() {
        set.packs = PackSet::bundled(ars::SYSTEM)?.packs;
    }
    for id in added {
        if !set.packs.iter().any(|pin| pin.id == id) {
            set.packs.push(isocosm_campaign::bundled_pack(&id)?.pin());
        }
    }
    Ok(())
}

pub(super) fn check(state: &State, r: &records::Records) -> Result<(), String> {
    if let Some(covenant) = &state.covenant {
        covenant.validate(r)?;
    }
    for (id, sheet) in &state.sheets {
        if !state.drafts.contains_key(id) && sheet.text(&ars::field("source")).is_none() {
            return Err("an Ars sheet has no creation record".into());
        }
    }
    Ok(())
}

pub(crate) const UNREADABLE_DRAFT: &str =
    "This character's saved choices no longer fit the rules. Discard the draft and start again.";
pub(crate) const UNREADABLE_HISTORY: &str =
    "The record of how this character was made no longer fits the rules. The sheet still works.";

pub(crate) fn readable(r: &records::Records, d: &draft::Draft) -> Result<draft::Walked, String> {
    draft::walk(r, d).map_err(|_| UNREADABLE_DRAFT.into())
}

pub fn season_ticks(session: &Session) -> u64 {
    season_ticks_for(session, records::builtin())
}

pub(crate) fn season_ticks_for(session: &Session, r: &records::Records) -> u64 {
    let unit = session.sim.genesis().rules.tick_microseconds();
    cosmograph::rules::year_ticks(unit) / r.time.seasons_per_year
}

fn year_ticks(session: &Session) -> u64 {
    cosmograph::rules::year_ticks(session.sim.genesis().rules.tick_microseconds())
}

pub fn age(sheet: &isocosm_core::SheetData, session: &Session) -> i64 {
    let made = u64::try_from(sheet.int(&ars::field("made")).unwrap_or(0)).unwrap_or(0);
    let years = session.sim.state().tick.saturating_sub(made) / year_ticks(session).max(1);
    sheet.int(&ars::field("age")).unwrap_or(0) + i64::try_from(years).unwrap_or(0)
}

fn native(session: &mut Session, command: Command) -> Result<(), String> {
    session.command(command).map(|_| ()).map_err(|e| format!("native body refused: {e}"))
}

fn unfinished<'a>(state: &'a mut State, map: &MapDocument, id: TokenId) -> Result<&'a mut draft::Draft, String> {
    if map.sheets.contains_key(&id) {
        return Err("this character is already finished".into());
    }
    state.drafts.get_mut(&id).ok_or_else(|| "this body has no creation draft".into())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewSumma {
    subject: String,
    level: u32,
    quality: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SummaBinding {
    pub item: ItemId,
}

pub(crate) fn book_pose(
    session: &Session, game: &crate::native::GameBindings, item: &ItemId,
) -> Result<crate::native::items::ItemPose, String> {
    let entity = game.item_records().iter().filter_map(|record| record.binding.as_ref())
        .find(|binding| &binding.item == item).ok_or_else(|| format!("item {} has no physical binding", item.0))?.entity;
    crate::native::items::current_item(session, game, entity)
}

pub(super) fn apply(
    catalog: &records::Catalog,
    state: &mut State,
    map: &mut MapDocument,
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    action: &Action,
    payload: &[u8],
) -> Result<(String, Vec<RollRecord>), String> {
    use frame::authorize;
    let r = &catalog.records;
    let note = match action {
        Action::Create(actor) => {
            let id = authorize(session, access, *actor)?;
            if map.sheets.contains_key(&id) || state.drafts.contains_key(&id) {
                return Err("this body already has a character or a draft".into());
            }
            state.drafts.insert(id, draft::Draft::default());
            format!("Ars Magica draft started for native body {actor}; experimental ruleset facts")
        },
        Action::Choose { actor, slot, value } => {
            let id = authorize(session, access, *actor)?;
            let d = unfinished(state, map, id)?;
            readable(r, d)?;
            let made = draft::choose(r, d, slot, value)?;
            format!("Character {actor} chose {} for {}", made.label, made.title)
        },
        Action::Undo(actor) => {
            let id = authorize(session, access, *actor)?;
            let d = unfinished(state, map, id)?;
            let last = readable(r, d)?.made.pop().ok_or("nothing to take back")?;
            d.choices.pop();
            format!("Character {actor} took back {} for {}", last.label, last.title)
        },
        Action::Finish(actor) => {
            let id = authorize(session, access, *actor)?;
            let d = unfinished(state, map, id)?;
            readable(r, d)?;
            let build = draft::finished(r, d)?;
            let now = session.sim.state().tick;
            let mut sheet = ars::sheet(r, &build, &format!("Character {actor}"));
            sheet.set_int(ars::field("made"), i64::try_from(now).map_err(|_| "clock overflow")?);
            map.set_sheet(id, sheet);
            let key = session.sim.state().population.get(*actor).and_then(|b| b.authored.as_ref()).map(|a| a.key.clone());
            let born = i64::try_from(now).map_err(|_| "clock overflow")?
                - i64::from(build.age) * i64::try_from(year_ticks(session)).map_err(|_| "clock overflow")?;
            if let Some(key) = key {
                let line = HistoryLine {
                    key: format!("ars-birth-{actor}"), time: born, kind: "birth".into(),
                    text: format!("{key} is born, {} years before the saga", build.age),
                    participants: vec![key], place: None, tags: ["ars5".to_owned()].into_iter().collect(),
                };
                native(session, Command::Assert(Assertion::History(line)))?;
            }
            let house = build.house.as_deref().and_then(|h| r.house(h)).map_or(String::new(), |h| format!(" of House {}", h.name));
            format!("Character {actor} finished as a {}{house}, {} years old", build.kind, build.age)
        },
        Action::Discard(actor) => {
            let id = authorize(session, access, *actor)
                .or_else(|refused| pathfinder::gm(access).map_err(|_| refused).and_then(|()| token(*actor)))?;
            unfinished(state, map, id)?;
            state.drafts.remove(&id);
            format!("Character {actor}'s unfinished draft was discarded")
        },
        Action::Ars(deed) => {
            let mut table = Table { catalog, state, map, session, sections, access, rolls: Vec::new() };
            let note = perform(&mut table, deed, payload)?;
            return Ok((note, table.rolls));
        },
        Action::CastSpell { actor, spell } => {
            let mut table = Table { catalog, state, map, session, sections, access, rolls: Vec::new() };
            let deed = Deed::of(Verb::Cast, *actor).about(spell.clone());
            let note = perform(&mut table, &deed, payload)?;
            return Ok((note, table.rolls));
        },
        Action::Damage { target, amount } => {
            let mut table = Table { catalog, state, map, session, sections, access, rolls: Vec::new() };
            table.gm()?;
            let soak = table.soak(token(*target)?).map_err(|_| "target has no Ars sheet")?;
            let note = table.hurt(*target, i64::from(*amount), soak)?;
            return Ok((format!("GM ruling: {note}"), table.rolls));
        },
        Action::AddSumma => {
            pathfinder::gm(access)?;
            let new: NewSumma = chirograph::wire::decode(payload).map_err(|_| "enter a summa: subject, level and quality")?;
            if r.art(&new.subject).is_none() && r.ability(&new.subject).is_none() {
                return Err(format!("{} is not an Art or Ability of this slice", new.subject));
            }
            if new.level == 0 || new.quality == 0 {
                return Err("a summa has a Level and a Quality above zero".into());
            }
            let covenant = state.covenant.get_or_insert_with(Covenant::default);
            covenant.add(Summa { subject: new.subject.clone(), level: new.level, quality: new.quality, item: None })?;
            format!("GM ruling: the covenant's library gains a summa on {}, Level {}, Quality {}", r.name(&new.subject), new.level, new.quality)
        },
        Action::BindSumma { copy } => {
            pathfinder::gm(access)?;
            let SummaBinding { item } = chirograph::wire::decode(payload).map_err(|_| "supply the physical item ID")?;
            let game = crate::native::GameBindings::decode(sections.get(crate::MODE).map_or(&[], Vec::as_slice))?;
            let pose = book_pose(session, &game, &item)?;
            let covenant = state.covenant.as_mut().ok_or("no covenant library")?;
            if covenant.library.values().any(|book| book.item.as_ref() == Some(&item)) {
                return Err("this physical item already represents a library copy".into());
            }
            let book = covenant.library.get_mut(copy).ok_or("unknown library copy")?;
            if book.item.is_some() { return Err("the copy already has a physical item".into()); }
            book.item = Some(item.clone());
            format!("Summa {} bound to item {} (native body {})", copy.0, item.0, pose.entity)
        },
        Action::Study { actor, .. } | Action::StudyCopy { actor, .. } => {
            let id = authorize(session, access, *actor)?;
            map.sheet(id).ok_or("no finished Ars character")?;
            let covenant = state.covenant.get_or_insert_with(Covenant::default);
            let copy = match action {
                Action::Study { summa, .. } => library::copy_id(*summa),
                Action::StudyCopy { copy, .. } => copy.clone(),
                _ => unreachable!(),
            };
            let book = covenant.library.get(&copy).ok_or("no such summa in the library")?;
            if covenant.studies.contains_key(&id) || covenant.charter.works.contains_key(&id) {
                return Err("one source a season: this character is already studying".into());
            }
            let now = session.sim.state().tick;
            let until = now.checked_add(season_ticks_for(session, r)).ok_or("clock overflow")?;
            covenant.studies.insert(id, Study { copy, until });
            format!("Character {actor} begins a season studying the summa on {}; completes after native tick {until}", r.name(&book.subject))
        },
        Action::Complete(actor) => {
            let id = authorize(session, access, *actor)?;
            let now = session.sim.state().tick;
            if state.covenant.as_ref().is_some_and(|c| c.charter.works.contains_key(&id)) {
                let mut table = Table { catalog, state, map, session, sections, access, rolls: Vec::new() };
                let note = seasons::complete(&mut table, *actor, id)?;
                return Ok((note, table.rolls));
            }
            let covenant = state.covenant.as_mut().ok_or("no study under way")?;
            let study = covenant.studies.get(&id).ok_or("no study under way")?.clone();
            if now < study.until {
                return Err(format!("{} native ticks of the season remain; propose downtime first", study.until - now));
            }
            let book = covenant.library.get(&study.copy).ok_or("the reserved copy is missing")?.clone();
            covenant.studies.remove(&id);
            let sheet = map.sheets.get_mut(&id).ok_or("no finished Ars character")?;
            let better = u32::try_from(sheet.int(&ars::field("book_bonus")).unwrap_or(0)).unwrap_or(0);
            let gain = ars::study(r, sheet, &book.subject, book.level, book.quality.saturating_add(better))?;
            let score = sheet.int(&ars::field(&book.subject)).unwrap_or(0);
            format!("Character {actor} completes a season of study: {gain} experience in {}, now {score}", r.name(&book.subject))
        },
        _ => return Err("this action is not part of Ars Magica".into()),
    };
    Ok((note, Vec::new()))
}
