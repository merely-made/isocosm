//! A fight uses the same map, camera and disclosed cells as every other action.
use crate::{UiState, VttProjectionView};
use isocosm_core::encounter_board::{EncounterBoard, HUNK_VALUE, HunkLayer, VALUE};

#[cfg(test)]
mod tests;

type Cell = [i64; 3];
const TABLE: &str = "vtt:table";

#[derive(Default)]
pub(crate) struct Encounters {
    selected: Option<Target>,
}

struct Target {
    card: String,
    at: Cell,
    solid: bool,
    site: u64,
    cut: (u64, u64),
}

pub(crate) fn targeted(action: &str) -> bool {
    action.starts_with("vtt.fire-bolt-object-") || action.starts_with("vtt.shatter-")
}

fn aim(view: &VttProjectionView, site: u64, hit: Cell, open: Cell) -> Option<Target> {
    view.cards.iter().find_map(|card| {
        let read = |label: &str| {
            card.values
                .iter()
                .find(|v| v.label == label)
                .map(|v| v.value.as_str())
        };
        let board: EncounterBoard = serde_json::from_str(read(VALUE)?).ok()?;
        let layer: HunkLayer = serde_json::from_str(read(HUNK_VALUE)?).ok()?;
        if layer.site != site || board.site != site {
            return None;
        }
        let solid = layer.hunks.iter().any(|h| h.at == hit && h.material != 0)
            || layer.terrain.iter().any(|c| c.at == hit && c.material != 0);
        let at = if solid {
            hit
        } else if board.cells.iter().any(|c| c.at == open) {
            open
        } else {
            return None;
        };
        Some(Target {
            card: card.id.clone(),
            at,
            solid,
            site,
            cut: (view.epoch, view.revision),
        })
    })
}

impl UiState {
    pub(crate) fn refresh_encounters(&mut self, projections: &[VttProjectionView]) {
        let same = |id: &str| {
            self.vtt_projections.iter().find(|p| p.id == id)
                == projections.iter().find(|p| p.id == id)
        };
        if !same(TABLE) || !same(super::MAP) {
            self.encounters.selected = None;
        }
    }

    pub(super) fn aim_on_map(&mut self, at: Option<(Cell, Cell)>) -> bool {
        if self.vtt_selected_projection != TABLE || self.drafts.open {
            return false;
        }
        let view = self.vtt_projections.iter().find(|p| p.id == TABLE);
        if !view.is_some_and(|v| {
            v.cards
                .iter()
                .flat_map(|c| &c.actions)
                .any(|a| targeted(&a.id))
        }) {
            return false;
        }
        self.encounters.selected = at
            .and_then(|(hit, open)| aim(view?, self.table_map.shown.as_ref()?.map.site, hit, open));
        self.status = match &self.encounters.selected {
            Some(target) if target.solid => "Solid target selected.",
            Some(_) => "Area selected.",
            None => "Choose a visible target in this fight.",
        }
        .into();
        true
    }

    pub(crate) fn aim_payload(&self, card: &str, action: &str, cut: (u64, u64)) -> Option<Vec<u8>> {
        let target = self.encounters.selected.as_ref()?;
        if self.vtt_selected_projection != TABLE
            || !targeted(action)
            || card != target.card
            || cut != target.cut
            || self.drafts.open
            || target.site != self.table_map.shown.as_ref()?.map.site
            || (!target.solid && action.starts_with("vtt.fire-bolt-object-"))
        {
            return None;
        }
        serde_json::to_vec(&serde_json::json!({"to":target.at})).ok()
    }

    pub fn encounter_keys(&self, keys: &mut Vec<u64>) {
        keys.extend(self.table_map_leaf());
    }

    pub(crate) fn encounter_steps(&self, site: u64) -> Vec<(Cell, String, String)> {
        let Some(view) = self.vtt_projections.iter().find(|view| view.id == TABLE) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for card in &view.cards {
            let Some(held) = card.values.iter().find(|value| value.label == VALUE) else {
                continue;
            };
            let Ok(board) = serde_json::from_str::<EncounterBoard>(&held.value) else {
                continue;
            };
            if board.site != site {
                continue;
            }
            for cell in board.cells {
                let offered = |id: &String| card.actions.iter().any(|action| action.id == *id);
                if let Some(step) = cell.stride.filter(offered) {
                    out.push((cell.at, card.id.clone(), step));
                }
            }
        }
        out
    }

    pub(crate) fn request_encounter(&mut self, card: String, action: String) {
        let Some(view) = self.vtt_projections.iter().find(|view| view.id == TABLE) else {
            return;
        };
        self.vtt_action_request = Some(crate::VttActionRequest {
            projection: TABLE.into(),
            card,
            action,
            payload: Vec::new(),
            epoch: view.epoch,
            revision: view.revision,
        });
    }
}
