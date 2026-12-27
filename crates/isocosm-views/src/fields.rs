use std::collections::BTreeMap;

use cambium::{TextInput, caret_text_field, el, lens, text};

use crate::{UiChild, UiState};

pub(crate) const CSS: &str = r#"
.field { margin: 6px 0; }
.form-numbers { display: flex; flex-wrap: wrap; gap: 0 8px; }
.form-numbers .field { flex: 1 1 88px; min-width: 88px; }
.field-label { font-size: 11px; color: #8a90a0; margin-bottom: 2px; }
.field-box { display: flex; align-items: center; min-height: 28px; padding: 4px 8px; background-color: #232734; border: 1px solid #343c52; border-radius: 3px; }
.field-box [role="textbox"] { flex: 1; color: #e8ebf2; background-color: transparent; border: 0; font-size: 13px; }
"#;

#[derive(Default)]
pub struct Fields {
    held: BTreeMap<String, TextInput>,
    blank: TextInput,
}

impl Fields {
    pub fn text(&self, key: &str) -> String {
        self.input(key).text().to_owned()
    }

    pub fn set(&mut self, key: &str, words: &str) {
        self.held.insert(key.to_owned(), TextInput::new(words));
    }

    pub fn take(&mut self, key: &str) -> String {
        self.held.remove(key).map_or_else(String::new, |field| field.text().to_owned())
    }

    pub fn clear(&mut self, prefix: &str) {
        self.held.retain(|key, _| !key.starts_with(prefix));
    }

    pub fn input(&self, key: &str) -> &TextInput {
        self.held.get(key).unwrap_or(&self.blank)
    }

    pub fn input_mut(&mut self, key: &str) -> &mut TextInput {
        self.held.entry(key.to_owned()).or_default()
    }
}

pub(crate) fn field(key: impl Into<String>, label: impl Into<String>) -> UiChild {
    let (key, label) = (key.into(), label.into());
    let slot = key.clone();
    let input = el(
        "div",
        lens(
            |field: &mut TextInput| caret_text_field(field, &[]),
            move |ui: &mut UiState| ui.fields.input_mut(&slot),
        ),
    )
    .attr("class", "field-box")
    .attr("data-field", key)
    .attr("aria-label", label.clone());
    let name = el("div", text(label)).attr("class", "field-label");
    Box::new(el("div", (name, input)).attr("class", "field"))
}

impl UiState {
    pub fn field_entered(&mut self, key: &str) {
        match key.split_once(':').map_or(key, |(panel, _)| panel) {
            "region" if key == "region:address" => self.find_region(),
            "story" => self.story_entered(key),
            "share" => self.share_entered(key),
            "form" => self.form_entered(key),
            "start" => self.rename_campaign(),
            _ => {},
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_keeps_its_words_until_its_panel_clears() {
        let mut fields = Fields::default();
        assert_eq!(fields.text("story:note"), "");
        fields.set("story:note", "The mill burned.");
        fields.set("share:name", "Ada");
        assert_eq!(fields.text("story:note"), "The mill burned.");
        fields.clear("story:");
        assert_eq!((fields.text("story:note").as_str(), fields.take("share:name").as_str()), ("", "Ada"));
        assert_eq!(fields.text("share:name"), "");
    }
}
