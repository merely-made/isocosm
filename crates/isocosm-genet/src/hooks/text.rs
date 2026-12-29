use cambium_genet_winit_host::FocusedTextSlot;
use genet_scripted_dom::NodeId;
use layout_dom_api::{LayoutDom as _, LocalName, Namespace};

use super::super::{Runner, UiState};

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Lane {
    MapName,
    StartName,
    Field(String),
}

pub(super) fn focused_lane(runner: &Runner) -> Option<(NodeId, Lane)> {
    let node = runner.focus()?;
    let dom = runner.dom();
    let dom = dom.borrow();
    dom.attribute(node, &Namespace::from(""), &LocalName::from("data-cambium-text-value"))?;
    let parent = dom.parent(node)?;
    let lane = match dom.attribute(parent, &Namespace::from(""), &LocalName::from("class"))? {
        "map-name-field" => Lane::MapName,
        "start-name" => Lane::StartName,
        "field-box" => {
            let key = dom.attribute(parent, &Namespace::from(""), &LocalName::from("data-field"))?;
            Lane::Field(key.to_owned())
        },
        _ => return None,
    };
    Some((node, lane))
}

pub(crate) fn focused_text(runner: &Runner) -> Option<FocusedTextSlot<UiState>> {
    if runner.state().editing_world() {
        let node = runner.focus()?;
        let dom = runner.dom();
        let dom = dom.borrow();
        let key = dom.attribute(dom.parent(node)?, &Namespace::from(""), &LocalName::from("class"))?;
        let (get, get_mut) = isocosm_views::world_editor::field_access(key)?;
        return Some(FocusedTextSlot { node, get: Box::new(get), get_mut: Box::new(get_mut) });
    }
    let (node, lane) = focused_lane(runner)?;
    Some(match lane {
        Lane::MapName => FocusedTextSlot {
            node,
            get: Box::new(UiState::table_map_name),
            get_mut: Box::new(UiState::table_map_name_mut),
        },
        Lane::StartName => FocusedTextSlot {
            node,
            get: Box::new(UiState::start_name),
            get_mut: Box::new(UiState::start_name_mut),
        },
        Lane::Field(key) => {
            let slot = key.clone();
            FocusedTextSlot {
                node,
                get: Box::new(move |ui: &UiState| ui.fields.input(&key)),
                get_mut: Box::new(move |ui: &mut UiState| ui.fields.input_mut(&slot)),
            }
        },
    })
}
