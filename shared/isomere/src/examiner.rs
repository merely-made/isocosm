use std::rc::Rc;

use cambium::{OptionalAction, clickable, el, focusable, text};

use crate::viewport::Child;

pub const PARTS_CLASS: &str = "parts";

pub const PART_CLASS: &str = "part";

pub const READING_CLASS: &str = "reading";

pub const FIELD_CLASS: &str = "field";

pub const FIELD_NAME_CLASS: &str = "field-name";

pub const FIELD_VALUE_CLASS: &str = "field-value";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExaminerRow<'a> {
    pub id: u64,
    pub label: String,
    pub state_class: Option<&'a str>,
    pub selected: bool,
    pub disabled: bool,
}

impl<'a> ExaminerRow<'a> {
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            state_class: None,
            selected: false,
            disabled: false,
        }
    }

    pub fn class(&self) -> String {
        match (self.state_class, self.selected) {
            (Some(state), _) => format!("{PART_CLASS} {state}"),
            (None, true) => format!("{PART_CLASS} selected"),
            (None, false) => PART_CLASS.to_owned(),
        }
    }

    pub fn button_attrs(&self) -> Vec<(&'static str, String)> {
        let mut attrs = vec![
            ("class", self.class()),
            ("aria-label", self.label.clone()),
            ("aria-pressed", self.selected.to_string()),
        ];
        if self.disabled {
            attrs.push(("aria-disabled", "true".to_owned()));
        }
        attrs
    }
}

pub struct ExaminerModel<'a, State, Action> {
    pub title: &'a str,
    pub rows: Vec<ExaminerRow<'a>>,
    pub readings: Vec<(String, String)>,
    pub schematic: Option<Child<State, Action>>,
    pub class: Option<&'a str>,
    pub note: Option<&'a str>,
}

impl<'a, State, Action> ExaminerModel<'a, State, Action> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            rows: Vec::new(),
            readings: Vec::new(),
            schematic: None,
            class: None,
            note: None,
        }
    }
}

fn chip<State, Action, F, OA>(row: &ExaminerRow<'_>, on_select: Rc<F>) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
    OA: OptionalAction<Action>,
    F: Fn(&mut State, u64) -> OA + 'static,
{
    let id = row.id;
    let mut button = el("button", text(row.label.clone()));
    for (name, value) in row.button_attrs() {
        button = button.attr(name, value);
    }
    if row.disabled {
        return Box::new(button);
    }
    Box::new(focusable(clickable(button, move |state: &mut State, _| {
        on_select(state, id)
    })))
}

pub fn field_cells(name: &str, value: &str) -> [(&'static str, String); 3] {
    [
        (FIELD_CLASS, String::new()),
        (FIELD_NAME_CLASS, name.to_owned()),
        (FIELD_VALUE_CLASS, value.to_owned()),
    ]
}

pub fn field<State, Action>(name: &str, value: &str) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let [(block, _), (name_class, name), (value_class, value)] = field_cells(name, value);
    Box::new(
        el(
            "div",
            (
                el("div", text(name)).attr("class", name_class),
                el("div", text(value)).attr("class", value_class),
            ),
        )
        .attr("class", block),
    )
}

pub fn parts_palette<State, Action, F, OA>(
    rows: &[ExaminerRow<'_>],
    on_select: F,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
    OA: OptionalAction<Action>,
    F: Fn(&mut State, u64) -> OA + 'static,
{
    let on_select = Rc::new(on_select);
    let chips: Vec<Child<State, Action>> = rows
        .iter()
        .map(|row| chip(row, Rc::clone(&on_select)))
        .collect();
    Box::new(el("div", chips).attr("class", PARTS_CLASS))
}

pub fn reading_column<State, Action>(
    readings: &[(String, String)],
    note: Option<&str>,
    schematic: Option<Child<State, Action>>,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let mut children: Vec<Child<State, Action>> = readings
        .iter()
        .map(|(name, value)| field(name, value))
        .collect();
    if let Some(note) = note {
        children.push(Box::new(el("p", text(note.to_owned()))));
    }
    children.extend(schematic);
    Box::new(el("div", children).attr("class", READING_CLASS))
}

pub fn examiner<State, Action, F, OA>(
    model: ExaminerModel<'_, State, Action>,
    on_select: F,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
    OA: OptionalAction<Action>,
    F: Fn(&mut State, u64) -> OA + 'static,
{
    let ExaminerModel {
        title,
        rows,
        readings,
        schematic,
        class,
        note,
    } = model;
    let children: Vec<Child<State, Action>> = vec![
        Box::new(el("h2", text(title.to_owned()))),
        parts_palette(&rows, on_select),
        reading_column(&readings, note, schematic),
    ];
    let panel = el("aside", children);
    Box::new(match class {
        Some(class) => panel.attr("class", class),
        None => panel,
    })
}
