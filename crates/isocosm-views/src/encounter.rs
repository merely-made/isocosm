use std::{cell::OnceCell, collections::BTreeMap, rc::Rc, time::Instant};

use isocosm_core::encounter_board::{BADGE, EncounterBoard, HUNK_VALUE, HunkLayer, VALUE};
use isometer::SlabCamera;

use crate::{UiState, VttCardView, VttProjectionView};

mod display;
mod scene;
#[cfg(test)]
mod tests;
pub(crate) use display::{landing, render, shatter};
pub use scene::FamilyScenes;
pub(crate) use scene::Pass;

type Cell = [i64; 3];
const SIZE: [u32; 2] = [640, 300];
const TABLE: &str = "vtt:table";
const LEAF: u64 = 0x150_0000_0000;
const EASE_MS: f32 = 200.;

#[derive(Default)]
pub(crate) struct Encounters {
    cards: BTreeMap<String, Rc<Picture>>,
    selected: Option<(String, Target)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    at: Cell,
    id: Option<u64>,
    material: Option<u16>,
}

impl Target {
    fn json(self) -> String {
        serde_json::json!({"to": self.at}).to_string()
    }

    fn description(self) -> &'static str {
        match (self.id, self.material) {
            (Some(_), _) => "the object",
            (None, Some(_)) => "the ground",
            (None, None) => "this spot",
        }
    }
}

struct Picture {
    key: u64,
    card: String,
    cut: (u64, u64),
    board: EncounterBoard,
    layer: HunkLayer,
    origin: Cell,
    camera: SlabCamera,
    started: Option<OnceCell<Instant>>,
}

impl Picture {
    fn read(
        item: &VttCardView,
        index: usize,
        cut: (u64, u64),
        old: &Encounters,
    ) -> Option<Rc<Self>> {
        if !item.badges.iter().any(|b| b == BADGE) {
            return None;
        }
        let value = |name: &str| Some(item.values.iter().find(|v| v.label == name)?.value.as_str());
        let layer: HunkLayer = serde_json::from_str(value(HUNK_VALUE)?).ok()?;
        let board: EncounterBoard = serde_json::from_str(value(VALUE)?).ok()?;
        if board.site != layer.site || layer.terrain.is_empty() && layer.hunks.is_empty() {
            return None;
        }
        let key = LEAF + index as u64;
        let previous = old.cards.values().find(|p| p.board.site == board.site);
        if let Some(p) = previous.filter(|p| {
            p.card == item.id
                && p.cut == cut
                && p.key == key
                && p.layer == layer
                && p.board == board
        }) {
            return Some(p.clone());
        }

        let points = layer.terrain.iter().map(|c| c.at).chain(
            layer
                .hunks
                .iter()
                .flat_map(|c| [c.at, c.from.unwrap_or(c.at)]),
        );
        let mut low = [i64::MAX; 3];
        let mut high = [i64::MIN; 3];
        for at in points {
            for i in 0..3 {
                low[i] = low[i].min(at[i]);
                high[i] = high[i].max(at[i]);
            }
        }
        if (0..3).any(|i| high[i].abs_diff(low[i]) > 32)
            || layer.terrain.len() + layer.hunks.len() > 4096
        {
            return None;
        }
        let origin = [
            low[0] + (high[0] - low[0]) / 2,
            low[1],
            low[2] + (high[2] - low[2]) / 2,
        ];
        let centre =
            [0, 1, 2].map(|i| ((high[i] - origin[i]) + (low[i] - origin[i]) + 1) as f32 * 0.5);
        let aspect = SIZE[0] as f32 / SIZE[1] as f32;
        let mut camera = SlabCamera::dimetric_2_1(centre, 1., aspect, 160.)?;
        let mut half = 3.0_f32;
        for at in layer
            .terrain
            .iter()
            .map(|c| c.at)
            .chain(
                layer
                    .hunks
                    .iter()
                    .flat_map(|c| [c.at, c.from.unwrap_or(c.at)]),
            )
            .chain(board.tokens.iter().map(|t| t.at))
            .chain(
                board
                    .cells
                    .iter()
                    .filter(|c| c.stride.is_some() || shatter(item))
                    .map(|c| c.at),
            )
        {
            if let Some(p) = local(origin, at) {
                let [x, y] = camera.ndc_of(p.map(|v| v as f32 + 0.5))?;
                half = half.max(x.abs()).max(y.abs());
            }
        }
        camera.half_height = half * 1.08 + 1.;
        let started =
            (layer.revision != 0 && layer.hunks.iter().any(|c| c.from.is_some())).then(|| {
                previous
                    .filter(|p| p.layer.revision == layer.revision)
                    .and_then(|p| p.started.clone())
                    .unwrap_or_default()
            });
        Some(Rc::new(Self {
            key,
            card: item.id.clone(),
            cut,
            board,
            layer,
            origin,
            camera,
            started,
        }))
    }

