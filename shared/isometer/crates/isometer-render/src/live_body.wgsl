@group(0) @binding(0)
var<uniform> frame: Frame;

@group(1) @binding(0)
var<uniform> palette: Palette;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) model_x: vec4<f32>,
    @location(3) model_y: vec4<f32>,
    @location(4) model_z: vec4<f32>,
    @location(5) model_w: vec4<f32>,
    @location(6) tint: vec4<f32>,
    @location(7) expression: vec4<f32>,
    @location(8) expression_tail: vec4<f32>,
    @location(9) material_shade: vec2<f32>,
};

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) world_position: vec3<f32>,
    @location(2) local_position: vec3<f32>,
    @location(3) expression: vec4<f32>,
    @location(4) expression_tail: vec4<f32>,
    @location(5) inspection_accent: f32,
    @location(6) @interpolate(flat) sprite_coverage: u32,
    @location(7) @interpolate(flat) normal_shade: vec4<f32>,
    @location(8) @interpolate(flat) domain: vec4<u32>,
    @location(9) local_ao: f32,
};

fn face_normal(shade: f32) -> vec3<f32> {
    if (shade > 0.93) { return vec3<f32>(0.0, 1.0, 0.0); }
    if (shade > 0.82) { return vec3<f32>(0.0, 0.0, 1.0); }
    if (shade > 0.72) { return vec3<f32>(1.0, 0.0, 0.0); }
    if (shade > 0.62) { return vec3<f32>(-1.0, 0.0, 0.0); }
    if (shade > 0.515) { return vec3<f32>(0.0, 0.0, -1.0); }
    return vec3<f32>(0.0, -1.0, 0.0);
}

@vertex
fn vs_main(input: VertexIn) -> VertexOut {
    let model = mat4x4<f32>(input.model_x, input.model_y, input.model_z, input.model_w);
    let world = model * vec4<f32>(input.position, 1.0);
    var base = input.color;
    let entry = palette.entries[u32(input.material_shade.x)];
    if (entry.w > 0.5) {
        base = entry.xyz * input.material_shade.y;
    }
    return VertexOut(
        frame.clip_from_world * world,
        base * input.tint.xyz,
        world.xyz,
        input.position,
        input.expression,
        input.expression_tail,
        input.tint.w,
        u32(input.expression_tail.y),
        vec4<f32>(
            normalize((model * vec4<f32>(face_normal(input.material_shade.y), 0.0)).xyz),
            input.material_shade.y,
        ),
        vec4<u32>(1u, 1u, 1u, 0u),
        1.0,
    );
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    if (selects_sprite(input.clip_position.xy, input.sprite_coverage)) {
        discard;
    }
    if (frame.slab_max_enabled.w > 0.5) {
        let slab = dot(frame.slab_normal_min.xyz, input.world_position);
        if (slab < frame.slab_normal_min.w || slab > frame.slab_max_enabled.x) {
            discard;
        }
    }
    if (frame.bounds_min.w > 0.5 &&
        (any(input.world_position < frame.bounds_min.xyz) ||
         any(input.world_position > frame.bounds_max.xyz))) {
        discard;
    }
    let mark = tissue_mark(input.local_position, input.expression, input.expression_tail.x);
    var colour = input.color * body_pattern_factor(input.local_position, input.domain.xyz, input.domain.w);
    if (all(mark >= vec3<f32>(0.0))) {
        let shade = max(max(input.color.x, input.color.y), input.color.z);
        colour = mix(colour, mark * shade, 0.72);
    }
    if (frame.slab_max_enabled.y > 0.5) {
        let lit = body_light_recess(input.world_position, input.normal_shade.xyz, input.local_ao);
        colour = colour / max(input.normal_shade.w, 0.001) * lit;
    }
    colour = mix(colour, vec3<f32>(1.0, 0.55, 0.10), input.inspection_accent * 0.28);
    if (input.expression_tail.z > 0.5) {
        return vec4<f32>(pow(max(pbr_neutral(colour), vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)), 1.0);
    }
    return vec4<f32>(srgb(colour), 1.0);
}
