use netrender::Scene;
use netrender_text::parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, Layout, LayoutContext, StyleProperty,
    fontique,
};
use std::sync::Arc;

pub(crate) const LOGICAL_SIZE: [u32; 2] = [1280, 720];

struct Text {
    font: FontContext,
    layouts: LayoutContext<[f32; 4]>,
    family: String,
}

impl Text {
    fn new() -> Result<Self, String> {
        let custom = std::env::var("PAREDROS_FONT").ok();
        let paths = custom.iter().map(String::as_str).chain([
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]);
        for path in paths {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let mut font = FontContext::new();
            let Some((id, _)) = font
                .collection
                .register_fonts(fontique::Blob::new(Arc::new(bytes)), None)
                .into_iter()
                .next()
            else {
                continue;
            };
            let Some(family) = font.collection.family_name(id).map(str::to_owned) else {
                continue;
            };
            return Ok(Self {
                font,
                layouts: LayoutContext::new(),
                family,
            });
        }
        Err("Timed action needs a readable local font.".into())
    }

    fn label(
        &mut self,
        scene: &mut Scene,
        text: &str,
        xy: [f32; 2],
        size: f32,
        color: [f32; 4],
        width: f32,
    ) {
        let mut builder = self.layouts.ranged_builder(&mut self.font, text, 1., true);
        builder.push_default(StyleProperty::FontSize(size));
        builder.push_default(StyleProperty::Brush(color));
        builder.push_default(StyleProperty::FontFamily(FontFamily::named(&self.family)));
        let mut layout: Layout<[f32; 4]> = builder.build(text);
        layout.break_all_lines(Some(width));
        layout.set_alignment(Alignment::Start, AlignmentOptions::default());
        netrender_text::push_layout(scene, &layout, xy);
    }
}

pub(crate) struct Hud {
    text: Text,
}

impl Hud {
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self { text: Text::new()? })
    }

    pub(crate) fn timed_scene(&mut self, title: &str, lines: &[String]) -> Scene {
        let mut scene = Scene::new(LOGICAL_SIZE[0], LOGICAL_SIZE[1]);
        scene.push_rect(0., 0., 1280., 720., [0.035, 0.05, 0.065, 1.]);
        scene.push_rect(24., 20., 1256., 680., [0.025, 0.04, 0.055, 0.96]);
        let ink = [0.91, 0.95, 0.96, 1.];
        self.text
            .label(&mut scene, title, [48., 48.], 28., ink, 1160.);
        for (index, line) in lines.iter().enumerate() {
            self.text.label(
                &mut scene,
                line,
                [54., 112. + index as f32 * 31.],
                18.,
                if index == 0 {
                    [0.95, 0.78, 0.42, 1.]
                } else {
                    ink
                },
                1140.,
            );
        }
        scene
    }
}
