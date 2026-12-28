fn prepass_probe(_pixel: vec2<u32>, _ray_origin: vec3<f32>, _ray_dir: vec3<f32>, _clip_from_world: mat4x4<f32>) -> vec4<f32> {
    return vec4(0.0, 0.0, 0.0, 1e30);
}

fn prepass_has_hit(_pixel: vec2<u32>) -> bool {
    return false;
}
