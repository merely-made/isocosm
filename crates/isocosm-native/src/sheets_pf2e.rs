#[path = "sheets_pf2e/view.rs"]
mod view;

use super::{Act, Built};
use super::sheets::{Offers, form, sheet_value};
use crate::ruleset::{self, Action, State, character_name, fight, forms::{self, Form}};
use isocosm_core::table_sheet::FIGHT_VALUE;
use chirograph::IntentEffect;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use isocosm_core::TokenId;
use crate::ruleset::pathfinder::play;
use isocosm_system::pf2e::{
    self,
    derive::derive,
    draft::{Progress, money, walk},
    play as rules,
    records,
};

const RULESET: &str = "Pathfinder 2e Player Core (Remaster); experimental";

fn push(built: &mut Built, id: u64, title: &str, values: Vec<chirograph::CardValueV1>,
    choices: Choices, forms: Offers) {
    let mut actions: Vec<chirograph::AdvertisedAction> = choices.iter().map(|(intent, label, why, _)|
        action(intent, label, why, NULL, IntentEffect::DomainTruth)).collect();
    let mut acts: Vec<Act> = choices.into_iter().map(|(_, _, _, act)| Act::Ruleset(act)).collect();
    actions.extend(forms.0);
    acts.extend(forms.1);
    built.push(Item { id: format!("sheet:{id}"), card: card(title, values, &["experimental"]), actions }, acts);
}

pub(crate) struct Seat {
    pub control: bool,
    pub gm: bool,
    pub alive: bool,
    pub measured: bool,
    pub targets: Vec<(u64, String)>,
    pub strides: Vec<(String, [i64; 3], bool)>,
}

pub(crate) fn strides(state: &State, session: &cosmograph::Session, sections: &std::collections::BTreeMap<String, Vec<u8>>,
    id: u64, token: TokenId, gm: bool) -> Vec<(String, [i64; 3], bool)> {
    let Ok(from) = play::position(sections, id) else { return Vec::new() };
    let start = from.placement.at;
    let Ok(game) = crate::native::GameBindings::decode(sections.get(crate::MODE).map_or(&[], Vec::as_slice)) else { return Vec::new() };
    let Some(build) = state.drafts.get(&token).and_then(|d| d.finished(records::builtin()).ok()) else { return Vec::new() };
    let feet = play::speed(&build, &play::gear(state, token));
    let (steps, ruled): (Vec<(i64, String)>, bool) = match state.cells_per_square {
        Some(scale) => ([1, feet / 5].iter().map(|k| (k * i64::from(scale), format!("{} feet", k * 5))).collect(), false),
        None if gm => ([1, 4].iter().map(|k| (*k, format!("{k} cells"))).collect(), true),
        None => return Vec::new(),
    };
    let Some(ground) = play::ground(session, &from) else { return Vec::new() };
    let mut out = Vec::new();
    for (name, dx, dz) in [("east", 1, 0), ("west", -1, 0), ("south", 0, 1), ("north", 0, -1)] {
        for (cells, distance) in &steps {
            let Some(at) = ground.landing(start[0] + dx * cells, start[2] + dz * cells) else { continue };
            if game.blocked(from.placement.site, start, at) { continue; }
            if let Some(scale) = state.cells_per_square {
                if pf2e::combat::feet(start, at, scale) > feet as u64 {
                    continue;
                }
            }
            out.push((format!("{distance} {name}"), at, ruled));
        }
    }
    out
}

