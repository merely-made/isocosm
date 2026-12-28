struct TraceCamera {
    origin: vec3<f32>,
    projection: u32,
    forward: vec3<f32>,
    far: f32,
    right: vec3<f32>,
    _right_pad: f32,
    up: vec3<f32>,
    _up_pad: f32,
    wall: vec4<f32>,
};

struct TraceParams {
    camera: TraceCamera,
    space: BrickTraceSpace,
    fog: vec4<f32>,
    look: vec4<f32>,
    terrain: array<vec4<f32>, TERRAIN_ENTRIES>,
    clip_from_world: mat4x4<f32>,
    light: LightBlock,
    sightline: vec4<f32>,
    critter: CritterParams,
};

struct CritterParams {
    bounds: vec4<f32>,
    tint_count: vec4<f32>,
    eyes: array<vec4<f32>, 2>,
    pairs: array<vec4<f32>, 192>,
};

@group(0) @binding(0) var<uniform> params: TraceParams;

struct FarVsIn {
    @location(0) position: vec3<f32>,
    @location(1) normal_mat: u32,
};

struct FarVsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) @interpolate(flat) normal_mat: u32,
};

fn decode_normal(face: u32) -> vec3<f32> {
    switch (face) {
        case 0u: { return vec3(1.0, 0.0, 0.0); }
        case 1u: { return vec3(-1.0, 0.0, 0.0); }
        case 2u: { return vec3(0.0, 1.0, 0.0); }
        case 3u: { return vec3(0.0, -1.0, 0.0); }
        case 4u: { return vec3(0.0, 0.0, 1.0); }
        default: { return vec3(0.0, 0.0, -1.0); }
    }
}

@vertex
fn vs_far(in: FarVsIn) -> FarVsOut {
    var out: FarVsOut;
    out.clip_pos = params.clip_from_world * vec4(in.position, 1.0);
    out.world_pos = in.position;
    out.normal_mat = in.normal_mat;
    return out;
}

fn material_colour_far(material: u32) -> vec3<f32> {
    let palette = u32(params.terrain[0].y);
    if (palette > 0u) {
        let index = select(0u, material, material < palette);
        return params.terrain[TERRAIN_BASE + index].xyz;
    }
    if (params.terrain[0].x > 0.5) {
        if (material == 3u) { return params.terrain[1].xyz; }
        if (material == 2u) { return params.terrain[2].xyz; }
        return params.terrain[3].xyz;
    }
    if (material == 3u) { return vec3(0.38, 0.24, 0.13); }
    if (material == 2u) { return vec3(0.32, 0.34, 0.40); }
    return vec3(0.66, 0.20, 0.72);
}

fn material_finish_far(material: u32) -> u32 {
    let palette = u32(params.terrain[0].y);
    if (material < palette) {
        return u32(params.terrain[TERRAIN_BASE + material].w);
    }
    return 0u;
}

fn bayer_far(pixel: vec2<u32>) -> f32 {
    var values = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    return values[(pixel.y % 4u) * 4u + (pixel.x % 4u)] / 16.0 - 0.5;
}

fn grade_far(colour: vec3<f32>, t: f32, pixel: vec2<u32>, along_hue: bool, floor_it: bool) -> vec3<f32> {
    var fog = clamp((t / params.camera.far - params.fog.w) / max(1.0 - params.fog.w, 0.001), 0.0, 1.0);
    if (params.look.y > 0.5) {
        fog = floor(fog * params.look.y) / params.look.y;
    }
    var out = mix(colour, params.fog.xyz, fog);
    if (params.look.z > 0.5) {
        if (floor_it) {
            let value = max(max(out.r, out.g), out.b);
            if (value > 0.0 && value < 0.25) {
                out = out * (0.26 / value);
            }
        }
        let dither = bayer_far(pixel) * params.look.x;
        if (along_hue) {
            let v = max(max(out.r, out.g), out.b);
            if (v < 1.0 / 512.0) {
                out = vec3(0.0);
            } else {
                let stepped = round(clamp(v + dither, 0.0, 1.0) * 5.0) / 4.0;
                out = min(out * (stepped / v), vec3(1.0));
            }
        } else {
            out = floor(clamp(out + vec3(dither), vec3(0.0), vec3(1.0)) * 5.0) / 4.0;
        }
    }
    return out;
}

@fragment
fn fs_far(in: FarVsOut) -> @location(0) vec4<f32> {
    let face = in.normal_mat & 7u;
    let material = (in.normal_mat >> 8u) & 255u;
    let normal = decode_normal(face);
    if (params.sightline.w > 0.0) {
        let voxel = vec3<i32>(floor(in.world_pos - normal * 0.01));
        let centre = vec3<f32>(voxel) + vec3<f32>(0.5);
        let to_voxel = centre - params.sightline.xyz;
        let fwd = normalize(params.camera.forward);
        let along = dot(to_voxel, fwd);
        if (along < -0.5) {
            let perp = to_voxel - fwd * along;
            if (dot(perp, perp) <= params.sightline.w * params.sightline.w) {
                discard;
            }
        }
    }
    let pixel = vec2<u32>(u32(in.clip_pos.x), u32(in.clip_pos.y));
    let footprint = max(length(dpdx(in.world_pos)), length(dpdy(in.world_pos)));
    let ray_vec = in.world_pos - params.camera.origin;
    let ray_dir = select(params.camera.forward, normalize(ray_vec), params.camera.projection == 0u && length(ray_vec) > 1e-5);
    let t = select(dot(ray_vec, params.camera.forward), length(ray_vec), params.camera.projection == 0u);
    let light = light_ambient(params.light) * ambient_open(in.world_pos, normal, SHADOW_GROUND)
        + light_direct(params.light, in.world_pos, normal, SHADOW_GROUND);
    let from_above = normal.y > 0.5 && ray_dir.y < 0.0;
    let finish = material_finish_far(material);
    let origin_phase = vec3(params.terrain[1].w, params.terrain[2].w, params.terrain[3].w);

    if (params.terrain[0].x > 0.5) {
        var albedo = material_colour_far(material);
        if (finish != 0u) {
            albedo = surface_colour(finish, in.world_pos + origin_phase, normal, albedo, footprint);
        }
        var linear = albedo * light;
        if (finish == 2u) {
            let horizon_srgb = params.terrain[4].xyz;
            let n_w = water_normal(in.world_pos + origin_phase, normal, footprint);
            let fresnel = 0.04 + 0.48 * pow(1.0 - clamp(dot(-ray_dir, n_w), 0.0, 1.0), 4.0);
            let sky_r = physical_sky_linear(reflect(ray_dir, n_w), horizon_srgb, params.light);
            linear = mix(linear * 0.65, sky_r, fresnel);
        }
        if (params.terrain[0].z > 0.5) {
            linear = aerial_perspective(
                linear,
                max(t, 0.0),
                params.camera.far,
                params.fog.w,
                ray_dir,
                params.terrain[4].xyz,
                params.light,
            );
        }
        let encoded = linear_to_srgb(linear);
        return vec4(grade_far(encoded, max(t, 0.0), pixel, from_above, true), 1.0);
    }
    return vec4(grade_far(material_colour_far(material) * light, max(t, 0.0), pixel, from_above, true), 1.0);
}
