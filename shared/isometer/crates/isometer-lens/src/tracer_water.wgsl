fn sightline_clips(voxel: vec3<i32>) -> bool {
    if (params.sightline.w <= 0.0) {
        return false;
    }
    let centre = vec3<f32>(voxel) + vec3<f32>(0.5);
    let to_voxel = centre - params.sightline.xyz;
    let fwd = normalize(params.camera.forward);
    let along = dot(to_voxel, fwd);
    if (along >= -0.5) {
        return false;
    }
    let perp = to_voxel - fwd * along;
    return dot(perp, perp) <= params.sightline.w * params.sightline.w;
}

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
