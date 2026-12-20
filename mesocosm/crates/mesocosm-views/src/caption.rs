use cambium::{AnyView, GenetCtx, GenetElement, el, text};

pub type CaptionChild = Box<dyn AnyView<Caption, (), GenetCtx, GenetElement>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caption {
    pub label: String,
    pub note: String,
}

impl Caption {
    pub fn new(label: impl Into<String>, note: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            note: note.into(),
        }
    }
}

pub fn caption_root(state: &Caption) -> CaptionChild {
    let mut children: Vec<CaptionChild> = vec![Box::new(
        el::<_, Caption, ()>("div", text(state.label.clone())).attr("class", "caption-label"),
    )];
    if !state.note.is_empty() {
        children.push(Box::new(
            el::<_, Caption, ()>("div", text(state.note.clone())).attr("class", "caption-note"),
        ));
    }
    Box::new(el::<_, Caption, ()>("div", children).attr("class", "caption"))
}

pub fn caption_css() -> &'static str {
    r#"
.caption {
    padding: 8px 14px;
    background-color: #11161a;
    color: #dfe6dd;
    font-family: sans-serif;
    font-size: 15px;
}
.caption-label {
    color: #e6d9a8;
    font-size: 19px;
    font-weight: bold;
    margin-bottom: 3px;
}
.caption-note {
    color: #8fa08c;
    font-size: 13px;
}
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_caption_with_no_note_is_just_the_name() {
        assert_eq!(
            Caption::new("side", ""),
            Caption {
                label: "side".into(),
                note: String::new(),
            }
        );
        assert_eq!(Caption::new("side", "the control").note, "the control");
    }
}
