// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use isometer_core::ground::{Ground, Terrain};
use isometer_core::{BodyDocument, VolumeRef};
use isometer_lens::{Grade, fixed_light};

use crate::scene::{GroundTerrain, SceneFrame, SceneHost};
use crate::{
    DeclaredExtentVolumes, LightBlock, PointLight, Pose, Scene, SceneBody, SceneVolumes,
    SlabCamera, SubjectKey,
};

const VIEW: u32 = 96;
const STONE: u8 = 3;

struct Flat;

impl Terrain for Flat {
    fn sea_level(&self, _: i32) -> i32 {
        1
    }
    fn surface(&self, _: i32, _: i32, _: i32) -> i32 {
        3
    }
}

struct Host(Option<LightBlock>);

impl SceneHost for Host {
    fn body_light(&self) -> Option<LightBlock> {
        self.0.clone()
    }
}

fn flat() -> Ground {
    let mut ground = Ground::grow_with(&Flat, 24, |_, _, _| STONE);
    ground.drain_dirty();
    ground
}

/// A wall 5 high, across the sun.
fn wall(material: u8) -> Vec<([i32; 3], u8)> {
    (4..9).flat_map(|y| (0..4).map(move |z| ([1, y, z], material))).collect()
}

fn walled() -> Ground {
    let mut ground = flat();
    ground.write(wall(STONE)).unwrap();
    ground
}

fn sun(casts_shadows: bool) -> LightBlock {
    let mut light = fixed_light();
    let sun = light.sun.as_mut().unwrap();
    // From behind the wall, so its shadow falls on the side the camera sees.
    (sun.direction, sun.casts_shadows) = ([0.7, -0.6, -0.2], casts_shadows);
    light
}

fn torch(casts_shadows: bool) -> LightBlock {
    LightBlock {
        sun: None,
        points: vec![PointLight {
            position: [-4.5, 7.0, 2.0],
            color: [1.0; 3],
            intensity: 3.0,
            radius: 16.0,
            casts_shadows,
        }],
        ..fixed_light()
    }
}

fn scene() -> Scene {
    let (device, queue) = crate::test_gpu::device().expect("GPU is required for the shadow receipts");
    Scene::new(device, queue, VIEW, VIEW).unwrap()
}

/// One frame of `ground` lit by `terrain`, with a box body at each of `at`
/// lit by `bodies`.
fn frame(
    scene: &mut Scene,
    ground: &mut Ground,
    terrain: &LightBlock,
    bodies: &LightBlock,
    at: &[[f32; 3]],
) -> Vec<u8> {
    let document = BodyDocument::new(VolumeRef::from_tag(81), [2; 3]);
    let volumes = DeclaredExtentVolumes::from_documents([&document], 1);
    let placed: Vec<_> = at
        .iter()
        .enumerate()
        .map(|(id, position)| SceneBody {
            subject: SubjectKey(id as u64 + 1),
            document: &document,
            pose: Pose { position: *position, yaw_radians: 0.0 },
            scale: 1.0,
            grounded: false,
            tint: [1.0; 3],
            materials: &[],
            always_visible: false,
            damage: &[],
        })
        .collect();
    let dirty = ground.drain_dirty();
    scene.set_light(terrain.clone()).unwrap();
    let mut encoder = scene.device.create_command_encoder(&Default::default());
    scene
        .render(
            &mut encoder,
            SceneFrame {
                camera: SlabCamera::dimetric_2_1([0.5, 4.0, 0.5], 10.0, 1.0, 64.0).unwrap(),
                bodies: &placed,
                volumes: SceneVolumes::DeclaredSolid(&volumes),
                terrain: Some(&GroundTerrain(ground)),
                dirty: &dirty,
                grade: Grade { fog_start: 1.0, ..Grade::clay() },
                terrain_appearance: None,
                body_budget: 8,
                capsules: None,
            },
            &mut Host(Some(bodies.clone())),
        )
        .unwrap();
    scene.queue.submit([encoder.finish()]);
    scene.capture(|_, _, _| {}).expect("a capture reads back").2
}

