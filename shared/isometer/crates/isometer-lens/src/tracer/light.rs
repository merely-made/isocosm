use isometer_core::LIGHT_POINTS;
pub use tenant::{Ambient, LIGHT_BLOCK_WGSL, LightBlock, LightError, PointLight, Sun};

pub(crate) const LIGHT_LEN: usize = LightBlock::packed_len(LIGHT_POINTS);

pub fn fixed_light() -> LightBlock {
    LightBlock {
        sun: Some(Sun {
            direction: [-0.4, -0.8, -0.3],
            color: [1.0; 3],
            intensity: 0.62,
            casts_shadows: false,
        }),
        ambient: Ambient {
            color: [1.0; 3],
            intensity: 0.38,
        },
        points: Vec::new(),
    }
}

pub(super) fn packed(block: Option<&LightBlock>) -> Result<[[f32; 4]; LIGHT_LEN], LightError> {
    let packed = match block {
        Some(block) => block.packed(LIGHT_POINTS)?,
        None => fixed_light().packed(LIGHT_POINTS)?,
    };
    Ok(packed.try_into().expect("packed_len vec4s"))
}

pub(crate) fn light_wgsl() -> String {
    format!("const LIGHT_POINTS: u32 = {LIGHT_POINTS}u;\n{LIGHT_BLOCK_WGSL}\n")
}
