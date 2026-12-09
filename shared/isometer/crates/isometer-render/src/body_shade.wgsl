// Shared by the mesh pass (`live_body.wgsl`) and the march (`march.wgsl`).

struct Frame {
    clip_from_world: mat4x4<f32>,
    slab_normal_min: vec4<f32>,
    slab_max_enabled: vec4<f32>,
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
    // The stack's one light block (case 472), read when
    // `slab_max_enabled.y` is 1; `LIGHT_BLOCK_WGSL` is prepended.
    light: LightBlock,
};

// The block's light on a body surface at `world` facing `normal` (unit,
// world): ambient, the sun and each point.
fn body_light(world: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    var light = light_ambient(frame.light) + light_sun(frame.light, normal);
    let points = min(u32(frame.light.header.x), LIGHT_POINTS);
    for (var i = 0u; i < points; i = i + 1u) {
        light = light + light_point(frame.light, i, world, normal);
    }
    return light;
}

// One body's colour table. Entry i is material i, and its w marks an entry the
// table actually names; an all-zero block is "no table" and every material
// then keeps the vertex's own hashed colour. Bound per draw by a dynamic
// offset, so bodies sharing a palette still batch.
struct Palette {
    entries: array<vec4<f32>, 256>,
};

fn channel_colour(index: u32) -> vec3<f32> {
    // One mark per tissue channel, in the producer's own channel order. These
    // marks mean an allocated material, not a kingdom or a guessed surface.
    switch index {
        case 0u: { return vec3<f32>(0.82, 0.30, 0.25); }
        case 1u: { return vec3<f32>(0.82, 0.55, 0.20); }
        case 2u: { return vec3<f32>(0.32, 0.72, 0.92); }
        case 3u: { return vec3<f32>(0.34, 0.76, 0.30); }
        default: { return vec3<f32>(0.78, 0.25, 0.72); }
    }
}

fn tissue_mark(local_position: vec3<f32>, expression: vec4<f32>, tail: f32) -> vec3<f32> {
    // A regular voxel-aligned screen. The mosaic has no render-voxel
    // coordinates, so this is a density reading of caller-supplied fractions,
    // never a fabricated cell-to-voxel assignment. The five fractions arrive
    // in the producer's channel order and are read positionally.
    let cell = floor(local_position + vec3<f32>(0.001));
    let phase = fract((cell.x + 3.0 * cell.y + 5.0 * cell.z) / 16.0);
    let end_0 = expression.x;
    let end_1 = end_0 + expression.y;
    let end_2 = end_1 + expression.z;
    let end_3 = end_2 + expression.w;
    let end_4 = end_3 + tail;
    if (phase < end_0) { return channel_colour(0u); }
    if (phase < end_1) { return channel_colour(1u); }
    if (phase < end_2) { return channel_colour(2u); }
    if (phase < end_3) { return channel_colour(3u); }
    if (phase < end_4) { return channel_colour(4u); }
    return vec3<f32>(-1.0);
}

// Khronos PBR Neutral, as kiss3d's resolve applies it.
fn pbr_neutral(colour_in: vec3<f32>) -> vec3<f32> {
    let start = 0.8 - 0.04;
    let x = min(colour_in.r, min(colour_in.g, colour_in.b));
    let colour = colour_in - vec3<f32>(select(0.04, x - 6.25 * x * x, x < 0.08));
    let peak = max(colour.r, max(colour.g, colour.b));
    if (peak < start) {
        return colour;
    }
    let d = 1.0 - start;
    let new_peak = 1.0 - d * d / (peak + d - start);
    let g = 1.0 - 1.0 / (0.15 * (peak - new_peak) + 1.0);
    return mix(colour * (new_peak / peak), vec3<f32>(new_peak), g);
}

fn srgb(linear: vec3<f32>) -> vec3<f32> {
    let low = linear * 12.92;
    let high = 1.055 * pow(max(linear, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(high, low, linear <= vec3<f32>(0.0031308));
}
