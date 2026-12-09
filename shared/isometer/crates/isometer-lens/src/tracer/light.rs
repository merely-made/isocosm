// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! The terrain's light: the stack's one block (case 472, destructible
//! volumes brief §10), sun, ambient and point lights, as every pass reads it.

use isometer_core::LIGHT_POINTS;
pub use tenant::{Ambient, LIGHT_BLOCK_WGSL, LightBlock, LightError, PointLight, Sun};

/// Vec4s of the packed block in the trace uniform.
pub(crate) const LIGHT_LEN: usize = LightBlock::packed_len(LIGHT_POINTS);

/// Ruling 970's fixed sun, the tracer's light when a frame names none:
/// brightness `0.38 + 0.62 · max(0, N·L)` toward `[0.4, 0.8, 0.3]`, white.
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

/// `block` in the uniform's form, the fixed sun when `None`.
pub(super) fn packed(block: Option<&LightBlock>) -> Result<[[f32; 4]; LIGHT_LEN], LightError> {
    let packed = match block {
        Some(block) => block.packed(LIGHT_POINTS)?,
        None => fixed_light().packed(LIGHT_POINTS)?,
    };
    Ok(packed.try_into().expect("packed_len vec4s"))
}

/// The WGSL the trace and every body pass prepend: the point count, then
/// the block's struct and its shading.
pub(crate) fn light_wgsl() -> String {
    format!("const LIGHT_POINTS: u32 = {LIGHT_POINTS}u;\n{LIGHT_BLOCK_WGSL}\n")
}
