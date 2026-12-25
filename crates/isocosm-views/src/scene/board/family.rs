use super::{BoardHandle, BoardSource, FrameRequest, SceneSignature, SlabCamera};

pub(crate) enum Leaf {
    Encounter(crate::encounter::Pass),
    Map(Box<crate::table_map::Pass>),
}

impl Leaf {
    pub(super) fn inputs(&self, request: &FrameRequest<'_>) -> SceneSignature {
        match self {
            Leaf::Encounter(pass) => pass.inputs(request),
            Leaf::Map(pass) => pass.inputs(request),
        }
    }

    pub(super) fn matches(&self, signature: &SceneSignature) -> bool {
        match self {
            Leaf::Encounter(pass) => pass.matches(signature),
            Leaf::Map(pass) => pass.matches(signature),
        }
    }

    pub(super) fn accepted(&self, signature: Option<&SceneSignature>) {
        if let Leaf::Encounter(pass) = self {
            pass.accepted(signature);
        }
    }

    fn draw(
        &mut self,
        request: &FrameRequest<'_>,
        scene: &mut isometer::Scene,
    ) -> Result<wgpu::TextureView, String> {
        match self {
            Leaf::Encounter(pass) => pass.draw(request, scene),
            Leaf::Map(pass) => pass.draw(request, scene),
        }
    }
}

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
