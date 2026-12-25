use super::*;
use crate::fields::field;
use isocosm_core::table_story::{TalkLine, Tie};

fn roll_words(line: &TalkLine) -> Option<String> {
    let roll = line.roll.as_ref()?;
    let dice: Vec<String> = roll.dice.iter().map(u16::to_string).collect();
    let why = if line.text.is_empty() {
        String::new()
    } else {
        format!(" {}", line.text)
    };
    let faces = if dice.is_empty() {
        String::new()
    } else {
        format!(" ({})", dice.join(", "))
    };
    Some(format!("rolled {}{why}: {}{faces}", roll.expr, roll.total))
}

fn heading(line: &TalkLine) -> String {
    match (line.to.is_empty(), line.mine) {
        (true, _) => line.who.clone(),
        (false, true) => format!("{}, whispering to {}", line.who, line.to.join(", ")),
        (false, false) => format!("{}, in a whisper", line.who),
    }
}

fn spoken(said: &TalkLine) -> UiChild {
    let class = match (said.to.is_empty(), said.narration) {
        (false, _) => "story-line story-whisper",
        (true, true) => "story-line story-narration",
        (true, false) => "story-line",
    };
    let words = roll_words(said).unwrap_or_else(|| said.text.clone());
    let parts = vec![line("story-who", heading(said)), line("story-words", words)];
    Box::new(el("div", parts).attr("class", class))
}

fn talk(ui: &UiState, view: &StoryView) -> Vec<UiChild> {
    let story = &ui.story;
    let showing = LINES + story.earlier;
    let hidden = view.talk.len().saturating_sub(showing);
    let mut out = Vec::new();
    if hidden > 0 {
        out.push(row(vec![button("Show earlier", false, |ui| {
            ui.story.earlier += LINES
        })]));
    } else if view.folded > 0 {
        out.push(line("map-help", "Older talk has been put away."));
    }
    if view.talk.is_empty() {
        out.push(line("map-help", "Nothing has been said yet."));
    }
    out.extend(view.talk[hidden..].iter().map(spoken));
    out.extend(results::listed(ui));
    if !view.acting {
        return out;
    }
    let speaking = view.cast.iter().filter(|member| member.speaks);
    let mut voices = vec![("Myself".to_owned(), Voice::Myself)];
    voices.extend(speaking.map(|m| (m.name.clone(), Voice::Character(m.body))));
    if view.gm {
        voices.push(("Narrator".into(), Voice::Narrator));
    }
    if voices.len() > 1 {
        out.push(line("map-head", "Speak as"));
        let choose = |(name, voice): (String, Voice)| {
            button(name, story.voice == voice, move |ui| ui.story.voice = voice)
        };
        out.push(row(voices.into_iter().map(choose).collect()));
    }
    if !view.companions.is_empty() {
        out.push(line("map-head", "Whisper to"));
        let choose = view.companions.iter().map(|companion| {
            let id = companion.participant;
            button(
                companion.name.clone(),
                story.whisper.contains(&id),
                move |ui| {
                    if !ui.story.whisper.remove(&id) {
                        ui.story.whisper.insert(id);
                    }
                },
            )
        });
        out.push(row(choose.collect()));
    }
    let hint = if story.whisper.is_empty() {
        "Everyone will hear this."
    } else {
        "Only the people chosen will see this."
    };
    out.push(line("map-help", hint));
    out.push(field("story:say", "Say something, or /roll 2d6+3"));
    out.push(row(vec![go("Say", UiState::story_say_line)]));
    out.push(field("story:dice", "Dice"));
    out.push(row(vec![go("Roll", UiState::story_roll)]));
    out
}

fn reach_note(reach: Reach) -> &'static str {
    match reach {
        Reach::Everyone => "",
        Reach::Gm => ", for the GM",
        Reach::Author => ", only for you",
    }
}

