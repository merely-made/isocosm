// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

use cambium::{TextInput, caret_text_field, clickable, el, lens, text};
use isocosm_native::founding::{ArsRuleKind, ArsRuleOptions, target_label};
use crate::{board::UiChild, state::UiState};
use crate::state::native::TableFileAction;

pub(super) fn selection(ui: &UiState) -> Vec<UiChild> {
    let mut body: Vec<UiChild> = vec![Box::new(el("div", (
        clickable(el("span", text("Table only")).attr("class", "btn"),
            |ui: &mut UiState, _| ui.choose_native_world(false)),
        clickable(el("span", text("Native world")).attr("class", "btn"),
            |ui: &mut UiState, _| ui.choose_native_world(true)),
    )).attr("class", "btn-row"))];
    if !ui.native.enabled { return body; }
    body.push(Box::new(el("div", (text("World profile file "), lens(
        |field: &mut TextInput| caret_text_field(field, &[]),
        |ui: &mut UiState| &mut ui.native.profile_path,
    ))).attr("class", "sheet-row")));
    body.push(Box::new(el("div", (text("Site attachments file (optional override) "), lens(
        |field: &mut TextInput| caret_text_field(field, &[]),
        |ui: &mut UiState| &mut ui.native.attachment_path,
    ))).attr("class", "sheet-row")));
    body.push(Box::new(clickable(el("div", text("Preview world")).attr("class", "btn"),
        |ui: &mut UiState, _| ui.preview_native_world())));
    if let Some(selected) = &ui.native.selection {
        body.push(Box::new(el("div", text(format!("{}: {} sites, {} living members; {} site attachments",
            selected.setup.name, selected.setup.founding.sites, selected.setup.founding.population,
            selected.setup.attachments.len()))).attr("class", "side-line")));
        for site in &selected.sites {
            body.push(Box::new(el("div", text(site.clone())).attr("class", "side-line")));
        }
    }
    body
}

pub(super) fn edition_selection(ui: &UiState) -> Vec<UiChild> {
    if !ui.can_edit_inventory || ui.native.world.is_some() { return Vec::new(); }
    let chosen = ui.native.chosen_edition();
    let editions: Vec<UiChild> = isocosm_native::founding::editions().into_iter().map(|edition| {
        let class = if edition == chosen { "btn btn-active" } else { "btn" };
        Box::new(clickable(el("span", text(isocosm_native::founding::edition_label(edition))).attr("class", class),
            move |ui: &mut UiState, _| ui.choose_edition(edition))) as UiChild
    }).collect();
    let mut body: Vec<UiChild> = vec![Box::new(el("div", (text("Edition "),
        el("span", editions).attr("class", "btn-row"))).attr("class", "sheet-row"))];
    body.extend(supplement_picker(ui, &chosen));
    body.extend(rule_picker(ui));
    body
}

fn supplement_picker(ui: &UiState, chosen: &str) -> Vec<UiChild> {
    let mut body: Vec<UiChild> = Vec::new();
    let Ok(packs) = isocosm_campaign::bundled() else { return body; };
    let mut matching = packs.iter().filter(|pack| pack.edition().extends.as_deref() == Some(chosen)).peekable();
    if matching.peek().is_none() { return body; }
    let open = ui.native.supplements_open;
    let label = format!("{} supplements ({} selected)", if open { "Hide" } else { "Show" },
        ui.native.supplements.len());
    body.push(Box::new(clickable(el("div", text(label)).attr("class", "btn"),
        |ui: &mut UiState, _| ui.native.supplements_open = !ui.native.supplements_open)));
    if !open { return body; }
    for pack in matching {
        let id = pack.id();
        let selected = ui.native.supplements.contains(id);
        let class = if selected { "btn btn-active" } else { "btn" };
        let label = format!("{} {}", if selected { "Remove" } else { "Add" }, pack.manifest().name);
        body.push(Box::new(clickable(el("div", text(label)).attr("class", class),
            move |ui: &mut UiState, _| ui.toggle_supplement(id))));
    }
    body
}

fn book_name(id: &str) -> &str {
    let pack = id.split_once(':').map_or(id, |(pack, _)| pack);
    isocosm_campaign::bundled_pack(pack).map_or(pack, |book| book.manifest().name.as_str())
}

