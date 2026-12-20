@group(0) @binding(2)
var<uniform> frame: Frame;

@group(0) @binding(3)
var<uniform> defaults: Palette;

@group(1) @binding(0)
var<uniform> palette: Palette;

struct MarchIn {
    @location(0) corner: vec3<f32>,
    @location(2) model_x: vec4<f32>,
    @location(3) model_y: vec4<f32>,
    @location(4) model_z: vec4<f32>,
    @location(5) model_w: vec4<f32>,
    @location(6) tint: vec4<f32>,
    @location(7) expression: vec4<f32>,
    @location(8) expression_tail: vec4<f32>,
    @location(9) view: vec4<f32>,
    @location(10) base: vec4<u32>,
    @location(11) grid: vec4<u32>,
    @location(12) size: vec4<u32>,
};

struct MarchOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) local_position: vec3<f32>,
    @location(1) @interpolate(flat) view: vec4<f32>,
    @location(2) @interpolate(flat) base: vec4<u32>,
    @location(3) @interpolate(flat) grid: vec4<u32>,
    @location(4) @interpolate(flat) tint: vec4<f32>,
    @location(5) @interpolate(flat) expression: vec4<f32>,
    @location(6) @interpolate(flat) expression_tail: vec4<f32>,
    @location(7) @interpolate(flat) model_x: vec4<f32>,
    @location(8) @interpolate(flat) model_y: vec4<f32>,
    @location(9) @interpolate(flat) model_z: vec4<f32>,
    @location(10) @interpolate(flat) model_w: vec4<f32>,
    @location(11) @interpolate(flat) share: f32,
};

struct MarchFrag {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@vertex
fn vs_march(input: MarchIn) -> MarchOut {
    let model = mat4x4<f32>(input.model_x, input.model_y, input.model_z, input.model_w);
    let local = input.corner * vec3<f32>(input.size.xyz);
    let world = model * vec4<f32>(local, 1.0);
    return MarchOut(
        frame.clip_from_world * world,
        local,
        input.view,
        input.base,
        input.grid,
        input.tint,
        input.expression,
        input.expression_tail,
        input.model_x,
        input.model_y,
        input.model_z,
        input.model_w,
        bitcast<f32>(input.size.w),
    );
}

fn hidden(voxel: vec3<i32>, seed: u32, share: f32) -> bool {
    if (share <= 0.0) {
        return false;
    }
    var h = seed ^ (u32(voxel.x) * 73856093u) ^ (u32(voxel.y) * 19349663u) ^ (u32(voxel.z) * 83492791u);
    h = (h ^ (h >> 16u)) * 0x45d9f3bu;
    h = (h ^ (h >> 16u)) * 0x45d9f3bu;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffu) / 65536.0 < share;
}

fn march(space: BrickTraceSpace, eye: vec3<f32>, direction: vec3<f32>, seed: u32, share: f32) -> BrickHit {
    let far = 1e30;
    let interval = brick_ray_box(space, far, eye, direction);
    let start_t = max(interval.x, 0.0) + 0.0001;
    if (interval.x > interval.y || start_t > interval.y) {
        return BrickHit(0u, far, vec3(0.0, 1.0, 0.0), false);
    }
    let low = vec3<i32>(space.world_min.xyz);
    let high = low + vec3<i32>(space.pointer_extent.xyz) * 8 - vec3(1);
    var voxel = clamp(vec3<i32>(floor(eye + direction * start_t)), low, high);
    let step = vec3<i32>(
        select(-1, 1, direction.x >= 0.0),
        select(-1, 1, direction.y >= 0.0),
        select(-1, 1, direction.z >= 0.0),
    );
    var crossing = vec3(
        brick_crossing(eye.x, direction.x, voxel.x),
        brick_crossing(eye.y, direction.y, voxel.y),
        brick_crossing(eye.z, direction.z, voxel.z),
    );
    let lo = vec3<f32>(low);
    let hi = vec3<f32>(high + vec3(1));
    var normal = vec3(0.0, 1.0, 0.0);
    var best = -1e30;
    for (var axis = 0; axis < 3; axis = axis + 1) {
        let d = direction[axis];
        if (abs(d) < 1e-6) {
            continue;
        }
        let plane = select(hi[axis], lo[axis], d > 0.0);
        let at = (plane - eye[axis]) / d;
        if (at > best) {
            best = at;
            normal = vec3(0.0);
            normal[axis] = -f32(step[axis]);
        }
    }
    var t = start_t;
    for (var count = 0; count < 1024; count = count + 1) {
        let material = brick_material_at(space, voxel);
        if (material != 0u && !hidden(voxel, seed, share)) {
            return BrickHit(material, t, normal, true);
        }
        if (crossing.x <= crossing.y && crossing.x <= crossing.z) {
            t = crossing.x;
            voxel.x = voxel.x + step.x;
            crossing.x = brick_crossing(eye.x, direction.x, voxel.x);
            normal = vec3(-f32(step.x), 0.0, 0.0);
        } else if (crossing.y <= crossing.z) {
            t = crossing.y;
            voxel.y = voxel.y + step.y;
            crossing.y = brick_crossing(eye.y, direction.y, voxel.y);
            normal = vec3(0.0, -f32(step.y), 0.0);
        } else {
            t = crossing.z;
            voxel.z = voxel.z + step.z;
            crossing.z = brick_crossing(eye.z, direction.z, voxel.z);
            normal = vec3(0.0, 0.0, -f32(step.z));
        }
        if (t > interval.y) {
            break;
        }
    }
    return BrickHit(0u, far, vec3(0.0, 1.0, 0.0), false);
}

