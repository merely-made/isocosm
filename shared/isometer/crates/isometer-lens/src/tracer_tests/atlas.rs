use super::*;

#[cfg(feature = "resident-atlas")]
#[test]
fn a_row_split_between_resident_pages_matches_the_cpu_picture() {
    use conatus::resident::{
        ChunkBounds, PlaneClass, PlaneId, ReadEpoch, ResidentChunk, ResidentClient,
    };

    let Some(gpu) = crate::test_gpu::gpu() else {
        eprintln!("adapter unavailable");
        return;
    };
    let ground = ground();
    let map = BrickMap::from_ground(&ground).unwrap();
    let extent = map.atlas_extent();
    let [width, height, depth] = extent.map(|n| n as usize);
    let revision = BrickRevision(ground.revision());
    let camera = flight(&ground);
    let grade = Grade::clay();
    let frame = || BrickFrameInput::new(&map, revision, &camera, &grade);
    let client = ResidentClient::from_wgpu(
        gpu.instance,
        gpu.adapter,
        gpu.device.clone(),
        gpu.queue.clone(),
    );
    let mut chunk = ResidentChunk::new(
        client,
        "held",
        ChunkBounds {
            origin: [0; 3],
            extent,
        },
        revision.0,
        ReadEpoch::new(7),
        vec![],
    );
    let id = PlaneId::new("atlas").unwrap();
    let page_bytes = width * 8 - 4;
    chunk
        .insert_paged_plane(
            id.clone(),
            PlaneClass::Exact,
            [depth, height, width],
            map.atlas(),
            page_bytes,
        )
        .unwrap();
    let view = chunk.paged_view(&id).unwrap();
    assert_eq!(
        view.slices((7 * width) as u64, width as u64)
            .unwrap()
            .count(),
        2
    );
    let lease =
        LeasedAtlas::pages(&view, map.projection_revision(), [0; 3], [0; 3], extent).unwrap();
    let capture = |frame| {
        BrickTracer::with_device(gpu.device.clone(), gpu.queue.clone(), 96, 64)
            .capture(frame)
            .unwrap()
    };
    let cpu = capture(frame());
    let paged = capture(frame().with_leased_atlas(lease).with_expected_read_epoch(7));
    assert_eq!(
        paged.diagnostics.leased_atlas_bytes,
        map.atlas().len() as u64
    );
    assert_eq!(paged.pixels, cpu.pixels);
    let forged = LeasedAtlas {
        read_epoch: 8,
        ..lease
    };
    let refused = capture(
        frame()
            .with_leased_atlas(forged)
            .with_expected_read_epoch(8),
    );
    assert_eq!(refused.diagnostics.misfit_lease_rejections, 1);
    assert_eq!(refused.diagnostics.leased_atlas_bytes, 0);
    assert_eq!(refused.pixels, cpu.pixels);
}

