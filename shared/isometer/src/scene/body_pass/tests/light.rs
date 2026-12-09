// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::{LightBlock, PointLight};

/// The tracer's fixed sun with its direction's x moved by `by`.
fn moved(by: f32) -> LightBlock {
    let mut light = isometer_lens::fixed_light();
    if let Some(sun) = &mut light.sun {
        sun.direction[0] -= by;
    }
    light
}

fn noon() -> LightBlock {
    moved(0.0)
}

fn torch(position: [f32; 3]) -> PointLight {
    PointLight {
        position,
        color: [1.0, 0.8, 0.6],
        intensity: 4.0,
        radius: 4.0,
        casts_shadows: false,
    }
}

fn lit(points: Vec<PointLight>) -> LightBlock {
    LightBlock { points, ..noon() }
}

/// A far sprite under `first`, then under `second`: (refreshes, hits, stamp changed).
fn relight(step: f32, first: LightBlock, second: LightBlock) -> (u32, u32, bool) {
    let (device, queue) =
        crate::test_gpu::device().expect("GPU is required for the sprite receipt");
    let doc = BodyDocument::new(VolumeRef::from_tag(81), [2; 3]);
    let volumes = DeclaredExtentVolumes::from_documents([&doc], 1);
    let bodies = [body(1, 0.0, &doc)];
    let mut scene = Scene::new(device, queue, VIEW, VIEW).unwrap();
    let mut host = host();
    host.settings = host.settings.with_light_step(step);
    host.light = Some(first);
    let before = render(&mut scene, camera(6.0), &bodies, &volumes, &mut host);
    assert_eq!((before.refreshes, before.sprite_bodies), (1, 1));
    host.light = Some(second);
    let after = render(&mut scene, camera(6.0), &bodies, &volumes, &mut host);
    assert_eq!(after.sprite_bodies, 1);
    (
        after.refreshes,
        after.hits,
        after.light_stamp != before.light_stamp,
    )
}

#[test]
fn the_sun_rebakes_an_image_only_past_its_quantum() {
    assert_eq!(relight(1.0 / 16.0, noon(), moved(-0.01)), (0, 1, false));
    assert_eq!(relight(1.0 / 16.0, noon(), moved(0.2)), (1, 0, true));
    // Control: an exact light rebakes on any movement.
    assert_eq!(relight(0.0, noon(), moved(-0.01)), (1, 0, true));
}

/// A point rebakes the images it reaches and no other: each image keys the
/// light in its own frame, quantized there.
#[test]
fn a_point_rebakes_only_the_images_it_reaches() {
    let (device, queue) =
        crate::test_gpu::device().expect("GPU is required for the sprite receipt");
    let doc = BodyDocument::new(VolumeRef::from_tag(81), [2; 3]);
    let volumes = DeclaredExtentVolumes::from_documents([&doc], 1);
    let bodies = [body(1, -3.0, &doc), body(2, 3.0, &doc)];
    let mut scene = Scene::new(device, queue, VIEW, VIEW).unwrap();
    let mut host = host();
    host.settings = host.settings.with_light_step(1.0 / 16.0);
    host.settings.max_refreshes = 2;
    host.light = Some(lit(vec![torch([-6.0, 1.0, 0.5])]));
    let mut frame = |host: &mut Host, light: LightBlock| {
        host.light = Some(light);
        let stats = render(&mut scene, camera(6.0), &bodies, &volumes, host);
        assert_eq!(stats.sprite_bodies, 2);
        (stats.refreshes, stats.hits)
    };
    assert_eq!(frame(&mut host, lit(vec![torch([-6.0, 1.0, 0.5])])), (2, 0));
    // The torch steps toward the first body: only its image rebakes.
    assert_eq!(frame(&mut host, lit(vec![torch([-5.5, 1.0, 0.5])])), (1, 1));
    // Controls: a move inside the quantum, and a torch that reaches
    // neither body, rebake nothing.
    assert_eq!(
        frame(&mut host, lit(vec![torch([-5.49, 1.0, 0.5])])),
        (0, 2)
    );
    let far = vec![torch([-5.5, 1.0, 0.5]), torch([40.0, 1.0, 0.5])];
    assert_eq!(frame(&mut host, lit(far)), (0, 2));
    // A sun step rebakes both.
    let mut turned = lit(vec![torch([-5.5, 1.0, 0.5])]);
    turned.sun = moved(0.2).sun;
    assert_eq!(frame(&mut host, turned), (2, 0));
}

