use std::sync::Arc;

use modulus::{
    BrickMap as SharedBrickMap, BrickProjectionRevision,
    pages::{Cells, Directory, Limits, Pages},
};

use crate::{ATLAS_BUDGET_BYTES, BrickChange, BrickDiagnostics, BrickFrameInput, BrickRevision};

#[cfg(feature = "resident-atlas")]
pub use conatus::resident::PagedView;

pub(super) struct ResidentPages {
    pub(super) pointer_extent: [u32; 3],
    pub(super) atlas_extent: [u32; 3],
    pub(super) revision: BrickRevision,
    pub(super) projection_revision: BrickProjectionRevision,
    pub(super) slot_cells: Vec<Option<Box<Cells>>>,
    pub(super) pages: Arc<Pages>,
    pub(super) buffer: wgpu::Buffer,
    pub(super) capacity_bytes: u64,
    pub(super) bind: wgpu::BindGroup,
}

pub(super) struct UploadContext<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) layout: &'a wgpu::BindGroupLayout,
    pub(super) params: &'a wgpu::Buffer,
    pub(super) roster: &'a wgpu::Buffer,
}

impl ResidentPages {
    pub(super) fn ensure(
        slot: &mut Option<Self>,
        ctx: UploadContext<'_>,
        input: BrickFrameInput<'_>,
        diagnostics: &mut BrickDiagnostics,
    ) {
        let shared = input.map;
        let capacity = shared.capacity();
        let shape_recreated = slot.as_ref().is_none_or(|r| {
            r.pointer_extent != shared.pointer_extent()
                || r.atlas_extent != shared.atlas_extent()
                || r.slot_cells.len() != capacity + 1
        });
        let full = shape_recreated || matches!(input.change, BrickChange::Full);
        let projection_changed = slot
            .as_ref()
            .is_none_or(|r| r.projection_revision != input.map.projection_revision());
        if let Some(resident) = slot.as_ref()
            && resident.revision == input.revision
            && !projection_changed
            && !full
        {
            diagnostics.map_revision_unchanged = true;
            return;
        }
        diagnostics.map_recreated = shape_recreated;
        diagnostics.projection_replaced = projection_changed && !shape_recreated;
        diagnostics.full_map_upload = full;

        let slot_cells = if full {
            let mut all = vec![None; capacity + 1];
            for s in 1..=capacity as u32 {
                all[s as usize] = extract_slot_yzx(shared, s);
            }
            all
        } else {
            let mut prev = std::mem::take(&mut slot.as_mut().expect("resident checked").slot_cells);
            if let BrickChange::Slots(slots) = input.change {
                diagnostics.changed_slots_declared = slots.len();
                for &s in slots {
                    if (s as usize) < prev.len() {
                        prev[s as usize] = extract_slot_yzx(shared, s);
                    }
                }
            }
            prev
        };

        let [sx, sy, sz] = shared.pointer_extent();
        let total_entries = (sx * sy * sz).max(1);
        let empty: Cells = [0u8; 512];
        let mut refs: Vec<Option<&Cells>> = Vec::with_capacity(total_entries as usize);
        for by in 0..sy {
            for bz in 0..sz {
                for bx in 0..sx {
                    let s = shared.pointer_at([bx, by, bz]).unwrap_or(0) as usize;
                    let cell_ref = if s == 0 {
                        Some(&empty)
                    } else {
                        slot_cells
                            .get(s)
                            .and_then(|c| c.as_deref())
                            .or(Some(&empty))
                    };
                    refs.push(cell_ref);
                }
            }
        }

        let max_binding = u64::from(ctx.device.limits().max_storage_buffer_binding_size);
        let budget = (u64::from(total_entries) * 544 + 4096)
            .max(ATLAS_BUDGET_BYTES * 2)
            .min(max_binding);
        let mut directory = Directory::new(Limits {
            budget,
            max_binding,
            max_entries: total_entries.max(512),
            alignment: 16,
        });
        let candidate = directory
            .stage(0, [sx, sy, sz], &refs)
            .expect("staged within computed page budget");
        let pages = directory.publish(candidate).expect("fresh directory");
        let byte_len = pages.bytes().max(16);

        let need_buffer = slot.as_ref().is_none_or(|r| r.capacity_bytes < byte_len);
        let (buffer, capacity_bytes, bind) = if need_buffer {
            let alloc = byte_len.next_power_of_two().max(65_536).min(max_binding);
            let buffer = ctx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("modulus classed terrain pages"),
                size: alloc,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("page tracer bind group"),
                layout: ctx.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: ctx.params.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: ctx.roster.as_entire_binding(),
                    },
                ],
            });
            diagnostics.resource_creations += 1;
            diagnostics.bind_group_rebuilds += 1;
            (buffer, alloc, bind)
        } else {
            let prev = slot.take().expect("resident exists");
            (prev.buffer, prev.capacity_bytes, prev.bind)
        };

        ctx.queue
            .write_buffer(&buffer, 0, bytemuck::cast_slice(pages.words()));
        diagnostics.brick_upload_bytes += pages.bytes();
        diagnostics.atlas_write_calls += 1;

        *slot = Some(Self {
            pointer_extent: shared.pointer_extent(),
            atlas_extent: shared.atlas_extent(),
            revision: input.revision,
            projection_revision: input.map.projection_revision(),
            slot_cells,
            pages,
            buffer,
            capacity_bytes,
            bind,
        });
    }

    /// Stage a `conatus::resident::PagedView` byte range directly into a
    /// destination GPU storage buffer while validating stamp freshness.
    #[cfg(feature = "resident-atlas")]
    pub(super) fn copy_paged_view(
        encoder: &mut wgpu::CommandEncoder,
        view: &PagedView,
        expected_revision: u64,
        expected_epoch: u64,
        destination: &wgpu::Buffer,
        dest_offset: u64,
        len: u64,
    ) -> Result<(), String> {
        let stamp = view.stamp();
        if stamp.revision != expected_revision || stamp.valid_read_epoch.get() != expected_epoch {
            return Err("stale PagedView stamp rejected before PageTracer copy".into());
        }
        view.copy_range(encoder, 0, destination, dest_offset, len)
            .map_err(|e| format!("PagedView copy: {e:?}"))
    }
}

fn extract_slot_yzx(map: &SharedBrickMap, slot: u32) -> Option<Box<Cells>> {
    let [base_x, base_y, base_z] = map.atlas_slot_origin(slot)?;
    let [width, height, _] = map.atlas_extent();
    let atlas = map.atlas();
    let mut cells = Box::new([0u8; 512]);
    let mut any_solid = false;
    for y in 0..8u32 {
        for z in 0..8u32 {
            let row_start = (((base_z + z) * height + (base_y + y)) * width + base_x) as usize;
            let dst_start = ((y * 8 + z) * 8) as usize;
            let slice = &atlas[row_start..row_start + 8];
            cells[dst_start..dst_start + 8].copy_from_slice(slice);
            any_solid |= slice.iter().any(|&m| m != 0);
        }
    }
    any_solid.then_some(cells)
}
