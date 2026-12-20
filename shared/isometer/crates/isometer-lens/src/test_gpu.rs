use std::sync::OnceLock;

use crate::renderer::Lens;
use crate::tracer::BrickTracer;

#[derive(Clone)]
pub(crate) struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

pub(crate) fn gpu() -> Option<Gpu> {
    static SHARED: OnceLock<Option<Gpu>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            let instance =
                wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
            let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
            let (device, queue) =
                pollster::block_on(adapter.request_device(&Default::default())).ok()?;
            Some(Gpu {
                instance,
                adapter,
                device,
                queue,
            })
        })
        .clone()
}

pub(crate) fn tracer(width: u32, height: u32) -> Option<BrickTracer> {
    let gpu = gpu()?;
    Some(BrickTracer::with_device(
        gpu.device, gpu.queue, width, height,
    ))
}

pub(crate) fn lens(width: u32, height: u32) -> Option<Lens> {
    let gpu = gpu()?;
    Some(Lens::with_device(gpu.device, gpu.queue, width, height))
}
