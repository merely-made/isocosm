use cambium_genet_winit_host::{Harness, Init, inert_hooks};
use isocosm_core::TokenId;
use layout_dom_api::LayoutDom as _;
use taproot::Selector;

use super::*;

type BoardHarness = Harness<UiState, Logic, UiChild>;

const WINDOW: (f32, f32) = (1_100.0, 820.0);

const BOARD_ELEMENT: [&str; 6] = ["tile", "tile-face", "fog-shroud", "prop", "token", "beat"];

const ALLOWED: [&str; 2] = ["marker", "scene-board"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Census {
    containers: usize,
    elements: [usize; BOARD_ELEMENT.len()],
    allowed: [usize; ALLOWED.len()],
}

impl Census {
    fn total(&self) -> usize {
        self.elements.iter().sum()
    }

    fn line(&self, arm: &str) -> String {
        let counted = BOARD_ELEMENT
            .iter()
            .zip(self.elements)
            .map(|(class, n)| format!(".{class} {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        let allowed = ALLOWED
            .iter()
            .zip(self.allowed)
            .map(|(class, n)| format!(".{class} {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "[isocosm-b5] {arm}: {} .board container(s) hold {counted} = {} board elements; \
             allowed beside them: {allowed}",
            self.containers,
            self.total(),
        )
    }
}

fn board(scene: bool, shrouded: bool) -> BoardHarness {
    let mut ui = UiState::new(demo_map());
    ui.camera = (420.0, 140.0);
    ui.viewport = (WINDOW.0 - PANEL_W, WINDOW.1);
    ui.scene_board = scene;
    ui.select_token(TokenId(1));
    if shrouded {
        ui.cycle_viewer();
        ui.recompute_fog();
        ui.sight_radius = 3;
        ui.recompute_fog();
    }
    let mut hooks = inert_hooks();
    hooks.key_intercept = Box::new(hooks::key_intercept);
    hooks.focused_text = Box::new(hooks::focused_text);
    let mut harness = Harness::with_hooks(
        Init {
            state: ui,
            logic: Box::new(board_root) as Logic,
            sheet: board_css(),
            fonts: Vec::new(),
            images: Vec::new(),
        },
        hooks,
    );
    harness.layout_at(WINDOW.0, WINDOW.1);
    harness
}

fn census(harness: &BoardHarness) -> Census {
    harness.with_dom(|dom| {
        let mut out = Census {
            containers: 0,
            elements: [0; BOARD_ELEMENT.len()],
            allowed: [0; ALLOWED.len()],
        };
        for root in taproot::matching_classes(dom, &Selector::class("board")) {
            out.containers += 1;
            let mut stack: Vec<_> = dom.dom_children(root).collect();
            while let Some(node) = stack.pop() {
                for (index, class) in BOARD_ELEMENT.iter().enumerate() {
                    if dom.has_class(node, class) {
                        out.elements[index] += 1;
                    }
                }
                for (index, class) in ALLOWED.iter().enumerate() {
                    if dom.has_class(node, class) {
                        out.allowed[index] += 1;
                    }
                }
                stack.extend(dom.dom_children(node));
            }
        }
        out
    })
}

#[test]
fn the_dom_board_fills_its_container_with_one_element_per_piece() {
    let harness = board(false, false);
    let census = census(&harness);
    eprintln!("{}", census.line("DOM board"));
    assert_eq!(
        census.containers, 1,
        "the DOM board has one .board container"
    );
    for (class, count) in BOARD_ELEMENT.iter().zip(census.elements) {
        if *class != "fog-shroud" {
            assert!(count > 0, "the DOM board draws .{class} elements");
        }
    }
    assert!(
        census.total() > 500,
        "the demo board is a few hundred elements, got {}",
        census.total()
    );
    assert_eq!(
        census.allowed[0], 1,
        "one selected token, so one DOM marker under it"
    );
    assert_eq!(census.allowed[1], 0, "and no scene leaf without the flag");
}

#[test]
fn the_scene_board_emits_no_board_elements() {
    let harness = board(true, false);
    let census = census(&harness);
    eprintln!("{}", census.line("scene board"));
    assert_eq!(
        census.containers, 2,
        "the leaf's container plus the markers' panned one"
    );
    for (class, count) in BOARD_ELEMENT.iter().zip(census.elements) {
        assert_eq!(count, 0, "the scene board emits no .{class} element");
    }
    assert_eq!(census.total(), 0, "zero board elements under the flag");
    assert_eq!(census.allowed[0], 1, "B4's marker is the allowed exception");
    assert_eq!(census.allowed[1], 1, "and the board itself is one leaf");
}

#[test]
fn a_shroud_is_an_element_on_one_arm_and_a_tint_on_the_other() {
    let dom = census(&board(false, true));
    eprintln!("{}", dom.line("DOM board, shrouded"));
    let shroud = BOARD_ELEMENT.iter().position(|c| *c == "fog-shroud");
    assert!(
        dom.elements[shroud.expect("the shroud is a counted class")] > 0,
        "a shortened light leaves remembered ground the DOM draws a shroud over"
    );

    let scene = census(&board(true, true));
    eprintln!("{}", scene.line("scene board, shrouded"));
    assert_eq!(
        scene.total(),
        0,
        "the scene board shrouds through the terrain palette, not the tree"
    );
}
