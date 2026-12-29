use cambium::{AnyView, GenetCtx, GenetElement, el};

use crate::state::UiState;

pub type UiChild = Box<dyn AnyView<UiState, (), GenetCtx, GenetElement>>;

pub fn app_root(ui: &UiState) -> UiChild {
    if let Some(page) = crate::world_editor::root(ui)
        .or_else(|| crate::start::root(ui))
        .or_else(|| crate::table_map::page::join_screen(ui))
        .or_else(|| crate::table_map::page::root(ui))
    {
        return page;
    }
    let page: Vec<UiChild> = crate::table_map::page::panels::standalone(ui).into_iter().collect();
    Box::new(el("div", page).attr("class", "app"))
}
