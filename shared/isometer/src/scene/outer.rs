use super::*;

pub(super) struct OuterTerrain {
    pub(super) faces: isometer_lens::FarFacePass,
    pub(super) tracer: isometer_lens::PageTracer,
    pub(super) map: Option<BrickMap>,
    pub(super) query: query_terrain::TerrainQueryCache,
    pub(super) cell: f32,
    pub(super) pending: bool,
}

pub(super) enum OuterPrepass {
    Drawn(BrickDiagnostics),
    Deferred { full: bool, slots: Vec<u32> },
}

pub(super) fn merge_diagnostics(total: &mut BrickDiagnostics, outer: BrickDiagnostics) {
    total.cpu_prepare_us += outer.cpu_prepare_us;
    total.brick_upload_bytes += outer.brick_upload_bytes;
    total.pointer_write_calls += outer.pointer_write_calls;
    total.atlas_write_calls += outer.atlas_write_calls;
    total.uniform_write_calls += outer.uniform_write_calls;
    total.uniform_upload_bytes += outer.uniform_upload_bytes;
    total.changed_slots_declared += outer.changed_slots_declared;
    total.resource_creations += outer.resource_creations;
    total.bind_group_rebuilds += outer.bind_group_rebuilds;
    total.trace_passes += outer.trace_passes;
    total.map_revision_unchanged &= outer.map_revision_unchanged;
    total.full_map_upload |= outer.full_map_upload;
    total.map_recreated |= outer.map_recreated;
    total.projection_replaced |= outer.projection_replaced;
}

impl Scene {
    pub(super) fn outer_map(&self) -> Option<(&BrickMap, f32)> {
        let outer = self.outer.as_ref().filter(|_| self.outer_drawn)?;
        Some((outer.map.as_ref()?, outer.cell))
    }

    fn ensure_outer_band(&mut self) -> &mut OuterTerrain {
        self.outer.get_or_insert_with(|| OuterTerrain {
            faces: isometer_lens::FarFacePass::with_format(
                self.device.clone(),
                self.queue.clone(),
                FRAME_FORMAT,
            ),
            tracer: isometer_lens::PageTracer::with_format(
                self.device.clone(),
                self.queue.clone(),
                FRAME_FORMAT,
            ),
            map: None,
            query: Default::default(),
            cell: 1.0,
            pending: true,
        })
    }

    pub(super) fn draw_outer_prepass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: &dyn TerrainSource,
        frame: &SceneFrame<'_>,
    ) -> Result<OuterPrepass, String> {
        self.ensure_outer_band();
        let band = self.outer.as_mut().expect("outer ensured");
        band.cell = source.cell_size();
        let camera = coordinates::camera(frame.camera, band.cell);
        let refresh = if let Some(map) = &mut band.map {
            source.refresh(map, &[])?
        } else {
            band.map = Some(source.brick_map()?);
            TerrainRefresh::Full
        };
        let (full, slots) = match refresh {
            _ if band.pending => (true, Vec::new()),
            TerrainRefresh::Full => (true, Vec::new()),
            TerrainRefresh::Current => (false, Vec::new()),
            TerrainRefresh::Slots(s) => (false, s),
        };
        let change = if full {
            BrickChange::Full
        } else {
            BrickChange::Slots(&slots)
        };
        let mut input = BrickFrameInput::for_camera(
            band.map.as_ref().expect("prepared band"),
            BrickRevision(source.revision()),
            camera.trace().ok_or("invalid outer terrain camera")?,
            &frame.grade,
        )
        .changed(change)
        .with_clip_from_world(camera.clip_from_world())
        .with_sightline(camera.sightline);
        input.terrain_palette = self.terrain_palette.as_ref();
        input.terrain_appearance = coordinates::appearance(frame.terrain_appearance, band.cell);
        let light = coordinates::light(&self.light, frame.camera.centre, band.cell);
        input.light = Some(&light);

        if let Some(diag) = band
            .faces
            .encode_if_cheaper(
                encoder,
                &self.traced_view,
                &self.bodies.depth_view,
                [self.width, self.height],
                input,
            )
            .map_err(|e| e.to_string())?
        {
            band.pending = false;
            self.outer_drawn = true;
            Ok(OuterPrepass::Drawn(diag))
        } else {
            Ok(OuterPrepass::Deferred { full, slots })
        }
    }

    pub(super) fn draw_outer_deferred(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: &dyn TerrainSource,
        frame: &SceneFrame<'_>,
        full: bool,
        slots: &[u32],
    ) -> Result<(), String> {
        let band = self.outer.as_mut().expect("outer prepared in prepass");
        let camera = coordinates::camera(frame.camera, band.cell);
        let change = if full {
            BrickChange::Full
        } else {
            BrickChange::Slots(slots)
        };
        let mut input = BrickFrameInput::for_camera(
            band.map.as_ref().expect("prepared band"),
            BrickRevision(source.revision()),
            camera.trace().ok_or("invalid outer terrain camera")?,
            &frame.grade,
        )
        .changed(change)
        .with_clip_from_world(camera.clip_from_world())
        .with_sightline(camera.sightline);
        input.terrain_palette = self.terrain_palette.as_ref();
        input.terrain_appearance = coordinates::appearance(frame.terrain_appearance, band.cell);
        let light = coordinates::light(&self.light, frame.camera.centre, band.cell);
        input.light = Some(&light);
        let outer = band
            .tracer
            .encode_with_prepass(
                encoder,
                &self.traced_view,
                &self.bodies.depth_view,
                None,
                true,
                input,
            )
            .map_err(|e| e.to_string())?;
        if let Some(total) = &mut self.terrain_diagnostics {
            merge_diagnostics(total, outer);
        }
        band.pending = false;
        self.outer_drawn = true;
        Ok(())
    }

    pub(super) fn draw_outer_after_capsules(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: &dyn TerrainSource,
        frame: &SceneFrame<'_>,
    ) -> Result<(), String> {
        match self.draw_outer_prepass(encoder, source, frame)? {
            OuterPrepass::Drawn(diag) => {
                if let Some(total) = &mut self.terrain_diagnostics {
                    merge_diagnostics(total, diag);
                }
                Ok(())
            }
            OuterPrepass::Deferred { full, slots } => {
                self.draw_outer_deferred(encoder, source, frame, full, &slots)
            }
        }
    }
}
