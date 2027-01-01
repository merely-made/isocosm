use cambium::{AnyView, GenetCtx, GenetElement, el};

use crate::state::UiState;

pub type UiChild = Box<dyn AnyView<UiState, (), GenetCtx, GenetElement>>;

pub fn app_root(ui: &UiState) -> UiChild {
    if ui.mere_waiting {
        return Box::new(el("p", "Opening campaigns…").attr("role", "status"));
    }
    if ui.mere_confirm {
        return Box::new(el("div", (
            el("p", "Switch campaign shelves? Unfinished campaign names will be discarded. Saved campaigns stay in their Mere."),
            cambium::button("Discard and open", |s: &mut UiState, _| s.mere_answer = Some(true)),
            cambium::button("Cancel", |s: &mut UiState, _| s.mere_answer = Some(false)),
        )).attr("class", "start"));
    }
    if ui.mere.visible() {
        return mere_places::view(&ui.mere, |s: &mut UiState, action| s.mere_action = Some(action));
    }
    if let Some(page) = crate::start::root(ui)
        .or_else(|| crate::table_map::page::join_screen(ui))
        .or_else(|| crate::table_map::page::root(ui))
    {
        return page;
    }
    let page: Vec<UiChild> = crate::vtt_page::overlay(ui).into_iter().collect();
    Box::new(el("div", page).attr("class", "app vtt-table"))
}
