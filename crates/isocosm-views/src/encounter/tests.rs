// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use crate::VttCardValue;
use isocosm_core::{
    MapDocument,
    encounter_board::{HunkCell, TerrainCell},
};
use std::time::Duration;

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
fn only_the_settled_cell_can_be_picked_even_during_the_ease() {
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.set_vtt_projections(vec![table(1, 11, Some(START))]);
    let p = ui.encounters.cards["A"].clone();
    let t = Instant::now();
    assert_eq!(p.progress(t + Duration::from_secs(1)), 0., "cold scene");
    p.started.as_ref().unwrap().set(t).unwrap();
    assert_eq!(p.progress(t), 0.);
    assert_eq!(p.progress(t + Duration::from_millis(100)), 0.5);
    assert_eq!(p.progress(t + Duration::from_millis(200)), 1.);
    let target = p.pick(p.pixel(END, 0.5).unwrap()).unwrap();
    assert_eq!(target.at, END);
    assert_eq!(target.id, Some(7));
    assert_eq!(p.pick(p.pixel(SOIL, 0.5).unwrap()).unwrap().at, SOIL);
    // The centre ray to this cell intersects the settled object first.
    assert_eq!(p.pick(p.pixel(BEHIND, 0.5).unwrap()).unwrap().at, END);
    assert!(p.pick(p.pixel(START, 0.5).unwrap()).is_none());
    assert!(p.pick((-1., 20.)).is_none());
    ui.aim(&p, Some(target));
    assert!(ui.take_vtt_action_request().is_none());
    assert_eq!(ui.vtt_action_payload.text(), r#"{"to":[2,101,2]}"#);

    // Replacement snapshots of the same motion do not restart it.
    ui.set_vtt_projections(vec![table(2, 11, Some(START))]);
    assert_eq!(
        ui.encounters.cards["A"].started.as_ref().unwrap().get(),
        Some(&t)
    );
    ui.aim(&p, Some(target));
    assert!(ui.vtt_action_payload.text().is_empty(), "stale pick");
    ui.set_vtt_projections(vec![table(3, 12, None)]);
    assert!(
        ui.encounters.cards["A"].started.is_none(),
        "undisclosed origin"
    );
    ui.set_vtt_projections(vec![]);
    assert!(ui.encounters.cards.is_empty());
}

#[test]
fn a_layer_from_another_site_or_a_distant_cell_cannot_enter_the_leaf() {
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    let mut bad = table(1, 11, None);
    bad.cards[0].values[1].value = bad.cards[0].values[1]
        .value
        .replace("\"site\":4", "\"site\":5");
    ui.set_vtt_projections(vec![bad]);
    assert!(ui.encounters.cards.is_empty());
    ui.set_vtt_projections(vec![table(2, 11, Some([i64::MIN, 1, i64::MAX]))]);
    assert!(ui.encounters.cards.is_empty());
}

#[test]
fn a_landing_can_be_an_area_center_but_never_an_automatic_object_target() {
    use crate::VttActionView;
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    let mut projection = table(2, 0, None);
    let bolt = "vtt.fire-bolt-object-1";
    let burst = "vtt.shatter-1-2";
    projection.cards[0].actions = [bolt, burst]
        .into_iter()
        .map(|id| VttActionView {
            id: id.into(),
            label: id.into(),
            explanation: String::new(),
            payload_schema: r#"{"type":"object"}"#.into(),
        })
        .collect();
    ui.set_vtt_projections(vec![projection]);
    ui.select_cell(
        "A",
        Some(Target {
            at: [1, 2, 3],
            id: None,
            material: None,
        }),
    );
    ui.request_vtt_action(TABLE, "A", bolt, (1, 2));
    assert!(ui.take_vtt_action_request().is_none());
    ui.request_vtt_action(TABLE, "A", burst, (1, 2));
    assert_eq!(
        ui.take_vtt_action_request().unwrap().payload,
        br#"{"to":[1,2,3]}"#
    );
    ui.vtt_action_payload = cambium::TextInput::new(r#"{"to":[2,101,2]}"#);
    ui.request_vtt_action(TABLE, "A", bolt, (1, 2));
    assert_eq!(
        ui.take_vtt_action_request().unwrap().payload,
        br#"{"to":[2,101,2]}"#
    );
}

#[test]
fn family_scene_traces_and_marches_then_parks_without_authority_updates() {
    use isometer::SceneSource;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("no adapter; skipping Family scene");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    let projection = table(1, 11, Some(START));
    ui.set_vtt_projections(vec![projection.clone()]);
    let mut host = FamilyScenes::default();
    let producer = host.producer(LEAF, &ui).unwrap();
    assert!(producer.borrow().source().supports_native_staging());
    let picture = &ui.encounters.cards["A"];
    let clock = picture.started.as_ref().unwrap();
    let r = isometer::FrameRequest {
        device: &device,
        queue: &queue,
        size: SIZE,
        aspect: SIZE[0] as f32 / SIZE[1] as f32,
        color: None,
        needs_frame: false,
        render_scale: 1,
    };
    {
        for ms in [0, 100, 200] {
            let begin = Instant::now();
            let at = clock.get().copied().unwrap_or_else(Instant::now) + Duration::from_millis(ms);
            assert_eq!(host.sync_at(&ui, at), ms < 200);
            let mut producer = producer.borrow_mut();
            if ms == 0 {
                assert!(clock.get().is_none());
            }
            assert!(producer.render_scene(&r).unwrap().is_some());
            assert!(clock.get().is_some());
            assert_eq!(producer.source().native_error(), None);
            let scene = producer.source().family_scene();
            assert_eq!(scene.bodies().stats.marched, 1);
            // Time the producer including GPU completion, not the readback
            // or file write. The first frame includes scene construction.
            device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            let elapsed = begin.elapsed();
            eprintln!(
                "Family scene {ms} ms: {} us (sync + encode + submit + GPU wait)",
                elapsed.as_micros()
            );
            let (w, h, bytes) = scene.capture(|_, _, _| {}).unwrap();
            let amber = |cell| {
                let (x, y) = picture.pixel(cell, 0.5).unwrap();
                let i = ((y as u32 * w + x as u32) * 4) as usize;
                bytes[i] > bytes[i + 2].saturating_add(30)
            };
            assert_eq!(amber(START), ms == 0, "old position at {ms} ms");
            assert_eq!(amber(END), ms == 200, "settled position at {ms} ms");
            assert!(producer.source().terrain_diagnostics().is_some());
            assert!(producer.render_scene(&r).unwrap().is_none());
            if let Some(path) = std::env::var_os("ISOCOSM_CAPTURE_DIR") {
                let png = isometer_mesh::bake::Sheet {
                    w: w as i32,
                    h: h as i32,
                    rgba: bytes,
                }
                .to_png();
                std::fs::write(
                    std::path::PathBuf::from(path).join(format!("family-scene-{ms}.png")),
                    png,
                )
                .unwrap();
            }
        }
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let mut source = producer.borrow_mut();
        assert_eq!(source.renders(), 3);
        // Native compositing requires transactional staging, even when
        // retaining a settled image. Preparing a new one is not a publish.
        assert!(source.render_scene_staged(&r).unwrap().is_none());
        assert!(source.source().staged_is_live());
        let candidate = source
            .render_scene_staged(&isometer::FrameRequest {
                needs_frame: true,
                ..r
            })
            .unwrap()
            .unwrap();
        assert_ne!(&candidate, source.source().family_scene().encoded_view());
        assert_eq!(source.renders(), 3);
        assert!(source.source().staged_is_live());
        source.source_mut().discard_staged();
        assert!(!source.source().staged_is_live());
        assert_eq!(source.renders(), 3);
        source.source_mut().stage_retained(&r).unwrap();
        assert!(source.source().staged_is_live());
    }
    assert_eq!(ui.vtt_projections, vec![projection]);
    assert!(ui.take_vtt_action_request().is_none());
    // A fresh motion is held at the origin even if cold shader preparation
    // outlasts the full interval. Only its first accepted image starts it.
    ui.set_vtt_projections(vec![table(2, 12, Some(START))]);
    let p = &ui.encounters.cards["A"];
    let clock = p.started.as_ref().unwrap();
    assert!(host.sync(&ui));
    {
        let mut source = producer.borrow_mut();
        assert!(!source.source().staged_is_live(), "old cut revoked");
        assert!(source.render_scene_staged(&r).unwrap().is_some());
        source.source_mut().discard_staged();
        assert_eq!(p.progress(Instant::now() + Duration::from_secs(1)), 0.);
        assert!(source.render_scene_staged(&r).unwrap().is_some());
        assert!(clock.get().is_none());
        source.source_mut().publish_staged();
        let start = *clock.get().unwrap();
        assert_eq!(p.progress(start + Duration::from_millis(100)), 0.5);
        source.source_mut().stage_retained(&r).unwrap();
        source.source_mut().publish_staged();
        assert_eq!(clock.get(), Some(&start));
        source.source_mut().stage_retained(&r).unwrap();
    }
    ui.set_vtt_projections(vec![]);
    assert!(!host.sync(&ui));
    assert!(producer.borrow().source().family.is_none());
    assert!(!producer.borrow().source().staged_is_live());
}