#[test]
fn a_held_sprite_bound_keeps_an_examined_subject_a_sprite() {
    let (device, queue) =
        crate::test_gpu::device().expect("GPU is required for the sprite receipt");
    let doc = BodyDocument::new(VolumeRef::from_tag(81), [2; 3]);
    let volumes = DeclaredExtentVolumes::from_documents([&doc], 1);
    let near = body(1, 0.0, &doc);
    let mut scene = Scene::new(device, queue, VIEW, VIEW).unwrap();
    let mut host = host();
    host.examined = Some(near.subject);
    host.held_sprite = Some(near.subject);
    let held = render(&mut scene, camera(1.5), &[near], &volumes, &mut host);
    assert_eq!((held.sprite_bodies, held.refreshes), (1, 1));
    // Control: once live detail is held, examination promotes at once.
    host.held_sprite = None;
    let live = render(&mut scene, camera(1.5), &[near], &volumes, &mut host);
    assert_eq!(live.sprite_bodies, 0);
}

#[test]
fn a_style_change_rebakes_only_when_the_style_moves() {
    let (device, queue) =
        crate::test_gpu::device().expect("GPU is required for the sprite receipt");
    let doc = BodyDocument::new(VolumeRef::from_tag(81), [2; 3]);
    let volumes = DeclaredExtentVolumes::from_documents([&doc], 1);
    let bodies = [body(1, 0.0, &doc)];
    let mut scene = Scene::new(device, queue, VIEW, VIEW).unwrap();
    let mut host = host();
    host.light = Some(noon());
    let mut refreshes =
        |host: &mut Host| render(&mut scene, camera(6.0), &bodies, &volumes, host).refreshes;
    assert_eq!(refreshes(&mut host), 1);
    // Control: an unchanged style keeps the image.
    assert_eq!(refreshes(&mut host), 0);
    host.display = crate::BodyDisplay::NeutralGamma22;
    assert_eq!(refreshes(&mut host), 1);
    assert_eq!(refreshes(&mut host), 0);
}

/// The hunks plan's H10 draw: one torch over a drawn hunk and body half sunk
/// in the ground brightens the traced terrain, the hunk and the body, each
/// drawn alone and all together, and darkens nothing (light only adds).
/// Control: a torch whose range reaches nothing in view changes no pixel.
#[test]
fn a_point_light_shades_terrain_bodies_and_hunks_alike() {
    use super::march::{Flat, at, near, shot_under, volume};
    use crate::bodies::BodyGeometry;
    use crate::scene::GroundTerrain;
    use isometer_core::ground::Ground;
    use isometer_mesh::VolumeMap;

    if crate::test_gpu::device().is_none() {
        eprintln!("no adapter; skipping the point light scene draw");
        return;
    }
    let ground = Ground::grow_with(&Flat, 16, |_x, _z, _depth| 7);
    let terrain = GroundTerrain(&ground);
    let mut map = VolumeMap::new();
    let (hunk_ref, body_ref) = (VolumeRef::from_tag(1), VolumeRef::from_tag(2));
    map.insert(hunk_ref, volume(3, [10, 6, 10], 1));
    map.insert(body_ref, volume(1003, [4, 10, 4], 8));
    let hunk = BodyDocument::new(hunk_ref, [5, 3, 5]);
    let figure = BodyDocument::new(body_ref, [2, 5, 2]);
    let both = [
        at(1, &hunk, [-2.31, 4.37, -1.83]),
        at(2, &figure, [-1.83, 6.41, -2.29]),
    ];
    let day = noon();
    let torch = |position, radius| PointLight {
        position,
        color: [1.0, 0.7, 0.4],
        intensity: 60.0,
        radius,
        casts_shadows: false,
    };
    let lit = lit(vec![torch([3.0, 11.0, 3.0], 16.0)]);
    let unseen = LightBlock {
        points: vec![torch([400.0, 11.0, 400.0], 4.0)],
        ..noon()
    };
    let brightness = |p: [u8; 4]| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]);
    let empty = shot_under(Some(&day), BodyGeometry::March, &[], &map, None);
    let scenes: [(&str, &[SceneBody<'_>], bool); 4] = [
        ("terrain", &[], true),
        ("hunk", &both[..1], false),
        ("body", &both[1..], false),
        ("all", &both, true),
    ];
    for (name, bodies, with_terrain) in scenes {
        let ground = with_terrain.then_some(&terrain);
        let shoot = |light| shot_under(Some(light), BodyGeometry::March, bodies, &map, ground);
        let (before, after) = (shoot(&day), shoot(&lit));
        let drawn = (0..before.len()).filter(|&i| !near(before[i], empty[i]) || with_terrain);
        let (mut brighter, mut darker) = (0, 0);
        for i in drawn {
            let (b, a) = (brightness(before[i]), brightness(after[i]));
            brighter += usize::from(a > b + 6);
            darker += usize::from(a + 3 < b);
        }
        eprintln!("H10 point light receipt, {name}: {brighter} pixels brighter, {darker} darker");
        assert!(brighter > 0, "{name}: the torch brightens nothing");
        assert_eq!(darker, 0, "{name}: the torch darkens a pixel");
        let control = shoot(&unseen);
        let moved = (0..before.len())
            .filter(|&i| !near(before[i], control[i]))
            .count();
        assert_eq!(
            moved, 0,
            "{name}: a torch out of range changes {moved} pixels"
        );
    }
}
