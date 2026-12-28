use super::*;

impl HorizonPool {
    pub fn prepare_view(
        &mut self,
        scene: &ResidencyScene,
        visible_range: i32,
        camera: TraceCamera,
        size: [u32; 2],
    ) -> Result<Option<HorizonOutcome>, ResidencyError> {
        let ground = &scene.ground;
        let focus = scene.focus;
        let ground_changed = self.ground_revision != Some(ground.revision());
        let world_changed = ground_changed || self.camera_focus != Some(focus);
        let mut keys = self.footprints.keys(ground, focus, camera, size)?;
        let mut proposed_anchor = self.near_anchor_keys.clone();
        if world_changed {
            proposed_anchor.clear();
        }
        let near_threshold = visible_range <= 40;
        if near_threshold && (world_changed || self.current_range.is_none_or(|r| r > 40)) {
            proposed_anchor.clone_from(&keys);
        } else if !near_threshold {
            keys.extend(proposed_anchor.iter().copied());
        }
        let selection_changed = self.current_range != Some(visible_range)
            || self.current_keys != keys
            || world_changed;
        if !selection_changed {
            return Ok(None);
        }
        let current_projection = self.map.projection_revision();
        let target_projection = if keys == self.current_keys {
            current_projection
        } else {
            BrickProjectionRevision(
                current_projection
                    .0
                    .checked_add(1)
                    .ok_or(ResidencyError::ProjectionRevisionOverflow)?,
            )
        };
        let mut delta = self.map.retarget(ground, target_projection, keys.iter().copied())?;
        let projection_revision = self.map.projection_revision();
        let loaded_bricks = delta.loaded_slots.len();
        if self.ground_revision.is_some() && ground_changed && !keys.is_empty() {
            let refreshed = self.map.refresh(ground, keys.iter().copied())?;
            delta.loaded_slots.extend(refreshed);
            delta.loaded_slots.sort_unstable();
            delta.loaded_slots.dedup();
        }
        if ground_changed {
            self.horizon.update_ground(Arc::new(ground.clone()));
        }
        let metrics = ResidencyMetrics {
            projection_revision,
            visible_range,
            resident_range: visible_range,
            loaded_bricks,
            evicted_bricks: delta.evicted,
            resident_bricks: keys.len(),
            pointer_bytes: self.pointer_bytes,
            atlas_bytes: self.atlas_bytes,
            resident_bytes: self.resident_bytes(),
        };
        self.current_range = Some(visible_range);
        self.current_keys = keys;
        self.projection_revision = projection_revision;
        self.ground_revision = Some(ground.revision());
        self.camera_focus = Some(focus);
        self.near_anchor_keys = proposed_anchor;
        Ok(Some(HorizonOutcome { delta, metrics }))
    }
}
