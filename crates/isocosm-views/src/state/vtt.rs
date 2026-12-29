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

impl UiState {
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
            let payload = if action_view.requires_payload() {
                let Some(payload) = self.aim_payload(card, action, cut).filter(|_|projection=="vtt:table") else {
                    self.status = if crate::table_map::fight::targeted(action) {
                        "Choose a target on the map. Fire Bolt needs a solid cell."
                    } else {
                        "This action needs a supported form."
                    }.into();
                    return;
                };
                payload
            } else {Vec::new()};
            self.vtt_action_request = Some(VttActionRequest {
                projection: projection.to_owned(),
                card: card.to_owned(),
                action: action.to_owned(),
                payload,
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
                    payload_schema: r#"{"type":"object","properties":{"name":{"type":"string"}},"required":["name"]}"#.into(),
                }],
            }],
        }
    }

    #[test]
    fn only_currently_advertised_actions_can_be_drained_and_refresh_clears_them() {
        let mut ui = UiState::default();
        ui.set_vtt_projections(vec![view("vtt:table", "vtt.join")]);
        let key = crate::table_map::page::panels::form::FormKey{
            projection:"vtt:table".into(),card:"card-1".into(),action:"vtt.join".into()
        };
        ui.toggle_form(key.clone());
        ui.fields.set(&key.field("name"), "Mira");
        ui.send_form(&key);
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
        ui.send_form(&key);
        assert!(ui.vtt_action_request.is_some());
        ui.set_vtt_projections(vec![view("vtt:table", "vtt.leave")]);
        assert!(ui.take_vtt_action_request().is_none());
    }

    #[test]
    fn stale_painted_action_cannot_acquire_a_new_observation_cut() {
        let mut ui = UiState::default();
        ui.set_vtt_projections(vec![view("vtt:table", "stride")]);
        ui.request_vtt_action("vtt:table", "card-1", "stride", (2, 6));
        assert!(ui.take_vtt_action_request().is_none());
        ui.request_vtt_action("vtt:table", "card-1", "stride", (1, 7));
        assert!(ui.take_vtt_action_request().is_none());
    }

    #[test]
    fn projection_refresh_preserves_a_valid_local_tab_or_selects_first() {
        let mut ui = UiState::default();
        ui.set_vtt_projections(vec![view("vtt:table", "a"), view("vtt:journeys", "b")]);
        ui.select_vtt_projection("vtt:journeys");
        ui.set_vtt_projections(vec![view("vtt:table", "a"), view("vtt:journeys", "b")]);
        assert_eq!(ui.vtt_selected_projection, "vtt:journeys");
        ui.set_vtt_projections(vec![view("vtt:table", "a")]);
        assert_eq!(ui.vtt_selected_projection, "vtt:table");
    }

    #[test]
    fn null_schema_actions_always_send_empty_bytes() {
        let mut ui = UiState::default();
        let mut view = view("vtt:table", "vtt.join");
        view.cards[0].actions[0].payload_schema = r#"{"type":"null"}"#.into();
        ui.set_vtt_projections(vec![view]);
        ui.fields.set("name", "stale details");
        ui.request_vtt_action("vtt:table", "card-1", "vtt.join", (2, 7));
        assert!(ui.take_vtt_action_request().unwrap().payload.is_empty());
    }
}