fn rule_picker(ui: &UiState) -> Vec<UiChild> {
    let options = match ui.native.rule_options() {
        Ok(options) => options,
        Err(error) => return vec![Box::new(el("div", text(error)).attr("class", "side-line"))],
    };
    if options.rules.is_empty() { return Vec::new(); }

    let selection = &ui.native.rule_choices;
    let open = ui.native.rules_open;
    let label = format!("{} optional rules ({} enabled)", if open { "Hide" } else { "Show" }, selection.enabled.len());
    let mut body: Vec<UiChild> = vec![Box::new(clickable(el("div", text(label)).attr("class", "btn"),
        |ui: &mut UiState, _| ui.native.rules_open = !ui.native.rules_open))];
    if open {
        for (id, rule) in &options.rules {
            let enabled = selection.enabled.contains(id);
            let class = if enabled { "btn btn-active" } else { "btn" };
            let verb = if enabled { "Disable" } else { "Enable" };
            let label = format!("{verb} {} · {}", rule.name, book_name(id));
            let detail = match rule.kind {
                ArsRuleKind::Manual => "GM applies at the table".to_owned(),
                ArsRuleKind::Amendment => format!("{} = {}", target_label(&rule.target), rule.value.expect("amendment value")),
            };
            let id = id.clone();
            body.push(Box::new(clickable(el("div", text(label)).attr("class", class),
                move |ui: &mut UiState, _| ui.toggle_optional_rule(&id))));
            body.push(Box::new(el("div", text(detail)).attr("class", "side-line")));
        }
    }
    body.extend(rule_conflicts(ui, &options));
    body
}

fn rule_conflicts(ui: &UiState, options: &ArsRuleOptions) -> Vec<UiChild> {
    let choices = &ui.native.rule_choices;
    let conflicts = match options.conflicts(&choices.enabled) {
        Ok(conflicts) => conflicts,
        Err(error) => return vec![Box::new(el("div", text(error)).attr("class", "side-line"))],
    };
    let mut body: Vec<UiChild> = Vec::new();
    for (target, contenders) in conflicts {
        let reconciliations: Vec<_> = options.matching_reconciliations(&target, &contenders).collect();
        let explicit = choices.resolutions.get(&target);
        let automatic = match reconciliations.as_slice() { [(id, _)] => Some(*id), _ => None };
        let selected = explicit.or(automatic);
        let status = if selected.is_some() { "Competing amendments resolved" } else { "Choose which amendment to use" };
        body.push(Box::new(el("div", text(format!("{} · {status}", target_label(&target)))).attr("class", "side-line")));
        for id in &contenders {
            let rule = &options.rules[id];
            let label = format!("Use {} ({}) · {}", rule.name, rule.value.expect("amendment value"), book_name(id));
            body.push(resolution_button(label, &target, Some(id), selected == Some(id)));
        }
        for (id, rule) in reconciliations {
            let label = format!("Use reconciliation {} ({}) · {}", rule.name, rule.value, book_name(id));
            body.push(resolution_button(label, &target, Some(id), selected == Some(id)));
        }
        if explicit.is_some() {
            let label = if automatic.is_some() { "Use the selected book's reconciliation" } else { "Clear resolution" };
            body.push(resolution_button(label.to_owned(), &target, None, false));
        }
    }
    body
}

fn resolution_button(label: String, target: &str, resolution: Option<&str>, selected: bool) -> UiChild {
    let class = if selected { "btn btn-active" } else { "btn" };
    let target = target.to_owned();
    let resolution = resolution.map(str::to_owned);
    Box::new(clickable(el("div", text(label)).attr("class", class), move |ui: &mut UiState, _|
        ui.choose_rule_resolution(&target, resolution.as_deref())))
}

/// Quick-start worlds (case 1023; Mark: "Picker + packs from disk"): each founds its world in one step.
pub(super) fn quickstarts(ui: &UiState) -> Vec<UiChild> {
    if !ui.can_edit_inventory || ui.native.world.is_some() || ui.native.quickstarts.is_empty() {
        return Vec::new();
    }
    let mut body: Vec<UiChild> = vec![Box::new(el("h3", text("Found a quick-start world")))];
    for (index, choice) in ui.native.quickstarts.iter().enumerate() {
        let label = format!("{} ({})", choice.name, choice.source);
        body.push(Box::new(clickable(el("div", text(label)).attr("class", "btn"),
            move |ui: &mut UiState, _| ui.request_quickstart(index))));
    }
    body
}

