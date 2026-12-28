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

fn shade_water(
    ray: Ray,
    water_t: f32,
    water_normal_base: vec3<f32>,
    water_material: u32,
    origin_phase: vec3<f32>,
    pixel_height: f32,
    in_wall: bool,
    pre: vec4<f32>,
) -> vec4<f32> {
    let water_pos = ray.origin + ray.direction * water_t;
    let water_world = water_pos + origin_phase;
    let footprint = pixel_height * select(water_t, 1.0, params.camera.projection == 1u);
    let n_water = select(
        water_normal(water_world, water_normal_base, footprint),
        -ray.direction,
        in_wall,
    );
    let water_base = material_colour(water_material);
    let face = select(SHADOW_GROUND, SHADOW_OFF, in_wall);
    let surface_light = light_ambient(params.light) * ambient_open(water_pos, water_normal_base, face)
        + light_direct(params.light, water_pos, water_normal_base, face);

    var refract_dir = ray.direction;
    if (!in_wall) {
        let bent = refract(ray.direction, n_water, 0.75);
        if (dot(bent, bent) >= 1e-4) {
            refract_dir = normalize(bent);
        }
    }

    // Walk through all contiguous water materials to the riverbed.
    let base_sub_origin = select(
        water_pos - water_normal_base * 0.002,
        water_pos + ray.direction * 0.002,
        in_wall,
    );
    var sub_origin = base_sub_origin;
    var skip_mat = water_material;
    var bed_found = false;
    var bed_t = 0.0;
    var bed_material = 0u;
    var bed_normal = vec3(0.0, 1.0, 0.0);
    let max_sub_reach = max(params.camera.far - water_t, 1.0);
    for (var pass_i = 0; pass_i < 4; pass_i = pass_i + 1) {
        let remain = max(max_sub_reach - bed_t, 0.05);
        let sub_walk = brick_walk_skip(params.space, 2147483647, skip_mat, remain, sub_origin, refract_dir);
        if (!sub_walk.hit.found) {
            bed_t = min(bed_t + 6.0, max_sub_reach);
            break;
        }
        bed_t += sub_walk.hit.t;
        if (material_finish(sub_walk.hit.material) == 2u) {
            skip_mat = sub_walk.hit.material;
            sub_origin = base_sub_origin + refract_dir * (bed_t + 0.002);
            continue;
        }
        bed_found = true;
        bed_material = sub_walk.hit.material;
        bed_normal = sub_walk.hit.normal;
        break;
    }

    var optical_depth = max(bed_t, 0.15);
    var bed_linear = water_base * surface_light * 0.38;
    if (bed_found) {
        let bed_pos = water_pos + refract_dir * bed_t;
        let bed_finish = material_finish(bed_material);
        var bed_albedo = material_colour(bed_material);
        if (bed_finish != 0u) {
            let bed_fp = pixel_height * select(water_t + bed_t, 1.0, params.camera.projection == 1u);
            bed_albedo = surface_colour(bed_finish, bed_pos + origin_phase, bed_normal, bed_albedo, bed_fp);
        }
        // Wet darkening + dappled underwater caustics and sunlight.
        bed_albedo *= 0.78;
        let bed_light = light_ambient(params.light) * ambient_open(bed_pos, bed_normal, SHADOW_GROUND)
            + light_direct(params.light, bed_pos, bed_normal, SHADOW_GROUND);
        let caustic_uv = (bed_pos.xz + origin_phase.xz) * 1.5;
        let caustic = clamp((water_wave(caustic_uv) + 0.18) * 1.4, 0.0, 0.45);
        bed_linear = bed_albedo * (bed_light * (1.0 + caustic * 0.55));
    }

    // If a wading character or far-horizon riverbed shelf from the prepass sits
    // between the water surface and the traced riverbed, show it submerged!
    if (pre.w > water_t + 0.001 && (!bed_found || (pre.w - water_t) < bed_t)) {
        optical_depth = max(pre.w - water_t, 0.08);
        bed_linear = srgb_to_linear(pre.xyz);
    }

    // Beer-Lambert exponential absorption per RGB channel (red absorbs fastest).
    let sigma = vec3(0.46, 0.19, 0.11) + max(vec3(0.0), (vec3(0.45) - water_base) * 0.45);
    let transmittance = exp(-sigma * optical_depth);
    let scatter_albedo = surface_colour(2u, water_world, n_water, water_base, footprint);
    let inscatter = scatter_albedo * surface_light * (vec3(1.0) - transmittance);
    var water_linear = bed_linear * transmittance + inscatter;

    // Fresnel physical-sky reflection and crisp solar glint on free water surfaces.
    let horizon_srgb = select(vec3(0.60, 0.73, 0.86), params.terrain[4].xyz, params.terrain[0].x > 0.5);
    if (!in_wall) {
        let cos_theta = clamp(dot(-ray.direction, n_water), 0.0, 1.0);
        let fresnel = 0.03 + 0.50 * pow(1.0 - cos_theta, 4.0);
        let refl_dir = reflect(ray.direction, n_water);
        let sky_refl = physical_sky_linear(refl_dir, horizon_srgb, params.light);
        water_linear = mix(water_linear, sky_refl, fresnel * select(0.25, 1.0, water_normal_base.y > 0.5));

        let sun_raw = -params.light.sun_direction.xyz;
        let sun_len = length(sun_raw);
        if (sun_len > 1e-5 && params.light.sun_color.w > 0.01) {
            let sun_dir = sun_raw / sun_len;
            let half_v = normalize(sun_dir - ray.direction);
            let spec = pow(max(dot(n_water, half_v), 0.0), 96.0);
            let sun_vis = select(1.0, shadow_lit(water_pos, water_normal_base, sun_dir, 1e20, face), params.light.sun_direction.w > 0.5);
            water_linear += params.light.sun_color.xyz * params.light.sun_color.w * spec * 1.15 * sun_vis;
        }

        // Crisp shoreline / wading contact foam in shallow margins.
        if ((bed_found || pre.w < 1e20) && optical_depth < 0.62 && water_normal_base.y > 0.5) {
            let foam_noise = fleck(floor(water_world.xz * 4.0));
            let foam_band = (1.0 - optical_depth / 0.62) * step(0.54, foam_noise);
            water_linear = mix(water_linear, surface_light * vec3(0.86, 0.92, 0.95), foam_band * 0.42);
        }
    }

    let depth_t = select(
        max(params.camera.far - 0.02, water_t),
        min(water_t + bed_t, params.camera.far - 0.001),
        bed_found,
    );
    return vec4(
        aerial_perspective(
            water_linear,
            water_t,
            params.camera.far,
            params.fog.w,
            ray.direction,
            horizon_srgb,
            params.light,
        ),
        depth_t,
    );
}

