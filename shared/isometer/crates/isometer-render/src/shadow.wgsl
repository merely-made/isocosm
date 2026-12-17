// What stands between a surface and a light: a walk through the occlusion
// volume, one bit a cell. `shadow_space` and `shadow_cells` are declared
// ahead of this source, after the light block's.

struct ShadowSpace {
    // The volume's low cell, and 1 when there is a volume to walk.
    low: vec4<i32>,
    // x cells a unit of the pass's positions; y the ambient occlusion's weight.
    scale: vec4<f32>,
};

const SHADOW_OFF: u32 = 0u;
// The surface stands in the cell in front of it, which is clear of ground.
const SHADOW_GROUND: u32 = 1u;
// The surface is in the volume itself, so the walk first leaves the cells it
// begins among.
const SHADOW_BODY: u32 = 2u;

// A cell's ground bit and its mover bit. A texel is 8 cells along x by 4
// along y; outside the volume is clear.
fn shadow_bits(cell: vec3<i32>) -> vec2<bool> {
    let texel = vec3<i32>(cell.x >> 3u, cell.y >> 2u, cell.z);
    if (any(texel < vec3<i32>(0)) || any(texel >= vec3<i32>(textureDimensions(shadow_cells)))) {
        return vec2<bool>(false);
    }
    let words = textureLoad(shadow_cells, texel, 0).xy;
    let bit = u32((cell.x & 7) + 8 * (cell.y & 3));
    return ((words >> vec2<u32>(bit)) & vec2<u32>(1u)) != vec2<u32>(0u);
}

fn shadow_crossing(origin: f32, direction: f32, cell: i32) -> f32 {
    if (direction > 1e-6) { return (f32(cell + 1) - origin) / direction; }
    if (direction < -1e-6) { return (f32(cell) - origin) / direction; }
    return 1e30;
}

// 1 where nothing stands within `reach` of `world` along `toward` (unit).
fn shadow_lit(world: vec3<f32>, normal: vec3<f32>, toward: vec3<f32>, reach: f32, surface: u32) -> f32 {
    if (surface == SHADOW_OFF || shadow_space.low.w == 0) {
        return 1.0;
    }
    let lift = select(0.01, 0.25, surface == SHADOW_BODY);
    let start = world * shadow_space.scale.x - vec3<f32>(shadow_space.low.xyz) + normal * lift;
    let far = reach * shadow_space.scale.x;
    let size = vec3<i32>(textureDimensions(shadow_cells)) * vec3<i32>(8, 4, 1);
    let step = select(vec3<i32>(-1), vec3<i32>(1), toward >= vec3<f32>(0.0));
    var cell = vec3<i32>(floor(start));
    var crossing = vec3<f32>(
        shadow_crossing(start.x, toward.x, cell.x),
        shadow_crossing(start.y, toward.y, cell.y),
        shadow_crossing(start.z, toward.z, cell.z),
    );
    var leaving = vec2<bool>(surface == SHADOW_BODY);
    for (var count = 0; count < 1024; count = count + 1) {
        if (any(cell < vec3<i32>(0)) || any(cell >= size)) {
            return 1.0;
        }
        let solid = shadow_bits(cell);
        if (any(solid & !leaving)) {
            return 0.0;
        }
        leaving = leaving & solid;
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

// The sun and every point on a surface, each dark where it casts shadows and
// something stands in its way.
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

fn shadow_any(cell: vec3<i32>) -> f32 {
    return select(0.0, 1.0, any(shadow_bits(cell)));
}

// How open a ground face is, 1 for open: the eight cells around the one in
// front of it, blended between the face's corners. `normal` is an axis.
fn ambient_open(world: vec3<f32>, normal: vec3<f32>, surface: u32) -> f32 {
    if (surface != SHADOW_GROUND || shadow_space.low.w == 0 || shadow_space.scale.y <= 0.0) {
        return 1.0;
    }
    let at = world * shadow_space.scale.x - vec3<f32>(shadow_space.low.xyz) + normal * 0.5;
    let cell = vec3<i32>(floor(at));
    let u = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 1, 0), abs(normal.x) > 0.5);
    let v = select(vec3<i32>(0, 0, 1), vec3<i32>(0, 1, 0), abs(normal.z) > 0.5);
    let within = at - vec3<f32>(cell);
    let f = vec2<f32>(dot(within, vec3<f32>(u)), dot(within, vec3<f32>(v)));
    let left = shadow_any(cell - u);
    let right = shadow_any(cell + u);
    let back = shadow_any(cell - v);
    let front = shadow_any(cell + v);
    let closed = mix(
        mix(left + back + shadow_any(cell - u - v), right + back + shadow_any(cell + u - v), f.x),
        mix(left + front + shadow_any(cell - u + v), right + front + shadow_any(cell + u + v), f.x),
        f.y,
    ) / 3.0;
    return 1.0 - shadow_space.scale.y * closed;
}
