use super::*;
use modulus::BrickTrace;

#[path = "tests/far_window_measurement.rs"]
mod far_window_measurement;

#[test]
fn horizon_pool_obeys_host_texture_limits_before_publication() {
    let scene = ResidencyScene::grow();
    let mut limits = AtlasLimits {
        max_texture_dimension_3d: 128,
        max_atlas_bytes: 8 * RESIDENT_BUDGET_BYTES,
    };
    let pool = HorizonPool::with_limits(&scene, limits).unwrap();
    assert!(pool.resident_bytes() <= RESIDENT_BUDGET_BYTES);
    assert!(pool.map().atlas_extent().into_iter().all(|axis| axis <= 128));
    assert!(pool.map().pointer_extent().into_iter().all(|axis| axis <= 128));
    assert_eq!(pool.capacity(), HorizonPool::new(&scene).unwrap().capacity());

    limits.max_texture_dimension_3d = 64;
    assert!(matches!(
        HorizonPool::with_limits(&scene, limits),
        Err(ResidencyError::BrickMap(BrickMapError::TooManyBricks {
            maximum: 0,
            ..
        }))
    ));
}

#[test]
fn horizon_pool_keeps_a_stricter_host_atlas_budget() {
    let scene = ResidencyScene::grow();
    let atlas_budget = 2 * 128 * 1024;
    let pool = HorizonPool::with_limits(
        &scene,
        AtlasLimits {
            max_atlas_bytes: atlas_budget,
            ..AtlasLimits::DEFAULT
        },
    )
    .unwrap();
    assert_eq!(pool.map().atlas().len() as u64, atlas_budget);
    assert_eq!(pool.capacity(), 511);
    assert!(pool.resident_bytes() <= RESIDENT_BUDGET_BYTES);
    assert!(pool.capacity() < HorizonPool::new(&scene).unwrap().capacity());
}

#[test]
fn the_zoom_trace_contains_continuous_and_rapid_changes() {
    assert_eq!(zoom_distance(0), CLOSE_DISTANCE);
    assert!(zoom_distance(24) > zoom_distance(23));
    assert_eq!(zoom_distance(47), FAR_DISTANCE);
    assert_eq!(zoom_distance(48), CLOSE_DISTANCE);
    assert_eq!(zoom_distance(60), FAR_DISTANCE);
    assert_eq!(visible_range(CLOSE_DISTANCE, 16.0 / 9.0), 32);
    assert_eq!(visible_range(FAR_DISTANCE, 16.0 / 9.0), 127);
}

