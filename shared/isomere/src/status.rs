use crate::viewport::Child;
use cambium::{el, text};

pub const STATUS_LINE_CLASS: &str = "status-line";

pub const STATUS_LINES_CLASS: &str = "status-lines";

pub const HELP_CLASS: &str = "controls-help";

pub fn status_attrs(id: &str) -> Vec<(&'static str, String)> {
    vec![
        ("class", STATUS_LINE_CLASS.to_owned()),
        ("id", id.to_owned()),
        ("role", "status".to_owned()),
    ]
}

pub fn status_line<State, Action>(id: &str, words: impl Into<String>) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let mut line = el("p", text(words.into()));
    for (name, value) in status_attrs(id) {
        line = line.attr(name, value);
    }
    Box::new(line)
}

#[derive(Clone, Debug, Default)]
pub struct StatusPanel<'a> {
    pub title: Option<&'a str>,
    pub lines: Vec<String>,
    pub class: Option<&'a str>,
    pub lines_class: Option<&'a str>,
}

impl<'a> StatusPanel<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title: Some(title),
            ..Self::default()
        }
    }
}

pub fn status_panel<State, Action>(panel: &StatusPanel<'_>) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let lines: Vec<Child<State, Action>> = panel
        .lines
        .iter()
        .map(|line| Box::new(el("p", text(line.clone()))) as Child<State, Action>)
        .collect();
    let mut children: Vec<Child<State, Action>> = Vec::with_capacity(2);
    if let Some(title) = panel.title {
        children.push(Box::new(el("h2", text(title.to_owned()))));
    }
    children.push(Box::new(el("div", lines).attr(
        "class",
        panel.lines_class.unwrap_or(STATUS_LINES_CLASS).to_owned(),
    )));
    let section = el("section", children);
    Box::new(match panel.class {
        Some(class) => section.attr("class", class),
        None => section,
    })
}

pub struct Binding<'a, Press, Command> {
    pub keys: &'a str,
    pub action: &'a str,
    pub presses: Vec<(Press, Command)>,
}

impl<'a, Press, Command> Binding<'a, Press, Command> {
    pub fn one(keys: &'a str, action: &'a str, press: Press, command: Command) -> Self {
        Self {
            keys,
            action,
            presses: vec![(press, command)],
        }
    }

    pub fn group(keys: &'a str, action: &'a str, presses: Vec<(Press, Command)>) -> Self {
        Self {
            keys,
            action,
            presses,
        }
    }

    pub fn said(keys: &'a str, action: &'a str) -> Self {
        Self {
            keys,
            action,
            presses: Vec::new(),
        }
    }

    pub fn words(&self, infix: &str) -> String {
        format!("{}{infix}{}", self.keys, self.action)
    }
}

pub struct Keymap<'a, Press, Command> {
    pub bindings: Vec<Binding<'a, Press, Command>>,
    pub separator: &'a str,
    pub infix: &'a str,
}

impl<'a, Press, Command> Keymap<'a, Press, Command> {
    pub const SEPARATOR: &'static str = " · ";

    pub const INFIX: &'static str = " ";

    pub fn new(bindings: Vec<Binding<'a, Press, Command>>) -> Self {
        Self {
            bindings,
            separator: Self::SEPARATOR,
            infix: Self::INFIX,
        }
    }

    pub fn help(&self) -> String {
        self.help_where(|_| true)
    }

    pub fn help_where(&self, keep: impl Fn(&Binding<'a, Press, Command>) -> bool) -> String {
        self.bindings
            .iter()
            .filter(|binding| keep(binding))
            .map(|binding| binding.words(self.infix))
            .collect::<Vec<_>>()
            .join(self.separator)
    }

    pub fn command(&self, press: &Press) -> Option<&Command>
    where
        Press: PartialEq,
    {
        self.bindings
            .iter()
            .flat_map(|binding| binding.presses.iter())
            .find(|(claimed, _)| claimed == press)
            .map(|(_, command)| command)
    }

    pub fn presses(&self) -> impl Iterator<Item = &Press> {
        self.bindings
            .iter()
            .flat_map(|binding| binding.presses.iter())
            .map(|(press, _)| press)
    }
}

pub fn help_attrs(id: &str) -> Vec<(&'static str, String)> {
    vec![("class", HELP_CLASS.to_owned()), ("id", id.to_owned())]
}

pub fn help_line<State, Action>(id: &str, words: impl Into<String>) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let mut line = el("p", text(words.into()));
    for (name, value) in help_attrs(id) {
        line = line.attr(name, value);
    }
    Box::new(line)
}