pub(crate) fn table_controls(ui: &UiState) -> Vec<UiChild> {
    let mut body: Vec<UiChild> = vec![Box::new(el("div", text(
        "Native table: explicitly admit characters/control, then bind tokens, authenticated peers and authored cells."
    )).attr("class", "side-line"))];
    body.push(Box::new(el("div", (text("Admission JSON file "), lens(
        |field: &mut TextInput| caret_text_field(field, &[]),
        |ui: &mut UiState| &mut ui.native.admission_path,
    ))).attr("class", "sheet-row")));
    body.push(Box::new(clickable(el("div", text("Admit native table input")).attr("class", "btn"),
        |ui: &mut UiState, _| ui.request_native_table_file(TableFileAction::Admit))));
    body.push(Box::new(el("div", (text("Binding JSON file "), lens(
        |field: &mut TextInput| caret_text_field(field, &[]),
        |ui: &mut UiState| &mut ui.native.binding_path,
    ))).attr("class", "sheet-row")));
    body.push(Box::new(clickable(el("div", text("Apply explicit table bindings")).attr("class", "btn"),
        |ui: &mut UiState, _| ui.request_native_table_file(TableFileAction::Bind))));
    body.push(Box::new(el("div", (text("Physical map JSON file "), lens(
        |field: &mut TextInput| caret_text_field(field, &[]),
        |ui: &mut UiState| &mut ui.native.physical_path,
    ))).attr("class", "sheet-row")));
    body.push(Box::new(el("div", (
        clickable(el("span", text("Quote supplied physical edit")).attr("class", "btn"),
            |ui: &mut UiState, _| ui.request_native_table_file(TableFileAction::QuotePhysical)),
        clickable(el("span", text("Apply supplied physical edit")).attr("class", "btn"),
            |ui: &mut UiState, _| ui.request_native_table_file(TableFileAction::ApplyPhysical)),
    )).attr("class", "btn-row")));
    if let Some((input, quote)) = &ui.native.physical_quote {
        body.push(Box::new(el("div", text(format!("Quoted physical edit {}", input.metadata.key)))
            .attr("class", "side-line")));
        body.push(Box::new(el("div", text(if quote.complete { "Physical quote is complete" }
            else { "Physical quote needs exact supplied quantities and debit choices" })).attr("class", "side-line")));
        for step in &quote.steps {
            body.push(Box::new(el("div", text(format!("Cell {}: terrain {}; supplied {}",
                step.index, step.terrain_before, step.supplied))).attr("class", "side-line")));
            for material in &step.materials {
                body.push(Box::new(el("div", text(format!("{}: {} cells, {} native units ({})",
                    material.material.key, material.cells, material.quantity, material.material.account)))
                    .attr("class", "side-line")));
            }
            for request in &step.debits.requests {
                body.push(Box::new(el("div", text(format!("Native debit: {request:?}"))).attr("class", "side-line")));
            }
        }
        if let Some(why) = &quote.refusal {
            body.push(Box::new(el("div", text(why.clone())).attr("class", "side-line")));
        }
    }
    body.push(Box::new(el("div", (text("Authoring export file "), lens(
        |field: &mut TextInput| caret_text_field(field, &[]),
        |ui: &mut UiState| &mut ui.native.export_path,
    ))).attr("class", "sheet-row")));
    body.push(Box::new(clickable(el("div", text("Export current native authoring context")).attr("class", "btn"),
        |ui: &mut UiState, _| ui.request_native_table_file(TableFileAction::Export))));
    if let Some(table) = &ui.native.table {
        body.push(Box::new(el("div", text(format!("Native host participant {}; {} peer bindings; {} board bindings",
            table.host_participant, table.peers.len(), table.boards.len()))).attr("class", "side-line")));
    }
    for endpoint in &ui.native.endpoints {
        let key: String = endpoint.iter().map(|byte| format!("{byte:02x}")).collect();
        body.push(Box::new(el("div", text(format!("Authenticated endpoint: {key}"))).attr("class", "side-line")));
    }
    body.extend(crate::native_items::controls(ui));
    body.extend(crate::native_composed_storylet::controls(ui));
    body.extend(crate::native_institutions::controls(ui));
    body.extend(crate::native_scene::controls(ui));
    body
}
