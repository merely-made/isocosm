use isometer_core::ground::{Ground, Terrain};
use isometer_core::{Attachment, BodyDocument, PartId, VolumeRef, Yaw};
use isometer_lens::BrickMap;
use isometer_mesh::{
    LiveBodyProjector, Volume, VolumeMap,
    figure::{Sculpt, articulate_dressed, dress},
};
use isometer_render::skinned::Skeleton;

use super::*;

fn solid_volumes(doc: &BodyDocument) -> VolumeMap {
    let mut map = VolumeMap::new();
    for part in &doc.parts {
        let size = part.half_extent.map(|h| (h.max(1) * 2) as u32);
        let mut vol = Volume::empty(size);
        for z in 0..size[2] {
            for y in 0..size[1] {
                for x in 0..size[0] {
                    vol.set(x, y, z, 1);
                }
            }
        }
        map.insert(part.volume, vol);
    }
    map
}

fn build_ik_quadruped() -> (BodyDocument, Skeleton) {
    let mut doc = BodyDocument::new(VolumeRef::from_tag(1), [4, 2, 6]);
    let mut tag = 2u8;
    for z in [-4, 4] {
        for side in [-1i32, 1] {
            let upper = doc
                .attach(
                    VolumeRef::from_tag(tag),
                    [3, 1, 1],
                    Attachment {
                        parent: doc.root,
                        offset: [side * 7, 0, z],
                        yaw: Yaw::Zero,
                    },
                    Some(u64::from(tag) * 100),
                )
                .unwrap();
            tag += 1;
            let lower = doc
                .attach(
                    VolumeRef::from_tag(tag),
                    [1, 4, 1],
                    Attachment {
                        parent: upper,
                        offset: [side * 2, -3, 0],
                        yaw: Yaw::Zero,
                    },
                    Some(u64::from(tag) * 100),
                )
                .unwrap();
            tag += 1;
            doc.attach(
                VolumeRef::from_tag(tag),
                [1, 1, 3],
                Attachment {
                    parent: lower,
                    offset: [0, -5, 1],
                    yaw: Yaw::Zero,
                },
                Some(u64::from(tag) * 100),
            )
            .unwrap();
            tag += 1;
        }
    }
    let volumes = solid_volumes(&doc);
    let mut proj = LiveBodyProjector::new();
    let (mesh, _) = proj.project_body(&doc, &volumes).unwrap();
    let skel = Skeleton::of(&doc, &mesh).unwrap();
    (doc, skel)
}

fn build_legless_undulator(segments: usize) -> (BodyDocument, Skeleton) {
    let mut doc = BodyDocument::new(VolumeRef::from_tag(1), [2, 2, 2]);
    let mut parent = doc.root;
    for i in 1..segments {
        parent = doc
            .attach(
                VolumeRef::from_tag((i + 1) as u8),
                [2, 2, 2],
                Attachment {
                    parent,
                    offset: [0, 0, 4],
                    yaw: Yaw::Zero,
                },
                Some(i as u64),
            )
            .unwrap();
    }
    let volumes = solid_volumes(&doc);
    let mut proj = LiveBodyProjector::new();
    let (mesh, _) = proj.project_body(&doc, &volumes).unwrap();
    let skel = Skeleton::of(&doc, &mesh).unwrap();
    (doc, skel)
}

#[test]
fn rest_pose_with_zero_motion_reproduces_exact_identity_bones() {
    let (doc, skel) = build_ik_quadruped();
    let circuit = MotorCircuit::of(&doc, &skel);
    assert_eq!(circuit.ik_chains.len(), 4);
    let mut state = MotorState::default();
    let bones = state
        .evaluate(
            &circuit,
            &skel,
            1,
            MotorInput {
                origin: [10.0, 12.0, 10.0],
                scale: 1.0,
                yaw_radians: 0.0,
                motion_seed: 0,
                time_seconds: 0.0,
                walk_phase: None,
                walk_amplitude: 0.0,
            },
            None,
        )
        .unwrap();
    assert_eq!(bones.len(), skel.len());
    for (idx, bone) in bones.iter().enumerate() {
        let expected = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        for r in 0..3 {
            for c in 0..4 {
                assert!(
                    (bone[r][c] - expected[r][c]).abs() < 1e-3,
                    "joint {idx} row {r} col {c}: got {}, expected {}",
                    bone[r][c],
                    expected[r][c]
                );
            }
        }
    }
}

