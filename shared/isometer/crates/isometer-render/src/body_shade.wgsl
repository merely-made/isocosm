struct Frame {
    clip_from_world: mat4x4<f32>,
    slab_normal_min: vec4<f32>,
    slab_max_enabled: vec4<f32>,
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
    light: LightBlock,
};

fn body_light(world: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    return light_ambient(frame.light) * ambient_open(world, normal, SHADOW_BODY)
        + light_direct(frame.light, world, normal, SHADOW_BODY);
}

fn body_light_recess(world: vec3<f32>, normal: vec3<f32>, local_ao: f32) -> vec3<f32> {
    let world_ao = ambient_open(world, normal, SHADOW_BODY);
    let ao = max(world_ao * local_ao, min(world_ao, local_ao) * 0.78);
    return light_ambient(frame.light) * ao
        + light_direct(frame.light, world, normal, SHADOW_BODY);
}

struct Palette {
    entries: array<vec4<f32>, 256>,
};

fn channel_colour(index: u32) -> vec3<f32> {
    switch index {
        case 0u: { return vec3<f32>(0.82, 0.30, 0.25); }
        case 1u: { return vec3<f32>(0.82, 0.55, 0.20); }
        case 2u: { return vec3<f32>(0.32, 0.72, 0.92); }
        case 3u: { return vec3<f32>(0.34, 0.76, 0.30); }
        default: { return vec3<f32>(0.78, 0.25, 0.72); }
    }
}

fn tissue_mark(local_position: vec3<f32>, expression: vec4<f32>, tail: f32) -> vec3<f32> {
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

fn march_hash(seed: u32, p: vec3<i32>) -> u32 {
    var h = seed ^ (u32(p.x) * 73856093u) ^ (u32(p.y) * 19349663u) ^ (u32(p.z) * 83492791u);
    h = (h ^ (h >> 16u)) * 0x45d9f3bu;
    h = (h ^ (h >> 16u)) * 0x45d9f3bu;
    return h ^ (h >> 16u);
}

fn body_pattern_factor(local_pos: vec3<f32>, part_size: vec3<u32>, pattern_seed: u32) -> vec3<f32> {
    if (pattern_seed == 0u) {
        return vec3(1.0);
    }
    let ext = max(vec3<f32>(part_size), vec3(1.0));
    let uvw = clamp(local_pos / ext, vec3(0.0), vec3(1.0));
    // Dorsal-ventral countershading: sunlit dorsal ridge, cooler soft belly.
    let dv = (uvw.y - 0.45) * 0.16;
    var factor = vec3(1.0 + dv * 1.05, 1.0 + dv * 0.95, 1.0 + dv * 0.78);

    let cell = vec3<i32>(floor(local_pos));
    let macro_cell = vec3<i32>(floor(local_pos * 0.5));
    let h_fine = f32(march_hash(pattern_seed, cell) & 0xffffu) / 65535.0;
    let h_macro = f32(march_hash(pattern_seed ^ 0x9e3779b9u, macro_cell) & 0xffffu) / 65535.0;
    let motif = pattern_seed & 3u;
    if (motif == 0u) {
        // Transverse / chevron bands along longest part axis.
        let axis_coord = select(select(local_pos.z, local_pos.x, ext.x >= ext.z), local_pos.y, ext.y > max(ext.x, ext.z) * 1.35);
        let phase = fract((axis_coord + (h_macro - 0.5) * 1.4) * 0.28);
        let band = select(1.04, 0.80, phase < 0.34);
        factor *= vec3(band, band * 0.99, band * 0.97);
    } else if (motif == 1u) {
        // Dappled body-space rosettes / spots.
        let spot = h_macro > 0.74 && h_fine > 0.32;
        factor *= select(vec3(1.03), vec3(0.76, 0.78, 0.82), spot);
    } else if (motif == 2u) {
        // Dorsal saddle cape + mottled flank speckle.
        let saddle = uvw.y > 0.58 + (h_macro - 0.5) * 0.18;
        factor *= select(vec3(1.06, 1.04, 1.00), vec3(0.82, 0.84, 0.88), saddle);
    } else {
        // Crisp micro-scale / plumage fleck variation.
        let scale_fleck = 0.90 + 0.20 * (0.65 * h_macro + 0.35 * h_fine);
        factor *= vec3(scale_fleck);
    }
    return factor;
}