fn trace_sample(in: VsOut) -> TraceSample {
    let pixel_height = abs(dpdy(in.ndc.y)) * length(params.camera.up);
    let ray = camera_ray(in.ndc);
    let pixel = vec2<u32>(u32(in.pos.x), u32(in.pos.y));
    let pre = prepass_probe(pixel, ray.origin, ray.direction, params.clip_from_world);
    let has_pre = pre.w < 1e20;
    let ray_far = min(params.camera.far, pre.w + 0.05);

    var walk = brick_walk(params.space, 2147483647, ray_far, ray.origin, ray.direction);
    var hit = walk.hit;
    var hit_voxel = walk.voxel;
    var cavity_ao = 1.0;

    let seeded = ray.origin + ray.direction * 0.0001;
    let in_wall = brick_material_at(params.space, vec3<i32>(floor(seeded))) != 0u;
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

    let light = light_ambient(params.light) * (ambient_open(surface, hit.normal, face) * cavity_ao)
        + light_direct(params.light, surface, hit.normal, face);

    if (params.terrain[0].x > 0.5) {
        var albedo = material_colour(hit.material);
        if (finish != 0u) {
            let footprint = pixel_height * select(hit.t, 1.0, params.camera.projection == 1u);
            let horiz_dir = vec3(ray.direction.x, 0.0, ray.direction.z);
            let cut_normal = select(-ray.direction, -normalize(horiz_dir), dot(horiz_dir, horiz_dir) > 1e-5);
            let surf_normal = select(hit.normal, cut_normal, in_wall);
            albedo = surface_colour(finish, surface + origin_phase, surf_normal, albedo, footprint);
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
