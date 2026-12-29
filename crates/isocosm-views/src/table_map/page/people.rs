use super::*;

pub(super) fn people(ui: &UiState, shown: &Shown) -> Vec<UiChild> {
    let mut out = asked(shown);
    // The creation fields must stay reachable even when the roster or
    // list of regions is long enough to scroll the side panel.
    if shown.offers("vtt.map-add") {
        out.extend(newcomer(ui, Some(shown)));
    }
    out.push(line("map-head", "On this map"));
    if shown.map.people.is_empty() {
        out.push(line("map-help", "Nobody yet."));
    }
    let (apart, here): (Vec<_>, Vec<_>) =
        shown.map.people.iter().partition(|person| person.elsewhere.is_some());
    let listed = |out: &mut Vec<UiChild>, people: Vec<&MapPerson>| {
        for person in people {
            out.push(entry(ui, shown, person));
            if ui.table_map.selected == Some(person.body) {
                out.extend(orders(ui, shown, person));
            }
        }
    };
    listed(&mut out, here);
    if !apart.is_empty() {
        out.push(line("map-head", "In other regions"));
        listed(&mut out, apart);
    }
    out.extend(muster::panel(ui, shown));
    out
}

fn asked(shown: &Shown) -> Vec<UiChild> {
    let mut out = Vec::new();
    for person in &shown.map.people {
        let mine = person.players.contains(&shown.map.me);
        let (body, name) = (person.body, &person.name);
        if let Some(wanted) = person.ask.as_ref().filter(|_| mine) {
            let by = &wanted.by;
            let words = match (&wanted.to, &wanted.to_name) {
                (Some(to), _) if *to == shown.map.me => continue,
                (Some(_), Some(to)) if to != by => format!("{by} asks you to hand {name} to {to}."),
                (Some(_), _) => format!("{by} asks to take over {name}."),
                (None, _) => format!("{by} asks you to stop playing {name}."),
            };
            let answer = |yes: bool| json!({ "body": body, "to": wanted.to, "yes": yes });
            out.push(line("map-notice", words));
            out.push(row(vec![
                ask("Yes", "vtt.map-answer", answer(true)),
                ask("No", "vtt.map-answer", answer(false)),
            ]));
        }
        let settles = mine || shown.map.gm && person.players.is_empty();
        if let Some(copy) = person.copy.as_ref().filter(|_| settles) {
            let settle = |keep: bool| json!({ "copy": copy.body, "keep": keep });
            let fate = if copy.alive { "" } else { " The copy died." };
            let since = match mine {
                true => format!("The table played a copy of {name} while you were away."),
                false => format!("Nobody plays {name} now, and a copy has been playing."),
            };
            out.push(line("map-notice", format!("{since}{fate}")));
            out.push(line(
                "map-help",
                format!(
                    "Keep it and what happened becomes part of {name}'s story. Leave it out and \
                     {name} comes back as they were, with the time counted as downtime."
                ),
            ));
            out.push(row(vec![
                ask("Keep what happened", "vtt.map-settle", settle(true)),
                ask("Leave it out", "vtt.map-settle", settle(false)),
            ]));
        }
    }
    out
}

fn entry(ui: &UiState, shown: &Shown, person: &MapPerson) -> UiChild {
    let on = ui.table_map.selected == Some(person.body);
    let class = if on { "map-person map-person-on" } else { "map-person" };
    let played = match person.players.as_slice() {
        [] => "Played by the GM".to_owned(),
        players if players.contains(&shown.map.me) => "Yours".to_owned(),
        players => {
            let names = players.iter().map(|id| player_name(shown, *id));
            format!("Played by {}", names.collect::<Vec<_>>().join(", "))
        },
    };
    let played = match (person.copy_of, person.copy.is_some()) {
        (Some(_), _) => format!("A copy. {played}"),
        (None, true) => format!("{played}, away"),
        (None, false) => played,
    };
    let place = match (person.at, person.elsewhere) {
        (Some(_), _) => played,
        (None, Some((site, _))) => format!("{played}, in {}", region_name(shown, site)),
        (None, None) => format!("{played}, off the map"),
    };
    let (body, at) = (person.body, person.at);
    Box::new(clickable(
        el(
            "button",
            (
                el("div", text(person.name.clone())),
                el("div", text(place)).attr("class", "map-person-sub"),
            ),
        )
        .attr("type", "button")
        .attr("class", class)
        .attr("aria-label", person.name.clone()),
        move |ui: &mut UiState, _| {
            ui.choose_person(body);
            if let (Some(at), Some(shown)) = (at, ui.table_map.shown.clone()) {
                ui.table_map.camera.look_at(&shown, [at[0], at[2]]);
            }
        },
    ))
}

fn region_name(shown: &Shown, site: u64) -> String {
    let known = shown.map.regions.iter().find(|region| region.site == site);
    known.map_or_else(|| "another region".to_owned(), |region| region.name.clone())
}

fn player_name(shown: &Shown, id: u64) -> String {
    let known = shown.map.players.iter().find(|player| player.participant == id);
    known.map_or_else(|| "another player".to_owned(), |player| player.name.clone())
}