fn reaches(chosen: Reach, set: impl Fn(&mut UiState, Reach) + Copy + 'static) -> UiChild {
    let choose = |reach: Reach| button(reach.label(), chosen == reach, move |ui| set(ui, reach));
    row(Reach::ALL.into_iter().map(choose).collect())
}

fn listed(entry: &EntryView) -> UiChild {
    let id = entry.id;
    let label = format!(
        "{} · {}{}",
        entry.name,
        entry.kind.label(),
        reach_note(entry.reach)
    );
    Box::new(clickable(
        el("button", text(label.clone()))
            .attr("type", "button")
            .attr("class", "map-person story-entry")
            .attr("aria-label", label),
        move |ui: &mut UiState, _| ui.story_open(id),
    ))
}

fn index(ui: &UiState, view: &StoryView) -> Vec<UiChild> {
    let mut out = vec![field("story:search", "Search the journal")];
    if view.acting {
        out.push(row(vec![go("New entry", |ui| ui.story_draft_new(None))]));
    }
    let search = ui.fields.text("story:search");
    let found = ui.story.found(&search);
    if found.is_empty() {
        let none = if search.trim().is_empty() {
            "The journal is empty."
        } else {
            "Nothing found."
        };
        out.push(line("map-help", none));
    }
    out.extend(found.into_iter().map(listed));
    let unwritten = ui.story.unwritten();
    if view.acting && search.trim().is_empty() && !unwritten.is_empty() {
        out.push(line("map-head", "Not yet written about"));
        out.push(row(unwritten
            .into_iter()
            .map(|member| {
                let member = member.clone();
                button(format!("Write about {}", member.name), false, move |ui| {
                    ui.story_draft_new(Some(member.clone()));
                })
            })
            .collect()));
    }
    out
}

fn tie_row(tie: &Tie) -> UiChild {
    let (other, id) = (tie.other, tie.id);
    let words = if tie.outward {
        format!("{} {}", tie.words, tie.name)
    } else {
        format!("{}: {} this", tie.name, tie.words)
    };
    let label = format!("{words}{}", reach_note(tie.reach));
    let mut parts = vec![button(label, false, move |ui| ui.story_open(other))];
    if tie.editable {
        if tie.reach != Reach::Everyone {
            parts.push(button("Reveal link", false, move |ui| {
                ui.request_story(shared::REVEAL, shared::Target { id });
            }));
        }
        parts.push(button("Unlink", false, move |ui| {
            ui.request_story(shared::REMOVE, shared::Target { id });
        }));
    }
    row(parts)
}

fn linking(ui: &UiState, from: u64) -> Vec<UiChild> {
    let mut out = vec![line("map-head", "Add a link")];
    out.push(field(
        "story:link-words",
        "How are they linked? (sister of, owes a debt to)",
    ));
    out.push(field("story:link-find", "Link to"));
    let found = ui.story.found(&ui.fields.text("story:link-find"));
    let mut choices: Vec<&EntryView> = found.into_iter().filter(|e| e.id != from).collect();
    choices.sort_by_key(|entry| ui.story.tied != Some(entry.id));
    out.push(row(choices
        .into_iter()
        .take(MATCHES)
        .map(|entry| {
            let id = entry.id;
            button(entry.name.clone(), ui.story.tied == Some(id), move |ui| {
                ui.story.tied = Some(id);
            })
        })
        .collect()));
    out.push(reaches(ui.story.tie_reach, |ui, reach| {
        ui.story.tie_reach = reach
    }));
    out.push(row(vec![go("Link", UiState::story_tie)]));
    out
}

