// Linear reflectance only. Sample the struck face in the map's frame, never
// the screen or the brick slot. Periods divide the 256-cell palette phase.
fn fleck(ij: vec2<f32>) -> f32 {
    let i = vec2<u32>(vec2<i32>(floor(ij)));
    var n = i.x * 0x8da6b343u ^ i.y * 0xd8163841u;
    n = (n ^ (n >> 16u)) * 0x7feb352du;
    n = (n ^ (n >> 15u)) * 0x846ca68bu;
    return f32(n >> 16u) / 65536.0;
}

// Interpolate between patches rather than assigning a colour to every cube.
fn patch_value(p: vec2<f32>, period: f32) -> f32 {
    let a = floor(p);
    let b = (a + 1.0) % vec2(period);
    let f = smoothstep(vec2(0.0), vec2(1.0), fract(p));
    return mix(mix(fleck(a), fleck(vec2(b.x,a.y)), f.x),
               mix(fleck(vec2(a.x,b.y)), fleck(b), f.x), f.y);
}

fn surface_colour(kind: u32, world: vec3<f32>, normal: vec3<f32>, base: vec3<f32>, pixel: f32) -> vec3<f32> {
    let horizontal = abs(normal.y) > 0.5;
    let side = select(world.xy, world.zy, abs(normal.x) > 0.5);
    let plane = select(side, world.xz, horizontal);
    let uv = plane - 256.0 * floor(plane / 256.0);
    // Quantize the small marks, fade them before their individual pixels alias.
    let p = floor(uv * 4.0) * 0.25;
    let fine = 1.0 - smoothstep(0.09, 0.32, pixel);
    let mid = 1.0 - smoothstep(0.40, 1.6, pixel);
    let grain = fleck(p * 4.0);
    let cell = fleck(p);
    if (kind == 1u || kind == 5u || kind == 7u) {
        let broad = patch_value(p / 16.0, 16.0);
        let clump = patch_value(p / 4.0, 64.0);
        let value = floor((broad * 0.56 + clump * 0.31 + cell * 0.13) * 7.0) / 6.0;
        let tone = mix(vec3(0.62,0.78,0.97), vec3(1.47,1.19,0.79), value);
        var colour = base * mix(vec3(1.0), tone, select(1.0, 0.52, kind == 7u));
        if (kind == 5u) {
            // Cool inside the crown, sunlit tips on its upward faces.
            let tip = max(normal.y, 0.0);
            let light = clamp(0.30 * clump + 0.49 * cell + 0.34 * tip, 0.0, 1.0);
            colour *= mix(vec3(0.36,0.55,0.75), vec3(1.65,1.37,0.82), light);
            colour += vec3(0.28,0.21,0.045) * fine * step(0.77,grain) * light;
        }
        if (kind == 1u && horizontal && clump > 0.53 && grain > 0.952) {
            colour += vec3(0.20,0.14,0.028) * fine;
        }
        return colour * (1.0 + (grain - 0.5) * 0.16 * fine);
    }
    if (kind == 2u) {
        let pool = patch_value(p / 16.0, 16.0);
        let row = floor(p.y * 4.0);
        let streak = fleck(vec2((p.x + 4.0 * fleck(vec2(row, 1.0))) % 256.0 / 2.0, row));
        let ripple = fleck(p * vec2(0.25, 1.0)) - 0.5;
        let deep = mix(vec3(0.60,0.65,0.90), vec3(1.23,1.32,1.09), pool);
        let water = base * deep * (1.0 + 0.24 * ripple * mid);
        let glint = smoothstep(0.90, 1.0, streak) * (0.14 + 0.30 * pool);
        return water + vec3(0.48,0.82,0.93) * glint * fine * select(0.0,1.0,horizontal);
    }
    if (kind == 4u) {
        let row = floor(uv.y);
        let board = fleck(vec2(floor(uv.x / 16.0), row));
        let fibre = fleck(p * vec2(0.25,4.0));
        let seam = 1.0 - smoothstep(0.013, 0.075 + pixel * 0.35, fract(uv.y));
        return base * (0.81 + board * 0.36 + fine * (fibre - 0.5) * 0.23 - seam * 0.46 * mid);
    }
    // Staggered courses. The side and top projections share a vertical datum.
    var scale = vec2(4.0, 2.0);
    if (kind == 8u) { scale = vec2(2.0,1.0); }
    if (kind == 6u) { scale = vec2(2.0,2.0); }
    let row = floor(uv.y / scale.y);
    let bond = vec2((uv.x / scale.x + 0.5 * (row % 2.0)) % (256.0 / scale.x), uv.y / scale.y);
    let block = fleck(bond);
    let edge = min(fract(bond), 1.0 - fract(bond)) * scale;
    let joint = 1.0 - smoothstep(0.018,0.086 + 0.3 * pixel, min(edge.x, edge.y));
    let variation = mix(vec3(0.79,0.84,0.93), vec3(1.24,1.15,1.04), block);
    let patina = 1.0 + (cell - 0.5) * 0.09 * mid + (grain - 0.5) * 0.12 * fine;
    return base * variation * (patina - joint * mid * 0.38);
}