#[test]
fn planted_ik_soles_hold_world_anchor_without_skating_across_60hz_substeps() {
    let (doc, skel) = build_ik_quadruped();
    let circuit = MotorCircuit::of(&doc, &skel);
    let mut state = MotorState::default();

    let _ = state
        .evaluate(
            &circuit,
            &skel,
            1,
            MotorInput {
                origin: [0.0, 12.0, 0.0],
                scale: 1.0,
                yaw_radians: 0.0,
                motion_seed: 77,
                time_seconds: 0.0,
                walk_phase: None,
                walk_amplitude: 1.0,
            },
            None,
        )
        .unwrap();

    let initial_planted: BTreeMap<PartId, [f32; 3]> = state
        .contacts()
        .filter(|c| c.planted)
        .map(|c| (c.part, c.current_world))
        .collect();
    assert!(initial_planted.len() >= 2, "at least two legs start planted");

    let mut held_unchanged = 0usize;
    for frame in 1..=6 {
        let t = frame as f32 / 60.0;
        let z = t * 2.4;
        let _ = state
            .evaluate(
                &circuit,
                &skel,
                1,
                MotorInput {
                    origin: [0.0, 12.0, z],
                    scale: 1.0,
                    yaw_radians: 0.0,
                    motion_seed: 77,
                    time_seconds: t,
                    walk_phase: None,
                    walk_amplitude: 1.0,
                },
                None,
            )
            .unwrap();
        for c in state.contacts().filter(|c| c.planted) {
            if let Some(prev) = initial_planted.get(&c.part) {
                let drift = ((c.current_world[0] - prev[0]).powi(2)
                    + (c.current_world[1] - prev[1]).powi(2)
                    + (c.current_world[2] - prev[2]).powi(2))
                .sqrt();
                if drift < 1e-4 {
                    held_unchanged += 1;
                }
            }
        }
    }
    assert!(
        held_unchanged >= 6,
        "planted soles stayed fixed in world coordinates while root advanced"
    );
}

#[test]
fn severing_one_quadruped_leg_rebinds_surviving_oscillators_into_tripod_gait() {
    let (mut doc, skel) = build_ik_quadruped();
    let circuit4 = MotorCircuit::of(&doc, &skel);
    let mut state = MotorState::default();
    for frame in 0..15 {
        let t = frame as f32 / 60.0;
        state.evaluate(
            &circuit4,
            &skel,
            1,
            MotorInput {
                origin: [0.0, 12.0, t * 3.0],
                scale: 1.0,
                yaw_radians: 0.0,
                motion_seed: 19,
                time_seconds: t,
                walk_phase: None,
                walk_amplitude: 1.0,
            },
            None,
        );
    }
    let kept_foot = circuit4.ik_chains[1].leg.foot;
    let phase_before = state
        .oscillators
        .get(&EffectorKey::of(&doc, kept_foot))
        .unwrap()
        .phase;

    let severed_upper = circuit4.ik_chains[0].leg.upper;
    for part_id in [
        severed_upper,
        circuit4.ik_chains[0].leg.lower,
        circuit4.ik_chains[0].leg.foot,
    ] {
        doc.parts.iter_mut().find(|p| p.id == part_id).unwrap().severed = true;
    }
    let volumes = solid_volumes(&doc);
    let mut proj = LiveBodyProjector::new();
    let (mesh3, _) = proj.project_body(&doc, &volumes).unwrap();
    let skel3 = Skeleton::of(&doc, &mesh3).unwrap();
    let circuit3 = MotorCircuit::of(&doc, &skel3);
    assert_eq!(circuit3.ik_chains.len(), 3, "severed chain removed");
    assert!(
        (circuit3.gait.leg_phases[1] - 1.0 / 3.0).abs() < 1e-3,
        "remaining 3 legs organize into 1/3 tripod ring offsets"
    );

    state.evaluate(
        &circuit3,
        &skel3,
        2,
        MotorInput {
            origin: [0.0, 12.0, 14.0 / 60.0 * 3.0],
            scale: 1.0,
            yaw_radians: 0.0,
            motion_seed: 19,
            time_seconds: 14.0 / 60.0,
            walk_phase: None,
            walk_amplitude: 1.0,
        },
        None,
    );
    let phase_at_rebind = state
        .oscillators
        .get(&EffectorKey::of(&doc, kept_foot))
        .unwrap()
        .phase;
    assert!(
        (phase_at_rebind - phase_before).abs() < 1e-4,
        "surviving limb preserved its phase across revision rebind"
    );

    state.evaluate(
        &circuit3,
        &skel3,
        2,
        MotorInput {
            origin: [0.0, 12.0, 15.0 / 60.0 * 3.0],
            scale: 1.0,
            yaw_radians: 0.0,
            motion_seed: 19,
            time_seconds: 15.0 / 60.0,
            walk_phase: None,
            walk_amplitude: 1.0,
        },
        None,
    );
    let phase_stepped = state
        .oscillators
        .get(&EffectorKey::of(&doc, kept_foot))
        .unwrap()
        .phase;
    let delta = wrap_signed(phase_stepped - phase_at_rebind);
    assert!(
        delta > 0.0 && delta < 0.1,
        "surviving limb continued advancing smoothly in the new 3-leg tripod circuit: delta={delta}"
    );
}