#[test]
fn a_leased_atlas_fills_the_tracer_without_a_cpu_upload() {
    use wgpu::util::DeviceExt;

    let ground = ground();
    let map = BrickMap::from_ground(&ground).expect("atlas capacity");
    let Some(mut tracer) = crate::test_gpu::tracer(64, 64) else {
        eprintln!("no adapter; skipping leased atlas receipt");
        return;
    };
    let camera = flight(&ground);
    let grade = Grade::clay();
    let source_revision = BrickRevision(ground.revision());
    let revision = BrickRevision(source_revision.0 + 1);

    tracer
        .capture(BrickFrameInput::new(&map, source_revision, &camera, &grade))
        .expect("baseline CPU frame");

    let edge = 8u32;
    let source_width = edge * 2;
    let mut voxels = vec![0u8; (source_width * edge * edge) as usize];
    for z in 0..edge {
        for y in 0..edge {
            for x in edge..source_width {
                voxels[((z * edge + y) * source_width + x) as usize] = 2;
            }
        }
    }
    let leased_buffer = tracer
        .device()
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test lease"),
            contents: &voxels,
            usage: wgpu::BufferUsages::COPY_SRC,
        });
    let leased = LeasedAtlas {
        source: crate::AtlasSource::Buffer(&leased_buffer),
        offset: 0,
        size: voxels.len() as u64,
        source_origin: [edge, 0, 0],
        source_bytes_per_row: source_width,
        source_rows_per_image: edge,
        slot_origin: map.atlas_slot_origin(1).expect("first atlas slot"),
        extent: [edge; 3],
        revision,
        projection_revision: map.projection_revision(),
        read_epoch: 73,
    };
    let changed_slots = [1];
    let extends_past_buffer = LeasedAtlas {
        offset: 4,
        ..leased
    };
    let overflow = LeasedAtlas {
        offset: u64::MAX,
        ..leased
    };
    assert!(!extends_past_buffer.copyable_into(map.atlas_extent()));
    assert!(!overflow.copyable_into(map.atlas_extent()));

    let leased_frame = tracer
        .capture(
            BrickFrameInput::new(&map, revision, &camera, &grade)
                .changed(BrickChange::Slots(&changed_slots))
                .with_leased_atlas(leased),
        )
        .expect("leased brick frame");
    assert_eq!(
        leased_frame.diagnostics.leased_atlas_bytes,
        u64::from(edge * edge * edge),
        "the lease did not reach the atlas"
    );
    assert_eq!(
        leased_frame.diagnostics.stale_lease_rejections, 0,
        "a current lease was refused"
    );
    assert_eq!(leased_frame.diagnostics.observed_read_epoch, Some(73));
    assert_eq!(leased_frame.diagnostics.incomplete_lease_rejections, 0);
    assert!(
        leased_frame.diagnostics.brick_upload_bytes < map.atlas().len() as u64,
        "the atlas was uploaded from the CPU despite the lease: {} bytes",
        leased_frame.diagnostics.brick_upload_bytes
    );

    let mut fresh = crate::test_gpu::tracer(64, 64).expect("second tracer");
    fresh
        .capture(BrickFrameInput::new(&map, source_revision, &camera, &grade))
        .expect("stale-case baseline");
    let stale = LeasedAtlas {
        revision: BrickRevision(revision.0 + 1),
        ..leased
    };
    let stale_frame = fresh
        .capture(
            BrickFrameInput::new(&map, revision, &camera, &grade)
                .changed(BrickChange::Slots(&changed_slots))
                .with_leased_atlas(stale),
        )
        .expect("stale lease frame");
    assert_eq!(stale_frame.diagnostics.stale_lease_rejections, 1);
    assert_eq!(stale_frame.diagnostics.leased_atlas_bytes, 0);
    assert_eq!(stale_frame.diagnostics.observed_read_epoch, None);
    assert_eq!(stale_frame.diagnostics.incomplete_lease_rejections, 0);
    assert!(
        stale_frame.diagnostics.brick_upload_bytes >= u64::from(edge * edge * edge + 4),
        "a refused lease must fall back to the CPU upload"
    );

    let mut projection_keys = ground.keys();
    let previous_key = projection_keys.next().expect("one ground brick");
    let replacement_key = projection_keys
        .find(|key| *key != previous_key)
        .expect("another ground brick");
    let previous_map =
        BrickMap::from_ground_keys(&ground, BrickProjectionRevision(0), [previous_key])
            .expect("previous projected map");
    let projected_map =
        BrickMap::from_ground_keys(&ground, BrickProjectionRevision(1), [replacement_key])
            .expect("replacement projected map");
    assert_eq!(
        previous_map.pointer_extent(),
        projected_map.pointer_extent()
    );
    assert_eq!(previous_map.atlas_extent(), projected_map.atlas_extent());
    let mut projected = crate::test_gpu::tracer(64, 64).expect("projected tracer");
    projected
        .capture(BrickFrameInput::new(
            &previous_map,
            source_revision,
            &camera,
            &grade,
        ))
        .expect("projection baseline");
    let wrong_projection = LeasedAtlas {
        revision: source_revision,
        projection_revision: BrickProjectionRevision(0),
        slot_origin: projected_map
            .atlas_slot_origin(1)
            .expect("projected first slot"),
        ..leased
    };
    let projection_frame = projected
        .capture(
            BrickFrameInput::new(&projected_map, source_revision, &camera, &grade)
                .with_leased_atlas(wrong_projection),
        )
        .expect("projection-mismatch lease frame");
    assert_eq!(projection_frame.diagnostics.projection_lease_rejections, 1);
    assert_eq!(projection_frame.diagnostics.leased_atlas_bytes, 0);
    assert!(projection_frame.diagnostics.projection_replaced);
    assert!(!projection_frame.diagnostics.map_recreated);
    assert_eq!(projection_frame.diagnostics.resource_creations, 0);
    assert_eq!(projection_frame.diagnostics.bind_group_rebuilds, 0);
    assert_eq!(
        projection_frame.diagnostics.brick_upload_bytes,
        size_of_val(projected_map.pointers()) as u64 + projected_map.atlas().len() as u64,
        "a projection-mismatch lease must fall back to a full CPU publication"
    );
    let mut projection_control =
        crate::test_gpu::tracer(64, 64).expect("projection CPU control tracer");
    let projection_control_frame = projection_control
        .capture(BrickFrameInput::new(
            &projected_map,
            source_revision,
            &camera,
            &grade,
        ))
        .expect("fresh projection CPU control");
    assert_eq!(
        projection_frame.pixels, projection_control_frame.pixels,
        "projection lease refusal did not render the CPU fallback"
    );

    let mut third = crate::test_gpu::tracer(64, 64).expect("third tracer");
    third
        .capture(BrickFrameInput::new(&map, source_revision, &camera, &grade))
        .expect("misfit-case baseline");
    let misfit = LeasedAtlas {
        extent: [edge * 2, edge, edge],
        ..leased
    };
    assert!(!misfit.fits());
    let misfit_frame = third
        .capture(
            BrickFrameInput::new(&map, revision, &camera, &grade)
                .changed(BrickChange::Slots(&changed_slots))
                .with_leased_atlas(misfit),
        )
        .expect("misfit lease frame");
    assert_eq!(misfit_frame.diagnostics.misfit_lease_rejections, 1);
    assert_eq!(misfit_frame.diagnostics.leased_atlas_bytes, 0);
    assert_eq!(misfit_frame.diagnostics.observed_read_epoch, None);
    assert_eq!(misfit_frame.diagnostics.incomplete_lease_rejections, 0);
    assert!(
        misfit_frame.diagnostics.brick_upload_bytes >= u64::from(edge * edge * edge + 4),
        "a misfit lease must fall back to the CPU upload: uploaded {} of atlas {} (stale case uploaded {})",
        misfit_frame.diagnostics.brick_upload_bytes,
        map.atlas().len(),
        stale_frame.diagnostics.brick_upload_bytes
    );

    let mut fourth = crate::test_gpu::tracer(64, 64).expect("fourth tracer");
    let incomplete_frame = fourth
        .capture(BrickFrameInput::new(&map, revision, &camera, &grade).with_leased_atlas(leased))
        .expect("incomplete lease frame");
    assert_eq!(incomplete_frame.diagnostics.incomplete_lease_rejections, 1);
    assert_eq!(incomplete_frame.diagnostics.leased_atlas_bytes, 0);
    assert_eq!(incomplete_frame.diagnostics.observed_read_epoch, None);
    assert!(
        incomplete_frame.diagnostics.brick_upload_bytes >= map.atlas().len() as u64,
        "an incomplete full-frame lease suppressed the CPU fallback"
    );
}

