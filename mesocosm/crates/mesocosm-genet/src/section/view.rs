use super::CameraMode;
use isometer::SlabCamera;

impl super::Section {
    pub(super) fn view(&self, centre: [f32; 3]) -> SlabCamera {
        if let Some(perspective) = self.perspective {
            return perspective;
        }
        SlabCamera { projection: Default::default(),
            centre,
            forward: self.custom_forward.unwrap_or_else(|| self.mode.forward()),
            half_height: self.half_height,
            aspect: self.aspect(),
            depth: self
                .view_depth
                .unwrap_or_else(|| self.mode.depth(self.half_height, self.aspect())),
            cutaway: None,
        sightline: None,
        }
    }

    pub fn set_view_depth(&mut self, depth: Option<f32>) -> Result<(), String> {
        if depth.is_some_and(|d| !d.is_finite() || !(1.0..=1024.0).contains(&d)) {
            return Err("view depth must be between 1 and 1024 voxels".into());
        }
        if self.view_depth != depth {
            self.invalidate_query();
            self.view_depth = depth;
        }
        Ok(())
    }

    pub fn set_forward(&mut self, forward: Option<[f32; 3]>) -> Result<(), String> {
        if forward.is_some_and(|f| {
            SlabCamera::new([0.0; 3], f, self.half_height, 1.0, super::SLAB_DEPTH).is_none()
        }) {
            return Err("invalid local section orientation".into());
        }
        if self.custom_forward != forward {
            self.invalidate_query();
            self.custom_forward = forward;
        }
        Ok(())
    }

    pub fn set_perspective(&mut self, camera: Option<SlabCamera>) {
        if self.perspective != camera {
            self.invalidate_query();
            self.perspective = camera;
        }
    }

    pub fn set_mode(&mut self, mode: CameraMode) {
        if self.mode != mode {
            self.invalidate_query();
            self.mode = mode;
            self.custom_forward = None;
        }
    }
}

#[cfg(test)]
pub(super) fn slab_camera(
    mode: CameraMode,
    centre: [f32; 3],
    half_height: f32,
    aspect: f32,
) -> SlabCamera {
    SlabCamera { projection: Default::default(),
        centre,
        forward: mode.forward(),
        half_height,
        aspect,
        depth: mode.depth(half_height, aspect),
        cutaway: None,
        sightline: None,
    }
}
