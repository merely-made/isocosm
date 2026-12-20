use crate::viewport::Child;
use cambium::{el, text};

pub const JOURNAL_CLASS: &str = "journal";

pub const ROW_CLASS: &str = "journal-row";

pub const SELECTED_CLASS: &str = "journal-row-on";

pub const HEADLINE_CLASS: &str = "journal-headline";

pub const FOUNDING_CLASS: &str = "journal-founding";

pub const LIVE_CLASS: &str = "journal-live";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JournalClasses<'a> {
    pub journal: Option<&'a str>,
    pub row: Option<&'a str>,
    pub selected: Option<&'a str>,
    pub headline: Option<&'a str>,
    pub founding: Option<&'a str>,
    pub live: Option<&'a str>,
}

impl<'a> JournalClasses<'a> {
    pub const SHARED: Self = Self {
        journal: None,
        row: None,
        selected: None,
        headline: None,
        founding: None,
        live: None,
    };

    fn journal_class(&self) -> &'a str {
        self.journal.unwrap_or(JOURNAL_CLASS)
    }

    fn row_class(&self) -> &'a str {
        self.row.unwrap_or(ROW_CLASS)
    }

    fn selected_class(&self) -> &'a str {
        self.selected.unwrap_or(SELECTED_CLASS)
    }

    fn headline_class(&self) -> &'a str {
        self.headline.unwrap_or(HEADLINE_CLASS)
    }

    fn founding_class(&self) -> &'a str {
        self.founding.unwrap_or(FOUNDING_CLASS)
    }

    fn live_class(&self) -> &'a str {
        self.live.unwrap_or(LIVE_CLASS)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JournalRow {
    pub headline: String,
    pub mark: Option<String>,
    pub founding: String,
    pub live: Option<String>,
    pub selected: bool,
}

impl JournalRow {
    pub fn new(headline: impl Into<String>, founding: impl Into<String>) -> Self {
        Self {
            headline: headline.into(),
            mark: None,
            founding: founding.into(),
            live: None,
            selected: false,
        }
    }

    #[must_use]
    pub fn marked(mut self, mark: impl Into<String>) -> Self {
        self.mark = Some(mark.into());
        self
    }

    pub fn headline_text(&self) -> String {
        match &self.mark {
            Some(mark) => format!("{}  {mark}", self.headline),
            None => self.headline.clone(),
        }
    }

    pub fn lines<'a>(&self, classes: &JournalClasses<'a>) -> Vec<(&'a str, String)> {
        let mut lines = vec![
            (classes.headline_class(), self.headline_text()),
            (classes.founding_class(), self.founding.clone()),
        ];
        if let Some(live) = &self.live {
            lines.push((classes.live_class(), live.clone()));
        }
        lines
    }

    pub fn class(&self, classes: &JournalClasses<'_>) -> String {
        if self.selected {
            format!("{} {}", classes.row_class(), classes.selected_class())
        } else {
            classes.row_class().to_owned()
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct JournalModel<'a> {
    pub title: Option<&'a str>,
    pub summary: Option<(&'a str, String)>,
    pub rows: Vec<JournalRow>,
    pub note: Option<&'a str>,
    pub class: Option<&'a str>,
    pub classes: JournalClasses<'a>,
}

impl<'a> JournalModel<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title: Some(title),
            ..Self::default()
        }
    }
}

pub fn journal_row<State, Action>(
    row: &JournalRow,
    classes: &JournalClasses<'_>,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let lines: Vec<Child<State, Action>> = row
        .lines(classes)
        .into_iter()
        .map(|(class, words)| {
            Box::new(el("div", text(words)).attr("class", class)) as Child<State, Action>
        })
        .collect();
    Box::new(el("div", lines).attr("class", row.class(classes)))
}

pub fn journal_rows<State, Action>(
    rows: &[JournalRow],
    note: Option<&str>,
    classes: &JournalClasses<'_>,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let children: Vec<Child<State, Action>> = if rows.is_empty() {
        note.into_iter()
            .map(|note| Box::new(el("p", text(note.to_owned()))) as Child<State, Action>)
            .collect()
    } else {
        rows.iter().map(|row| journal_row(row, classes)).collect()
    };
    Box::new(el("div", children).attr("class", classes.journal_class()))
}

pub fn journal<State, Action>(model: &JournalModel<'_>) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let mut children: Vec<Child<State, Action>> = Vec::with_capacity(3);
    if let Some(title) = model.title {
        children.push(Box::new(el("h2", text(title.to_owned()))));
    }
    if let Some((id, words)) = &model.summary {
        children.push(crate::status::status_line(id, words.clone()));
    }
    children.push(journal_rows(&model.rows, model.note, &model.classes));
    let panel = el("aside", children);
    Box::new(match model.class {
        Some(class) => panel.attr("class", class),
        None => panel,
    })
}