fn orders(ui: &UiState, shown: &Shown, person: &MapPerson) -> Vec<UiChild> {
    let body = person.body;
    let mine = person.players.contains(&shown.map.me);
    let mut out = Vec::new();
    match person.at {
        Some(at) if person.movable && !person.fighting => {
            let turned = |by: u8| {
                json!({ "body": body, "at": at, "quarter": (person.quarter + by) % 4 })
            };
            out.push(ask("Turn left", "vtt.map-move", turned(1)));
            out.push(ask("Turn right", "vtt.map-move", turned(3)));
            if let Some(side) = shown.edge_near(at) {
                let over = json!({ "body": body, "over": side });
                out.push(ask("Cross into the next region", "vtt.map-move", over));
            }
        },
        None if person.elsewhere.is_some() => {
            if let Some((site, at)) = person.elsewhere.filter(|_| shown.map.gm) {
                out.push(ask("Go there", "vtt.map-look", json!({ "site": site, "at": at })));
                if person.copy.is_none() {
                    out.push(go("Bring them here", move |ui| {
                        ui.table_map.dropping = Some(Dropping::Held(body));
                    }));
                }
            }
        },
        None if person.copy.is_none() && mine && !shown.map.gm => {
            out.push(ask("Put on the map", "vtt.map-move", json!({ "body": body })));
        },
        None if person.copy.is_none() && shown.map.gm => out.push(go("Put on the map", move |ui| {
            ui.table_map.dropping = Some(Dropping::Held(body));
        })),
        _ => {},
    }
    if person.at.is_some() && (shown.map.gm || mine && !person.fighting) {
        out.push(ask("Set aside", "vtt.map-set-aside", json!(body)));
    }
    let mut rows = vec![row(out)];
    if (mine || shown.map.gm) && shown.offers("vtt.map-appearance") {
        rows.extend(look::worn(ui, person));
    }
    if mine {
        let lend = json!({ "body": body, "lend": !person.lent });
        rows.push(row(vec![button("A GM may play them too", person.lent, move |ui| {
            ui.request_map("vtt.map-lend", lend.clone());
        })]));
        rows.push(line("map-help", "Turn this on before you are away, so the GM can play for you."));
    }
    if shown.map.gm {
        rows.extend(played_by(shown, person));
    } else if person.players.is_empty() && person.copy_of.is_none() {
        let me = shown.map.me;
        rows.push(row(vec![ask(
            "Play this character",
            "vtt.map-assign",
            json!({ "body": body, "player": me }),
        )]));
    }
    rows
}

fn played_by(shown: &Shown, person: &MapPerson) -> Vec<UiChild> {
    let (body, me) = (person.body, shown.map.me);
    let choices = shown.map.players.iter().map(|player| {
        let held = person.players.contains(&player.participant);
        let id = player.participant;
        let to = if held { Value::Null } else { json!(id) };
        let name = if id == me { "You".to_owned() } else { player.name.clone() };
        button(name, held, move |ui| {
            ui.request_map("vtt.map-assign", json!({ "body": body, "player": to }));
        })
    });
    let mut rows = vec![line("map-help", "Played by"), row(choices.collect())];
    let others: Vec<String> = person
        .players
        .iter()
        .filter(|player| **player != me)
        .map(|player| player_name(shown, *player))
        .collect();
    if others.is_empty() || person.copy_of.is_some() {
        return rows;
    }
    let others = others.join(" and ");
    if let Some(wanted) = &person.ask {
        let no = json!({ "body": body, "to": wanted.to, "yes": false });
        rows.push(line("map-help", format!("Waiting for {others} to say yes.")));
        rows.push(row(vec![ask("Stop asking", "vtt.map-answer", no)]));
    } else {
        rows.push(line("map-help", format!("Changing this asks {others} first.")));
    }
    if person.lent {
        rows.push(line("map-help", format!("{others} lets you play {}.", person.name)));
    } else if person.copy.is_none() {
        rows.push(row(vec![ask("Play on with a copy", "vtt.map-copy", json!({ "body": body }))]));
        rows.push(line(
            "map-help",
            format!(
                "For when {others} is away. {} steps off the map and a copy takes their place. \
                 {others} decides later whether to keep what the copy did.",
                person.name
            ),
        ));
    }
    rows
}

pub(super) fn newcomer(ui: &UiState, shown: Option<&Shown>) -> Vec<UiChild> {
    let gm = shown.is_some_and(|shown| shown.map.gm);
    let mut out = vec![
        line("map-head", if gm { "Add a character or creature" } else { "Your character" }),
        Box::new(
            el(
                "div",
                lens(
                    |field: &mut TextInput| caret_text_field(field, &[]),
                    |ui: &mut UiState| &mut ui.table_map.name,
                ),
            )
            .attr("class", "map-name-field")
            .attr("aria-label", "Name"),
        ) as UiChild,
    ];
    out.extend(look::chosen(ui));
    let mut ends = Vec::new();
    if gm {
        let mine = ui.table_map.mine;
        ends.push(button("I will play them", mine, move |ui| ui.table_map.mine = !mine));
    }
    ends.push(match shown {
        Some(_) => go("Choose a spot", |ui| ui.start_newcomer()),
        None => go("Join the map", |ui| ui.join_map()),
    });
    out.push(row(ends));
    out
}