    fn progress(&self, now: Instant) -> f32 {
        let Some(clock) = &self.started else {
            return 1.;
        };
        let Some(&start) = clock.get() else {
            return 0.;
        };
        let t = (now.saturating_duration_since(start).as_secs_f32() * 1000. / EASE_MS).min(1.);
        t * t * (3. - 2. * t)
    }

    fn targets(&self) -> impl Iterator<Item = Target> + '_ {
        self.layer
            .hunks
            .iter()
            .map(|c| Target {
                at: c.at,
                material: Some(c.material),
                id: Some(c.id),
            })
            .chain(self.layer.terrain.iter().map(|c| Target {
                at: c.at,
                material: Some(c.material),
                id: None,
            }))
    }

    fn pixel(&self, at: Cell, height: f32) -> Option<(f32, f32)> {
        let [x, y, z] = local(self.origin, at)?.map(|p| p as f32);
        let [a, b] = self.camera.ndc_of([x + 0.5, y + height, z + 0.5])?;
        (a.abs() <= 1. && b.abs() <= 1.).then_some((
            (a + 1.) * SIZE[0] as f32 / 2.,
            (1. - b) * SIZE[1] as f32 / 2.,
        ))
    }

    fn pick(&self, (x, y): (f32, f32)) -> Option<Target> {
        let ndc = [x * 2. / SIZE[0] as f32 - 1., 1. - y * 2. / SIZE[1] as f32];
        if !ndc.iter().all(|v| v.abs() <= 1.) {
            return None;
        }
        let (o, d) = self.camera.trace()?.ray_at(ndc)?;
        self.targets()
            .filter_map(|target| {
                let p = local(self.origin, target.at)?;
                let mut near = 0f32;
                let mut far = f32::INFINITY;
                for i in 0..3 {
                    let a = (p[i] as f32 - o[i]) / d[i];
                    let b = (p[i] as f32 + 1. - o[i]) / d[i];
                    near = near.max(a.min(b));
                    far = far.min(a.max(b));
                }
                (near < far).then_some((near, target))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, t)| t)
    }
}

fn local(origin: Cell, at: Cell) -> Option<[i32; 3]> {
    (0..3)
        .all(|i| origin[i].abs_diff(at[i]) <= 48)
        .then(|| [0, 1, 2].map(|i| (at[i] - origin[i]) as i32))
}

impl UiState {
    pub(crate) fn refresh_encounters(&mut self, projections: &[VttProjectionView]) {
        let table = projections.iter().find(|p| p.id == TABLE);
        let cards: BTreeMap<_, _> = table
            .into_iter()
            .flat_map(|p| {
                p.cards.iter().enumerate().filter_map(|(i, item)| {
                    let picture = Picture::read(item, i, (p.epoch, p.revision), &self.encounters)?;
                    Some((item.id.clone(), picture))
                })
            })
            .collect();
        if let Some((_, target)) = self.encounters.selected.as_ref().filter(|(card, _)| {
            !cards.get(card).is_some_and(|p| {
                self.encounters
                    .cards
                    .get(card)
                    .is_some_and(|q| Rc::ptr_eq(p, q))
            })
        }) {
            if self.vtt_action_payload.text() == target.json() {
                self.vtt_action_payload = Default::default();
            }
            self.encounters.selected = None;
        }
        self.encounters.cards = cards;
    }

    fn aim(&mut self, picture: &Rc<Picture>, target: Option<Target>) {
        if self.vtt_selected_projection != TABLE
            || self.drafts.open
            || !self
                .encounters
                .cards
                .get(&picture.card)
                .is_some_and(|p| Rc::ptr_eq(p, picture))
        {
            return;
        }
        self.select_cell(&picture.card, target);
    }

    fn select_cell(&mut self, card: &str, target: Option<Target>) {
        if let Some(t) = target {
            self.encounters.selected = Some((card.to_owned(), t));
            self.vtt_action_payload = cambium::TextInput::new(&t.json());
        } else if self
            .encounters
            .selected
            .take()
            .is_some_and(|(_, old)| self.vtt_action_payload.text() == old.json())
        {
            self.vtt_action_payload = Default::default();
        }
    }

    pub(crate) fn mismatched_aim(&self, card: &str, action: &str) -> bool {
        if !action.starts_with("vtt.fire-bolt-object-") && !action.starts_with("vtt.shatter-") {
            return false;
        }
        self.encounters.selected.as_ref().is_some_and(|(owner, t)| {
            self.vtt_action_payload.text() == t.json()
                && (owner != card
                    || (action.starts_with("vtt.fire-bolt-object-") && t.material.is_none()))
        })
    }

    fn visible_pictures(&self) -> impl Iterator<Item = &Rc<Picture>> {
        self.encounters
            .cards
            .values()
            .filter(|_| self.vtt_selected_projection == TABLE && !self.drafts.open)
    }

    pub fn encounter_keys(&self, keys: &mut Vec<u64>) {
        keys.extend(self.visible_pictures().map(|p| p.key));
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
