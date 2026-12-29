use cambium::{TextInput, clickable, el, lens, text};
use serde_json::{Map, Value};

use crate::{UiChild, UiState, VttActionRequest, VttActionView};

#[cfg(test)]
mod tests;

const SEARCHED_FROM: usize = 9;
const LISTED: usize = 40;

pub(crate) const CSS: &str = r#"
.campaign-form { margin: 6px 0 8px; padding: 8px; border: 1px solid #3c8a5f; border-radius: 3px; background-color: #181d27; }
.campaign-choices { display: flex; flex-wrap: wrap; gap: 4px; margin: 2px 0 6px; }
.campaign-choice { font-size: 12px; color: #cfd3dd; background-color: #232734; border: 1px solid #343c52; border-radius: 3px; padding: 4px 8px; cursor: pointer; }
.campaign-choice-on { color: #fff; background-color: #31527a; border-color: #4d79ab; }
.campaign-long { align-items: flex-start; min-height: 84px; white-space: pre-wrap; }
.campaign-send { display: inline-block; background-color: #2c6e49; color: #eaffea; padding: 5px 12px; border-radius: 3px; cursor: pointer; font-size: 12px; margin-right: 6px; }
.campaign-fold { display: inline-block; font-size: 12px; color: #aeb8cf; padding: 4px 8px; border: 1px solid #343c52; border-radius: 3px; cursor: pointer; margin-top: 8px; }
.campaign-problem { color: #e8a46a; font-size: 12px; margin: 4px 0; }
"#;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FormKey {
    pub projection: String,
    pub card: String,
    pub action: String,
}

impl FormKey {
    pub(crate) fn field(&self, name: &str) -> String {
        format!("form:{}|{}|{}|{name}", self.projection, self.card, self.action)
    }

    fn search(&self, name: &str) -> String {
        format!("{}|search", self.field(name))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    Text { long: bool },
    Whole { least: Option<i64>, most: Option<i64> },
    Flag,
    Choice(Vec<(Value, String)>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Input {
    pub name: String,
    pub title: String,
    pub kind: Kind,
    pub required: bool,
    pub default: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Form {
    pub inputs: Vec<Input>,
    bare: bool,
}

fn input(name: &str, fallback: &str, required: bool, schema: &Value) -> Option<Input> {
    let title = schema["title"].as_str().map_or_else(
        || super::words::capital(&fallback.replace(['_', '-'], " ")),
        str::to_owned,
    );
    let kind = if let Some(offered) = schema["enum"].as_array() {
        let labels = schema["x-labels"].as_array();
        Kind::Choice(
            offered
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    let named = labels.and_then(|labels| labels.get(index)?.as_str());
                    let label = named.map_or_else(
                        || value.as_str().map_or_else(|| value.to_string(), str::to_owned),
                        str::to_owned,
                    );
                    (value.clone(), label)
                })
                .collect(),
        )
    } else {
        match schema["type"].as_str()? {
            "string" => Kind::Text { long: schema["x-long"].as_bool().unwrap_or(false) },
            "integer" => Kind::Whole {
                least: schema["minimum"].as_i64(),
                most: schema["maximum"].as_i64(),
            },
            "boolean" => Kind::Flag,
            _ => return None,
        }
    };
    let default = schema.get("default").filter(|value| !value.is_null()).map(|value| match &kind {
        Kind::Choice(_) => value.to_string(),
        Kind::Flag => if value.as_bool() == Some(true) { "yes".into() } else { String::new() },
        _ => value.as_str().map_or_else(|| value.to_string(), str::to_owned),
    });
    Some(Input { name: name.to_owned(), title, kind, required, default })
}

impl Form {
    pub(crate) fn read(schema: &str, label: &str) -> Option<Self> {
        let schema: Value = serde_json::from_str(schema).ok()?;
        let Some(properties) = schema["properties"].as_object() else {
            let single = matches!(schema["type"].as_str(), Some("string" | "integer" | "boolean"));
            let only = single.then(|| input("value", label, true, &schema))??;
            return Some(Self { inputs: vec![only], bare: true });
        };
        if properties.is_empty() {
            return None;
        }
        let required: Vec<&str> = schema["required"]
            .as_array()
            .map_or_else(Vec::new, |names| names.iter().filter_map(Value::as_str).collect());
        let ordered = schema["x-order"].as_array();
        let mut names: Vec<&str> = ordered.map_or_else(Vec::new, |names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .filter(|name| properties.contains_key(*name))
                .collect()
        });
        for name in properties.keys() {
            if !names.contains(&name.as_str()) {
                names.push(name);
            }
        }
        let inputs = names
            .into_iter()
            .map(|name| input(name, name, required.contains(&name), &properties[name]))
            .collect::<Option<Vec<_>>>()?;
        Some(Self { inputs, bare: false })
    }

    pub(crate) fn payload(&self, held: impl Fn(&str) -> String) -> Result<Vec<u8>, String> {
        let mut out = Map::new();
        for input in &self.inputs {
            let words = held(&input.name);
            let title = &input.title;
            let value = match &input.kind {
                Kind::Flag => Some(Value::Bool(words == "yes")),
                Kind::Text { long } => {
                    let words = if *long { words.trim_end() } else { words.trim() };
                    (!words.trim().is_empty()).then(|| Value::String(words.to_owned()))
                },
                Kind::Whole { least, most } => {
                    let words = words.trim();
                    if words.is_empty() {
                        None
                    } else {
                        let number: i64 = words
                            .parse()
                            .map_err(|_| format!("{title} must be a whole number."))?;
                        if let Some(least) = least.filter(|least| number < *least) {
                            return Err(format!("{title} must be at least {least}."));
                        }
                        if let Some(most) = most.filter(|most| number > *most) {
                            return Err(format!("{title} must be no more than {most}."));
                        }
                        Some(Value::from(number))
                    }
                },
                Kind::Choice(offered) => offered
                    .iter()
                    .find(|(value, _)| value.to_string() == words)
                    .map(|(value, _)| value.clone()),
            };
            match value {
                Some(value) => {
                    out.insert(input.name.clone(), value);
                },
                None if input.required => {
                    return Err(match input.kind {
                        Kind::Choice(_) => format!("Choose one for {title}."),
                        _ => format!("Fill in {title}."),
                    });
                },
                None => {},
            }
        }
        let sent = if self.bare {
            out.into_iter().next().map_or(Value::Null, |(_, value)| value)
        } else {
            Value::Object(out)
        };
        Ok(sent.to_string().into_bytes())
    }
}

impl UiState {
    fn advertised(&self, key: &FormKey) -> Option<(&VttActionView, (u64, u64))> {
        let view = self.vtt_projections.iter().find(|view| view.id == key.projection)?;
        let card = view.cards.iter().find(|card| card.id == key.card)?;
        let action = card.actions.iter().find(|action| action.id == key.action)?;
        Some((action, (view.epoch, view.revision)))
    }

    pub(crate) fn toggle_form(&mut self, key: FormKey) {
        self.pages.problem.clear();
        if self.pages.form.as_ref() == Some(&key) {
            self.pages.form = None;
            return;
        }
        let Some((action, _)) = self.advertised(&key) else { return };
        let Some(form) = Form::read(&action.payload_schema, &action.label) else { return };
        for input in &form.inputs {
            let slot = key.field(&input.name);
            let unfilled = self.fields.text(&slot).is_empty();
            if let Some(default) = input.default.as_ref().filter(|_| unfilled) {
                self.fields.set(&slot, default);
            }
        }
        self.pages.form = Some(key);
    }

    pub(crate) fn send_form(&mut self, key: &FormKey) {
        let Some((action, (epoch, revision))) = self.advertised(key) else {
            self.pages.problem = "That is no longer offered.".into();
            return;
        };
        let Some(form) = Form::read(&action.payload_schema, &action.label) else { return };
        match form.payload(|name| self.fields.text(&key.field(name))) {
            Ok(payload) => {
                self.pages.problem.clear();
                self.pages.form = None;
                self.vtt_action_request = Some(VttActionRequest {
                    projection: key.projection.clone(),
                    card: key.card.clone(),
                    action: key.action.clone(),
                    payload,
                    epoch,
                    revision,
                });
            },
            Err(problem) => self.pages.problem = problem,
        }
    }

    pub(crate) fn form_entered(&mut self, field: &str) {
        let Some(key) = self.pages.form.clone() else { return };
        let Some((action, _)) = self.advertised(&key) else { return };
        let Some(form) = Form::read(&action.payload_schema, &action.label) else { return };
        let long = form.inputs.iter().any(|input| {
            matches!(input.kind, Kind::Text { long: true }) && key.field(&input.name) == field
        });
        if long {
            self.fields.input_mut(field).insert_str("\n");
        } else if form.inputs.iter().any(|input| key.field(&input.name) == field) {
            self.send_form(&key);
        }
    }
}

fn chip(label: String, on: bool, press: impl Fn(&mut UiState) + 'static) -> UiChild {
    let class = if on { "campaign-choice campaign-choice-on" } else { "campaign-choice" };
    Box::new(clickable(
        el("button", text(label.clone()))
            .attr("type", "button")
            .attr("class", class)
            .attr("aria-pressed", if on { "true" } else { "false" })
            .attr("aria-label", label),
        move |ui: &mut UiState, _| press(ui),
    ))
}

fn title_of(words: String) -> UiChild {
    Box::new(el("div", text(words)).attr("class", "field-label"))
}

fn long_field(slot: String, label: String) -> UiChild {
    let held = slot.clone();
    let area = el(
        "div",
        lens(
            |field: &mut TextInput| cambium::textarea(field),
            move |ui: &mut UiState| ui.fields.input_mut(&held),
        ),
    )
    .attr("class", "field-box campaign-long")
    .attr("data-field", slot)
    .attr("aria-label", label.clone());
    Box::new(el("div", (title_of(label), area)).attr("class", "field"))
}

fn choices(ui: &UiState, key: &FormKey, input: &Input, offered: &[(Value, String)]) -> Vec<UiChild> {
    let slot = key.field(&input.name);
    let held = ui.fields.text(&slot);
    let mut out = vec![title_of(input.title.clone())];
    let searched = offered.len() >= SEARCHED_FROM;
    let wanted = if searched {
        out.push(crate::fields::field(key.search(&input.name), "Search"));
        ui.fields.text(&key.search(&input.name)).trim().to_lowercase()
    } else {
        String::new()
    };
    let matching: Vec<&(Value, String)> = offered
        .iter()
        .filter(|(value, label)| {
            value.to_string() == held || label.to_lowercase().contains(&wanted)
        })
        .collect();
    let hidden = matching.len().saturating_sub(LISTED);
    let chips: Vec<UiChild> = matching
        .iter()
        .enumerate()
        .filter(|(index, (value, _))| *index < LISTED || value.to_string() == held)
        .map(|(_, (value, label))| {
            let value = value.to_string();
            let on = value == held;
            let slot = slot.clone();
            let optional = !input.required;
            chip(label.clone(), on, move |ui| {
                let next = if on && optional { "" } else { value.as_str() };
                ui.fields.set(&slot, next);
            })
        })
        .collect();
    out.push(Box::new(el("div", chips).attr("class", "campaign-choices")));
    if matching.is_empty() {
        out.push(Box::new(el("div", text("Nothing matches.")).attr("class", "campaign-action-help")));
    }
    if hidden > 0 {
        let words = format!("{hidden} more. Search to narrow the list.");
        out.push(Box::new(el("div", text(words)).attr("class", "campaign-action-help")));
    }
    out
}

fn gather(out: &mut Vec<UiChild>, numbers: &mut Vec<UiChild>) {
    if !numbers.is_empty() {
        out.push(Box::new(
            el("div", std::mem::take(numbers)).attr("class", "form-numbers"),
        ));
    }
}

pub(super) fn draw(ui: &UiState, key: &FormKey, form: &Form, send: &str) -> UiChild {
    let mut out: Vec<UiChild> = Vec::new();
    let mut numbers: Vec<UiChild> = Vec::new();
    for input in &form.inputs {
        let slot = key.field(&input.name);
        if matches!(input.kind, Kind::Whole { .. }) {
            numbers.push(crate::fields::field(slot, input.title.clone()));
            continue;
        }
        gather(&mut out, &mut numbers);
        match &input.kind {
            Kind::Whole { .. } => {},
            Kind::Text { long: true } => out.push(long_field(slot, input.title.clone())),
            Kind::Text { long: false } => {
                out.push(crate::fields::field(slot, input.title.clone()));
            },
            Kind::Flag => {
                let on = ui.fields.text(&slot) == "yes";
                out.push(title_of(input.title.clone()));
                let pick = |label: &str, yes: bool| {
                    let slot = slot.clone();
                    chip(label.to_owned(), on == yes, move |ui| {
                        ui.fields.set(&slot, if yes { "yes" } else { "" });
                    })
                };
                let both = vec![pick("Yes", true), pick("No", false)];
                out.push(Box::new(el("div", both).attr("class", "campaign-choices")));
            },
            Kind::Choice(offered) => out.extend(choices(ui, key, input, offered)),
        }
    }
    gather(&mut out, &mut numbers);
    if !ui.pages.problem.is_empty() {
        out.push(Box::new(
            el("div", text(ui.pages.problem.clone()))
                .attr("class", "campaign-problem")
                .attr("role", "alert"),
        ));
    }
    let sent = key.clone();
    out.push(Box::new(clickable(
        el("button", text(send.to_owned()))
            .attr("type", "button")
            .attr("class", "campaign-send"),
        move |ui: &mut UiState, _| ui.send_form(&sent),
    )));
    let closed = key.clone();
    out.push(Box::new(clickable(
        el("button", text("Close"))
            .attr("type", "button")
            .attr("class", "campaign-choice"),
        move |ui: &mut UiState, _| ui.toggle_form(closed.clone()),
    )));
    Box::new(el("div", out).attr("class", "campaign-form"))
}
