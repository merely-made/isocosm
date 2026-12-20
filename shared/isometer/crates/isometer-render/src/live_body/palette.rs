use bytemuck::{Pod, Zeroable};

pub const PALETTE_ENTRIES: usize = 256;

pub type PaletteColour = [u8; 3];

pub(super) const BLOCK_BYTES: u64 = (PALETTE_ENTRIES * 16) as u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialPalette<'a>(&'a [PaletteColour]);

impl<'a> MaterialPalette<'a> {
    pub fn new(colours: &'a [PaletteColour]) -> Self {
        Self(&colours[..colours.len().min(PALETTE_ENTRIES)])
    }

    pub fn entries(&self) -> &'a [PaletteColour] {
        self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn colour(&self, id: u8) -> Option<PaletteColour> {
        self.0.get(usize::from(id)).copied()
    }

    pub fn linear(&self, id: u8) -> Option<[f32; 3]> {
        self.colour(id).map(|colour| colour.map(linear_from_display))
    }
}

pub fn linear_from_display(channel: u8) -> f32 {
    let value = f32::from(channel) / 255.0;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

pub(super) fn palette_slot<'a>(
    palette: Option<MaterialPalette<'a>>,
    tables: &mut Vec<MaterialPalette<'a>>,
) -> u32 {
    let Some(palette) = palette.filter(|table| !table.is_empty()) else {
        return 0;
    };
    let index = tables
        .iter()
        .position(|table| table.entries() == palette.entries())
        .unwrap_or_else(|| {
            tables.push(palette);
            tables.len() - 1
        });
    index as u32 + 1
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct PaletteBlock {
    entries: [[f32; 4]; PALETTE_ENTRIES],
}

impl PaletteBlock {
    pub(super) fn of(palette: MaterialPalette<'_>) -> Self {
        let mut block = Self::zeroed();
        for (slot, colour) in block.entries.iter_mut().zip(palette.entries()) {
            let linear = colour.map(linear_from_display);
            *slot = [linear[0], linear[1], linear[2], 1.0];
        }
        block
    }
}

pub(super) struct PaletteTable {
    pub(super) layout: wgpu::BindGroupLayout,
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    slots: usize,
    uploaded: Vec<u8>,
}

impl PaletteTable {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mesocosm live body palette layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(BLOCK_BYTES),
                },
                count: None,
            }],
        });
        let (buffer, bind_group) = allocate(device, &layout, 1);
        Self {
            layout,
            buffer,
            bind_group,
            slots: 1,
            uploaded: vec![0; BLOCK_BYTES as usize],
        }
    }

    pub(super) fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    pub(super) fn offset(slot: u32) -> u32 {
        slot * BLOCK_BYTES as u32
    }

    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        blocks: &[PaletteBlock],
        mut write: impl FnMut(&wgpu::Buffer, u64, &[u8]),
    ) -> usize {
        if blocks.len() > self.slots {
            let slots = blocks.len().next_power_of_two();
            (self.buffer, self.bind_group) = allocate(device, &self.layout, slots);
            self.slots = slots;
            self.uploaded = vec![0; slots * BLOCK_BYTES as usize];
        }
        let mut written = 0;
        for (slot, block) in blocks.iter().enumerate() {
            let bytes = bytemuck::bytes_of(block);
            let at = slot * BLOCK_BYTES as usize;
            if self.uploaded[at..at + bytes.len()] == *bytes {
                continue;
            }
            write(&self.buffer, at as wgpu::BufferAddress, bytes);
            self.uploaded[at..at + bytes.len()].copy_from_slice(bytes);
            written += bytes.len();
        }
        written
    }
}

fn allocate(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    slots: usize,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("mesocosm live body palettes"),
        size: slots as wgpu::BufferAddress * BLOCK_BYTES,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("mesocosm live body palette bind group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &buffer,
                offset: 0,
                size: wgpu::BufferSize::new(BLOCK_BYTES),
            }),
        }],
    });
    (buffer, bind_group)
}