pub(crate) fn body(built: &mut Built, state: &State, map: &isocosm_core::MapDocument, id: u64,
    token: TokenId, title: &str, seat: &Seat) -> Result<(), String> {
    let control = seat.control;
    let r = records::builtin();
    let mut values = vec![value("Ruleset", RULESET)];
    let mut choices = Vec::new();
    let mut forms = Offers::default();
    let Some(draft) = state.drafts.get(&token) else {
        values.push(value("Character", "not started"));
        if control {
            choices.push(("vtt.sheet-create".into(), "Start Pathfinder 2e character".into(),
                "Begin a saved draft; each choice is explained and can be taken back.".into(), Action::Create(id)));
        }
        push(built, id, title, values, choices, forms);
        return Ok(());
    };
    let walked = walk(r, draft)?;
    if let Some(sheet) = map.sheet(token) {
        let derived = derive(r, &walked.build);
        let flag = |k: &str| sheet.int(k).unwrap_or(0);
        let status = if !seat.alive { "dead (the character has died)".to_owned() }
            else if flag("dead") > 0 { "dead".to_owned() }
            else if flag("dying") > 0 { format!("dying {}, unconscious", flag("dying")) }
            else if flag("unconscious") > 0 { "unconscious (off-guard, -4 AC)".to_owned() }
            else if flag("off_guard") > 0 { "off-guard (-2 AC, a GM ruling)".to_owned() }
            else { "able to act".to_owned() };
        values.push(value("Condition", status));
        values.push(value("Hit Points", format!("{} / {}", flag("hp_current"), derived.hp_max)));
        values.push(value("Wounded", flag("wounded")));
        let gear = play::gear(state, token);
        let raised = state.encounter.as_ref().and_then(|e| e.turn(token.0)).is_some_and(|t| t.shield_raised);
        values.push(value("Armor Class", rules::armor_class(&walked.build, &gear, raised)));
        values.push(value("Armor worn", gear.armor.map_or_else(
            || "none: carried armour counts once readied".to_owned(), |a| a.name.clone())));
        let weapon = gear.weapon.cloned().unwrap_or_else(rules::fist);
        values.push(value("Strike", format!("{} {:+}, {} {}", weapon.name, rules::attack(&walked.build, &weapon),
            weapon.damage.as_deref().unwrap_or("1"), weapon.damage_type.as_deref().unwrap_or(""))));
        values.push(value("Coins", money(flag("coins_cp"))));
        if let Some(turn) = state.encounter.as_ref().and_then(|e| e.turn(token.0)) {
            values.push(value("This turn", format!("{} actions left, {} attacks made, reaction {}",
                turn.actions, turn.attacks, if turn.reaction { "ready" } else { "spent" })));
        }
        values.push(value("Level", derived.level));
        values.extend(derived.lines.iter().filter(|l| !["Hit Points", "Coins", "Armor Class (unarmored)"].contains(&l.label.as_str()))
            .map(|l| value(&l.label, &l.value)));
        let mut view = view::sheet(state, sheet, token, id, title, &walked.build, &derived);
        if control && seat.alive && flag("dead") == 0 {
            actions(&mut choices, state, id, token, &walked.build, seat);
            view::attack(&mut forms, &mut view, state, id, token, seat);
        }
        view::link(&mut view, &choices);
        let passes = seat.gm && !(control && seat.alive && flag("dead") == 0);
        if passes && state.encounter.as_ref().and_then(|e| e.current()).is_some_and(|t| t.token == token.0) {
            let (label, about) = if seat.alive {
                ("End turn", "Pass to the next in initiative order.")
            } else {
                ("Pass this place in initiative", "Resolve any event at the end of this dead character's turn.")
            };
            choices.push(("vtt.end-turn".into(), label.into(), about.into(), Action::EndTurn(id)));
        }
        if seat.gm && seat.alive && flag("dead") == 0 {
            form(&mut forms, forms::HURT, "Hurt", "A GM ruling: damage from outside a Strike, with the dying track.",
                &forms::amount_schema(), Form::Hurt(id));
            form(&mut forms, forms::HEAL, "Heal", "", &forms::amount_schema(), Form::Heal(id));
            form(&mut forms, forms::ITEM, "Give an item", "", &forms::pathfinder_item_schema(), Form::Item(id));
            let on = flag("off_guard") == 0;
            let ruling = format!("vtt.pf2e-off-guard-{}", if on { "on" } else { "off" });
            view.changes = vec![forms::HURT.to_owned(), ruling.clone()];
            choices.push((ruling,
                if on { "Rule off-guard".to_owned() } else { "Clear off-guard".to_owned() },
                "A GM ruling: -2 circumstance to AC, and Sneak Attack applies.".into(), Action::OffGuard { target: id, on }));
        }
        values.push(sheet_value(&view)?);
        push(built, id, title, values, choices, forms);
        return Ok(());
    }
    values.push(value("Choices made", walked.made.len()));
    for made in &walked.made {
        let shown = if made.summary.is_empty() { made.label.clone() } else { format!("{}. {}", made.label, made.summary) };
        values.push(value(&made.title, shown));
    }
    match &walked.progress {
        Progress::Pending(slot) => {
            values.push(value("Next decision", &slot.title));
            values.push(value("What it decides", r.step(slot.kind)));
            for o in &slot.options {
                if let Some(why) = &o.refused {
                    values.push(value(format!("Not available: {}", o.label), why));
                }
            }
            if control {
                for o in slot.options.iter().filter(|o| o.refused.is_none()) {
                    let why = if o.summary.is_empty() { r.step(slot.kind).to_owned() } else { o.summary.clone() };
                    choices.push((format!("vtt.draft-{}", o.value), o.label.clone(), why,
                        Action::Choose { actor: id, slot: slot.id.clone(), value: o.value.clone() }));
                }
            }
        },
        Progress::Complete => {
            values.push(value("Next decision", "none: ready to finish"));
            values.push(value("What it decides", r.step("finish")));
            values.extend(derive(r, &walked.build).lines.iter().map(|l| value(&l.label, &l.value)));
            if control {
                choices.push(("vtt.draft-finish".into(), "Finish character".into(),
                    r.step("finish").into(), Action::Finish(id)));
            }
        },
    }
    if control {
        if !walked.made.is_empty() {
            choices.push(("vtt.draft-undo".into(), "Take back last choice".into(),
                "Undo the most recent choice; later steps follow from what remains.".into(), Action::Undo(id)));
        }
    }
    if control || seat.gm {
        choices.push(("vtt.draft-discard".into(), "Discard draft".into(),
            "Abandon this unfinished character.".into(), Action::Discard(id)));
    }
    values.push(sheet_value(&view::draft(id, title, &walked))?);
    push(built, id, title, values, choices, forms);
    Ok(())
}

