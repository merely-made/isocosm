@group(2) @binding(0) var prepass_colour: texture_2d<f32>;
@group(2) @binding(1) var prepass_depth: texture_depth_2d;

fn prepass_has_hit(pixel: vec2<u32>) -> bool {
    let dims = textureDimensions(prepass_depth);
    if (pixel.x >= dims.x || pixel.y >= dims.y) {
        return false;
    }
    let d = textureLoad(prepass_depth, vec2<i32>(pixel), 0);
    return d < 0.999999;
}

fn prepass_probe(pixel: vec2<u32>, ray_origin: vec3<f32>, ray_dir: vec3<f32>, clip_from_world: mat4x4<f32>) -> vec4<f32> {
    let dims = textureDimensions(prepass_depth);
    if (pixel.x >= dims.x || pixel.y >= dims.y) {
        return vec4(0.0, 0.0, 0.0, 1e30);
    }
    let d = textureLoad(prepass_depth, vec2<i32>(pixel), 0);
    if (d >= 0.999999) {
        return vec4(0.0, 0.0, 0.0, 1e30);
    }
    let c0 = clip_from_world * vec4(ray_origin, 1.0);
    let cd = clip_from_world * vec4(ray_dir, 0.0);
    let denom = cd.z - d * cd.w;
    if (abs(denom) < 1e-7) {
        return vec4(0.0, 0.0, 0.0, 1e30);
    }
    let t = (d * c0.w - c0.z) / denom;
    if (t <= 0.0) {
        return vec4(0.0, 0.0, 0.0, 1e30);
    }
    let col = textureLoad(prepass_colour, vec2<i32>(pixel), 0).xyz;
    return vec4(col, t);
}
