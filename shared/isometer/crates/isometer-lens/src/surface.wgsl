// Linear reflectance, deterministic seeded sub-cell micro-voxel relief,
// optical water normals, and physical sky / aerial perspective.
// All spatial coordinates are anchored in the map's modulo-256 frame so moving
// the disclosed window never shifts a micro-voxel or surface mark.

fn fleck(ij: vec2<f32>) -> f32 {
    let wrapped = ij - 256.0 * floor(ij / 256.0);
    let i = vec2<u32>(vec2<i32>(floor(wrapped)));
    var n = i.x * 0x8da6b343u ^ i.y * 0xd8163841u;
    n = (n ^ (n >> 16u)) * 0x7feb352du;
    n = (n ^ (n >> 15u)) * 0x846ca68bu;
    return f32(n >> 16u) / 65536.0;
}

fn fleck3(ijk: vec3<i32>) -> f32 {
    let w = ((ijk % vec3<i32>(1024)) + vec3<i32>(1024)) % vec3<i32>(1024);
    let u = vec3<u32>(w);
    var n = u.x * 0x8da6b343u ^ u.y * 0xd8163841u ^ u.z * 0xcb1ab31fu;
    n = (n ^ (n >> 16u)) * 0x7feb352du;
    n = (n ^ (n >> 15u)) * 0x846ca68bu;
    return f32(n >> 16u) / 65536.0;
}

fn patch_value(p: vec2<f32>, period: f32) -> f32 {
    let a = floor(p) - period * floor(floor(p) / period);
    let b = (a + vec2(1.0)) - period * floor((a + vec2(1.0)) / period);
    let f = smoothstep(vec2(0.0), vec2(1.0), fract(p));
    return mix(
        mix(fleck(a), fleck(vec2(b.x, a.y)), f.x),
        mix(fleck(vec2(a.x, b.y)), fleck(b), f.x),
        f.y,
    );
}

fn linear_to_srgb(linear: vec3<f32>) -> vec3<f32> {
    let c = max(linear, vec3(0.0));
    return select(
        1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055,
        12.92 * c,
        c <= vec3(0.0031308),
    );
}

fn srgb_to_linear(encoded: vec3<f32>) -> vec3<f32> {
    let c = clamp(encoded, vec3(0.0), vec3(1.0));
    return select(
        pow((c + 0.055) / 1.055, vec3(2.4)),
        c / 12.92,
        c <= vec3(0.04045),
    );
}

fn physical_sky_linear(ray_dir: vec3<f32>, horizon_srgb: vec3<f32>, light: LightBlock) -> vec3<f32> {
    let base = max(srgb_to_linear(horizon_srgb), vec3(0.006, 0.010, 0.018));
    let sun_raw = -light.sun_direction.xyz;
    let sun_len = length(sun_raw);
    let sun_dir = select(vec3(0.0, 1.0, 0.0), sun_raw / max(sun_len, 1e-5), sun_len > 1e-5);
    let sun_energy = light.sun_color.xyz * light.sun_color.w;
    let up = clamp(ray_dir.y, -0.35, 1.0);
    let zenith = base * vec3(0.38, 0.56, 0.96) + light.ambient.xyz * light.ambient.w * vec3(0.05, 0.09, 0.18);
    let low_sun = clamp(1.0 - abs(sun_dir.y), 0.0, 1.0);
    let horizon = base * vec3(1.10, 1.05, 0.98) + sun_energy * (0.06 + 0.12 * low_sun) * vec3(1.0, 0.78, 0.52);
    let optical = 1.0 - exp(-max(up, 0.0) * 3.2);
    var sky = mix(horizon, zenith, optical);
    if (up < 0.0) {
        let ground_bounce = base * vec3(0.44, 0.46, 0.50);
        sky = mix(horizon, ground_bounce, clamp(-up * 3.0, 0.0, 1.0));
    }
    let cos_s = max(dot(ray_dir, sun_dir), 0.0);
    let mie_halo = pow(cos_s, 10.0) * 0.10 + pow(cos_s, 64.0) * 0.24;
    let disc = smoothstep(0.9985, 0.9997, cos_s) * 1.35;
    sky += sun_energy * (mie_halo + disc);
    return sky;
}

fn aerial_perspective(
    linear_colour: vec3<f32>,
    t: f32,
    far: f32,
    fog_start: f32,
    ray_dir: vec3<f32>,
    horizon_srgb: vec3<f32>,
    light: LightBlock,
) -> vec3<f32> {
    if (fog_start >= 0.999) {
        return linear_colour;
    }
    let start = fog_start * 0.35;
    let ratio = clamp((t / max(far, 1.0) - start) / max(1.0 - start, 0.05), 0.0, 1.0);
    let inscatter = (1.0 - exp(-ratio * 1.35)) * 0.58;
    let sky = physical_sky_linear(ray_dir, horizon_srgb, light);
    return mix(linear_colour, sky, inscatter);
}

