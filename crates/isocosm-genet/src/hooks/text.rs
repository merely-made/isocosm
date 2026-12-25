use cambium_genet_winit_host::FocusedTextSlot;
use genet_scripted_dom::NodeId;
use layout_dom_api::{LayoutDom as _, LocalName, Namespace};

use super::super::{Runner, UiState};

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Lane {
    Command,
    Whisper,
    Search,
    CharacterName,
    CharacterOwner,
    VttPayload,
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
        "cmd-line" => Lane::Command,
        "compose-line" => Lane::Whisper,
        "search-field" => Lane::Search,
        "character-name" => Lane::CharacterName,
        "character-owner" => Lane::CharacterOwner,
        "vtt-payload" => Lane::VttPayload,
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
    let (node, lane) = focused_lane(runner)?;
    Some(match lane {
        Lane::Command => FocusedTextSlot {
            node,
            get: Box::new(|ui: &UiState| &ui.command_draft),
            get_mut: Box::new(|ui: &mut UiState| &mut ui.command_draft),
        },
        Lane::Whisper => FocusedTextSlot {
            node,
            get: Box::new(|ui: &UiState| &ui.whisper_draft),
            get_mut: Box::new(|ui: &mut UiState| &mut ui.whisper_draft),
        },
        Lane::Search => FocusedTextSlot {
            node,
            get: Box::new(|ui: &UiState| &ui.compendium_search),
            get_mut: Box::new(|ui: &mut UiState| &mut ui.compendium_search),
        },
        Lane::CharacterName => FocusedTextSlot {
            node,
            get: Box::new(|ui: &UiState| &ui.character_name),
            get_mut: Box::new(|ui: &mut UiState| &mut ui.character_name),
        },
        Lane::CharacterOwner => FocusedTextSlot {
            node,
            get: Box::new(|ui: &UiState| &ui.character_owner),
            get_mut: Box::new(|ui: &mut UiState| &mut ui.character_owner),
        },
        Lane::VttPayload => FocusedTextSlot {
            node,
            get: Box::new(|ui: &UiState| &ui.vtt_action_payload),
            get_mut: Box::new(|ui: &mut UiState| &mut ui.vtt_action_payload),
        },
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
