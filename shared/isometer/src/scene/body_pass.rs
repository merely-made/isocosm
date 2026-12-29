use super::{Scene, SceneFrame, SceneHost};

mod hybrid;
#[cfg(test)]
mod tests;
pub(super) use hybrid::HybridFrame;

impl Scene {
    pub fn hybrid_stats(&self) -> crate::hybrid::HybridStats {
        self.hybrid.stats
    }

    pub fn hybrid_needs_frame(&self) -> bool {
        self.hybrid.needs_frame
    }

    pub(super) fn draw_bodies(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &SceneFrame<'_>,
        host: &mut dyn SceneHost,
        changed: Option<&[u32]>,
    ) -> Result<[[f32; 4]; 4], String> {
        let camera = frame.camera;
        let window = camera.window();
        host.begin();
        let Self { bodies, .. } = &mut *self;
        bodies.budget = frame.body_budget.max(1);
        bodies.prepare(frame.bodies, frame.volumes, window, |body, stats| {
            host.fallback(body, stats)
        });
        host.prepared(&mut self.bodies);
        let cell = frame.terrain.map(|terrain| terrain.cell_size());
        self.prepare_shadows(host, host.body_light().as_ref(), changed, cell);
        {
            let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear shared scene attachments"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.traced_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.bodies.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        let matrix = camera.clip_from_world();
        if host.uses_body_tenant() {
            self.hybrid.inactive(&self.queue);
            return Ok(matrix);
        }
        let Self {
            device,
            queue,
            map,
            terrain_cell,
            bodies,
            traced_view,
            hybrid,
            width,
            height,
            ..
        } = &mut *self;
        bodies.prepare_motors(map.as_ref().map(|m| (m, *terrain_cell)));
        let settings = host.hybrid_settings();
        let light = host.body_light();
        let live = light.as_ref().map(|light| {
            let near = isometer_render::light::nearest(light, camera.centre);
            settings.map_or(near.clone(), |s| isometer_render::light::quantized(&near, s.light_step))
        });
        bodies
            .set_light(live.as_ref())
            .map_err(|error| format!("body light: {error}"))?;
        let styles = bodies
            .drawn()
            .map(|subject| (subject, host.body_display(subject)))
            .collect();
        bodies.set_styles(styles);
        let result = if let Some(settings) = settings {
            let coverage = hybrid.draw(
                device,
                queue,
                encoder,
                traced_view,
                bodies,
                camera,
                [*width, *height],
                host,
                settings,
                light.as_ref(),
            );
            bodies.draw_hybrid(device, queue, encoder, traced_view, camera, &coverage)
        } else {
            hybrid.inactive(queue);
            bodies.draw(device, queue, encoder, traced_view, camera)
        };
        if let Err(error) = result {
            if settings.is_some() {
                return Err(error);
            }
            eprintln!("{error}; using capsule fallback");
            bodies.stats.last_error = Some(error);
            for subject in bodies.take_drawn() {
                if let Some(body) = frame.bodies.iter().find(|body| body.subject == subject) {
                    host.fallback(body, &mut bodies.stats);
                }
            }
        }
        Ok(matrix)
    }
}