fn water_wave(xz: vec2<f32>) -> f32 {
    let uv = xz - 256.0 * floor(xz / 256.0);
    let swell = patch_value(uv * 0.5, 128.0) - 0.5;
    let chop = patch_value(uv * 1.5 + vec2(13.0, 7.0), 128.0) - 0.5;
    let fine = patch_value(uv * 3.0 + vec2(29.0, 41.0), 128.0) - 0.5;
    return swell * 0.55 + chop * 0.30 + fine * 0.15;
}

fn water_normal(world_anchored: vec3<f32>, base_normal: vec3<f32>, pixel: f32) -> vec3<f32> {
    if (base_normal.y < 0.5) {
        return base_normal;
    }
    let strength = (1.0 - smoothstep(0.15, 1.4, pixel)) * 0.16;
    if (strength <= 0.001) {
        return base_normal;
    }
    let q = floor(world_anchored.xz * 4.0) * 0.25;
    let e = 0.25;
    let h0 = water_wave(q);
    let hx = water_wave(q + vec2(e, 0.0));
    let hz = water_wave(q + vec2(0.0, e));
    return normalize(vec3((h0 - hx) * strength / e, 1.0, (h0 - hz) * strength / e));
}

// Open-face mask bits: 1=+X, 2=-X, 4=+Y, 8=-Y, 16=+Z, 32=-Z.
fn subcell_solid(kind: u32, anchored: vec3<i32>, sub: vec3<i32>, open_mask: u32) -> bool {
    if (kind == 0u || kind == 2u || open_mask == 0u) {
        return true;
    }
    let on_px = sub.x == 3 && (open_mask & 1u) != 0u;
    let on_nx = sub.x == 0 && (open_mask & 2u) != 0u;
    let on_py = sub.y == 3 && (open_mask & 4u) != 0u;
    let on_ny = sub.y == 0 && (open_mask & 8u) != 0u;
    let on_pz = sub.z == 3 && (open_mask & 16u) != 0u;
    let on_nz = sub.z == 0 && (open_mask & 32u) != 0u;
    let side_open = on_px || on_nx || on_pz || on_nz;
    let open_count = u32(on_px) + u32(on_nx) + u32(on_py) + u32(on_ny) + u32(on_pz) + u32(on_nz);
    if (open_count == 0u) {
        return true;
    }
    let h = fleck3(anchored * 4 + sub);
    // Foliage: porous 4x4x4 leaf clusters on exposed crown shells.
    if (kind == 5u) {
        if (open_count >= 2u) {
            return h < 0.42;
        }
        return h < 0.80;
    }
    // Meadow: clumped grass micro-tufts on top + rounded bank lips.
    if (kind == 1u) {
        if (on_py && side_open) {
            return h < 0.36;
        }
        if (on_py) {
            let clump = fleck(vec2(f32(anchored.x), f32(anchored.z)) * 0.5);
            return h < 0.72 + 0.22 * clump;
        }
        return true;
    }
    // Earth: rounded soil bank lips and sparse pebble pockets.
    if (kind == 7u) {
        if (on_py && side_open) {
            return h < 0.44;
        }
        if (on_py) {
            return h < 0.90;
        }
        return true;
    }
    // Timber: horizontal plank bevel seams and chamfered beam ends.
    if (kind == 4u) {
        if (side_open && sub.y == 2) {
            return h < 0.18;
        }
        if (open_count >= 2u && (sub.y > 0 || on_ny)) {
            return h < 0.50;
        }
        return true;
    }
    // Brick: crisp running-bond mortar bed & perpend recesses + weathered edges.
    if (kind == 8u) {
        if (sub.y == 0 && !on_ny) {
            return true;
        }
        let course = (anchored.y * 2 + sub.y / 2) & 1;
        let bed_joint = sub.y == 2;
        let perpend_x = ((sub.x + course * 2) & 3) == 0;
        let perpend_z = ((sub.z + course * 2) & 3) == 0;
        if ((on_pz || on_nz) && (bed_joint || perpend_x)) {
            return false;
        }
        if ((on_px || on_nx) && (bed_joint || perpend_z)) {
            return false;
        }
        if (open_count >= 2u) {
            return h < 0.65;
        }
        return true;
    }
    // Tile: overlapped roof/floor courses and tile seam grooves.
    if (kind == 6u) {
        if (sub.y == 0 && !on_ny) {
            return true;
        }
        if (on_py && (sub.x == 0 || sub.z == 0)) {
            return h < 0.25;
        }
        if (side_open && sub.y == 2) {
            return false;
        }
        if (open_count >= 2u) {
            return h < 0.60;
        }
        return true;
    }
    // Stone (kind == 3u): weathered ashlar courses and chipped corners.
    if (sub.y == 0 && !on_ny) {
        return true;
    }
    if (open_count >= 2u) {
        return h < 0.45;
    }
    if (side_open && sub.y == 2 && ((anchored.y + anchored.x / 2 + anchored.z / 2) & 1) == 0) {
        return h < 0.30;
    }
    return true;
}