#[test]
fn articulated_vtt_humanoid_wolf_and_legless_undulator_all_drive_distinct_gaits() {
    let mut palette = vec![[180, 140, 110]; 12];
    let hum_cuts = [Sculpt::Regular, Sculpt::Tunic, Sculpt::Short];
    let hum_vox = dress(&hum_cuts, &mut palette).unwrap();
    let (hum_doc, hum_vols) = articulate_dressed(&hum_cuts, &hum_vox, 7).unwrap();
    let mut proj = LiveBodyProjector::new();
    let (hum_mesh, _) = proj.project_body(&hum_doc, &hum_vols).unwrap();
    let hum_skel = Skeleton::of(&hum_doc, &hum_mesh).unwrap();
    let hum_circuit = MotorCircuit::of(&hum_doc, &hum_skel);
    assert_eq!(hum_circuit.gait.leg_phases.len(), 2, "humanoid discovers 2 ground legs");
    assert!(
        hum_circuit
            .oscillators
            .iter()
            .filter(|o| matches!(o.kind, EffectorKind::UpperAppendage(_)))
            .count()
            == 2,
        "humanoid discovers 2 counter-swinging arms"
    );

    let wolf_cuts = [Sculpt::Wolf, Sculpt::Tunic];
    let wolf_vox = dress(&wolf_cuts, &mut palette).unwrap();
    let (wolf_doc, wolf_vols) = articulate_dressed(&wolf_cuts, &wolf_vox, 11).unwrap();
    let (wolf_mesh, _) = proj.project_body(&wolf_doc, &wolf_vols).unwrap();
    let wolf_skel = Skeleton::of(&wolf_doc, &wolf_mesh).unwrap();
    let wolf_circuit = MotorCircuit::of(&wolf_doc, &wolf_skel);
    assert_eq!(wolf_circuit.gait.leg_phases.len(), 4, "wolf discovers 4 ground legs");

    let (snake_doc, snake_skel) = build_legless_undulator(6);
    let snake_circuit = MotorCircuit::of(&snake_doc, &snake_skel);
    assert!(snake_circuit.gait.leg_phases.is_empty());
    assert!(
        snake_circuit
            .oscillators
            .iter()
            .filter(|o| matches!(o.kind, EffectorKind::SpineWave(_)))
            .count()
            >= 4,
        "legless undulator wires traveling spine-wave oscillators"
    );

    struct StepGround;
    impl Terrain for StepGround {
        fn sea_level(&self, _extent: i32) -> i32 {
            16
        }
        fn surface(&self, _extent: i32, x: i32, _z: i32) -> i32 {
            if x >= 16 { 24 } else { 23 }
        }
    }
    let ground = Ground::grow(&StepGround, 32);
    let map = BrickMap::from_ground(&ground).unwrap();
    let mut wolf_state = MotorState::default();
    let bones_a = wolf_state
        .evaluate(
            &wolf_circuit,
            &wolf_skel,
            1,
            MotorInput {
                origin: [16.0, 24.0, 16.0],
                scale: 1.0 / 16.0,
                yaw_radians: 0.0,
                motion_seed: 123,
                time_seconds: 0.1,
                walk_phase: Some(0.15),
                walk_amplitude: 1.0,
            },
            Some((&map, 1.0)),
        )
        .unwrap();
    let bones_b = wolf_state
        .evaluate(
            &wolf_circuit,
            &wolf_skel,
            1,
            MotorInput {
                origin: [16.0, 24.0, 16.5],
                scale: 1.0 / 16.0,
                yaw_radians: 0.0,
                motion_seed: 123,
                time_seconds: 0.1,
                walk_phase: Some(0.65),
                walk_amplitude: 1.0,
            },
            Some((&map, 1.0)),
        )
        .unwrap();
    assert_ne!(bones_a, bones_b, "gait cycle advances bone transforms");
}

