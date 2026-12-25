use super::{Act, Built};
use crate::ruleset::{Action, State, ars::{Deed, UNREADABLE_DRAFT, UNREADABLE_HISTORY, Verb, season_ticks_for}};
use chirograph::IntentEffect;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::vtt::{TimeIntent, VttIntent};
use isocosm_core::{FieldValue, MapDocument, SheetData, TokenId};
use isocosm_system::ars::{self, draft::{self, Progress, walk}, records};

#[path = "sheets_ars/covenant.rs"]
mod covenant;
#[path = "sheets_ars/offers.rs"]
mod offers;
#[path = "sheets_ars/schema.rs"]
mod schema;
#[path = "sheets_ars/view.rs"]
mod view;
pub(crate) use covenant::covenant;

const RULESET: &str = "Ars Magica Fifth Edition; experimental";
const BUTTONS: usize = 40;

pub(super) struct Choice {
    intent: String,
    label: String,
    why: String,
    schema: Option<String>,
    act: Act,
}

impl Choice {
    fn new(intent: impl Into<String>, label: impl Into<String>, why: impl Into<String>, act: Action) -> Self {
        Self { intent: intent.into(), label: label.into(), why: why.into(), schema: None, act: Act::Ruleset(act) }
    }
    fn with(mut self, schema: String) -> Self {
        self.schema = Some(schema);
        self
    }
}

fn push(built: &mut Built, id: String, title: &str, values: Vec<chirograph::CardValueV1>, choices: Vec<Choice>) {
    let actions = choices.iter().map(|c| action(&c.intent, &c.label, &c.why, c.schema.as_deref().unwrap_or(NULL),
        IntentEffect::DomainTruth)).collect();
    built.push(Item { id, card: card(title, values, &["experimental"]), actions },
        choices.into_iter().map(|c| c.act).collect());
}

pub(crate) struct Seat {
    pub control: bool,
    pub gm: bool,
    pub alive: bool,
    pub propose: bool,
    pub tick: u64,
    pub others: Vec<u64>,
    pub own: Vec<u64>,
}

fn starting(r: &records::Records, id: u64, seat: &Seat) -> Vec<Choice> {
    let mut choices = Vec::new();
    if seat.control {
        choices.push(Choice::new("vtt.sheet-create", "Start Ars Magica character",
            "Make a character step by step; each choice can be taken back.", Action::Create(id)));
        if !r.templates.is_empty() {
            let templates = r.templates.iter().map(|t| (t.id.clone(), t.name.clone()));
            choices.push(Choice::new("vtt.ars-template", "Use a ready character", "A character from the book, ready to play.",
                Action::Ars(Deed::of(Verb::Template, id))).with(schema::object(vec![
                    ("template", schema::choice("Character", templates)), ("name", schema::words("Name"))], &["template"])));
        }
    }
    if seat.gm && !r.creatures.is_empty() {
        let creatures = r.creatures.iter().map(|c| (c.id.clone(), c.name.clone()));
        choices.push(Choice::new("vtt.ars-creature", "Place a creature", "A creature from the book, ready to play.",
            Action::Ars(Deed::of(Verb::Creature, id))).with(schema::object(vec![
                ("creature", schema::choice("Creature", creatures)), ("name", schema::words("Name"))], &["creature"])));
    }
    choices
}

