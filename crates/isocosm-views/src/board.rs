use cambium::{AnyView, GenetCtx, GenetElement, el};

use crate::state::UiState;

pub type UiChild = Box<dyn AnyView<UiState, (), GenetCtx, GenetElement>>;

pub fn board_root(ui: &UiState) -> UiChild {
    if let Some(page) = crate::start::root(ui)
        .or_else(|| crate::table_map::page::join_screen(ui))
        .or_else(|| crate::table_map::page::root(ui))
    {
        return page;
    }
    let page: Vec<UiChild> = crate::vtt_page::overlay(ui).into_iter().collect();
    Box::new(el("div", page).attr("class", "app vtt-family"))
}
