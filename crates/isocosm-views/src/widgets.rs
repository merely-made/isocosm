use cambium::{el, on_pointer, text, PointerEvent};

use crate::board::UiChild;
use crate::state::UiState;

pub(crate) fn overlay_panel(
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