pub(crate) fn body(built: &mut Built, catalog: &records::Catalog, state: &State, map: &MapDocument, session: &cosmograph::Session,
    id: u64, token: TokenId, title: &str, seat: &Seat) -> Result<(), String> {
    let r = &catalog.records;
    let mut values = vec![value("Native body", id), value("Ruleset", RULESET)];
    let replayed = state.drafts.get(&token).map(|d| walk(r, d));
    let unreadable = matches!(replayed, Some(Err(_)));
    let walked = replayed.and_then(Result::ok);
    if let Some(sheet) = map.sheet(token) {
        let build = walked.as_ref().map(|w| &w.build);
        let choices = finished(r, state, map, session, id, token, sheet, seat);
        let age = crate::ruleset::ars::age(sheet, session);
        let season = match busy(r, state, token, seat.tick) {
            Some((words, _)) => format!("This season: {words}"),
            None => "This season: free".into(),
        };
        let offered = choices.iter().map(|c| c.intent.clone()).collect();
        let mut shown = view::view(r, sheet, view::Seen { body: id, name: title, age, build, season, offered });
        if unreadable {
            shown.notes.push(UNREADABLE_HISTORY.into());
        }
        values.push(super::sheets::sheet_value(&shown)?);
        push(built, format!("sheet:{id}"), title, values, choices);
        return Ok(());
    }
    let Some(walked) = walked else {
        let (words, choices) = if unreadable {
            let discard = (seat.control || seat.gm).then(|| discard(id));
            (UNREADABLE_DRAFT, discard.into_iter().collect())
        } else {
            ("not started", starting(r, id, seat))
        };
        values.push(value("Character", words));
        push(built, format!("sheet:{id}"), title, values, choices);
        return Ok(());
    };
    let mut choices = Vec::new();
    values.push(value("Choices made", walked.made.len()));
    for made in walked.made.iter().rev().take(4).rev() {
        values.push(value(&made.title, &made.label));
    }
    match &walked.progress {
        Progress::Pending(slot) => {
            values.push(value("Next decision", &slot.title));
            values.push(value("What it decides", r.step(slot.kind)));
            for o in slot.options.iter().filter(|o| o.refused.is_some()).take(6) {
                values.push(value(format!("Not available: {}", o.label), o.refused.as_deref().unwrap_or("")));
            }
            let open: Vec<&draft::Opt> = slot.options.iter().filter(|o| o.refused.is_none()).collect();
            let why = |o: &draft::Opt| if o.summary.is_empty() { r.step(slot.kind).to_owned() } else { o.summary.clone() };
            if seat.control && open.len() <= BUTTONS {
                for o in &open {
                    choices.push(Choice::new(format!("vtt.draft-{}", o.value), o.label.clone(), why(o),
                        Action::Choose { actor: id, slot: slot.id.clone(), value: o.value.clone() }));
                }
            } else if seat.control {
                if let Some(done) = open.iter().find(|o| o.value == "done") {
                    choices.push(Choice::new("vtt.draft-done", done.label.clone(), why(done),
                        Action::Choose { actor: id, slot: slot.id.clone(), value: done.value.clone() }));
                }
                let listed = open.iter().filter(|o| o.value != "done").map(|o| (o.value.clone(), o.label.clone()));
                choices.push(Choice::new("vtt.ars-pick", slot.title.clone(), r.step(slot.kind),
                    Action::Ars(Deed::of(Verb::Pick, id).about(slot.id.clone())))
                    .with(schema::object(vec![("value", schema::choice(&slot.title, listed))], &["value"])));
            }
        },
        Progress::Complete => {
            values.push(value("Next decision", "none: ready to finish"));
            values.push(value("What it decides", r.step("finish")));
            if seat.control {
                choices.push(Choice::new("vtt.draft-finish", "Finish character", r.step("finish"), Action::Finish(id)));
            }
        },
    }
    if seat.control && !walked.made.is_empty() {
        choices.push(Choice::new("vtt.draft-undo", "Take back last choice",
            "Undo the most recent choice; later steps follow from what remains.", Action::Undo(id)));
    }
    if seat.control || seat.gm {
        choices.push(discard(id));
    }
    push(built, format!("sheet:{id}"), title, values, choices);
    Ok(())
}

fn discard(id: u64) -> Choice {
    Choice::new("vtt.draft-discard", "Discard draft", "Abandon this unfinished character.", Action::Discard(id))
}

