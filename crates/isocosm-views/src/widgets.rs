use cambium::{el, on_pointer, text, PointerEvent};

use crate::board::UiChild;
use crate::state::UiState;

pub fn overlay_panel(
    panel_class: &'static str,
    title: String,
    actions: Vec<UiChild>,
    body: Vec<UiChild>,
) -> UiChild {
    let header = el::<_, UiState, ()>(
        "div",
        (
            el::<_, UiState, ()>("span", text(title)).attr("class", "overlay-title"),
            el::<_, UiState, ()>("div", actions).attr("class", "overlay-actions"),
        ),
    )
    .attr("class", "overlay-header");
    let mut kids: Vec<UiChild> = vec![Box::new(header)];
    kids.extend(body);
    Box::new(on_pointer(
        el::<_, UiState, ()>("div", kids).attr("class", panel_class),
        |_ui: &mut UiState, _event: PointerEvent| {},
    ))
}

pub fn record_card(name: &str, subtitle: &str, sections: Vec<UiChild>) -> UiChild {
    let mut kids: Vec<UiChild> = vec![Box::new(
        el::<_, UiState, ()>("div", text(name.to_owned())).attr("class", "entry-name"),
    )];
    if !subtitle.is_empty() {
        kids.push(Box::new(
            el::<_, UiState, ()>("div", text(subtitle.to_owned())).attr("class", "entry-sub"),
        ));
    }
    kids.extend(sections);
    Box::new(el::<_, UiState, ()>("div", kids))
}

pub fn stat_row(label: &str, value: impl Into<String>) -> UiChild {
    Box::new(
        el::<_, UiState, ()>(
            "div",
            (
                el("span", text(label.to_owned())).attr("class", "stat-label"),
                el("span", text(value.into())).attr("class", "stat-val"),
            ),
        )
        .attr("class", "stat-row"),
    )
}

pub fn stat_list(
    pairs: impl IntoIterator<Item = (String, String)>,
    container_class: &'static str,
) -> UiChild {
    let rows: Vec<UiChild> = pairs.into_iter().map(|(l, v)| stat_row(&l, v)).collect();
    Box::new(el::<_, UiState, ()>("div", rows).attr("class", container_class))
}
