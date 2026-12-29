use cambium::{clickable, el, text};

use crate::{
    board::UiChild,
    state::{DraftPane, UiState},
};

pub(super) fn tab(selected: bool) -> UiChild {
    let class = if selected {
        "campaign-tab campaign-tab-selected"
    } else {
        "campaign-tab"
    };
    Box::new(clickable(
        el("button", text("Drafts")).attr("type", "button").attr("class", class),
        |ui: &mut UiState, _| {
            ui.drafts.open = ui.drafts.pane.is_some();
        },
    ))
}

pub(super) fn review(ui: &UiState, pane: &DraftPane) -> Vec<UiChild> {
    let mut rows = vec![line(&format!("Scope: {}", pane.scope))];
    if let Some(revision) = pane.publish_revision {
        rows.push(line(&format!("Reviewing table revision {revision}")));
    }
    for fact in &pane.facts {
        let label = if fact.published {
            format!("Published fact: {}", fact.kind)
        } else {
            fact.kind.clone()
        };
        let mut body = vec![line(&fact.text)];
        if pane.publish_revision.is_some() && !fact.published {
            let id = fact.id;
            let label = if ui.drafts.fact_is_selected(id) {
                "Remove from selection"
            } else {
                "Select fact"
            };
            body.push(Box::new(clickable(
                el("button", text(label)).attr("type", "button").attr("class", "campaign-action"),
                move |ui: &mut UiState, _| ui.drafts.toggle_fact(id),
            )));
        }
        rows.push(card(label, body));
    }
    for group in &pane.groups {
        let mut body = Vec::new();
        if let Some(accepted) = &group.accepted {
            body.push(line(&format!("Published choice: {accepted}")));
        }
        if group.alternatives.len() > 1 {
            body.push(line("Competing drafts"));
        }
        for alternative in &group.alternatives {
            body.push(line(&alternative.label));
            if pane.publish_revision.is_some() {
                let id = alternative.id;
                let group_id = group.id;
                let label = if ui.drafts.choice_is_selected(group_id, id) {
                    "Remove from selection"
                } else {
                    "Choose this draft"
                };
                body.push(Box::new(clickable(
                    el("button", text(label)).attr("type", "button").attr("class", "campaign-action"),
                    move |ui: &mut UiState, _| ui.drafts.choose(group_id, id),
                )));
            }
        }
        rows.push(card(group.title.clone(), body));
    }
    if pane.facts.is_empty() && pane.groups.is_empty() {
        rows.push(line("There are no drafts in this scope."));
    }
    if pane.publish_revision.is_some() && ui.drafts.has_selection() {
        rows.push(Box::new(clickable(
            el("button", text("Publish selected"))
                .attr("type", "button")
                .attr("class", "campaign-action"),
            |ui: &mut UiState, _| ui.drafts.request_publish(),
        )));
    }
    rows.push(Box::new(
        el("div", text(ui.status.clone())).attr("class", "campaign-status"),
    ));
    rows
}

fn line(value: &str) -> UiChild {
    Box::new(el("div", text(value.to_owned())).attr("class", "campaign-value"))
}

fn card(label: String, body: Vec<UiChild>) -> UiChild {
    Box::new(
        el(
            "div",
            (el("div", text(label)).attr("class", "campaign-card-title"), body),
        )
        .attr("class", "campaign-card"),
    )
}