fn page_of(ui: &UiState, view: &StoryView, entry: &EntryView) -> Vec<UiChild> {
    let id = entry.id;
    let mut out = vec![row(vec![button("Back to the journal", false, |ui| {
        ui.story.open = None
    })])];
    out.push(line("map-title", entry.name.clone()));
    let about = format!(
        "{} written by {}{}",
        entry.kind.label(),
        entry.author,
        reach_note(entry.reach).replace("only for you", "kept to its writer")
    );
    out.push(line("map-person-sub", about));
    if !entry.tags.is_empty() {
        out.push(line("map-person-sub", entry.tags.join(", ")));
    }
    if !entry.text.is_empty() {
        out.push(line("story-words", entry.text.clone()));
    }
    if entry.kind == EntryKind::Place {
        let mut spot = Vec::new();
        if let Some(pin) = entry.pin {
            spot.push(button("Look there", false, move |ui| ui.story_look(pin)));
        }
        if entry.editable {
            spot.push(button("Pin to the middle of my view", false, move |ui| {
                ui.story_pin_here(id)
            }));
            if entry.pin.is_some() {
                spot.push(button("Unpin", false, move |ui| {
                    ui.request_story(shared::PIN, shared::Pinning { id, pin: None });
                }));
            }
        }
        out.push(row(spot));
    }
    let renames = view
        .cast
        .iter()
        .any(|m| Some(m.body) == entry.body && m.renames);
    if renames {
        out.push(field("story:rename", "Character name"));
        out.push(row(vec![button(
            "Rename everywhere",
            false,
            UiState::story_rename,
        )]));
    }
    if !entry.ties.is_empty() {
        out.push(line("map-head", "Links"));
        out.extend(entry.ties.iter().map(tie_row));
    }
    if !view.acting {
        return out;
    }
    if entry.editable {
        let mut tools = vec![button("Edit", false, move |ui| ui.story_draft_edit(id))];
        if entry.reach != Reach::Everyone {
            tools.push(go("Reveal to everyone", move |ui| {
                ui.request_story(shared::REVEAL, shared::Target { id });
            }));
        }
        let remove = if ui.story.removing {
            "Really remove it?"
        } else {
            "Remove"
        };
        tools.push(button(remove, ui.story.removing, UiState::story_remove));
        out.push(row(tools));
    }
    out.extend(linking(ui, id));
    out
}

fn form(draft: Draft) -> Vec<UiChild> {
    let title = if draft.id.is_some() {
        "Edit the entry"
    } else {
        "New entry"
    };
    let mut out = vec![line("map-title", title)];
    let kinds = EntryKind::ALL.into_iter().map(|kind| {
        button(kind.label(), draft.kind == kind, move |ui| {
            if let Some(draft) = &mut ui.story.draft {
                draft.kind = kind;
            }
        })
    });
    out.push(row(kinds.collect()));
    if draft.body.is_none() {
        out.push(field("story:name", "Name"));
    }
    let words = if draft.kind == EntryKind::Person {
        "Background"
    } else {
        "Text"
    };
    out.push(field("story:text", words));
    out.push(field("story:tags", "Tags, separated by commas"));
    out.push(line("map-head", "Who can read it"));
    out.push(reaches(draft.reach, |ui, reach| {
        if let Some(draft) = &mut ui.story.draft {
            draft.reach = reach;
        }
    }));
    out.push(row(vec![
        go("Save", UiState::story_save),
        button("Cancel", false, |ui| ui.story.draft = None),
    ]));
    out
}

pub(in crate::table_map::page) fn panel(ui: &UiState, _shown: Option<&Shown>) -> Vec<UiChild> {
    let story = &ui.story;
    let Some(view) = &story.view else {
        return vec![line("map-help", "The story is not ready yet.")];
    };
    let part = |label: &'static str, part: Part| {
        button(label, story.part == part, move |ui| ui.story.part = part)
    };
    let mut out = vec![row(vec![
        part("Talk", Part::Talk),
        part("Journal", Part::Journal),
    ])];
    match story.part {
        Part::Talk => out.extend(talk(ui, view)),
        Part::Journal => match (story.draft, story.open.and_then(|id| story.entry(id))) {
            (Some(draft), _) => out.extend(form(draft)),
            (None, Some(entry)) => out.extend(page_of(ui, view, entry)),
            (None, None) => out.extend(index(ui, view)),
        },
    }
    out
}
