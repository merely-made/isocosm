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

struct RosterPose {
    bounds: vec4<f32>,
    tint_count: vec4<f32>,
    pairs: array<vec4<f32>, ROSTER_PAIRS>,
};

struct RosterParams {
    count: vec4<u32>,
    poses: array<RosterPose, ROSTER_MEMBERS>,
};

@group(0) @binding(2) var<uniform> params: TraceParams;
@group(0) @binding(3) var<uniform> roster: RosterParams;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

struct Ray {
    origin: vec3<f32>,
    direction: vec3<f32>,
};

@vertex
fn vs(@builtin(vertex_index) index: u32) -> VsOut {
    var corners = array<vec2<f32>, 3>(
        vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0),
    );
    var out: VsOut;
    out.pos = vec4(corners[index], 0.0, 1.0);
    out.ndc = corners[index];
    return out;
}

fn material_colour(material: u32) -> vec3<f32> {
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
    if (material == 3u) {
        return vec3(0.38, 0.24, 0.13);
    }
    if (material == 2u) {
        return vec3(0.32, 0.34, 0.40);
    }
    return vec3(0.66, 0.20, 0.72);
}

fn material_finish(material: u32) -> u32 {
    let palette = u32(params.terrain[0].y);
    if (material < palette) {
        return u32(params.terrain[TERRAIN_BASE + material].w);
    }
    return 0u;
}

fn is_air_or_water(m: u32) -> bool {
    return m == 0u || material_finish(m) == 2u;
}

fn side_is_exterior(voxel: vec3<i32>, step: vec3<i32>) -> bool {
    let side = brick_material_at(params.space, voxel + step);
    if (side != 0u) {
        return material_finish(side) == 2u;
    }
    // In seat-disclosed surface shells, underground fill beneath an upward step
    // is omitted (`0u`); treat a `0u` side as exterior only when the cell above
    // it is not solid ground stepping up.
    let above_side = brick_material_at(params.space, voxel + step + vec3<i32>(0, 1, 0));
    return is_air_or_water(above_side);
}

fn open_face_mask(voxel: vec3<i32>) -> u32 {
    var mask = 0u;
    if (side_is_exterior(voxel, vec3<i32>(1, 0, 0))) { mask |= 1u; }
    if (side_is_exterior(voxel, vec3<i32>(-1, 0, 0))) { mask |= 2u; }
    let py = brick_material_at(params.space, voxel + vec3<i32>(0, 1, 0));
    if (is_air_or_water(py)) { mask |= 4u; }
    if (side_is_exterior(voxel, vec3<i32>(0, 0, 1))) { mask |= 16u; }
    if (side_is_exterior(voxel, vec3<i32>(0, 0, -1))) { mask |= 32u; }
    return mask;
}

fn bayer(pixel: vec2<u32>) -> f32 {
    var values = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    return values[(pixel.y % 4u) * 4u + (pixel.x % 4u)] / 16.0 - 0.5;
}

const GRADE_STEPS: f32 = 5.0;
const GRADE_SPAN: f32 = 4.0;

fn steps_per_channel(colour: vec3<f32>, dither: f32) -> vec3<f32> {
    return floor(clamp(colour + vec3(dither), vec3(0.0), vec3(1.0)) * GRADE_STEPS) / GRADE_SPAN;
}

fn steps_along_hue(colour: vec3<f32>, dither: f32) -> vec3<f32> {
    let value = max(max(colour.r, colour.g), colour.b);
    if (value < 1.0 / 512.0) {
        return vec3(0.0);
    }
    let stepped = round(clamp(value + dither, 0.0, 1.0) * GRADE_STEPS) / GRADE_SPAN;
    return min(colour * (stepped / value), vec3(1.0));
}

fn grade(colour: vec3<f32>, t: f32, pixel: vec2<u32>, along_hue: bool, floor_it: bool) -> vec3<f32> {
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
        let dither = bayer(pixel) * params.look.x;
        if (along_hue) {
            out = steps_along_hue(out, dither);
        } else {
            out = steps_per_channel(out, dither);
        }
    }
    return out;
}

