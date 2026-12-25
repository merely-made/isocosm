use super::*;
use super::schema::{choice, number, object, words};
use crate::ruleset::ars::{Charter, Deed, Verb};

const BIND: &str = r#"{"type":"object","properties":{"item":{"type":"string","title":"Item","minLength":1}},"required":["item"],"additionalProperties":false}"#;

fn pairs<'a>(entries: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<(String, String)> {
    entries.map(|(a, b)| (a.to_owned(), b.to_owned())).collect()
}

pub(crate) fn covenant(built: &mut Built, r: &records::Records, state: &State, session: &cosmograph::Session,
    game: &crate::native::GameBindings, set: &crate::founding::PackSet, gm: bool) {
    let held = state.covenant.as_ref().map(|c| c.charter.clone()).unwrap_or_default();
    let tick = session.sim.state().tick;
    let (year, season) = held.now(tick, season_ticks_for(session, r), r.time.seasons_per_year);
    let season = r.time.season_names.get(season).cloned().unwrap_or_default();
    let mut values = vec![value("Ruleset", RULESET), value("A season", format!("{} native ticks", season_ticks_for(session, r)))];
    if !held.name.is_empty() {
        values.push(value("Covenant", &held.name));
    }
    values.push(value("Now", format!("{season} {year}")));
    let members: Vec<String> = held.members.iter()
        .map(|id| crate::ruleset::character_name(session, u64::from(id.0))).collect();
    if !members.is_empty() {
        values.push(value("Members", members.join(", ")));
    }
    let vis: Vec<String> = held.vis.iter().filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", r.name(a))).collect();
    if !vis.is_empty() {
        values.push(value("Vis", vis.join(", ")));
    }
    let library: Vec<_> = state.covenant.iter().flat_map(|c| c.library.values()).collect();
    if library.is_empty() {
        values.push(value("Library", "empty"));
    }
    for book in library {
        values.push(value(format!("Summa on {}", r.name(&book.subject)), format!("Level {}, Quality {}", book.level, book.quality)));
    }
    for (spell, level) in &held.texts {
        if let Some(s) = r.spell(spell) {
            values.push(value(format!("Laboratory text: {}", s.name), format!("level {level}")));
        }
    }
    let mut choices: Vec<Choice> = Vec::new();
    if gm {
        for (copy, book) in state.covenant.iter().flat_map(|c| &c.library) {
            let title = format!("Summa on {}", r.name(&book.subject));
            let mut details = vec![value("Library copy", &copy.0)];
            let mut actions = Vec::new();
            if let Some(item) = &book.item {
                details.push(value("Physical item", &item.0));
                match crate::ruleset::ars::book_pose(session, game, item) {
                    Ok(pose) => {
                        details.push(value("Native body", pose.entity));
                        details.push(value("Site", pose.site));
                        details.push(value("Position", format!("{}, {}, {}", pose.at[0], pose.at[1], pose.at[2])));
                        if let Some(carrier) = pose.carrier { details.push(value("Carried by", carrier)); }
                        if let Some(pin) = set.packs.iter().find(|p| p.id == "ars5-covenants") {
                            details.push(value("Item appearance", serde_json::json!({
                                "pack": pin, "template": "ars5:summa", "seed": pose.entity
                            })));
                        }
                    },
                    Err(reason) => details.push(value("Current location unavailable", reason)),
                }
            } else {
                actions.push(Choice::new("vtt.ars-bind-summa", "Bind physical copy",
                    "Use the item ID that was accepted in Native operation authoring.",
                    Action::BindSumma { copy: copy.clone() }).with(BIND.into()));
            }
            push(built, format!("summa:{}", copy.0), &title, details, actions);
        }
        choices = keeper(r, state, &held, session);
    }
    push(built, "ars-covenant".into(), "Covenant", values, choices);
}

fn keeper(r: &records::Records, state: &State, held: &Charter, session: &cosmograph::Session) -> Vec<Choice> {
    let subjects = pairs(r.arts.iter().map(|a| (a.id.as_str(), a.name.as_str()))
        .chain(r.abilities.iter().map(|a| (a.id.as_str(), a.name.as_str()))));
    let mut choices = vec![Choice::new("vtt.ars-add-summa", "Add a summa to the library",
        "A GM ruling: the subject, its Level and its Quality.", Action::AddSumma).with(object(vec![
            ("subject", choice("Subject", subjects)),
            ("level", number("Level", 1, 30, 5)),
            ("quality", number("Quality", 1, 30, 10)),
        ], &["subject", "level", "quality"]))];
    let seasons = pairs(r.time.season_names.iter().map(|s| (s.as_str(), s.as_str())));
    choices.push(Choice::new("vtt.ars-covenant-name", "Name the covenant and set the date",
        "A GM ruling.", Action::Ars(Deed::table(Verb::Name))).with(object(vec![
            ("name", words("Name")),
            ("year", number("Year", 1, 3000, crate::ruleset::ars::FOUNDING_YEAR)),
            ("season", choice("Season", seasons)),
        ], &["name", "year", "season"])));
    let members: Vec<(String, String)> = state.sheets.iter().map(|(id, _)| {
        let body = u64::from(id.0);
        let mark = if held.members.contains(id) { " (member)" } else { "" };
        (body.to_string(), format!("{}{mark}", crate::ruleset::character_name(session, body)))
    }).collect();
    if !members.is_empty() {
        choices.push(Choice::new("vtt.ars-member", "Add or remove a member", "", Action::Ars(Deed::table(Verb::Member)))
            .with(object(vec![("member", choice("Character", members))], &["member"])));
    }
    let arts = pairs(r.arts.iter().map(|a| (a.id.as_str(), a.name.as_str())));
    choices.push(Choice::new("vtt.ars-vis", "Change the vis stores", "A GM ruling.", Action::Ars(Deed::table(Verb::Vis)))
        .with(object(vec![("art", choice("Art", arts)), ("pawns", number("Pawns gained or spent", -100, 100, 1))],
            &["art", "pawns"])));
    let spells = pairs(r.spells.iter().map(|s| (s.id.as_str(), s.name.as_str())));
    choices.push(Choice::new("vtt.ars-text", "Add a laboratory text", "A GM ruling.", Action::Ars(Deed::table(Verb::Text)))
        .with(object(vec![("spell", choice("Spell", spells)), ("level", number("Level, for General spells", 5, 75, 5))],
            &["spell"])));
    choices
}
