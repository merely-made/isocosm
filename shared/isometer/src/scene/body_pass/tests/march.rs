// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H9 scene draws: marched hunks, bodies and the traced
//! terrain meet per pixel as the greedy mesh met them; and a body whose
//! content the march cannot hold takes its sprite under hybrid settings.

use super::*;
use crate::bodies::{BodyGeometry, MarchSettings};
use crate::scene::{GroundTerrain, TerrainSource};
use isometer_core::ground::{Ground, Terrain};
use isometer_mesh::{Volume, VolumeMap};

const SIDE: u32 = 129;

/// A host whose bodies take `0` (or the fixed face shade).
pub(super) struct Lit(pub(super) Option<crate::LightBlock>);
impl SceneHost for Lit {
    fn body_light(&self) -> Option<crate::LightBlock> {
        self.0.clone()
    }
}

pub(super) struct Flat;
impl Terrain for Flat {
    fn sea_level(&self, _extent: i32) -> i32 {
        1
    }
    fn surface(&self, _extent: i32, _x: i32, _z: i32) -> i32 {
        3
    }
}

pub(super) fn draw(seed: u64, k: u64, n: u64) -> u64 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ k.wrapping_add(0xD1B5_4A32_D192_ED03);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) % n.max(1)
}

/// `size` cells of material `base` with drawn holes and other materials.
pub(super) fn volume(seed: u64, size: [u32; 3], base: u8) -> Volume {
    let mut v = Volume::solid(size, base);
    for x in 0..size[0] {
        for y in 0..size[1] {
            for z in 0..size[2] {
                let k = u64::from(x + 97 * y + 9409 * z);
                match draw(seed, k, 6) {
                    0 => v.set(x, y, z, 0),
                    1 => v.set(x, y, z, base + 1 + draw(seed, 50_000 + k, 4) as u8),
                    _ => {},
                }
            }
        }
    }
    v
}

pub(super) fn at(subject: u64, document: &BodyDocument, position: [f32; 3]) -> SceneBody<'_> {
    SceneBody {
        pose: Pose {
            position,
            yaw_radians: 0.0,
        },
        ..body(subject, 0.0, document)
    }
}

/// One frame's colour, RGBA8, under `geometry`, with or without the terrain.
fn shot(
    geometry: BodyGeometry,
    bodies: &[SceneBody<'_>],
    map: &VolumeMap,
    terrain: Option<&GroundTerrain<'_>>,
) -> Vec<[u8; 4]> {
    shot_under(None, geometry, bodies, map, terrain)
}

/// As [`shot`], with terrain and bodies both lit by `light`, or the
/// tracer's fixed sun and the fixed face shade.
pub(super) fn shot_under(
    light: Option<&crate::LightBlock>,
    geometry: BodyGeometry,
    bodies: &[SceneBody<'_>],
    map: &VolumeMap,
    terrain: Option<&GroundTerrain<'_>>,
) -> Vec<[u8; 4]> {
    let (device, queue) = crate::test_gpu::device().expect("an adapter");
    let mut scene = Scene::new(device, queue, SIDE, SIDE).unwrap();
    scene.bodies_mut().set_geometry(geometry);
    if let Some(light) = light {
        scene.set_light(light.clone()).expect("a valid light");
    }
    let mut encoder = scene.device.create_command_encoder(&Default::default());
    scene
        .render(
            &mut encoder,
            SceneFrame {
                camera: SlabCamera::dimetric_2_1([0.0, 4.0, 0.0], 12.0, 1.0, 64.0).unwrap(),
                bodies,
                volumes: SceneVolumes::Voxels(map),
                terrain: terrain.map(|t| t as &dyn TerrainSource),
                dirty: &[],
                grade: isometer_lens::Grade {
                    fog_start: 1.0,
                    ..isometer_lens::Grade::clay()
                },
                terrain_appearance: None,
                body_budget: 8,
                capsules: None,
            },
            &mut Lit(light.cloned()),
        )
        .unwrap();
    scene.queue.submit([encoder.finish()]);
    assert_eq!(scene.bodies().stats.unresident, 0);
    let (_, _, pixels) = scene.capture(|_, _, _| {}).expect("a capture reads back");
    pixels
        .chunks_exact(4)
        .map(|p| [p[0], p[1], p[2], p[3]])
        .collect()
}

pub(super) fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= 3)
}

