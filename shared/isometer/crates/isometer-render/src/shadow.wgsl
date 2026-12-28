struct ShadowSpace {
    low: vec4<i32>,
    scale: vec4<f32>,
};

const SHADOW_OFF: u32 = 0u;
const SHADOW_GROUND: u32 = 1u;
const SHADOW_BODY: u32 = 2u;

fn shadow_texel_words(texel: vec3<i32>, dims: vec3<i32>) -> vec2<u32> {
    if (any(texel < vec3<i32>(0)) || any(texel >= dims)) {
        return vec2<u32>(0u);
    }
    return textureLoad(shadow_cells, texel, 0).xy;
}

fn shadow_bits(cell: vec3<i32>) -> vec2<bool> {
    let dims = vec3<i32>(textureDimensions(shadow_cells));
    let texel = vec3<i32>(cell.x >> 3u, cell.y >> 2u, cell.z);
    let words = shadow_texel_words(texel, dims);
    let bit = u32((cell.x & 7) + 8 * (cell.y & 3));
    return ((words >> vec2<u32>(bit)) & vec2<u32>(1u)) != vec2<u32>(0u);
}

fn shadow_crossing(origin: f32, direction: f32, cell: i32) -> f32 {
    if (direction > 1e-6) { return (f32(cell + 1) - origin) / direction; }
    if (direction < -1e-6) { return (f32(cell) - origin) / direction; }
    return 1e30;
}

fn shadow_block_crossing(origin: f32, direction: f32, block_min: i32, span: i32) -> f32 {
    if (direction > 1e-6) { return (f32(block_min + span) - origin) / direction; }
    if (direction < -1e-6) { return (f32(block_min) - origin) / direction; }
    return 1e30;
}

fn shadow_sync_axis(origin: f32, direction: f32, step: i32, t: f32, current: i32, lo: i32, hi: i32) -> i32 {
    if (abs(direction) <= 1e-6) {
        return current;
    }
    let raw = clamp(i32(floor(origin + direction * t)), lo, hi);
    if (step > 0) {
        return max(current, raw);
    }
    return min(current, raw);
}

fn shadow_lit(world: vec3<f32>, normal: vec3<f32>, toward: vec3<f32>, reach: f32, surface: u32) -> f32 {
    if (surface == SHADOW_OFF || shadow_space.low.w == 0) {
        return 1.0;
    }
    let lift = select(0.01, 0.25, surface == SHADOW_BODY);
    let start = world * shadow_space.scale.x - vec3<f32>(shadow_space.low.xyz) + normal * lift;
    let far = reach * shadow_space.scale.x;
    let dims = vec3<i32>(textureDimensions(shadow_cells));
    let size = dims * vec3<i32>(8, 4, 1);
    let step = select(vec3<i32>(-1), vec3<i32>(1), toward >= vec3<f32>(0.0));
    var cell = vec3<i32>(floor(start));
    var crossing = vec3<f32>(
        shadow_crossing(start.x, toward.x, cell.x),
        shadow_crossing(start.y, toward.y, cell.y),
        shadow_crossing(start.z, toward.z, cell.z),
    );
    var leave_ground = surface == SHADOW_BODY;
    var leave_mover = select(0, 2, surface == SHADOW_BODY);
    for (var count = 0; count < 1536; count = count + 1) {
        if (any(cell < vec3<i32>(0)) || any(cell >= size)) {
            return 1.0;
        }
        let texel = vec3<i32>(cell.x >> 3u, cell.y >> 2u, cell.z);
        let words = shadow_texel_words(texel, dims);
        // Empty 8x4x1 shadow texel macro-step once outside self-leaving grace.
        if (words.x == 0u && words.y == 0u && !leave_ground && leave_mover == 0) {
            let bx = texel.x * 8;
            let by = texel.y * 4;
            let tx = shadow_block_crossing(start.x, toward.x, bx, 8);
            let ty = shadow_block_crossing(start.y, toward.y, by, 4);
            let tz = crossing.z;
            var t = tz;
            if (tx <= ty && tx <= tz) {
                t = tx;
                cell.x = select(bx - 1, bx + 8, step.x > 0);
                cell.y = shadow_sync_axis(start.y, toward.y, step.y, t, cell.y, by, by + 3);
                crossing.x = shadow_crossing(start.x, toward.x, cell.x);
                crossing.y = shadow_crossing(start.y, toward.y, cell.y);
            } else if (ty <= tz) {
                t = ty;
                cell.y = select(by - 1, by + 4, step.y > 0);
                cell.x = shadow_sync_axis(start.x, toward.x, step.x, t, cell.x, bx, bx + 7);
                crossing.y = shadow_crossing(start.y, toward.y, cell.y);
                crossing.x = shadow_crossing(start.x, toward.x, cell.x);
            } else {
                cell.z = cell.z + step.z;
                cell.x = shadow_sync_axis(start.x, toward.x, step.x, t, cell.x, bx, bx + 7);
                cell.y = shadow_sync_axis(start.y, toward.y, step.y, t, cell.y, by, by + 3);
                crossing.z = shadow_crossing(start.z, toward.z, cell.z);
                crossing.x = shadow_crossing(start.x, toward.x, cell.x);
                crossing.y = shadow_crossing(start.y, toward.y, cell.y);
            }
            if (t > far) {
                return 1.0;
            }
            continue;
        }

        let bit = u32((cell.x & 7) + 8 * (cell.y & 3));
        let solid = ((words >> vec2<u32>(bit)) & vec2<u32>(1u)) != vec2<u32>(0u);
        if ((solid.x && !leave_ground) || (solid.y && leave_mover == 0)) {
            return 0.0;
        }
        leave_ground = leave_ground && solid.x;
        if (!solid.y && leave_mover > 0) {
            leave_mover = leave_mover - 1;
        } else if (solid.y && leave_mover == 1) {
            leave_mover = 0;
        }
        var t = crossing.z;
        if (crossing.x <= crossing.y && crossing.x <= crossing.z) {
            t = crossing.x;
            cell.x = cell.x + step.x;
            crossing.x = shadow_crossing(start.x, toward.x, cell.x);
        } else if (crossing.y <= crossing.z) {
            t = crossing.y;
            cell.y = cell.y + step.y;
            crossing.y = shadow_crossing(start.y, toward.y, cell.y);
        } else {
            cell.z = cell.z + step.z;
            crossing.z = shadow_crossing(start.z, toward.z, cell.z);
        }
        if (t > far) {
            return 1.0;
        }
    }
    return 1.0;
}