struct SubcellHit {
    found: bool,
    t: f32,
    exit_t: f32,
    normal: vec3<f32>,
    cavity_ao: f32,
};

fn trace_subcell(
    kind: u32,
    voxel: vec3<i32>,
    anchored: vec3<i32>,
    open_mask: u32,
    entry_t: f32,
    entry_normal: vec3<f32>,
    eye: vec3<f32>,
    direction: vec3<f32>,
) -> SubcellHit {
    let low = vec3<f32>(voxel);
    let high = low + vec3(1.0);
    var enter = entry_t;
    var exit = 1e30;
    for (var axis = 0; axis < 3; axis = axis + 1) {
        let d = direction[axis];
        if (abs(d) < 1e-6) {
            continue;
        }
        let a = (low[axis] - eye[axis]) / d;
        let b = (high[axis] - eye[axis]) / d;
        enter = max(enter, min(a, b));
        exit = min(exit, max(a, b));
    }
    if (open_mask == 0u || exit < enter) {
        return SubcellHit(true, entry_t, max(exit, entry_t), entry_normal, 1.0);
    }
    let start_t = max(enter, 0.0) + 0.00005;
    if (start_t > exit) {
        return SubcellHit(true, entry_t, exit, entry_normal, 1.0);
    }
    let local_pos = (eye + direction * start_t - low) * 4.0;
    var sub = clamp(vec3<i32>(floor(local_pos)), vec3<i32>(0), vec3<i32>(3));
    let step_dir = vec3<i32>(
        select(-1, 1, direction.x >= 0.0),
        select(-1, 1, direction.y >= 0.0),
        select(-1, 1, direction.z >= 0.0),
    );
    let sub_eye = (eye - low) * 4.0;
    let sub_dir = direction * 4.0;
    var crossing = vec3(
        brick_crossing(sub_eye.x, sub_dir.x, sub.x),
        brick_crossing(sub_eye.y, sub_dir.y, sub.y),
        brick_crossing(sub_eye.z, sub_dir.z, sub.z),
    );
    var t = start_t;
    var normal = entry_normal;
    var stepped = false;
    for (var iter = 0; iter < 12; iter = iter + 1) {
        if (subcell_solid(kind, anchored, sub, open_mask)) {
            var occ = 0.0;
            if (stepped) {
                let adj = sub + vec3<i32>(normal);
                let u = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 1, 0), abs(normal.x) > 0.5);
                let v = select(vec3<i32>(0, 0, 1), vec3<i32>(0, 1, 0), abs(normal.z) > 0.5);
                let c0 = adj + u;
                let c1 = adj - u;
                let c2 = adj + v;
                let c3 = adj - v;
                if (all(c0 >= vec3(0)) && all(c0 <= vec3(3)) && subcell_solid(kind, anchored, c0, open_mask)) { occ += 1.0; }
                if (all(c1 >= vec3(0)) && all(c1 <= vec3(3)) && subcell_solid(kind, anchored, c1, open_mask)) { occ += 1.0; }
                if (all(c2 >= vec3(0)) && all(c2 <= vec3(3)) && subcell_solid(kind, anchored, c2, open_mask)) { occ += 1.0; }
                if (all(c3 >= vec3(0)) && all(c3 <= vec3(3)) && subcell_solid(kind, anchored, c3, open_mask)) { occ += 1.0; }
            }
            let cavity = 1.0 - occ * 0.065;
            return SubcellHit(true, t, exit, normal, cavity);
        }
        stepped = true;
        if (crossing.x <= crossing.y && crossing.x <= crossing.z) {
            t = crossing.x;
            sub.x = sub.x + step_dir.x;
            crossing.x = brick_crossing(sub_eye.x, sub_dir.x, sub.x);
            normal = vec3(-f32(step_dir.x), 0.0, 0.0);
        } else if (crossing.y <= crossing.z) {
            t = crossing.y;
            sub.y = sub.y + step_dir.y;
            crossing.y = brick_crossing(sub_eye.y, sub_dir.y, sub.y);
            normal = vec3(0.0, -f32(step_dir.y), 0.0);
        } else {
            t = crossing.z;
            sub.z = sub.z + step_dir.z;
            crossing.z = brick_crossing(sub_eye.z, sub_dir.z, sub.z);
            normal = vec3(0.0, 0.0, -f32(step_dir.z));
        }
        if (t > exit || any(sub < vec3<i32>(0)) || any(sub > vec3<i32>(3))) {
            break;
        }
    }
    return SubcellHit(false, exit, exit, entry_normal, 1.0);
}

