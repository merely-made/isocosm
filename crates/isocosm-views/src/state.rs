use std::rc::Rc;

use cambium::TextInput;

mod drafts;
mod vtt;

pub use drafts::{
    DraftAlternative, DraftFactRow, DraftPane, DraftPublish, DraftReviewGroup, DraftsWindow,
};
pub use vtt::{VttActionRequest, VttActionView, VttCardValue, VttCardView, VttProjectionView};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetMode {
    Local,
    Remote,
}

pub struct UiState {
    pub(crate) founding: Option<Box<crate::world_editor::founding::Panel>>,
    pub world_request: Option<crate::world_editor::WorldRequest>,
    pub viewport: (f32, f32),
    pub status: String,
    pub net_mode: NetMode,
    pub appearance: Rc<crate::appearance::Library>,
    pub(crate) appearance_bakes: crate::appearance::Bakes,
    pub invited_table: bool,
    pub vtt_projections: Vec<VttProjectionView>,
    pub(crate) encounters: crate::table_map::fight::Encounters,
    pub(crate) pages: crate::table_map::page::panels::Pages,
    pub(crate) table_map: crate::table_map::TableMapUi,
    pub start: Option<crate::StartScreen>,
    pub fields: crate::Fields,
    pub story: crate::StoryUi,
    pub share: crate::ShareUi,
    pub files: crate::FilesUi,
    pub leave_requested: bool,
    pub drafts: DraftsWindow,
    pub vtt_selected_projection: String,
    pub inactive_start_name: TextInput,
    pub vtt_action_request: Option<VttActionRequest>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            founding: None,
            world_request: None,
            viewport: (0.0, 0.0),
            status: String::new(),
            net_mode: NetMode::Local,
            appearance: Rc::new(crate::appearance::Library::core()),
            appearance_bakes: Default::default(),
            invited_table: false,
            vtt_projections: Vec::new(),
            encounters: Default::default(),
            pages: Default::default(),
            table_map: Default::default(),
            start: None,
            fields: Default::default(),
            story: Default::default(),
            share: Default::default(),
            files: Default::default(),
            leave_requested: false,
            drafts: DraftsWindow::default(),
            vtt_selected_projection: String::new(),
            inactive_start_name: TextInput::default(),
            vtt_action_request: None,
        }
    }
}
