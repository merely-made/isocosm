use super::UiState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VttProjectionView {
    pub id: String,
    pub label: String,
    pub epoch: u64,
    pub revision: u64,
    pub cards: Vec<VttCardView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VttCardValue {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VttCardView {
    pub id: String,
    pub title: String,
    pub values: Vec<VttCardValue>,
    pub badges: Vec<String>,
    pub actions: Vec<VttActionView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VttActionView {
    pub id: String,
    pub label: String,
    pub explanation: String,
    pub payload_schema: String,
}

impl VttActionView {
    pub fn requires_payload(&self) -> bool {
        self.payload_schema.trim() != r#"{"type":"null"}"#
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VttActionRequest {
    pub projection: String,
    pub card: String,
    pub action: String,
    pub payload: Vec<u8>,
    pub epoch: u64,
    pub revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableBoard {
    pub places: Vec<(String, String)>,
    pub time: String,
}

impl UiState {
    pub fn save_name(&self) -> String {
        let lifted = self.native.table.as_ref().is_some_and(|table| table.boards.iter().any(|board| board.lifted.is_some()));
        self.native.world.as_ref().filter(|_| lifted).and_then(|world| world.name().ok())
            .unwrap_or_else(|| self.map.name.clone())
    }

    pub fn shows_table_board(&self) -> bool {
        self.table_board.is_some() && !self.table_pages
    }

    pub fn set_table_board(&mut self, table: isonetry::NativeTable, maps: Vec<isocosm_campaign::CampaignMap>, home: &str, time: String) {
        for map in maps { self.campaign_maps.insert(map.id.clone(), map); }
        let places: Vec<(String, String)> = table.boards.iter().filter(|board| board.lifted.is_some())
            .filter_map(|board| Some((board.map.clone(), self.campaign_maps.get(&board.map)?.document.name.clone())))
            .collect();
        self.native.table = Some(table);
        let first = self.table_board.is_none();
        self.table_board = Some(TableBoard { places, time });
        let held = self.active_map.clone().filter(|id| self.is_table_place(id));
        self.show_place(held.as_deref().unwrap_or(home));
        if first {
            self.mode = super::EditMode::Play;
            self.sync_selection_rows();
        }
    }

    fn is_table_place(&self, id: &str) -> bool {
        self.table_board.as_ref().is_some_and(|board| board.places.iter().any(|(place, _)| place == id))
    }

    pub fn open_place(&mut self, id: &str) {
        if self.is_table_place(id) && self.active_map.as_deref() != Some(id) {
            self.selected_token = None;
            self.selected = None;
            self.show_place(id);
        }
    }

    fn show_place(&mut self, id: &str) {
        let Some(place) = self.campaign_maps.get(id) else { return };
        let moved = self.active_map.as_deref() != Some(id);
        self.map = place.document.clone();
        self.active_map = Some(id.to_owned());
        self.turns = isocosm_core::TurnList::new();
        if self.selected_token.is_some_and(|token| self.map.token(token).is_none()) { self.selected_token = None; }
        self.recompute_fog();
        self.recompute_reach();
        if moved { self.centre_board(); }
    }

    pub fn centre_board(&mut self) {
        let centre = (self.map.ground.width() as i32 / 2, self.map.ground.height() as i32 / 2);
        let (x, y) = self.geo.tile_to_screen(centre, 0);
        self.camera = (self.viewport.0 / 2.0 - x, self.viewport.1 / 2.0 - y);
    }
    pub fn set_vtt_projections(&mut self, projections: Vec<VttProjectionView>) {
        self.refresh_encounters(&projections);
        self.refresh_table_map(&projections);
        self.refresh_story(&projections);
        if !projections
            .iter()
            .any(|view| view.id == self.vtt_selected_projection)
        {
            self.vtt_selected_projection = projections
                .first()
                .map_or_else(String::new, |view| view.id.clone());
        }
        if projections.is_empty() {
            self.fields.clear("form:");
            self.pages = Default::default();
        }
        self.vtt_projections = projections;
        self.vtt_action_request = None;
        self.page_followed();
    }

    pub fn select_vtt_projection(&mut self, id: &str) {
        if self.vtt_projections.iter().any(|view| view.id == id) {
            self.drafts.open = false;
            if self.vtt_selected_projection != id {
                self.vtt_action_request = None;
            }
            self.vtt_selected_projection = id.to_owned();
        }
    }

    pub fn take_vtt_action_request(&mut self) -> Option<VttActionRequest> {
        self.vtt_action_request.take()
    }

    pub(crate) fn request_vtt_action(
        &mut self,
        projection: &str,
        card: &str,
        action: &str,
        cut: (u64, u64),
    ) {
        if std::env::var_os("ISOCOSM_VTT_ACTION_TRACE").is_some() {
            let current = self
                .vtt_projections
                .iter()
                .find(|v| v.id == projection)
                .map(|v| (v.epoch, v.revision));
            eprintln!(
                "[vtt-input] action={action} cut={cut:?} current={current:?} selected={}",
                projection == self.vtt_selected_projection,
            );
        }
        if projection == self.vtt_selected_projection {
            self.press_vtt_action(projection, card, action, cut);
        }
    }

    pub(crate) fn press_vtt_action(
        &mut self,
        projection: &str,
        card: &str,
        action: &str,
        cut: (u64, u64),
    ) {
        let view = self
            .vtt_projections
            .iter()
            .find(|view| view.id == projection && (view.epoch, view.revision) == cut);
        let action_view = view.and_then(|view| {
            view.cards
                .iter()
                .find(|item| item.id == card)
                .and_then(|item| item.actions.iter().find(|candidate| candidate.id == action))
        });
        if let (Some(view), Some(action_view)) = (view, action_view) {
            if action_view.requires_payload() && self.mismatched_aim(card, action) {
                self.status = "Choose a target on this board. Fire Bolt needs a solid cell.".into();
                return;
            }
            self.vtt_action_request = Some(VttActionRequest {
                projection: projection.to_owned(),
                card: card.to_owned(),
                action: action.to_owned(),
                payload: if action_view.requires_payload() {
                    self.vtt_action_payload.text().as_bytes().to_vec()
                } else {
                    Vec::new()
                },
                epoch: view.epoch,
                revision: view.revision,
            });
        }
    }

    pub(crate) fn open_map(&mut self, story: bool) {
        self.select_vtt_projection(crate::table_map::MAP);
        self.table_map.side = if story {
            crate::table_map::Side::Story
        } else if self.table_map.side == crate::table_map::Side::Story {
            crate::table_map::Side::People
        } else {
            self.table_map.side
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use isocosm_core::MapDocument;

    fn view(id: &str, action: &str) -> VttProjectionView {
        VttProjectionView {
            id: id.into(),
            label: id.into(),
            epoch: 2,
            revision: 7,
            cards: vec![VttCardView {
                id: "card-1".into(),
                title: "Card".into(),
                values: Vec::new(),
                badges: Vec::new(),
                actions: vec![VttActionView {
                    id: action.into(),
                    label: "Act".into(),
                    explanation: String::new(),
                    payload_schema: "{\"type\":\"object\"}".into(),
                }],
            }],
        }
    }

    #[test]
    fn only_currently_advertised_actions_can_be_drained_and_refresh_clears_them() {
        let mut ui = UiState::new(MapDocument::new("VTT control", 4, 3));
        ui.set_vtt_projections(vec![view("vtt:table", "vtt.join")]);
        ui.vtt_action_payload = cambium::TextInput::new("{\"name\":\"Mira\"}");
        ui.request_vtt_action("vtt:table", "card-1", "vtt.join", (2, 7));
        assert_eq!(
            ui.take_vtt_action_request(),
            Some(VttActionRequest {
                projection: "vtt:table".into(),
                card: "card-1".into(),
                action: "vtt.join".into(),
                payload: br#"{"name":"Mira"}"#.to_vec(),
                epoch: 2,
                revision: 7,
            })
        );
        ui.request_vtt_action("vtt:table", "card-1", "invented", (2, 7));
        assert!(ui.take_vtt_action_request().is_none());
        ui.request_vtt_action("vtt:table", "card-1", "vtt.join", (2, 7));
        ui.set_vtt_projections(vec![view("vtt:table", "vtt.leave")]);
        assert!(ui.take_vtt_action_request().is_none());
    }

    #[test]
    fn stale_painted_action_cannot_acquire_a_new_observation_cut() {
        let mut ui = UiState::new(MapDocument::new("VTT", 1, 1));
        ui.set_vtt_projections(vec![view("vtt:table", "stride")]);
        ui.request_vtt_action("vtt:table", "card-1", "stride", (2, 6));
        assert!(ui.take_vtt_action_request().is_none());
        ui.request_vtt_action("vtt:table", "card-1", "stride", (1, 7));
        assert!(ui.take_vtt_action_request().is_none());
    }

    #[test]
    fn projection_refresh_preserves_a_valid_local_tab_or_selects_first() {
        let mut ui = UiState::new(MapDocument::new("VTT control", 4, 3));
        ui.set_vtt_projections(vec![view("vtt:table", "a"), view("vtt:journeys", "b")]);
        ui.select_vtt_projection("vtt:journeys");
        ui.set_vtt_projections(vec![view("vtt:table", "a"), view("vtt:journeys", "b")]);
        assert_eq!(ui.vtt_selected_projection, "vtt:journeys");
        ui.set_vtt_projections(vec![view("vtt:table", "a")]);
        assert_eq!(ui.vtt_selected_projection, "vtt:table");
    }

    #[test]
    fn null_schema_actions_always_send_empty_bytes() {
        let mut ui = UiState::new(MapDocument::new("VTT control", 4, 3));
        let mut view = view("vtt:table", "vtt.join");
        view.cards[0].actions[0].payload_schema = r#"{"type":"null"}"#.into();
        ui.set_vtt_projections(vec![view]);
        ui.vtt_action_payload = cambium::TextInput::new("stale details");
        ui.request_vtt_action("vtt:table", "card-1", "vtt.join", (2, 7));
        assert!(ui.take_vtt_action_request().unwrap().payload.is_empty());
    }
}