fn light_direct(block: LightBlock, world: vec3<f32>, normal: vec3<f32>, surface: u32) -> vec3<f32> {
    var sun = light_sun(block, normal);
    if (block.sun_direction.w > 0.5 && any(sun > vec3<f32>(0.0))) {
        sun = sun * shadow_lit(world, normal, -block.sun_direction.xyz, 1e20, surface);
    }
    var light = sun;
    let points = min(u32(block.header.x), LIGHT_POINTS);
    for (var i = 0u; i < points; i = i + 1u) {
        var one = light_point(block, i, world, normal);
        if (block.points[i].color_shadows.w > 0.5 && any(one > vec3<f32>(0.0))) {
            let offset = block.points[i].position_radius.xyz - world;
            let reach = length(offset);
            one = one * shadow_lit(world, normal, offset / reach, reach, surface);
        }
        light = light + one;
    }
    return light;
}

fn shadow_occ(cell: vec3<i32>, ground_only: bool) -> f32 {
    let bits = shadow_bits(cell);
    let hit = select(any(bits), bits.x, ground_only);
    return select(0.0, 1.0, hit);
}

fn ambient_open(world: vec3<f32>, normal: vec3<f32>, surface: u32) -> f32 {
    if (surface == SHADOW_OFF || shadow_space.low.w == 0 || shadow_space.scale.y <= 0.0) {
        return 1.0;
    }
    let ground_only = surface == SHADOW_BODY;
    let weight = shadow_space.scale.y * select(1.0, 0.72, ground_only);
    let at = world * shadow_space.scale.x - vec3<f32>(shadow_space.low.xyz) + normal * 0.5;
    let cell = vec3<i32>(floor(at));
    let u = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 1, 0), abs(normal.x) > 0.5);
    let v = select(vec3<i32>(0, 0, 1), vec3<i32>(0, 1, 0), abs(normal.z) > 0.5);
    let within = at - vec3<f32>(cell);
    let f = vec2<f32>(dot(within, vec3<f32>(u)), dot(within, vec3<f32>(v)));
    let left = shadow_occ(cell - u, ground_only);
    let right = shadow_occ(cell + u, ground_only);
    let back = shadow_occ(cell - v, ground_only);
    let front = shadow_occ(cell + v, ground_only);
    let closed = mix(
        mix(left + back + shadow_occ(cell - u - v, ground_only), right + back + shadow_occ(cell + u - v, ground_only), f.x),
        mix(left + front + shadow_occ(cell - u + v, ground_only), right + front + shadow_occ(cell + u + v, ground_only), f.x),
        f.y,
    ) / 3.0;
    return 1.0 - weight * closed;
}
