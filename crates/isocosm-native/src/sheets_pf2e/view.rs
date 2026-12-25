use super::{Choices, Seat};
use crate::endpoint::sheets::{Offers, form};
use crate::ruleset::{self, State, forms::{self, Form}, pathfinder::play};
use isocosm_core::{SheetData, TokenId, table_sheet::{Meter, SheetGroup, SheetLine, SheetView}};
use isocosm_system::pf2e::{derive::Derived, draft::{Build, Progress, Walked}, play as rules, records};

fn line(label: impl Into<String>, shown: impl ToString, detail: impl Into<String>) -> SheetLine {
    SheetLine { label: label.into(), value: shown.to_string(), detail: detail.into(), action: None }
}

pub(super) fn draft(id: u64, name: &str, walked: &Walked) -> SheetView {
    let next = match &walked.progress {
        Progress::Pending(slot) => format!("Next: {}", slot.title),
        Progress::Complete => "Ready to finish".into(),
    };
    SheetView {
        body: id,
        name: name.into(),
        summary: "Still being made".into(),
        stats: walked.made.iter().map(|made| line(made.title.clone(), &made.label, "")).collect(),
        notes: vec![next],
        ..SheetView::default()
    }
}

pub(super) fn sheet(state: &State, sheet: &SheetData, token: TokenId, id: u64, name: &str, build: &Build,
    derived: &Derived) -> SheetView {
    let r = records::builtin();
    let flag = |key: &str| sheet.int(key).unwrap_or(0);
    let gear = play::gear(state, token);
    let raised = state.encounter.as_ref().and_then(|e| e.turn(token.0)).is_some_and(|turn| turn.shield_raised);
    let ac = rules::armor_class(build, &gear, raised);
    let speed = play::speed(build, &gear);
    let ancestry = build.ancestry.as_ref().map_or("", |a| r.ancestries[a].name.as_str());
    let class = build.class.as_ref().map_or("", |c| r.classes[c].name.as_str());
    let mut stats: Vec<SheetLine> = records::ATTRIBUTES.iter()
        .map(|key| line(records::attribute_name(key), format!("{:+}", build.modifier(key)), ""))
        .collect();
    stats.push(line("Armor Class", ac, ""));
    stats.push(line("Perception", format!("{:+}", rules::perception(build)), ""));
    stats.push(line("Speed", format!("{speed} ft"), ""));
    let skills = records::SKILLS.iter().map(|(skill, _)| {
        let mut shown = line(records::title(skill), format!("{:+}", rules::skill(build, &gear, skill)),
            if build.trained(skill) { "Trained" } else { "" });
        shown.action = Some(format!("vtt.pf2e-check-{skill}"));
        shown
    }).collect();
    let weapon = gear.weapon.cloned().unwrap_or_else(rules::fist);
    let attacks = vec![line(weapon.name.clone(), format!("{:+} to hit, {} {}", rules::attack(build, &weapon),
        weapon.damage.as_deref().unwrap_or("1"), weapon.damage_type.as_deref().unwrap_or("")), "")];
    let carried = state.inventories.get(&token).map_or_else(Vec::new, |inventory| {
        inventory.items.iter().map(|(item_id, item)| {
            let readied = inventory.equipped.values().any(|held| held == item_id);
            let mut shown = line(item.name.clone(), format!("x{}", item.quantity),
                if readied { "Readied" } else { "" });
            shown.action = Some(format!("vtt.pf2e-equip-{}", item_id.0));
            shown
        }).collect()
    });
    let groups = [("Attacks", attacks), ("Skills", skills), ("Carried", carried)]
        .into_iter()
        .filter(|(_, lines): &(&str, Vec<SheetLine>)| !lines.is_empty())
        .map(|(title, lines)| SheetGroup { title: title.into(), lines })
        .collect();
    let notes = ["dead", "dying", "unconscious", "wounded", "off_guard"].iter()
        .filter(|key| flag(key) > 0)
        .map(|key| match *key {
            "dead" => "Dead".to_owned(),
            "dying" => format!("Dying {}", flag("dying")),
            "unconscious" => "Unconscious".into(),
            "wounded" => format!("Wounded {}", flag("wounded")),
            _ => "Off-guard".into(),
        })
        .collect();
    SheetView {
        body: id,
        name: name.into(),
        summary: format!("Level {} {ancestry} {class} · AC {ac} · {speed} ft", derived.level),
        health: Some(Meter { label: "Hit points".into(), now: flag("hp_current"), most: derived.hp_max }),
        stats,
        groups,
        notes,
        changes: Vec::new(),
    }
}

pub(super) fn attack(offers: &mut Offers, view: &mut SheetView, state: &State, id: u64, token: TokenId,
    seat: &Seat) {
    let my_turn = state.encounter.as_ref().and_then(|e| e.current())
        .is_some_and(|turn| turn.token == token.0 && turn.actions > 0);
    let targets: Vec<(u64, String)> = seat.targets.iter()
        .filter(|(target, _)| ruleset::token(*target).is_ok_and(|target| play::participating(state, target)))
        .cloned().collect();
    if !my_turn || targets.is_empty() || !(seat.measured || seat.gm) || state.pending.is_some() {
        return;
    }
    let weapon = play::gear(state, token).weapon.cloned().unwrap_or_else(rules::fist);
    let intent = format!("{}0", forms::ATTACK);
    form(offers, &intent, &format!("Strike with {}", weapon.name),
        "One action: an attack roll against Armor Class.", &forms::target_schema(targets),
        Form::Attack { actor: id, with: None, ruled: !seat.measured });
    for group in view.groups.iter_mut().filter(|group| group.title == "Attacks") {
        for shown in &mut group.lines {
            shown.action = Some(intent.clone());
        }
    }
}

pub(super) fn link(view: &mut SheetView, choices: &Choices) {
    let offered = |id: &str| choices.iter().any(|(intent, ..)| intent == id);
    for group in &mut view.groups {
        if group.title == "Attacks" {
            continue;
        }
        for shown in &mut group.lines {
            if shown.action.as_deref().is_some_and(|id| !offered(id)) {
                shown.action = None;
            }
        }
    }
}
