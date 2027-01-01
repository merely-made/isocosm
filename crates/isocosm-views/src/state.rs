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
    pub viewport: (f32, f32),
    pub status: String,
    pub net_mode: NetMode,
    pub appearance: Rc<crate::appearance::Library>,
    pub(crate) appearance_bakes: crate::appearance::Bakes,
    pub invited_table: bool,
    pub vtt_projections: Vec<VttProjectionView>,
    pub(crate) encounters: crate::encounter::Encounters,
    pub(crate) pages: crate::vtt_page::Pages,
    pub(crate) table_map: crate::table_map::TableMapUi,
    pub start: Option<crate::StartScreen>,
    pub mere: mere_places::Model,
    pub request_mere: bool,
    pub mere_action: Option<mere_places::Action>,
    pub mere_waiting: bool,
    pub mere_confirm: bool,
    pub mere_answer: Option<bool>,
    pub fields: crate::Fields,
    pub story: crate::StoryUi,
    pub share: crate::ShareUi,
    pub files: crate::FilesUi,
    pub leave_requested: bool,
    pub drafts: DraftsWindow,
    pub vtt_selected_projection: String,
    pub vtt_action_payload: TextInput,
    pub vtt_action_request: Option<VttActionRequest>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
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
            mere: Default::default(),
            request_mere: false,
            mere_action: None,
            mere_waiting: false,
            mere_confirm: false,
            mere_answer: None,
            fields: Default::default(),
            story: Default::default(),
            share: Default::default(),
            files: Default::default(),
            leave_requested: false,
            drafts: DraftsWindow::default(),
            vtt_selected_projection: String::new(),
            vtt_action_payload: TextInput::default(),
            vtt_action_request: None,
        }
    }
}