fn busy(r: &records::Records, state: &State, token: TokenId, tick: u64) -> Option<(String, bool)> {
    let covenant = state.covenant.as_ref()?;
    if let Some(study) = covenant.studies.get(&token) {
        let book = covenant.library.get(&study.copy)?;
        let left = study.until.saturating_sub(tick);
        return Some((format!("studying the summa on {}; {left} native ticks to go", r.name(&book.subject)), left == 0));
    }
    let work = covenant.charter.works.get(&token)?;
    let left = work.until.saturating_sub(tick);
    let kind = if work.open { "offering to teach" } else { work.kind.as_str() };
    Some((format!("{kind}; {left} native ticks to go"), left == 0))
}

fn finished(r: &records::Records, state: &State, map: &MapDocument, session: &cosmograph::Session, id: u64, token: TokenId,
    sheet: &SheetData, seat: &Seat) -> Vec<Choice> {
    let mut choices = Vec::new();
    let alive = seat.alive && sheet.int(&ars::field("dead")).unwrap_or(0) == 0;
    let others = seat.others.iter().filter_map(|other| {
        let token = crate::ruleset::token(*other).ok()?;
        Some((*other, map.sheet(token)?))
    }).collect();
    let open = |token: TokenId| state.covenant.as_ref().and_then(|c| c.charter.works.get(&token)).is_some_and(|w| w.open);
    let teachers = seat.others.iter().copied().filter(|other| {
        crate::ruleset::token(*other).is_ok_and(|token| map.sheet(token).is_some()
            && (open(token) || seat.own.contains(other) && busy(r, state, token, seat.tick).is_none()))
    }).collect();
    let hand = offers::Hand { r, sheet, session, id, others, teachers };
    let creature = sheet.text(&ars::field("type")) == Some("creature");
    if seat.control && alive {
        hand.play(&mut choices);
        hand.keeping(&mut choices);
        hand.notes(&mut choices);
        match busy(r, state, token, seat.tick) {
            Some((_, true)) => choices.push(Choice::new("vtt.ars-complete", "Complete the season",
                "Gain what the season's work gives.", Action::Complete(id))),
            Some(_) if open(token) => hand.teaching(&mut choices, "Stop offering to teach"),
            Some(_) => {},
            None if !creature => {
                for (copy, book) in state.covenant.iter().flat_map(|c| c.library.iter()) {
                    let key = copy.0.strip_prefix("ars5:summa:").unwrap_or(&copy.0);
                    choices.push(Choice::new(format!("vtt.ars-study-{key}"),
                        format!("Study the summa on {} for a season", r.name(&book.subject)),
                        "One source a season; the season passes as downtime.",
                        Action::StudyCopy { actor: id, copy: copy.clone() }));
                }
                let texts: Vec<String> = state.covenant.iter().flat_map(|c| c.charter.texts.keys().cloned()).collect();
                hand.seasons(&mut choices, &texts);
                if crate::ruleset::ars::age(sheet, session) >= 35 {
                    hand.aging(&mut choices);
                }
            },
            None => {},
        }
    }
    let until = state.covenant.as_ref().and_then(|c| c.studies.get(&token).map(|s| s.until)
        .or_else(|| c.charter.works.get(&token).map(|w| w.until)));
    if let Some(until) = until && seat.gm && seat.propose && seat.tick < until {
        choices.push(Choice { intent: "vtt.ars-propose-season".into(), label: "Propose downtime for the rest of the season".into(),
            why: "Propose elapsed time through the table's ordinary consent path.".into(), schema: None,
            act: Act::Send(VttIntent::Time(TimeIntent::Downtime { ticks: until - seat.tick })) });
    }
    if seat.gm && alive {
        for amount in [3, 8, 15] {
            choices.push(Choice::new(format!("vtt.sheet-damage-{amount}"), format!("Rule a Damage Total of {amount}"),
                "A GM ruling: damage past Soak becomes a Wound, and every Wound wounds the body.",
                Action::Damage { target: id, amount }));
        }
    }
    choices
}
