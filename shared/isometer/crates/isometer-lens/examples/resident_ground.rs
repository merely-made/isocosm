use std::mem::{size_of, size_of_val};

use burn::{
    backend::wgpu::{RuntimeOptions, WgpuDevice, graphics::AutoGraphicsApi, init_setup},
    tensor::Tensor,
};
use conatus::resident::{
    ChunkBounds, ChunkStamp, DirtyRegion, PagedView, PlaneBundle, PlaneClass, PlaneId, PlaneWrite,
    ReadEpoch, ResidentChunk, ResidentChunkError, ResidentClient,
};
use isometer_core::{fixtures, ground::Ground};
use isometer_lens::{
    BrickChange, BrickFrameInput, BrickMap, BrickRevision, BrickTracer, Flight, Grade, LeasedAtlas,
};
use serde::{Deserialize, Serialize};

#[path = "resident_ground/atlas.rs"]
mod atlas;
use atlas::{changed_texels, resident_atlas};

const PAGE_BYTES: usize = 4096;
const ATLAS: &str = "ground:atlas";
const WIDTH: u32 = 96;
const HEIGHT: u32 = 64;
const SOURCE_EPOCH: u64 = 10;
const COMMITTED_EPOCH: u64 = 11;
const FIELD_SHAPE: [usize; 3] = [3, 3, 3];
const FIELD_CENTER: usize = 13;