fn surface_colour(kind: u32, world: vec3<f32>, normal: vec3<f32>, base: vec3<f32>, pixel: f32) -> vec3<f32> {
    let horizontal = abs(normal.y) > 0.5;
    let side = select(world.xy, world.zy, abs(normal.x) > 0.5);
    let plane = select(side, world.xz, horizontal);
    let uv = plane - 256.0 * floor(plane / 256.0);
    let p = floor(uv * 4.0) * 0.25;
    let fine = 1.0 - smoothstep(0.09, 0.36, pixel);
    let mid = 1.0 - smoothstep(0.40, 1.7, pixel);
    let grain = fleck(p * 4.0);
    let cell = fleck(p);
    if (kind == 1u || kind == 5u || kind == 7u) {
        let broad = patch_value(p / 16.0, 16.0);
        let clump = patch_value(p / 4.0, 64.0);
        let value = floor((broad * 0.54 + clump * 0.33 + cell * 0.13) * 7.0) / 6.0;
        let tone = mix(vec3(0.60, 0.78, 0.96), vec3(1.48, 1.20, 0.78), value);
        var colour = base * mix(vec3(1.0), tone, select(1.0, 0.56, kind == 7u));
        if (kind == 5u) {
            let tip = max(normal.y, 0.0);
            let light = clamp(0.30 * clump + 0.48 * cell + 0.36 * tip, 0.0, 1.0);
            colour *= mix(vec3(0.34, 0.54, 0.74), vec3(1.66, 1.38, 0.82), light);
            colour += vec3(0.28, 0.21, 0.045) * fine * step(0.76, grain) * light;
        }
        if (kind == 1u && horizontal && clump > 0.52 && grain > 0.948) {
            colour += vec3(0.22, 0.15, 0.032) * fine;
        }
        return colour * (1.0 + (grain - 0.5) * 0.17 * fine);
    }
    if (kind == 2u) {
        let pool = patch_value(p / 16.0, 16.0);
        let row = floor(p.y * 4.0);
        let streak = fleck(vec2((p.x + 4.0 * fleck(vec2(row, 1.0))) % 256.0 / 2.0, row));
        let ripple = fleck(p * vec2(0.25, 1.0)) - 0.5;
        let deep = mix(vec3(0.60, 0.68, 0.92), vec3(1.22, 1.32, 1.08), pool);
        let water = base * deep * (1.0 + 0.24 * ripple * mid);
        let glint = smoothstep(0.90, 1.0, streak) * (0.14 + 0.30 * pool);
        return water + vec3(0.48, 0.82, 0.93) * glint * fine * select(0.0, 1.0, horizontal);
    }
    if (kind == 4u) {
        let row = floor(uv.y);
        let board = fleck(vec2(floor(uv.x / 16.0), row));
        let fibre = fleck(p * vec2(0.25, 4.0));
        let seam = 1.0 - smoothstep(0.013, 0.075 + pixel * 0.35, fract(uv.y));
        return base * (0.81 + board * 0.36 + fine * (fibre - 0.5) * 0.23 - seam * 0.46 * mid);
    }
    var scale = vec2(4.0, 2.0);
    if (kind == 8u) { scale = vec2(2.0, 1.0); }
    if (kind == 6u) { scale = vec2(2.0, 2.0); }
    let row = floor(uv.y / scale.y);
    let bond = vec2((uv.x / scale.x + 0.5 * (row % 2.0)) % (256.0 / scale.x), uv.y / scale.y);
    let block = fleck(bond);
    let edge = min(fract(bond), 1.0 - fract(bond)) * scale;
    let joint = 1.0 - smoothstep(0.018, 0.088 + 0.3 * pixel, min(edge.x, edge.y));
    let variation = mix(vec3(0.78, 0.84, 0.93), vec3(1.25, 1.15, 1.04), block);
    let patina = 1.0 + (cell - 0.5) * 0.10 * mid + (grain - 0.5) * 0.13 * fine;
    return base * variation * (patina - joint * mid * 0.42);
}