type Choices = Vec<(String, String, String, Action)>;

fn actions(choices: &mut Choices, state: &State, id: u64, token: TokenId, build: &pf2e::draft::Build, seat: &Seat) {
    let r = records::builtin();
    let outside = !play::participating(state, token);
    if state.pending.as_ref().is_some_and(|p| p.target == token.0) {
        choices.push(("vtt.pf2e-shield-block".into(), "Shield Block".into(),
            "Reaction: the shield stops damage up to its Hardness; you and it each take the rest.".into(),
            Action::Block { target: id, block: true }));
        choices.push(("vtt.pf2e-take-hit".into(), "Take the hit".into(), "Keep your reaction; take the full damage.".into(),
            Action::Block { target: id, block: false }));
        return;
    }
    if state.pending.is_some() && !outside {
        return;
    }
    if let Some(inventory) = state.inventories.get(&token) {
        for (item_id, instance) in &inventory.items {
            if inventory.equipped.values().any(|e| e == item_id) {
                continue;
            }
            let Some(item) = play::item_of(state, token, item_id)
                .filter(|i| matches!(i.kind.as_str(), "weapon" | "armor" | "shield")) else { continue };
            choices.push((format!("vtt.pf2e-equip-{}", item_id.0), format!("Ready {}", instance.name),
                item.summary.clone(), Action::Equip { actor: id, item: item_id.clone() }));
        }
    }
    let encounter = state.encounter.as_ref();
    let my_turn = encounter.and_then(|e| e.current()).is_some_and(|t| t.token == token.0 && t.actions > 0);
    if my_turn {
        for (target, name) in &seat.targets {
            if !ruleset::token(*target).is_ok_and(|target| play::participating(state, target)) {
                continue;
            }
            let (intent, label, act) = if seat.measured {
                (format!("vtt.pf2e-strike-{target}"), format!("Strike {name}"), Action::Attack { actor: id, target: *target })
            } else if seat.gm {
                (format!("vtt.pf2e-rule-strike-{target}"), format!("Rule within reach or range and Strike {name}"),
                    Action::RuleAttack { actor: id, target: *target })
            } else {
                continue;
            };
            choices.push((intent, label,
                "One action: an attack roll against Armor Class, with the multiple attack penalty after the first.".into(), act));
        }
        for (label, at, ruled) in &seat.strides {
            let act = if *ruled { Action::RuleStride { actor: id, to: *at } } else { Action::Stride { actor: id, to: *at } };
            choices.push((format!("vtt.pf2e-stride-{}", label.replace(' ', "-")), format!("Stride {label}"),
                "One action: move within Speed.".into(), act));
        }
        if play::gear(state, token).shield.is_some() {
            choices.push(("vtt.pf2e-raise-shield".into(), "Raise a Shield".into(),
                "One action: the shield's bonus to AC until your next turn starts.".into(), Action::RaiseShield(id)));
        }
    }
    let toolkit = state.inventories.get(&token).is_some_and(|inv| inv.items.values().any(|i| i.template == "pf2e:healers-toolkit"));
    if (outside || my_turn) && toolkit && build.feats.iter().any(|f| f == "battle-medicine") {
        for (patient, name) in patients(id, seat) {
            if state.pending.is_some() && ruleset::token(patient).is_ok_and(|tid| play::participating(state, tid)) {
                continue;
            }
            choices.push((format!("vtt.pf2e-battle-medicine-{patient}"), format!("Battle Medicine on {name}"),
                "One action: a Medicine check at DC 15 heals 2d8 (4d8 on a critical success); once a day per patient.".into(),
                Action::BattleMedicine { actor: id, target: patient }));
        }
    }
    if outside {
        match state.activities.iter().find(|a| a.actor == token.0) {
            Some(_) => choices.push(("vtt.pf2e-complete".into(), "Complete the activity".into(),
                "Finish when the shared clock reaches the end of the activity.".into(), Action::Complete(id))),
            None => {
                if toolkit && build.trained("medicine") {
                    for (patient, name) in patients(id, seat)
                        .filter(|(target, _)| ruleset::token(*target).is_ok_and(|tid| !play::participating(state, tid))) {
                        choices.push((format!("vtt.pf2e-treat-wounds-{patient}"), format!("Begin Treat Wounds on {name}"),
                            "Ten minutes: a Medicine check at DC 15 heals and removes wounded; once an hour per patient.".into(),
                            Action::Begin { actor: id, target: patient, kind: "treat-wounds".into() }));
                    }
                }
                choices.push(("vtt.pf2e-rest".into(), "Begin 8 hours' rest".into(),
                    "Regain Hit Points equal to your Constitution modifier times your level.".into(),
                    Action::Begin { actor: id, target: id, kind: "rest".into() }));
            },
        }
    }
    if outside || my_turn {
        for (skill, _) in &records::SKILLS {
            choices.push((format!("vtt.pf2e-check-{skill}"), format!("{} check", records::title(skill)),
                format!("{} against the table's DC; one action in an encounter.", r.step("check")),
                Action::Check { actor: id, skill: (*skill).into() }));
        }
    }
    if encounter.and_then(|e| e.current()).is_some_and(|t| t.token == token.0) {
        choices.push(("vtt.end-turn".into(), "End turn".into(), "Pass to the next in initiative order.".into(),
            Action::EndTurn(id)));
    }
}