#[test]
fn a_retargeted_projection_uploads_pointers_and_only_loaded_slots() {
    let ground = ground();
    let keys: Vec<[i16; 3]> = ground.keys().collect();
    assert!(keys.len() > 8, "the fixture world has a real brick set");
    let mut low = keys[0];
    let mut high = keys[0];
    for key in &keys {
        for axis in 0..3 {
            low[axis] = low[axis].min(key[axis]);
            high[axis] = high[axis].max(key[axis]);
        }
    }
    let pointer_extent =
        [0, 1, 2].map(|axis| (i32::from(high[axis]) - i32::from(low[axis]) + 1) as u32);
    let rows = (keys.len() as u32 + 1).div_ceil(256);

    let a: Vec<_> = keys[..keys.len() - 1].to_vec();
    let b: Vec<_> = keys[1..].to_vec();

    let mut map = BrickMap::with_capacity(BrickProjectionRevision(0), rows, pointer_extent)
        .expect("capacity map");
    map.retarget(&ground, BrickProjectionRevision(1), a.iter().copied())
        .expect("first selection");
    let Some(mut tracer) = crate::test_gpu::tracer(96, 64) else {
        eprintln!("no adapter; skipping retarget receipt");
        return;
    };
    let camera = flight(&ground);
    let grade = Grade::clay();
    let revision = BrickRevision(ground.revision());
    tracer
        .capture(BrickFrameInput::new(&map, revision, &camera, &grade))
        .expect("first full frame");

    let delta = map
        .retarget(&ground, BrickProjectionRevision(2), b.iter().copied())
        .expect("travelled selection");
    assert_eq!(delta.loaded_slots.len(), 1);
    assert_eq!(delta.evicted, 1);
    let travelled = tracer
        .capture(
            BrickFrameInput::new(&map, revision, &camera, &grade)
                .changed(BrickChange::Slots(&delta.loaded_slots)),
        )
        .expect("retargeted frame");

    assert_eq!(travelled.diagnostics.resource_creations, 0);
    assert!(!travelled.diagnostics.map_recreated);
    assert!(travelled.diagnostics.projection_replaced);
    let pointer_bytes = std::mem::size_of_val(map.pointers()) as u64;
    assert_eq!(
        travelled.diagnostics.brick_upload_bytes,
        pointer_bytes + delta.loaded_slots.len() as u64 * 512,
        "a retarget publishes the pointer volume plus only its loaded slots"
    );

    let rebuilt = BrickMap::from_ground_keys(&ground, BrickProjectionRevision(2), b)
        .expect("rebuilt selection");
    let mut fresh = crate::test_gpu::tracer(96, 64).expect("fresh tracer");
    let reference = fresh
        .capture(BrickFrameInput::new(&rebuilt, revision, &camera, &grade))
        .expect("rebuilt frame");
    assert_eq!(travelled.pixels, reference.pixels);
}