#[test]
fn horizon_pool_pages_a_region_that_cannot_be_wholly_resident() {
    let scene = ResidencyScene::grow();
    assert!(matches!(
        crate::brick::from_ground(&scene.ground),
        Err(BrickMapError::TooManyBricks { .. })
    ));
    let mut pool = HorizonPool::new(&scene).unwrap();
    let (close_visible, close_camera) = view(&scene, CLOSE_DISTANCE);
    let close = pool
        .prepare_view(&scene, close_visible, close_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("initial page");
    let close_keys = pool.current_keys.clone();
    assert!(
        pool.prepare_view(&scene, close_visible, close_camera, crate::gpu::SIZE)
            .unwrap()
            .is_none()
    );
    let (far_visible, far_camera) = view(&scene, FAR_DISTANCE);
    let far = pool
        .prepare_view(&scene, far_visible, far_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("far page");
    assert!(far.metrics.loaded_bricks > 0);
    assert!(far.metrics.resident_bricks > close.metrics.resident_bricks);
    assert!(far.metrics.resident_bytes <= RESIDENT_BUDGET_BYTES);
    assert!(pool.current_keys.is_superset(&close_keys));
    assert_exact_view(pool.footprints.source_map(), pool.map(), far_camera, crate::gpu::SIZE);
    let (close_visible, close_camera) = view(&scene, CLOSE_DISTANCE);
    let recovered = pool
        .prepare_view(&scene, close_visible, close_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("rapid close recovery");
    assert!(recovered.metrics.evicted_bricks > 0);
    let ground_at = [scene.focus[0], scene.focus[1] - 1, scene.focus[2]];
    assert!(scene.ground.solid(ground_at));
    assert_ne!(pool.map().material_at(ground_at), 0);
}

#[test]
fn horizon_pool_retargets_without_changing_its_extents() {
    let mut scene = ResidencyScene::grow();
    let mut pool = HorizonPool::new(&scene).expect("horizon pool under budget");
    assert!(pool.resident_bytes() <= RESIDENT_BUDGET_BYTES);
    let rows = u64::from(pool.map().atlas_extent()[1] / 8);
    let row = pool.map().atlas().len() as u64 / rows;
    assert!(pool.resident_bytes() + row > RESIDENT_BUDGET_BYTES);
    let extents = (pool.map().pointer_extent(), pool.map().atlas_extent());

    let (close_visible, close_camera) = view(&scene, CLOSE_DISTANCE);
    let first = pool
        .prepare_view(&scene, close_visible, close_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("initial page");
    let close_keys = pool.current_keys.clone();
    assert_eq!(first.delta.loaded_slots.len(), first.metrics.resident_bricks);
    assert!(
        pool.prepare_view(&scene, close_visible, close_camera, crate::gpu::SIZE)
            .unwrap()
            .is_none()
    );

    let (far_visible, far_camera) = view(&scene, FAR_DISTANCE);
    let far = pool
        .prepare_view(&scene, far_visible, far_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("far page");
    assert!(far.metrics.resident_bricks <= pool.capacity());
    assert_eq!(far.delta.evicted, 0, "zooming out keeps the close page");
    assert!(far.delta.retained > 0);
    assert!(pool.current_keys.is_superset(&close_keys));
    assert_exact_view(pool.footprints.source_map(), pool.map(), far_camera, crate::gpu::SIZE);
    assert_eq!((pool.map().pointer_extent(), pool.map().atlas_extent()), extents);

    assert!(scene.move_focus_x(BRICK));
    let far_camera = scene.camera(FAR_DISTANCE, crate::gpu::SIZE[0] as f32 / crate::gpu::SIZE[1] as f32);
    let travelled = pool
        .prepare_view(&scene, far_visible, far_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("same-band travel");
    assert!(!travelled.delta.loaded_slots.is_empty());
    assert_eq!(travelled.delta.loaded_slots.len(), travelled.metrics.loaded_bricks);
    assert!(travelled.delta.evicted > 0);
    assert_eq!((pool.map().pointer_extent(), pool.map().atlas_extent()), extents);
    let ground_at = [scene.focus[0], scene.focus[1] - 1, scene.focus[2]];
    assert!(scene.ground.solid(ground_at));
    assert_ne!(pool.map().material_at(ground_at), 0);
}

#[test]
fn horizon_residency_frames_ground_and_reports_shortfall() {
    let scene = ResidencyScene::grow();
    let mut pool = HorizonPool::new(&scene).unwrap();
    let cam = isometer::SlabCamera::dimetric_2_1(scene.focus.map(|v| v as f32), 20.0, 1.5, 128.0).unwrap();
    let stats = pool.prepare_horizon(&scene.ground, cam).unwrap();
    assert_eq!(stats.cell[0], 1);
    assert!(stats.bricks[0] > 0);
    assert_eq!(stats.anchor, [0, 0, 0]);
    let tiny = HorizonPool::with_limits(
        &scene,
        AtlasLimits {
            max_texture_dimension_3d: 128,
            max_atlas_bytes: 128 * 1024,
        },
    );
    if let Ok(mut tiny_pool) = tiny {
        let wide = isometer::SlabCamera::dimetric_2_1(scene.focus.map(|v| v as f32), 80.0, 1.5, 256.0).unwrap();
        let err = tiny_pool.prepare_horizon(&scene.ground, wide).err().expect("tiny budget reports D2 shortfall").to_string();
        assert!(err.contains("examined ground") && err.contains("horizon") && err.contains("available"), "{err}");
    }
}

#[test]
fn refused_world_change_preserves_stable_anchor_and_map_then_recovers() {
    let mut scene = ResidencyScene::grow();
    let original_focus = scene.focus;
    let limits = AtlasLimits {
        max_texture_dimension_3d: 2048,
        max_atlas_bytes: 256 * 1024,
    };
    let mut pool = HorizonPool::with_limits(&scene, limits).unwrap();
    let (near_visible, near_camera) = view(&scene, CLOSE_DISTANCE);
    let near = pool
        .prepare_view(&scene, near_visible, near_camera, crate::gpu::SIZE)
        .unwrap()
        .expect("initial near page");
    let original_anchor = pool.near_anchor_keys.clone();
    let original_keys = pool.current_keys.clone();
    let original_revision = pool.projection_revision();
    let original_pointers = pool.map().pointers().to_vec();
    let original_atlas = pool.map().atlas().to_vec();

    assert!(scene.move_focus_x(BRICK));
    let (far_visible, far_camera) = view(&scene, FAR_DISTANCE);
    let far_keys = pool.footprints.keys(&scene.ground, scene.focus, far_camera, crate::gpu::SIZE).unwrap();
    assert!(far_keys.len() > pool.capacity());
    assert!(matches!(
        pool.prepare_view(&scene, far_visible, far_camera, crate::gpu::SIZE),
        Err(ResidencyError::BrickMap(BrickMapError::TooManyBricks { .. }))
    ));
    assert_eq!(pool.near_anchor_keys, original_anchor);
    assert_eq!(pool.current_keys, original_keys);
    assert_eq!(pool.projection_revision(), original_revision);
    assert_eq!(pool.map().pointers(), original_pointers);
    assert_eq!(pool.map().atlas(), original_atlas);

    assert!(scene.move_focus_x(-BRICK));
    assert_eq!(scene.focus, original_focus);
    let far_camera = scene.camera(FAR_DISTANCE, 1.0);
    let far_visible = visible_range(FAR_DISTANCE, 1.0);
    let recovered = pool
        .prepare_view(&scene, far_visible, far_camera, [1, 1])
        .unwrap()
        .expect("coarse far view fits alongside retained near page");
    assert_eq!(recovered.metrics.projection_revision, pool.map().projection_revision());
    assert_eq!(recovered.delta.evicted, 0);
    assert!(pool.current_keys.is_superset(&original_keys));
    assert_eq!(pool.near_anchor_keys, original_anchor);
    assert!(pool.current_keys.len() <= pool.capacity());
    assert_eq!(near.metrics.resident_bricks, original_keys.len());
}

#[test]
fn same_key_ground_edit_refreshes_content_without_changing_projection_identity() {
    use isometer::core::ground::{ROCK, SOIL};

    let mut scene = ResidencyScene::grow();
    let camera = scene.camera(CLOSE_DISTANCE, 1.0);
    let visible = visible_range(CLOSE_DISTANCE, 1.0);
    let mut pool = HorizonPool::new(&scene).unwrap();
    pool.prepare_view(&scene, visible, camera, [1, 1]).unwrap().expect("initial one-pixel selection");
    let selected_keys = pool.current_keys.clone();
    let key = *selected_keys.iter().next().expect("camera hits terrain");
    let projection = pool.map().projection_revision();
    let (brick, origin) = scene.ground.brick_materials(key).unwrap();
    let (index, old_material) = brick.raw().iter().copied().enumerate().find(|(_, m)| *m != 0).expect("solid voxel");
    let local = [
        (index % BRICK as usize) as i32,
        (index / (BRICK * BRICK) as usize) as i32,
        (index / BRICK as usize % BRICK as usize) as i32,
    ];
    let at = [origin[0] + local[0], origin[1] + local[1], origin[2] + local[2]];
    let new_material = if old_material == SOIL { ROCK } else { SOIL };
    assert_eq!(scene.ground.write([(at, new_material)]).unwrap(), 1);
    let content_revision = scene.ground.revision();

    let updated = pool.prepare_view(&scene, visible, camera, [1, 1]).unwrap().expect("content revision refresh");
    assert_eq!(pool.current_keys, selected_keys);
    assert_eq!(pool.ground_revision, Some(content_revision));
    assert_eq!(updated.metrics.projection_revision, projection);
    assert_eq!(pool.map().projection_revision(), projection);
    assert_eq!(updated.delta.loaded_slots.len(), selected_keys.len());
    assert_eq!(pool.map().material_at(at), new_material);
}

fn view(scene: &ResidencyScene, distance: f32) -> (i32, TraceCamera) {
    let aspect = crate::gpu::SIZE[0] as f32 / crate::gpu::SIZE[1] as f32;
    (visible_range(distance, aspect), scene.camera(distance, aspect))
}

fn assert_exact_view(source: &BrickMap, resident: &BrickMap, camera: TraceCamera, size: [u32; 2]) {
    for y in 0..size[1] {
        for x in 0..size[0] {
            let ndc = [
                2.0 * (x as f32 + 0.5) / size[0] as f32 - 1.0,
                1.0 - 2.0 * (y as f32 + 0.5) / size[1] as f32,
            ];
            let (origin, direction) = camera.ray_at(ndc).unwrap();
            match (
                source.trace(origin, direction, camera.far()),
                resident.trace(origin, direction, camera.far()),
            ) {
                (BrickTrace::Hit(s), BrickTrace::Hit(r)) => assert_eq!(s.voxel, r.voxel, "pixel ({x},{y})"),
                (BrickTrace::Clear, BrickTrace::Clear) => {},
                (s, r) => panic!("pixel ({x},{y}) differs: source={s:?}, resident={r:?}"),
            }
        }
    }
}
