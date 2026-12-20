use super::*;

impl Section {
    pub fn withdraw(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        surface: Option<&wgpu::TextureView>,
    ) {
        self.invalidate_query();
        self.scene.bodies_mut().clear_inspection();
        self.scene.bodies_mut().stats = BodyFrameStats::default();
        self.host_bodies.fallback.clear();
        self.host_bodies.played_fallback = None;
        let terrain = self
            .scene
            .display_texture()
            .create_view(&Default::default());
        let bodies = self.body_tenant.view();
        for (view, colour) in std::iter::once((&terrain, wgpu::Color::BLACK))
            .chain(std::iter::once((&bodies, wgpu::Color::TRANSPARENT)))
            .chain(surface.map(|view| (view, wgpu::Color::BLACK)))
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Mesocosm withdrawn native view"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(colour),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
    }

    pub fn capture(
        &self,
        overlay: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView, wgpu::TextureFormat),
    ) -> Option<(u32, u32, Vec<u8>)> {
        self.scene.capture(|encoder, view, format| {
            if let Some(body) = self.body_view() {
                Composite::new(&self.device, format).draw(
                    &self.device,
                    &self.queue,
                    encoder,
                    view,
                    &body,
                    (0.0, 0.0, self.width as f32, self.height as f32),
                    (self.width, self.height),
                );
            }
            overlay(encoder, view, format);
        })
    }

    pub fn capture_from(
        &self,
        master: &wgpu::Texture,
        overlay: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView, wgpu::TextureFormat),
    ) -> Option<(u32, u32, Vec<u8>)> {
        self.scene.capture_from(master, overlay)
    }

    pub fn draw(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        surface: &wgpu::TextureView,
        frame: SectionFrame<'_>,
    ) -> Result<(), String> {
        self.render(encoder, frame)?;
        self.composite.draw(
            &self.device,
            &self.queue,
            encoder,
            surface,
            self.scene.display_view(),
            (0.0, 0.0, self.width as f32, self.height as f32),
            (self.width, self.height),
        );
        if let Some(body) = self.body_view() {
            self.composite.draw(
                &self.device,
                &self.queue,
                encoder,
                surface,
                &body,
                (0.0, 0.0, self.width as f32, self.height as f32),
                (self.width, self.height),
            );
        }
        Ok(())
    }
}