fn patients(id: u64, seat: &Seat) -> impl Iterator<Item = (u64, &str)> {
    std::iter::once((id, "yourself")).chain(seat.targets.iter().map(|(target, name)| (*target, name.as_str())))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn table(built: &mut Built, state: &State, map: &isocosm_core::MapDocument, session: &cosmograph::Session,
    gm: bool, clock: ruleset::ElapsedClock, propose: bool, visible: &std::collections::BTreeSet<u64>) -> Result<(), String> {
    let shows = |token: u32| gm || visible.contains(&u64::from(token));
    let mut values = vec![value("Ruleset", RULESET), value("Skill check DC", state.check_dc.unwrap_or(15))];
    let named = |token: u32| if shows(token) { character_name(session, u64::from(token)) }
        else { ruleset::sight::UNSEEN.to_owned() };
    if let Some(p) = &state.pending && shows(p.target) {
        values.push(value("Waiting on", format!("{}'s Shield Block decision ({} damage from {})",
            named(p.target), p.amount, named(p.attacker))));
    }
    let activities = state.activities.iter().filter(|a| shows(a.actor) && shows(a.target));
    for a in activities.clone() {
        values.push(value(character_name(session, u64::from(a.actor)), format!("{} for {}; {} seconds to go",
            a.kind, character_name(session, u64::from(a.target)), clock.remaining_microseconds(a.until, a.until_microseconds).div_ceil(1_000_000))));
    }
    if propose && state.encounter.is_none() {
        let wait = activities.map(|a| clock.remaining_microseconds(a.until, a.until_microseconds))
            .max().unwrap_or(0).div_ceil(u128::from(clock.tick_microseconds));
        if let Ok(wait) = u64::try_from(wait) && wait > 0 {
            built.push(Item { id: "pf2e-activity-time".into(),
                card: card("Activity and table time", vec![], &["time"]),
                actions: vec![action("vtt.pf2e-propose-downtime", "Propose downtime for the activities",
                    "Propose elapsed time through the table's ordinary consent path.", NULL, IntentEffect::DomainTruth)] },
                vec![Act::Send(cosmograph_overlay::vtt::VttIntent::Time(cosmograph_overlay::vtt::TimeIntent::Downtime { ticks: wait }))]);
        }
    }
    let mut choices: Choices = Vec::new();
    match &state.encounter {
        Some(e) => {
            values.push(value("Round", e.round));
            for (n, t) in e.order.iter().enumerate() {
                values.push(value(format!("{} {}", if n == e.current { "Now:" } else { "Then:" }, named(t.token)),
                    if shows(t.token) { format!("initiative {}, {} actions", t.initiative, t.actions) }
                    else { crate::endpoint::sheets::veil::OUT_OF_SIGHT.to_owned() }));
                if gm {
                    for event in state.events.iter().filter(|event| event.trigger.after == t.token
                        && event.trigger.round == e.round && event.disposition == ruleset::initiative::Disposition::Pending) {
                        values.push(value("Then: event", &event.trigger.cause));
                    }
                }
            }
            if gm {
                choices.push(("vtt.encounter-end".into(), "End encounter".into(), "Leave encounter mode.".into(),
                    Action::EndEncounter));
            }
        },
        None => {
            values.push(value("Mode", "free play"));
        },
    }
    if gm {
        events(built, state, session, clock);
        for delta in [-1, 1] {
            choices.push((format!("vtt.pf2e-dc-{delta}"), format!("DC {delta:+}"),
                "A GM ruling on how hard checks are.".into(), Action::SetDc(delta)));
        }
    }
    if let Some(view) = fight::view(pf2e::SYSTEM, state, map, session, |_| true) {
        let view = crate::endpoint::sheets::veil::fight(view, |id| gm || visible.contains(&id));
        values.push(value(FIGHT_VALUE, serde_json::to_string(&view).map_err(|e| e.to_string())?));
    }
    let actions = choices.iter().map(|(intent, label, why, _)| action(intent, label, why, NULL, IntentEffect::DomainTruth))
        .collect();
    built.push(Item { id: "pf2e-table".into(), card: card("Encounter", values, &["experimental"]), actions },
        choices.into_iter().map(|(_, _, _, act)| Act::Ruleset(act)).collect());
    Ok(())
}

fn events(built: &mut Built, state: &State, session: &cosmograph::Session, clock: ruleset::ElapsedClock) {
    use ruleset::initiative::{Disposition, Effect};
    let mut values = Vec::new();
    let mut actions = Vec::new();
    let mut acts = Vec::new();
    if state.encounter.as_ref().and_then(|e| e.current()).is_some() {
        actions.push(action("vtt.pf2e-schedule", "Schedule event",
            "Name a cause, a round, whom it follows and what happens.",
            r#"{"type":"object","required":["cause","round","after","effect"]}"#, IntentEffect::DomainTruth));
        acts.push(Act::Edition(super::edition_controls::Edit::Schedule));
    }
    for (index,event) in state.events.iter().enumerate() {
        let t = &event.trigger;
        let status = match event.disposition {
            Disposition::Pending => format!("Round {}, after {}", t.round, character_name(session, u64::from(t.after))),
            Disposition::OnClock { deadline, .. } => format!("{} seconds left on the world clock",
                clock.remaining_microseconds(deadline.tick,deadline.microseconds).div_ceil(1_000_000)),
            Disposition::Applied => "Applied".to_owned(),
            Disposition::Cancelled => "Cancelled".to_owned(),
            Disposition::Jammed => "Jammed".to_owned(),
            Disposition::Reopened => "Reopened".to_owned(),
        };
        let effect = match &t.effect {
            Effect::ClosePassage(_) => "Close a passage".to_owned(),
            Effect::OffGuard { target, on } => format!("{} off-guard for {}", if *on { "Set" } else { "Clear" },
                character_name(session, u64::from(*target))),
        };
        values.push(value(&t.cause,format!("{status}: {effect}")));
        if matches!(event.disposition,Disposition::Pending | Disposition::OnClock { .. }) {
            actions.push(action(&format!("vtt.pf2e-cancel-event-{index}"),&format!("Cancel {}", t.cause),
                "Prevent this cause from firing.", NULL, IntentEffect::DomainTruth));
            acts.push(Act::Ruleset(Action::CancelEvent(t.cause.clone())));
        } else if event.disposition == Disposition::Applied && matches!(t.effect, Effect::ClosePassage(_)) {
            actions.push(action(&format!("vtt.pf2e-reopen-{index}"),&format!("Reopen {}", t.cause),
                "Open this passage again.", NULL, IntentEffect::DomainTruth));
            acts.push(Act::Ruleset(Action::ReopenPassage(t.cause.clone())));
        }
    }
    if !values.is_empty() || !actions.is_empty() {
        built.push(Item { id: "pf2e-events".into(), card: card("GM events", values, &[]), actions }, acts);
    }
}

pub(crate) fn plays(sections: &std::collections::BTreeMap<String, Vec<u8>>) -> Result<bool, String> {
    Ok(ruleset::edition(sections)? == pf2e::SYSTEM)
}
