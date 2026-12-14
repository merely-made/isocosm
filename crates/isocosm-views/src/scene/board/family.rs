// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{BoardHandle, BoardSource, FrameRequest, SceneSignature, SlabCamera};

#[derive(Default)]
pub(super) struct Publication {
    pub(super) pending: Option<SceneSignature>,
    pub(super) camera: Option<SlabCamera>,
}

impl BoardSource {
    pub(crate) fn encounter(view: BoardHandle) -> Self {
        let mut source = Self::new(view);
        source.publication = Some(Publication::default());
        source
    }

    /// A failed encode must never leave the previous seat's image visible.
    pub(super) fn family_frame(&mut self, request: &FrameRequest<'_>) -> wgpu::TextureView {
        let draw = self.ensure_scene(request).and_then(|()| {
            let scene = self.scene.as_mut().ok_or("missing encounter scene")?;
            self.family
                .as_mut()
                .ok_or("missing disclosed picture")?
                .draw(request, scene)
        });
        match draw {
            Ok(view) => {
                self.native.error = None;
                view
            },
            Err(why) => {
                if self.native.error.as_ref() != Some(&why) {
                    eprintln!("[isocosm] encounter scene: {why}");
                    self.native.error = Some(why);
                }
                self.withdraw_native(request)
            },
        }
    }

    #[cfg(test)]
    pub(crate) fn family_scene(&self) -> &isometer::Scene {
        self.scene.as_ref().unwrap()
    }
}
