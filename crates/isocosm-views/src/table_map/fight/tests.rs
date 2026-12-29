use super::*;
use crate::VttCardValue;
use isocosm_core::{
    encounter_board::{HunkCell, TerrainCell},
};
use crate::VttCardView;
use isocosm_core::encounter_board::{BADGE, BoardCell};

const START: Cell = [-3, 101, 2];
const END: Cell = [2, 101, 2];
const SOIL: Cell = [-2, 100, 0];
const BEHIND: Cell = [0, 100, 0];

fn table(cut: u64, revision: u64, from: Option<Cell>) -> VttProjectionView {
    let board = EncounterBoard {
        site: 4,
        cells_per_square: 1,
        cells: vec![],
        tokens: vec![],
    };
    let layer = HunkLayer {
        site: 4,
        revision,
        terrain: vec![
            TerrainCell {
                at: SOIL,
                material: 3,
            },
            TerrainCell {
                at: BEHIND,
                material: 3,
            },
        ],
        hunks: vec![HunkCell {
            id: 7,
            material: 5,
            from,
            at: END,
        }],
    };
    VttProjectionView {
        id: TABLE.into(),
        label: "Table".into(),
        epoch: 1,
        revision: cut,
        cards: vec![VttCardView {
            id: "A".into(),
            title: "Encounter board".into(),
            badges: vec![BADGE.into()],
            actions: vec![],
            values: vec![
                VttCardValue {
                    label: VALUE.into(),
                    value: serde_json::to_string(&board).unwrap(),
                },
                VttCardValue {
                    label: HUNK_VALUE.into(),
                    value: serde_json::to_string(&layer).unwrap(),
                },
            ],
        }],
    }
}

#[test]
fn only_settled_geometry_at_this_site_is_a_target() {
    let v = table(2, 8, Some(START));
    let open = [2,102,2];
    assert!(aim(&v,4,START,open).is_none());
    assert!(aim(&v,5,END,open).is_none());
    let target = aim(&v,4,END,open).unwrap();
    assert!(target.solid);
    assert_eq!(target.at, END);
    assert_eq!(target.cut,(1,2));
    assert!(aim(&v,4,SOIL,open).unwrap().solid);
    let mut ui=UiState::default();
    ui.set_vtt_projections(vec![v]);
    ui.encounters.selected=Some(target);
    ui.set_vtt_projections(vec![table(3,8,Some(START))]);
    assert!(ui.encounters.selected.is_none());
    assert!(ui.take_vtt_action_request().is_none());
}

#[test]
fn landing_is_not_a_solid_object_and_requires_matching_layer() {
    let mut v=table(1,1,None);
    let open=[1,101,1];
    let values=&mut v.cards[0].values;
    let mut board:EncounterBoard=serde_json::from_str(&values[0].value).unwrap();
    board.cells.push(BoardCell{at:open,stride:None});
    values[0].value=serde_json::to_string(&board).unwrap();
    let t=aim(&v,4,[1,100,1],open).unwrap();
    assert!(!t.solid);
    assert_eq!(t.at,open);
    board.site=5;
    v.cards[0].values[0].value=serde_json::to_string(&board).unwrap();
    assert!(aim(&v,4,END,open).is_none());
}
