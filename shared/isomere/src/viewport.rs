use cambium::{
    AnyView, El, GenetCtx, GenetElement, OptionalAction, PointerEvent, custom_leaf, el, on_pointer,
    text,
};

pub type Child<State, Action> = Box<dyn AnyView<State, Action, GenetCtx, GenetElement>>;

pub const CARD_CLASS: &str = "scene-card";

pub const LEAF_CLASS: &str = "viewport";

pub const ERROR_CLASS: &str = "error-line";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewportCard<'a> {
    pub key: u64,
    pub size: (u32, u32),
    pub label: &'a str,
    pub class: Option<&'a str>,
    pub id: Option<&'a str>,
    pub description: Option<&'a str>,
    pub style: Option<&'a str>,
    pub card_class: Option<&'a str>,
}

impl<'a> ViewportCard<'a> {
    pub const fn new(key: u64, size: (u32, u32), label: &'a str) -> Self {
        Self {
            key,
            size,
            label,
            class: None,
            id: None,
            description: None,
            style: None,
            card_class: None,
        }
    }

    pub fn leaf_class(&self) -> &str {
        self.class.unwrap_or(LEAF_CLASS)
    }

    pub fn container_class(&self) -> &str {
        self.card_class.unwrap_or(CARD_CLASS)
    }

    pub fn leaf_attrs(&self) -> Vec<(&'static str, String)> {
        let (width, height) = self.size;
        let style = self.style.map_or_else(
            || format!("display:block;width:{width}px;height:{height}px"),
            str::to_owned,
        );
        let mut attrs = vec![("key", self.key.to_string()), ("style", style)];
        if let Some(id) = self.id {
            attrs.push(("id", id.to_owned()));
        }
        attrs.push(("class", self.leaf_class().to_owned()));
        attrs.push(("role", "img".to_owned()));
        attrs.push(("aria-label", self.label.to_owned()));
        if let Some(description) = self.description {
            attrs.push(("aria-description", description.to_owned()));
        }
        attrs
    }
}

pub fn viewport_leaf<State, Action>(card: &ViewportCard<'_>) -> El<(), State, Action>
where
    State: 'static,
    Action: 'static,
{
    let mut leaf = custom_leaf::<State, Action>(card.key, card.size.0, card.size.1);
    for (name, value) in card.leaf_attrs() {
        leaf = leaf.attr(name, value);
    }
    leaf
}

pub fn scene_card<State, Action>(
    class: Option<&str>,
    children: Vec<Child<State, Action>>,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    Box::new(el("div", children).attr("class", class.unwrap_or(CARD_CLASS)))
}

pub fn viewport_card<State, Action, F, OA>(
    card: &ViewportCard<'_>,
    overlay: Option<Child<State, Action>>,
    pointer: Option<F>,
) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
    OA: OptionalAction<Action>,
    F: Fn(&mut State, PointerEvent) -> OA + 'static,
{
    let leaf = viewport_leaf::<State, Action>(card);
    let leaf: Child<State, Action> = match pointer {
        Some(handler) => Box::new(on_pointer(leaf, handler)),
        None => Box::new(leaf),
    };
    let mut children: Vec<Child<State, Action>> = Vec::with_capacity(2);
    children.push(leaf);
    children.extend(overlay);
    scene_card(card.card_class, children)
}

pub fn error_attrs(id: &str) -> Vec<(&'static str, String)> {
    vec![
        ("class", ERROR_CLASS.to_owned()),
        ("id", id.to_owned()),
        ("role", "status".to_owned()),
    ]
}

pub fn error_line<State, Action>(id: &str, message: impl Into<String>) -> Child<State, Action>
where
    State: 'static,
    Action: 'static,
{
    let mut line = el("p", text(message.into()));
    for (name, value) in error_attrs(id) {
        line = line.attr(name, value);
    }
    Box::new(line)
}