fn entered_shade(normal: vec3<f32>) -> f32 {
    if (normal.y > 0.5) { return 1.0; }
    if (normal.y < -0.5) { return 0.45; }
    if (normal.x > 0.5) { return 0.78; }
    if (normal.x < -0.5) { return 0.66; }
    if (normal.z > 0.5) { return 0.86; }
    return 0.58;
}

@fragment
fn fs_march(input: MarchOut) -> MarchFrag {
    if (selects_sprite(input.clip_position.xy, u32(input.expression_tail.y))) {
        discard;
    }
    let model = mat4x4<f32>(input.model_x, input.model_y, input.model_z, input.model_w);
    let level = input.grid.w;
    let unit = f32(1u << level);
    var direction = input.view.xyz;
    if (input.view.w != 0.0) {
        direction = input.local_position - input.view.xyz / input.view.w;
    }
    direction = normalize(direction);
    let reach = length(vec3<f32>(input.grid.xyz) * 8.0 * unit) + 1.0;
    var eye = (input.local_position - direction * reach) / unit;
    if (input.view.w != 0.0) {
        eye = input.view.xyz / input.view.w / unit;
    }
    let space = BrickTraceSpace(
        vec4<f32>(0.0),
        vec4<u32>(input.grid.xyz, 0u),
        vec4<u32>(16u, 0u, 16u, 0u),
        vec4<u32>(input.base.xyz, 0u),
    );
    let hit = march(space, eye, direction, input.base.w, input.share);
    if (!hit.found) {
        discard;
    }
    let local = (eye + direction * hit.t) * unit;
    let world = model * vec4<f32>(local, 1.0);
    let clip = frame.clip_from_world * world;
    if (frame.slab_max_enabled.w > 0.5) {
        let slab = dot(frame.slab_normal_min.xyz, world.xyz);
        if (slab < frame.slab_normal_min.w || slab > frame.slab_max_enabled.x) {
            discard;
        }
    }
    if (frame.bounds_min.w > 0.5 &&
        (any(world.xyz < frame.bounds_min.xyz) || any(world.xyz > frame.bounds_max.xyz))) {
        discard;
    }
    let shade = entered_shade(hit.normal);
    var base = defaults.entries[hit.material].xyz * shade;
    let entry = palette.entries[hit.material];
    if (entry.w > 0.5) {
        base = entry.xyz * shade;
    }
    let lit = base * input.tint.xyz;
    let mark = tissue_mark(local, input.expression, input.expression_tail.x);
    var colour = lit;
    if (all(mark >= vec3<f32>(0.0))) {
        let peak = max(max(lit.x, lit.y), lit.z);
        colour = mix(lit, mark * peak, 0.72);
    }
    if (frame.slab_max_enabled.y > 0.5) {
        let normal = normalize((model * vec4<f32>(hit.normal, 0.0)).xyz);
        colour = colour / max(shade, 0.001) * body_light(world.xyz, normal);
    }
    colour = mix(colour, vec3<f32>(1.0, 0.55, 0.10), input.tint.w * 0.28);
    var out: vec4<f32>;
    if (input.expression_tail.z > 0.5) {
        out = vec4<f32>(pow(max(pbr_neutral(colour), vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)), 1.0);
    } else {
        out = vec4<f32>(srgb(colour), 1.0);
    }
    return MarchFrag(out, clip.z / clip.w);
}