#[test]
fn personal_motor_offsets_adapt_and_survive_rebind_without_leaking_to_newborns() {
    let (mut doc, skel) = build_ik_quadruped();
    let circuit = MotorCircuit::of(&doc, &skel);
    assert_eq!(circuit.oscillators.len(), 4);

    let mut parent = MotorState::born();
    let _ = parent
        .evaluate(
            &circuit,
            &skel,
            1,
            MotorInput {
                origin: [0.0, 6.0, 0.0],
                scale: 1.0,
                yaw_radians: 0.0,
                motion_seed: 9,
                time_seconds: 0.0,
                walk_phase: None,
                walk_amplitude: 1.0,
            },
            None,
        )
        .unwrap();

    for step in 1..=20 {
        let _ = parent
            .evaluate(
                &circuit,
                &skel,
                1,
                MotorInput {
                    origin: [0.0, 6.0, step as f32 * 4.5],
                    scale: 1.0,
                    yaw_radians: 0.0,
                    motion_seed: 9,
                    time_seconds: step as f32 / 60.0,
                    walk_phase: None,
                    walk_amplitude: 1.0,
                },
                None,
            )
            .unwrap();
    }

    let adapted: Vec<(EffectorKey, f32)> = circuit
        .oscillators
        .iter()
        .filter_map(|osc| {
            let v = parent.learned_offset(osc.key)?;
            (v.abs() > 1e-5).then_some((osc.key, v))
        })
        .collect();
    assert!(
        !adapted.is_empty(),
        "overstretch collision during simultaneous neighbor swing adapts personal learned_offset"
    );

    let _ = doc.sever(PartId(1));
    let volumes = solid_volumes(&doc);
    let mut proj = LiveBodyProjector::new();
    let (severed_mesh, _) = proj.project_body(&doc, &volumes).unwrap();
    let severed_skel = Skeleton::of(&doc, &severed_mesh).unwrap();
    let severed_circuit = MotorCircuit::of(&doc, &severed_skel);
    assert_eq!(severed_circuit.oscillators.len(), 3);
    let _ = parent
        .evaluate(
            &severed_circuit,
            &severed_skel,
            2,
            MotorInput {
                origin: [0.0, 6.0, 90.0],
                scale: 1.0,
                yaw_radians: 0.0,
                motion_seed: 9,
                time_seconds: 20.0 / 60.0,
                walk_phase: None,
                walk_amplitude: 0.0,
            },
            None,
        )
        .unwrap();
    let surviving_adapted = adapted
        .iter()
        .filter(|(k, _)| severed_circuit.oscillators.iter().any(|o| o.key == *k))
        .all(|(k, prev)| (parent.learned_offset(*k).unwrap_or(0.0) - *prev).abs() < 1e-6);
    assert!(surviving_adapted, "personal learned_offset survives body_revision rebind");

    let mut newborn = MotorState::born();
    let _ = newborn
        .evaluate(
            &circuit,
            &skel,
            1,
            MotorInput {
                origin: [0.0, 6.0, 0.0],
                scale: 1.0,
                yaw_radians: 0.0,
                motion_seed: 9,
                time_seconds: 0.0,
                walk_phase: None,
                walk_amplitude: 1.0,
            },
            None,
        )
        .unwrap();
    for osc in &circuit.oscillators {
        assert_eq!(newborn.learned_offset(osc.key), Some(0.0));
    }
    parent.reset_personal_offsets();
    for osc in &severed_circuit.oscillators {
        assert_eq!(parent.learned_offset(osc.key), Some(0.0));
    }
}