fn camera_ray(ndc: vec2<f32>) -> Ray {
    if (params.camera.projection == 1u) {
        let plane = params.camera.origin + params.camera.right * ndc.x + params.camera.up * ndc.y;
        let advance = dot(params.camera.wall.xyz, vec3(ndc.x, ndc.y, 1.0));
        return Ray(plane + params.camera.forward * advance, params.camera.forward);
    }
    return Ray(
        params.camera.origin,
        normalize(
            params.camera.forward + params.camera.right * ndc.x + params.camera.up * ndc.y,
        ),
    );
}

struct TraceSample {
    colour: vec4<f32>,
    world: vec3<f32>,
    hit: bool,
    discard_pixel: bool,
};

fn trace_sample(in: VsOut) -> TraceSample {
    let pixel_height = abs(dpdy(in.ndc.y)) * length(params.camera.up);
    let ray = camera_ray(in.ndc);
    let pixel = vec2<u32>(u32(in.pos.x), u32(in.pos.y));
    let pre = prepass_probe(pixel, ray.origin, ray.direction, params.clip_from_world);
    let has_pre = pre.w < 1e20;
    let ray_far = min(params.camera.far, pre.w + 0.05);

    var walk_origin = ray.origin;
    var walk_t = 0.0;
    var walk = brick_walk(params.space, 2147483647, ray_far, walk_origin, ray.direction);
    var hit = walk.hit;
    var hit_voxel = walk.voxel;
    if (params.sightline.w > 0.0) {
        // Step past crisp voxel-aligned sightline aperture cells in front of the followed subject.
        for (var skip_i = 0; skip_i < 128; skip_i = skip_i + 1) {
            if (!hit.found || !sightline_clips(hit_voxel)) {
                break;
            }
            let step_t = walk_t + hit.t;
            let resume_t = step_t + 0.002;
            if (resume_t >= ray_far) {
                hit.found = false;
                break;
            }
            walk_t = resume_t;
            walk_origin = ray.origin + ray.direction * walk_t;
            walk = brick_walk(params.space, 2147483647, ray_far - walk_t, walk_origin, ray.direction);
            hit = walk.hit;
            hit_voxel = walk.voxel;
        }
        if (hit.found) {
            hit.t += walk_t;
        }
    }
    var cavity_ao = 1.0;

    let seeded = ray.origin + ray.direction * 0.0001;
    let in_wall = brick_material_at(params.space, vec3<i32>(floor(seeded))) != 0u
        && !sightline_clips(vec3<i32>(floor(seeded)));
    let rich_surfaces = params.terrain[0].z > 0.5;
    let origin_phase = vec3(params.terrain[1].w, params.terrain[2].w, params.terrain[3].w);
    let origin_i = vec3<i32>(i32(origin_phase.x), i32(origin_phase.y), i32(origin_phase.z));

    // Near-camera seeded 4x4x4 sub-cell micro-voxel refinement (case 1466 / D16).
    if (hit.found && rich_surfaces && !in_wall) {
        for (var graze = 0; graze < 3; graze = graze + 1) {
            let finish = material_finish(hit.material);
            let fp = pixel_height * select(hit.t, 1.0, params.camera.projection == 1u);
            if (finish == 0u || finish == 2u || fp >= 0.42) {
                break;
            }
            let open_mask = open_face_mask(hit_voxel);
            if (open_mask == 0u) {
                break;
            }
            let anchored = ((hit_voxel + origin_i) % vec3<i32>(256) + vec3<i32>(256)) % vec3<i32>(256);
            let sub = trace_subcell(
                finish,
                hit_voxel,
                anchored,
                open_mask,
                hit.t,
                hit.normal,
                ray.origin,
                ray.direction,
            );
            if (sub.found) {
                hit.t = sub.t;
                hit.normal = sub.normal;
                cavity_ao = sub.cavity_ao;
                break;
            }
            let resume_t = sub.exit_t + 0.0002;
            let exit_cell = vec3<i32>(floor(ray.origin + ray.direction * (sub.exit_t + 0.0005)));
            if (brick_material_at(params.space, exit_cell) == 0u
                && !is_air_or_water(brick_material_at(params.space, exit_cell + vec3<i32>(0, 1, 0)))) {
                hit.t = sub.exit_t;
                cavity_ao = 0.76;
                break;
            }
            if (resume_t >= ray_far) {
                hit.found = false;
                break;
            }
            let next_origin = ray.origin + ray.direction * resume_t;
            let next_walk = brick_walk(
                params.space,
                2147483647,
                ray_far - resume_t,
                next_origin,
                ray.direction,
            );
            if (!next_walk.hit.found) {
                hit.found = false;
                break;
            }
            hit = next_walk.hit;
            hit.t += resume_t;
            hit_voxel = next_walk.voxel;
        }
    }

    let terrain = select(1e30, hit.t, hit.found);

    var body_t = -1.0;
    var normal = vec3(0.0, 1.0, 0.0);
    var tint = vec3(0.0);
    var on_eye = false;

    let own = trace_critter(ray.origin, ray.direction);
    if (own > 0.0 && own < terrain && own < pre.w) {
        let point = ray.origin + ray.direction * own;
        body_t = own;
        normal = critter_normal(point);
        tint = params.critter.tint_count.xyz;
        on_eye = eye_distance(point) < 0.05;
    }
    let other = trace_roster(ray.origin, ray.direction);
    if (other.t > 0.0 && other.t < terrain && other.t < pre.w && (body_t < 0.0 || other.t < body_t)) {
        let point = ray.origin + ray.direction * other.t;
        body_t = other.t;
        normal = roster_normal(other.member, point);
        tint = roster.poses[other.member].tint_count.xyz;
        on_eye = false;
    }
    if (body_t > 0.0) {
        let point = ray.origin + ray.direction * body_t;
        var base = tint;
        if (on_eye) {
            base = base * 0.12;
        }
        let lit = shade_body(normal, base, ray.direction);
        return TraceSample(vec4(grade(lit, body_t, pixel, false, false), 1.0), point, true, false);
    }

    // If a prepass body or far-horizon face is closer than our near terrain hit
    // (or near terrain missed where prepass already hit), keep the prepass pixel!
    if (has_pre && (!hit.found || pre.w <= hit.t + 0.0005)) {
        return TraceSample(vec4(pre.xyz, 1.0), ray.origin + ray.direction * pre.w, true, true);
    }

    if (!hit.found) {
        var sky = mix(
            vec3(0.65, 0.72, 0.80),
            vec3(0.35, 0.45, 0.62),
            clamp(ray.direction.y * 3.0 + 0.3, 0.0, 1.0),
        );
        if (params.terrain[0].x > 0.5) {
            let horizontal = vec3(params.camera.forward.x, 0.0, params.camera.forward.z);
            let denominator = dot(ray.direction, horizontal);
            var plane_y = ray.origin.y + ray.direction.y * params.camera.far;
            if (abs(denominator) > 1e-5) {
                let plane_t = dot(params.terrain[6].xyz - ray.origin, horizontal) / denominator;
                plane_y = ray.origin.y + ray.direction.y * plane_t;
            }
            if (plane_y < params.terrain[6].w) {
                sky = params.terrain[5].xyz;
            } else if (rich_surfaces) {
                sky = linear_to_srgb(physical_sky_linear(ray.direction, params.terrain[4].xyz, params.light));
            } else {
                sky = params.terrain[4].xyz;
            }
        } else if (rich_surfaces) {
            sky = linear_to_srgb(physical_sky_linear(ray.direction, vec3(0.62, 0.74, 0.86), params.light));
        }
        let colour = select(
            grade(sky, params.camera.far, pixel, false, false),
            sky,
            params.terrain[0].x > 0.5,
        );
        return TraceSample(vec4(colour, 1.0), ray.origin + ray.direction * params.camera.far, false, false);
    }

    let surface = ray.origin + ray.direction * hit.t;
    let face = select(SHADOW_GROUND, SHADOW_OFF, in_wall);
    let from_above = hit.normal.y > 0.5 && ray.direction.y < 0.0 && !in_wall;

    // Optical water path: refraction, Beer-Lambert depth absorption, riverbed, Fresnel sky.
    let finish = material_finish(hit.material);
    if (params.terrain[0].x > 0.5 && finish == 2u) {
        let water_shaded = shade_water(
            ray,
            hit.t,
            hit.normal,
            hit.material,
            origin_phase,
            pixel_height,
            in_wall,
            pre,
        );
        let water_srgb = linear_to_srgb(water_shaded.xyz);
        let depth_world = ray.origin + ray.direction * water_shaded.w;
        return TraceSample(
            vec4(grade(water_srgb, hit.t, pixel, true, true), 1.0),
            depth_world,
            true,
            false,
        );
    }

    // The occlusion volume contains whole cells. Start lighting at its
    // outward face, but retain the carved hit for depth and material detail.
    let centre = vec3<f32>(hit_voxel) + vec3(0.5);
    let exit_distance = max(0.0, 0.5 - dot(surface - centre, hit.normal));
    let shade_surface = surface + hit.normal * exit_distance;
    let light = light_ambient(params.light) * (ambient_open(shade_surface, hit.normal, face) * cavity_ao)
        + light_direct(params.light, shade_surface, hit.normal, face);

    if (params.terrain[0].x > 0.5) {
        var albedo = material_colour(hit.material);
        if (finish != 0u) {
            let footprint = pixel_height * select(hit.t, 1.0, params.camera.projection == 1u);
            let horiz_dir = vec3(ray.direction.x, 0.0, ray.direction.z);
            let cut_normal = select(-ray.direction, -normalize(horiz_dir), dot(horiz_dir, horiz_dir) > 1e-5);
            let surf_normal = select(hit.normal, cut_normal, in_wall);
            albedo = surface_colour(finish, surface + origin_phase, surf_normal, albedo, footprint);
        }
        let spacing = params.terrain[0].w;
        if (spacing > 0.0 && !in_wall) {
            let phase = vec2(params.terrain[4].w, params.terrain[5].w);
            let tile = vec2<i32>(floor((surface.xz - hit.normal.xz * 0.001 + phase) / spacing));
            if (((tile.x + tile.y) & 1) != 0) {
                albedo *= 0.948;
            }
        }
        var linear = albedo * light;
        if (rich_surfaces) {
            linear = aerial_perspective(
                linear,
                hit.t,
                params.camera.far,
                params.fog.w,
                ray.direction,
                params.terrain[4].xyz,
                params.light,
            );
        }
        let encoded = linear_to_srgb(linear);
        return TraceSample(
            vec4(grade(encoded, hit.t, pixel, from_above, true), 1.0),
            surface,
            true,
            false,
        );
    }
    return TraceSample(
        vec4(grade(material_colour(hit.material) * light, hit.t, pixel, from_above, true), 1.0),
        surface,
        true,
        false,
    );
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    return trace_sample(in).colour;
}

struct DepthOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_depth(in: VsOut) -> DepthOut {
    let sample = trace_sample(in);
    if (sample.discard_pixel) {
        discard;
    }
    return surface_depth(sample);
}

@fragment
fn fs_depth_hits(in: VsOut) -> DepthOut {
    let sample = trace_sample(in);
    if (!sample.hit || sample.discard_pixel) {
        discard;
    }
    return surface_depth(sample);
}

fn surface_depth(sample: TraceSample) -> DepthOut {
    let clip = params.clip_from_world * vec4(sample.world, 1.0);
    var out: DepthOut;
    out.colour = sample.colour;
    out.depth = select(1.0, clamp(clip.z / max(clip.w, 1e-6), 0.0, 1.0), sample.hit);
    return out;
}