/// A drawn hunk half sunk in the ground with a drawn body standing up
/// through it: the march's frame equals the mesh's but for edge ties; each
/// pixel is the terrain's or the bodies', and each of terrain, hunk and body
/// wins somewhere over another (controls: each drawn alone).
#[test]
fn hunks_bodies_and_traced_terrain_occlude_each_other_per_pixel() {
    if crate::test_gpu::device().is_none() {
        eprintln!("no adapter; skipping the march scene draw");
        return;
    }
    let ground = Ground::grow_with(&Flat, 16, |_x, _z, _depth| 7);
    let terrain = GroundTerrain(&ground);
    for seed in [3_u64, 11, 29] {
        let mut map = VolumeMap::new();
        let (hunk_ref, body_ref) = (VolumeRef::from_tag(1), VolumeRef::from_tag(2));
        map.insert(hunk_ref, volume(seed, [10, 6, 10], 1));
        map.insert(body_ref, volume(seed + 1000, [4, 10, 4], 8));
        let hunk = BodyDocument::new(hunk_ref, [5, 3, 5]);
        let figure = BodyDocument::new(body_ref, [2, 5, 2]);
        // Off the cell grid, so no face lies in the terrain's plane and no
        // edge through a pixel centre: those ties may fall either way.
        let both = [
            at(1, &hunk, [-2.31, 4.37, -1.83]),
            at(2, &figure, [-1.83, 6.41, -2.29]),
        ];

        let marched = shot(BodyGeometry::March, &both, &map, Some(&terrain));
        let meshed = shot(BodyGeometry::Mesh, &both, &map, Some(&terrain));
        let differ = marched
            .iter()
            .zip(&meshed)
            .filter(|(a, b)| !near(**a, **b))
            .count();
        assert!(
            differ * 200 <= marched.len(),
            "seed {seed}: {differ} pixels differ from the mesh"
        );
        // A tie at an edge moves it by a pixel: each differing pixel shows
        // what the mesh shows beside it.
        let side = SIDE as i64;
        for i in (0..marched.len()).filter(|i| !near(marched[*i], meshed[*i])) {
            let (x, y) = (i as i64 % side, i as i64 / side);
            let beside = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)));
            let tie = beside
                .filter(|(x, y)| (0..side).contains(x) && (0..side).contains(y))
                .any(|(x, y)| near(marched[i], meshed[(y * side + x) as usize]));
            assert!(
                tie,
                "seed {seed}: pixel ({x}, {y}) differs from the mesh away from an edge"
            );
        }

        let ground_only = shot(BodyGeometry::March, &[], &map, Some(&terrain));
        let bodies_only = shot(BodyGeometry::March, &both, &map, None);
        let hunk_only = shot(BodyGeometry::March, &both[..1], &map, None);
        let figure_only = shot(BodyGeometry::March, &both[1..], &map, None);
        let empty = shot(BodyGeometry::March, &[], &map, None);
        let (mut buried, mut standing, mut hunk_front, mut figure_front, mut neither) =
            (0, 0, 0, 0, 0);
        for i in 0..marched.len() {
            let (c, t, b) = (marched[i], ground_only[i], bodies_only[i]);
            let drawn = !near(b, empty[i]);
            if !near(c, t) && !near(c, b) {
                neither += 1;
            }
            if drawn && !near(t, b) {
                buried += usize::from(near(c, t));
                standing += usize::from(near(c, b));
            }
            let (h, f) = (hunk_only[i], figure_only[i]);
            if !near(h, empty[i]) && !near(f, empty[i]) && !near(h, f) {
                hunk_front += usize::from(near(b, h));
                figure_front += usize::from(near(b, f));
            }
        }
        eprintln!(
            "H9 scene receipt, seed {seed}: {differ} differ from the mesh, {neither} neither, terrain hides {buried}, bodies stand {standing}, hunk ahead {hunk_front}, body ahead {figure_front}"
        );
        assert!(
            neither * 200 <= marched.len(),
            "seed {seed}: {neither} pixels are neither terrain nor bodies"
        );
        assert!(
            buried > 0 && standing > 0,
            "seed {seed}: terrain hides {buried}, bodies stand over {standing}"
        );
        assert!(
            hunk_front > 0 && figure_front > 0,
            "seed {seed}: hunk ahead {hunk_front}, body ahead {figure_front}"
        );
    }
}

/// A body whose content no march level fits draws by its mesh that frame,
/// then takes its sprite for the held frames and tries the march again.
/// Control: with room, it stays live.
#[test]
fn a_starved_body_takes_its_sprite_until_the_hold_ends() {
    let (device, queue) =
        crate::test_gpu::device().expect("GPU is required for the sprite receipt");
    let doc = BodyDocument::new(VolumeRef::from_tag(82), [6, 2, 6]);
    let volumes = DeclaredExtentVolumes::from_documents([&doc], 1);
    let bodies = [body(1, 0.0, &doc)];
    let none = MarchSettings {
        atlas_bytes: 256 * 512,
        page_edge: 1,
        pool_edge: 1,
        mips: 0,
    };
    let run = |starve: bool| {
        let mut scene = Scene::new(device.clone(), queue.clone(), VIEW, VIEW).unwrap();
        if starve {
            let device = scene.device.clone();
            scene
                .bodies_mut()
                .set_march_settings(&device, none)
                .unwrap();
        }
        let mut host = host();
        host.settings = host.settings.with_starved_frames(2);
        (0..5)
            .map(|_| {
                let stats = render(&mut scene, camera(6.0), &bodies, &volumes, &mut host);
                (
                    stats.starved_bodies,
                    stats.sprite_bodies,
                    scene.bodies().stats.unresident,
                )
            })
            .collect::<Vec<_>>()
    };
    // Frame 1 draws live by its mesh; 2 and 3 hold the sprite; 4 releases
    // it into the transition back, which starves again; 5 holds again.
    assert_eq!(
        run(true),
        [(0, 0, 1), (1, 1, 0), (1, 1, 0), (0, 1, 1), (1, 1, 0)]
    );
    assert!(run(false).iter().all(|frame| *frame == (0, 0, 0)));
}
