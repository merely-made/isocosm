// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What leaves a section's frame: a withdrawn view, a readback, and the
//! chromeless draw into a surface.

use super::*;

impl Section {
    /// Replace departed/refused native input in display, capture and queries.
    /// No substitute terrain or body is created for an off-site critter.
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

    /// Reads the most recently traced frame back as RGBA8, with `overlay`
    /// given the chance to composite chrome over it first. The staging buffer
    /// and the row padding are the scene's.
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

    /// Reads a completed frame master back as RGBA8. RG3 uses this route so
    /// its evidence crosses the same imported-tenant master as the live
    /// window.
    pub fn capture_from(
        &self,
        master: &wgpu::Texture,
        overlay: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView, wgpu::TextureFormat),
    ) -> Option<(u32, u32, Vec<u8>)> {
        self.scene.capture_from(master, overlay)
    }

    /// Chromeless fallback: trace and composite directly into the surface.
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