#[test]
fn a_lease_at_the_wrong_epoch_is_refused() {
    use wgpu::util::DeviceExt;

    let ground = ground();
    let map = BrickMap::from_ground(&ground).expect("atlas capacity");
    let Some(mut tracer) = crate::test_gpu::tracer(64, 64) else {
        eprintln!("no adapter; skipping epoch receipt");
        return;
    };
    let camera = flight(&ground);
    let grade = Grade::clay();
    let source_revision = BrickRevision(ground.revision());
    let revision = BrickRevision(source_revision.0 + 1);
    tracer
        .capture(BrickFrameInput::new(&map, source_revision, &camera, &grade))
        .expect("baseline CPU frame");

    let edge = 8u32;
    let voxels = vec![2u8; (edge * edge * edge) as usize];
    let lease_buffer = |device: &wgpu::Device| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("epoch lease"),
            contents: &voxels,
            usage: wgpu::BufferUsages::COPY_SRC,
        })
    };
    fn lease<'a>(
        buffer: &'a wgpu::Buffer,
        map: &BrickMap,
        revision: BrickRevision,
        size: u64,
        read_epoch: u64,
    ) -> LeasedAtlas<'a> {
        LeasedAtlas {
            source: crate::AtlasSource::Buffer(buffer),
            offset: 0,
            size,
            source_origin: [0, 0, 0],
            source_bytes_per_row: 8,
            source_rows_per_image: 8,
            slot_origin: map.atlas_slot_origin(1).expect("first atlas slot"),
            extent: [8; 3],
            revision,
            projection_revision: map.projection_revision(),
            read_epoch,
        }
    }
    let changed_slots = [1];

    let refused_buffer = lease_buffer(tracer.device());
    let refused = tracer
        .capture(
            BrickFrameInput::new(&map, revision, &camera, &grade)
                .changed(BrickChange::Slots(&changed_slots))
                .with_leased_atlas(lease(
                    &refused_buffer,
                    &map,
                    revision,
                    voxels.len() as u64,
                    72,
                ))
                .with_expected_read_epoch(73),
        )
        .expect("mismatched epoch frame");
    assert_eq!(refused.diagnostics.epoch_lease_rejections, 1);
    assert_eq!(refused.diagnostics.leased_atlas_bytes, 0);
    assert!(
        refused.diagnostics.brick_upload_bytes > 0,
        "the CPU path must fill a frame whose lease was refused"
    );

    let mut fresh = crate::test_gpu::tracer(64, 64).expect("second tracer");
    fresh
        .capture(BrickFrameInput::new(&map, source_revision, &camera, &grade))
        .expect("matching-case baseline");
    let accepted_buffer = lease_buffer(fresh.device());
    let accepted = fresh
        .capture(
            BrickFrameInput::new(&map, revision, &camera, &grade)
                .changed(BrickChange::Slots(&changed_slots))
                .with_leased_atlas(lease(
                    &accepted_buffer,
                    &map,
                    revision,
                    voxels.len() as u64,
                    73,
                ))
                .with_expected_read_epoch(73),
        )
        .expect("matching epoch frame");
    assert_eq!(accepted.diagnostics.epoch_lease_rejections, 0);
    assert_eq!(
        accepted.diagnostics.leased_atlas_bytes,
        u64::from(edge * edge * edge)
    );
    assert_eq!(accepted.diagnostics.observed_read_epoch, Some(73));
}
