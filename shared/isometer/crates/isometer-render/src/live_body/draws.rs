use super::*;

impl LiveBodyRenderer {
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        clip_from_world: [[f32; 4]; 4],
        clip_slab: Option<ClipSlab>,
        bodies: &[LiveBody<'_>],
    ) -> Result<BodyDrawStats, LiveBodyError> {
        self.draw_inner(
            device,
            Some(queue),
            encoder,
            colour,
            depth,
            clip_from_world,
            clip_slab,
            bodies,
            &[],
            &[],
        )
    }

    pub fn draw_hybrid(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        clip_from_world: [[f32; 4]; 4],
        clip_slab: Option<ClipSlab>,
        bodies: &[LiveBody<'_>],
        sprite_coverage: &[u32],
    ) -> Result<BodyDrawStats, LiveBodyError> {
        if sprite_coverage.len() != bodies.len()
            || sprite_coverage.iter().any(|&weight| weight > 16)
        {
            return Err(LiveBodyError::InvalidSpriteCoverage);
        }
        self.draw_styled(
            device,
            queue,
            encoder,
            colour,
            depth,
            clip_from_world,
            clip_slab,
            bodies,
            &[],
            sprite_coverage,
        )
    }

    pub fn draw_styled(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        clip_from_world: [[f32; 4]; 4],
        clip_slab: Option<ClipSlab>,
        bodies: &[LiveBody<'_>],
        styles: &[BodyDisplay],
        sprite_coverage: &[u32],
    ) -> Result<BodyDrawStats, LiveBodyError> {
        self.draw_inner(
            device,
            Some(queue),
            encoder,
            colour,
            depth,
            clip_from_world,
            clip_slab,
            bodies,
            styles,
            sprite_coverage,
        )
    }

    pub(crate) fn bake(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        clip_from_world: [[f32; 4]; 4],
        body: LiveBody<'_>,
    ) -> Result<BodyDrawStats, LiveBodyError> {
        self.draw_inner(
            device,
            None,
            encoder,
            colour,
            depth,
            clip_from_world,
            None,
            &[body],
            &[],
            &[],
        )
    }
}
