use std::sync::Arc;

use modulus::{BrickProjectionRevision, pages::Pages};

use crate::{BrickChange, BrickDiagnostics, BrickFrameInput, BrickRevision};

#[cfg(feature = "resident-atlas")]
pub use conatus::resident::PagedView;

pub(super) struct ResidentPages {
    pub(super) pointer_extent: [u32; 3],
    pub(super) atlas_extent: [u32; 3],
    pub(super) revision: BrickRevision,
    pub(super) projection_revision: BrickProjectionRevision,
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
        let shape_recreated = slot.as_ref().is_none_or(|r| {
            r.pointer_extent != shared.pointer_extent() || r.atlas_extent != shared.atlas_extent()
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

        if let BrickChange::Slots(slots) = input.change {
            diagnostics.changed_slots_declared = slots.len();
        }
        let max_binding = u64::from(ctx.device.limits().max_storage_buffer_binding_size);
        let pages = Arc::clone(shared.pages());
        let byte_len = pages.bytes().max(16);

        let need_buffer = slot.as_ref().is_none_or(|r| r.capacity_bytes < byte_len);
        let previous = slot.as_ref().map(|r| Arc::clone(&r.pages));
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

        // A class change may move payloads after the edited slot. Compare
        // the published words, not the slot number. Leave equal prefixes
        // and suffixes in place, including on camera-only changes.
        let words = pages.words();
        let (start, end) = if !full && !need_buffer {
            let old = previous.as_ref().expect("resident").words();
            let start = words.iter().zip(old).take_while(|(a, b)| a == b).count();
            let end = if words.len() == old.len() {
                words.len()
                    - words[start..]
                        .iter()
                        .rev()
                        .zip(old[start..].iter().rev())
                        .take_while(|(a, b)| a == b)
                        .count()
            } else {
                words.len()
            };
            (start, end)
        } else {
            (0, words.len())
        };
        if end > start {
            ctx.queue.write_buffer(
                &buffer,
                (start * 4) as u64,
                bytemuck::cast_slice(&words[start..end]),
            );
            diagnostics.brick_upload_bytes += ((end - start) * 4) as u64;
            diagnostics.atlas_write_calls += 1;
        }

        *slot = Some(Self {
            pointer_extent: shared.pointer_extent(),
            atlas_extent: shared.atlas_extent(),
            revision: input.revision,
            projection_revision: input.map.projection_revision(),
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