#[derive(Clone, Debug)]
struct CandidateGroundDelta {
    source_revision: u64,
    observed_read_epoch: u64,
    at: [i32; 3],
    radius: i32,
    proposed_occupancy: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct AcceptedGroundDelta {
    source_revision: u64,
    committed_revision: u64,
    observed_read_epoch: u64,
    at: [i32; 3],
    radius: i32,
    removed_voxels: u32,
}

#[derive(Debug, Serialize)]
struct Receipt {
    gate: &'static str,
    adapter: String,
    backend: String,
    source_revision: u64,
    committed_revision: u64,
    burn_raw_same_allocation: bool,
    durability_readback_bytes: usize,
    proposed_occupancy: f32,
    accepted_removed_voxels: u32,
    protected_previous_frame: bool,
    overlapping_atlas_bytes: u64,
    publication_extra_bytes: u64,
    scratch_bytes: u64,
    publication_us: u128,
    resident_patch_bytes: usize,
    initial_resident_voxel_bytes: u64,
    committed_resident_voxel_bytes: u64,
    committed_read_epoch: u64,
    committed_cpu_projection_bytes: u64,
    expected_read_epoch: u64,
    epoch_mismatch_refusals: u32,
    epoch_fallback_matches_committed: bool,
    resident_bytes_in_use: u64,
    resident_number_allocs: u64,
    resident_commit_allocator_growth: u64,
    changed_pixels: usize,
    unchanged_atlas_bytes: u64,
    accepted_delta_bytes: usize,
    replay_matches: bool,
}

fn field_index([x, y, z]: [usize; 3]) -> usize {
    x * FIELD_SHAPE[1] * FIELD_SHAPE[2] + y * FIELD_SHAPE[2] + z
}

fn material_field(ground: &Ground, centre: [i32; 3]) -> Vec<f32> {
    let mut values = vec![0.0; FIELD_SHAPE.iter().product()];
    for x in 0..FIELD_SHAPE[0] {
        for y in 0..FIELD_SHAPE[1] {
            for z in 0..FIELD_SHAPE[2] {
                let at = [
                    centre[0] + x as i32 - 1,
                    centre[1] + y as i32 - 1,
                    centre[2] + z as i32 - 1,
                ];
                values[field_index([x, y, z])] = if ground.solid(at) { 1.0 } else { 0.0 };
            }
        }
    }
    values
}

fn shift_negative(tensor: Tensor<3>, dim: usize) -> Tensor<3> {
    let [x, y, z] = tensor.dims();
    match dim {
        0 => Tensor::cat(
            vec![
                tensor.clone().slice([0..1, 0..y, 0..z]),
                tensor.slice([0..x - 1, 0..y, 0..z]),
            ],
            0,
        ),
        1 => Tensor::cat(
            vec![
                tensor.clone().slice([0..x, 0..1, 0..z]),
                tensor.slice([0..x, 0..y - 1, 0..z]),
            ],
            1,
        ),
        2 => Tensor::cat(
            vec![
                tensor.clone().slice([0..x, 0..y, 0..1]),
                tensor.slice([0..x, 0..y, 0..z - 1]),
            ],
            2,
        ),
        _ => unreachable!("a 3D tensor has three axes"),
    }
}

fn shift_positive(tensor: Tensor<3>, dim: usize) -> Tensor<3> {
    let [x, y, z] = tensor.dims();
    match dim {
        0 => Tensor::cat(
            vec![
                tensor.clone().slice([1..x, 0..y, 0..z]),
                tensor.slice([x - 1..x, 0..y, 0..z]),
            ],
            0,
        ),
        1 => Tensor::cat(
            vec![
                tensor.clone().slice([0..x, 1..y, 0..z]),
                tensor.slice([0..x, y - 1..y, 0..z]),
            ],
            1,
        ),
        2 => Tensor::cat(
            vec![
                tensor.clone().slice([0..x, 0..y, 1..z]),
                tensor.slice([0..x, 0..y, z - 1..z]),
            ],
            2,
        ),
        _ => unreachable!("a 3D tensor has three axes"),
    }
}

fn diffuse(input: Tensor<3>) -> Tensor<3> {
    let neighbors = shift_negative(input.clone(), 0)
        + shift_positive(input.clone(), 0)
        + shift_negative(input.clone(), 1)
        + shift_positive(input.clone(), 1)
        + shift_negative(input.clone(), 2)
        + shift_positive(input.clone(), 2);
    input.clone() + (neighbors - input.mul_scalar(6.0)).mul_scalar(0.1)
}

fn propose(client: ResidentClient, ground: &Ground, at: [i32; 3]) -> (CandidateGroundDelta, bool) {
    let values = material_field(ground, at);
    assert_eq!(values[FIELD_CENTER], 1.0, "proposal target must be solid");
    let plane = PlaneId::new("candidate_occupancy").expect("valid plane name");
    let mut chunk = ResidentChunk::new(
        client,
        "ground:proposal",
        ChunkBounds {
            origin: at.map(|axis| i64::from(axis - 1)),
            extent: FIELD_SHAPE.map(|axis| axis as u32),
        },
        ground.revision(),
        ReadEpoch::new(SOURCE_EPOCH),
        vec![DirtyRegion {
            origin: [0; 3],
            extent: FIELD_SHAPE.map(|axis| axis as u32),
        }],
    );
    chunk
        .insert_plane(plane.clone(), PlaneClass::Temporary, FIELD_SHAPE, &values)
        .expect("resident candidate plane");
    let raw = chunk.raw_kernel_view(&plane).expect("raw candidate view");
    let burn = chunk.burn_f32_view(&plane).expect("Burn candidate view");
    let same_allocation = raw.allocation() == burn.allocation();
    let proposed_occupancy = diffuse(burn.into_tensor())
        .slice([1..2, 1..2, 1..2])
        .into_data()
        .try_to_vec::<f32>()
        .expect("one candidate scalar")[0];
    (
        CandidateGroundDelta {
            source_revision: raw.stamp().revision,
            observed_read_epoch: raw.stamp().valid_read_epoch.get(),
            at,
            radius: 0,
            proposed_occupancy,
        },
        same_allocation,
    )
}

fn accept(
    ground: &mut Ground,
    candidate: CandidateGroundDelta,
) -> Result<AcceptedGroundDelta, String> {
    if candidate.source_revision != ground.revision() {
        return Err("candidate was produced from a stale Ground revision".into());
    }
    if candidate.observed_read_epoch != SOURCE_EPOCH {
        return Err("candidate was produced outside the accepted read epoch".into());
    }
    if !candidate.proposed_occupancy.is_finite() || candidate.proposed_occupancy >= 1.0 {
        return Err("candidate does not propose a finite material reduction".into());
    }
    if !ground.solid(candidate.at) {
        return Err("candidate target is not an authoritative solid voxel".into());
    }
    let removed_voxels = ground.carve(candidate.at, candidate.radius);
    if removed_voxels == 0 {
        return Err("accepted carve changed no authoritative voxel".into());
    }
    Ok(AcceptedGroundDelta {
        source_revision: candidate.source_revision,
        committed_revision: ground.revision(),
        observed_read_epoch: candidate.observed_read_epoch,
        at: candidate.at,
        radius: candidate.radius,
        removed_voxels,
    })
}

fn camera(ground: &Ground) -> Flight {
    let top = ground.surface(4, 4).expect("fixture column");
    Flight {
        eye: [4.5, top as f32 + 14.0, 4.5],
        yaw: 0.0,
        pitch: -1.52,
        fov: 0.15,
        far: 48.0,
    }
}

fn main() {
    let mut ground = fixtures::ground(4_242, 64);
    let initial_ground = ground.clone();
    let mut map = BrickMap::from_ground(&ground).expect("Ground fits the brick atlas");
    let view = camera(&ground);
    let grade = Grade::clay();
    let target = [4, ground.surface(4, 4).expect("fixture column"), 4];

    let device_key = WgpuDevice::default();
    let setup = init_setup::<AutoGraphicsApi>(&device_key, RuntimeOptions::default());
    let adapter = setup.adapter.get_info();
    let client = ResidentClient::from_wgpu(
        setup.instance.clone(),
        setup.adapter.clone(),
        setup.device.clone(),
        setup.queue.clone(),
    );
    let mut tracer =
        BrickTracer::with_device(setup.device.clone(), setup.queue.clone(), WIDTH, HEIGHT);

    let initial_extent = map.atlas_extent();
    let (mut resident_atlas, atlas_plane) = resident_atlas(
        client.clone(),
        ATLAS,
        map.atlas(),
        initial_extent,
        ground.revision(),
        SOURCE_EPOCH,
    );
    let initial_atlas = resident_atlas
        .paged_view(&atlas_plane)
        .expect("initial paged atlas view");
    let source = map.clone();
    let capture_source = |tracer: &mut BrickTracer, atlas: &PagedView| {
        tracer
            .capture(
                BrickFrameInput::new(
                    &source,
                    BrickRevision(atlas.stamp().revision),
                    &view,
                    &grade,
                )
                .with_leased_atlas(
                    LeasedAtlas::pages(
                        atlas,
                        source.projection_revision(),
                        [0; 3],
                        [0; 3],
                        initial_extent,
                    )
                    .expect("whole atlas lease"),
                )
                .with_expected_read_epoch(SOURCE_EPOCH),
            )
            .expect("initial resident Ground frame")
    };
    let initial = capture_source(&mut tracer, &initial_atlas);
    assert_eq!(initial.diagnostics.epoch_lease_rejections, 0);
    assert_eq!(
        initial.diagnostics.leased_atlas_bytes,
        map.atlas().len() as u64
    );
    assert_eq!(
        initial.diagnostics.brick_upload_bytes,
        size_of_val(map.pointers()) as u64,
        "the tracer should upload pointers, not voxel materials"
    );

    let (candidate, same_allocation) = propose(client.clone(), &ground, target);
    let proposed_occupancy = candidate.proposed_occupancy;
    let accepted = accept(&mut ground, candidate).expect("Ground accepts bounded candidate");
    assert_eq!(accepted.committed_revision, accepted.source_revision + 1);
    let dirty = ground.drain_dirty();
    let slots = map
        .refresh(&ground, dirty)
        .expect("a carve preserves the brick map shape");
    assert_eq!(slots.len(), 1, "the radius-zero delta changes one brick");
    let slot = slots[0];
    let slot_origin = map.atlas_slot_origin(slot).expect("assigned atlas slot");
    let changed_indices = changed_texels(&source, &map, slot_origin);
    assert_eq!(
        changed_indices.len(),
        accepted.removed_voxels as usize,
        "the accepted radius-zero carve should alter one atlas texel"
    );
    let changed_index = changed_indices[0];
    let patch_start =
        changed_index / wgpu::COPY_BUFFER_ALIGNMENT as usize * wgpu::COPY_BUFFER_ALIGNMENT as usize;
    let patch_end = patch_start + wgpu::COPY_BUFFER_ALIGNMENT as usize;
    let atlas_xy = initial_extent[0] as usize * initial_extent[1] as usize;
    let dirty_origin = [
        (changed_index % initial_extent[0] as usize) as u32,
        ((changed_index / initial_extent[0] as usize) % initial_extent[1] as usize) as u32,
        (changed_index / atlas_xy) as u32,
    ];
    assert!((0..3).all(|axis| {
        dirty_origin[axis] >= slot_origin[axis] && dirty_origin[axis] < slot_origin[axis] + 8
    }));
    let committed_stamp = ChunkStamp {
        revision: ground.revision(),
        valid_read_epoch: ReadEpoch::new(COMMITTED_EPOCH),
    };
    let memory_before_commit = client
        .compute_client()
        .memory_report(burn::cubecl::MemoryScope::Device)
        .usage();
    let writes = [PlaneWrite::new(
        &atlas_plane,
        patch_start,
        &map.atlas()[patch_start..patch_end],
    )];
    let bundle = |max_extra_bytes| PlaneBundle {
        identity: &ATLAS,
        expected: initial_atlas.stamp(),
        committed: committed_stamp,
        writes: &writes,
        dirty: vec![DirtyRegion {
            origin: dirty_origin,
            extent: [1; 3],
        }],
        max_extra_bytes,
    };
    let required = (2 * PAGE_BYTES + patch_end - patch_start) as u64;
    assert_eq!(
        resident_atlas.commit_bundle(&setup.queue, bundle(required - 1)),
        Err(ResidentChunkError::PublicationBudget {
            required,
            available: required - 1
        })
    );
    assert_eq!(resident_atlas.stamp(), initial_atlas.stamp());
    assert_eq!(client.bytes_in_use(), memory_before_commit.in_use_bytes);
    let started = std::time::Instant::now();
    let publication = resident_atlas
        .commit_bundle(&setup.queue, bundle(required))
        .expect("patch retained resident atlas");
    let publication_us = started.elapsed().as_micros();
    let publication_extra_bytes = publication.working_bytes().unwrap();
    assert_eq!(publication_extra_bytes, required);
    let overlapping_atlas_bytes = client
        .bytes_in_use()
        .checked_sub(memory_before_commit.in_use_bytes)
        .expect("the source is still leased");
    let committed_atlas = resident_atlas
        .paged_view(&atlas_plane)
        .expect("committed paged atlas view");
    assert_eq!(overlapping_atlas_bytes, PAGE_BYTES as u64);
    assert_eq!(initial_atlas.stamp().revision, accepted.source_revision);
    let mut reader =
        BrickTracer::with_device(setup.device.clone(), setup.queue.clone(), WIDTH, HEIGHT);
    let previous = capture_source(&mut reader, &initial_atlas);
    assert_eq!(previous.diagnostics.epoch_lease_rejections, 0);
    assert_eq!(
        previous.diagnostics.leased_atlas_bytes,
        source.atlas().len() as u64
    );
    assert_eq!(previous.pixels, initial.pixels);
    drop(reader);
    drop(initial_atlas);
    client.poll_device();
    let memory_after_commit = client
        .compute_client()
        .memory_report(burn::cubecl::MemoryScope::Device)
        .usage();
    assert_eq!(
        memory_before_commit.in_use_bytes,
        memory_after_commit.in_use_bytes
    );
    assert_eq!(
        memory_before_commit.allocation_count,
        memory_after_commit.allocation_count
    );
    assert_eq!(committed_atlas.stamp().revision, ground.revision());
    assert_eq!(
        committed_atlas.stamp().valid_read_epoch.get(),
        COMMITTED_EPOCH
    );
    let committed_slot = LeasedAtlas::pages(
        &committed_atlas,
        map.projection_revision(),
        slot_origin,
        slot_origin,
        [8; 3],
    )
    .expect("committed slot lease");
    let forged = LeasedAtlas {
        read_epoch: SOURCE_EPOCH,
        ..committed_slot
    };
    assert!(!forged.fits());
    let committed = tracer
        .capture(
            BrickFrameInput::new(&map, BrickRevision(ground.revision()), &view, &grade)
                .changed(BrickChange::Slots(&slots))
                .with_leased_atlas(committed_slot)
                .with_expected_read_epoch(COMMITTED_EPOCH),
        )
        .expect("committed resident Ground frame");
    assert_eq!(committed.diagnostics.epoch_lease_rejections, 0);
    assert_eq!(
        committed.diagnostics.leased_atlas_bytes,
        8 * 8 * 8,
        "the committed lease should copy only its retained brick"
    );
    assert_eq!(
        committed.diagnostics.observed_read_epoch,
        Some(COMMITTED_EPOCH)
    );
    assert_eq!(
        committed.diagnostics.brick_upload_bytes,
        size_of::<u32>() as u64,
        "the committed frame should upload one pointer and zero voxel bytes"
    );
    let changed_pixels = initial
        .pixels
        .chunks_exact(4)
        .zip(committed.pixels.chunks_exact(4))
        .filter(|(before, after)| before != after)
        .count();
    assert!(
        changed_pixels > 0,
        "the accepted resident delta is not visible"
    );

    let mut epoch_probe =
        BrickTracer::with_device(setup.device.clone(), setup.queue.clone(), WIDTH, HEIGHT);
    epoch_probe
        .capture(BrickFrameInput::new(
            &map,
            BrickRevision(accepted.source_revision),
            &view,
            &grade,
        ))
        .expect("epoch probe baseline");
    let refused = epoch_probe
        .capture(
            BrickFrameInput::new(&map, BrickRevision(ground.revision()), &view, &grade)
                .changed(BrickChange::Slots(&slots))
                .with_leased_atlas(committed_slot)
                .with_expected_read_epoch(COMMITTED_EPOCH + 1),
        )
        .expect("mismatched epoch frame");
    assert_eq!(refused.diagnostics.epoch_lease_rejections, 1);
    assert_eq!(refused.diagnostics.leased_atlas_bytes, 0);
    assert_eq!(
        refused.diagnostics.brick_upload_bytes,
        size_of::<u32>() as u64 + 512,
        "the refused lease falls back to one CPU slot"
    );
    assert_eq!(
        refused.pixels, committed.pixels,
        "the CPU fallback must draw the committed picture"
    );

    let steady = tracer
        .capture(BrickFrameInput::new(
            &map,
            BrickRevision(ground.revision()),
            &view,
            &grade,
        ))
        .expect("unchanged committed frame");
    assert_eq!(steady.pixels, committed.pixels);
    assert_eq!(steady.diagnostics.brick_upload_bytes, 0);
    assert_eq!(steady.diagnostics.leased_atlas_bytes, 0);

    let wire = serde_json::to_vec(&accepted).expect("serialize accepted delta");
    let replayed: AcceptedGroundDelta =
        serde_json::from_slice(&wire).expect("deserialize accepted delta");
    let mut replay_ground = initial_ground;
    let replay_removed = replay_ground.carve(replayed.at, replayed.radius);
    assert_eq!(replay_removed, replayed.removed_voxels);
    assert_eq!(replay_ground, ground);

    println!(
        "{}",
        serde_json::to_string_pretty(&Receipt {
            gate: "resident-ground-composition",
            adapter: adapter.name,
            backend: format!("{:?}", adapter.backend),
            source_revision: accepted.source_revision,
            committed_revision: accepted.committed_revision,
            burn_raw_same_allocation: same_allocation,
            durability_readback_bytes: size_of::<f32>(),
            proposed_occupancy,
            accepted_removed_voxels: accepted.removed_voxels,
            protected_previous_frame: previous.pixels == initial.pixels,
            overlapping_atlas_bytes,
            publication_extra_bytes,
            scratch_bytes: publication.scratch,
            publication_us,
            resident_patch_bytes: patch_end - patch_start,
            initial_resident_voxel_bytes: initial.diagnostics.leased_atlas_bytes,
            committed_resident_voxel_bytes: committed.diagnostics.leased_atlas_bytes,
            committed_read_epoch: committed
                .diagnostics
                .observed_read_epoch
                .expect("committed lease epoch"),
            committed_cpu_projection_bytes: committed.diagnostics.brick_upload_bytes,
            expected_read_epoch: COMMITTED_EPOCH,
            epoch_mismatch_refusals: refused.diagnostics.epoch_lease_rejections,
            epoch_fallback_matches_committed: refused.pixels == committed.pixels,
            resident_bytes_in_use: memory_after_commit.in_use_bytes,
            resident_number_allocs: memory_after_commit.allocation_count,
            resident_commit_allocator_growth: memory_after_commit
                .in_use_bytes
                .saturating_sub(memory_before_commit.in_use_bytes),
            changed_pixels,
            unchanged_atlas_bytes: steady.diagnostics.leased_atlas_bytes,
            accepted_delta_bytes: wire.len(),
            replay_matches: true,
        })
        .expect("serialize receipt")
    );
}