/// Pixels darker in `b` than in `a`; none may be brighter.
fn darkened(a: &[u8], b: &[u8]) -> usize {
    let mut count = 0;
    for (a, b) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        assert!((0..3).all(|k| b[k] <= a[k]), "a shadow brightened {a:?} to {b:?}");
        count += usize::from(a != b);
    }
    count
}

#[test]
fn open_ground_is_exactly_as_it_was_under_every_light_that_casts() {
    for (plain, casting) in [(sun(false), sun(true)), (torch(false), torch(true))] {
        let before = frame(&mut scene(), &mut flat(), &plain, &plain, &[]);
        let after = frame(&mut scene(), &mut flat(), &casting, &casting, &[]);
        assert_eq!(darkened(&before, &after), 0, "ground shadowed itself");
    }
}

#[test]
fn a_wall_shadows_the_ground_behind_it_from_the_sun_and_from_a_torch() {
    for (plain, casting) in [(sun(false), sun(true)), (torch(false), torch(true))] {
        let before = frame(&mut scene(), &mut walled(), &plain, &plain, &[]);
        let after = frame(&mut scene(), &mut walled(), &casting, &casting, &[]);
        let count = darkened(&before, &after);
        assert!(count > 40, "{count} pixels fell in shadow");
        assert!(count < (VIEW * VIEW / 2) as usize, "{count} pixels fell in shadow");
    }
}

#[test]
fn a_body_shadows_the_ground_and_not_itself() {
    let (plain, casting) = (sun(false), sun(true));
    let at = [[0.0, 7.0, 0.0]];
    let before = frame(&mut scene(), &mut flat(), &plain, &plain, &at);
    let ground = frame(&mut scene(), &mut flat(), &casting, &plain, &at);
    assert!(darkened(&before, &ground) > 10, "the body cast nothing");
    let body = frame(&mut scene(), &mut flat(), &plain, &casting, &at);
    assert_eq!(darkened(&before, &body), 0, "a body in the open shadowed itself");
}

#[test]
fn a_body_behind_a_wall_stands_in_its_shadow() {
    let (plain, casting) = (sun(false), sun(true));
    let at = [[4.0, 5.0, 0.5]];
    let before = frame(&mut scene(), &mut walled(), &plain, &plain, &at);
    let after = frame(&mut scene(), &mut walled(), &plain, &casting, &at);
    assert!(darkened(&before, &after) > 10, "the wall left the body lit");
}

/// The volume follows edits and moving bodies: one scene kept through them
/// draws what a new one does.
#[test]
fn edits_and_movement_leave_no_stale_shadow() {
    let light = sun(true);
    let mut kept = scene();
    let mut ground = walled();
    for at in [[4.0, 5.0, 0.5], [6.0, 8.0, -4.0], [6.5, 8.0, -4.0]] {
        let moved = frame(&mut kept, &mut ground, &light, &light, &[at]);
        assert!(moved == frame(&mut scene(), &mut walled(), &light, &light, &[at]), "stale at {at:?}");
    }
    ground.write(wall(0)).unwrap();
    let cleared = frame(&mut kept, &mut ground, &light, &light, &[]);
    assert!(cleared == frame(&mut scene(), &mut flat(), &light, &light, &[]), "stale after the edit");
}

#[test]
fn ambient_occlusion_darkens_corners_alone() {
    let light = sun(false);
    let mut dim = scene();
    dim.set_ambient_occlusion(1.0);
    let open = frame(&mut scene(), &mut flat(), &light, &light, &[]);
    assert_eq!(darkened(&open, &frame(&mut dim, &mut flat(), &light, &light, &[])), 0);
    let mut dim = scene();
    dim.set_ambient_occlusion(1.0);
    let before = frame(&mut scene(), &mut walled(), &light, &light, &[]);
    let after = frame(&mut dim, &mut walled(), &light, &light, &[]);
    assert!(darkened(&before, &after) > 20, "no corner darkened");
}
