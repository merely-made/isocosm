fn capsule_distance(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h) - r;
}

fn blend_capsule(distance: f32, next: f32) -> f32 {
    let blend = 0.4;
    let amount = clamp(0.5 + 0.5 * (distance - next) / blend, 0.0, 1.0);
    return mix(distance, next, amount) - blend * amount * (1.0 - amount);
}

fn one_capsule(p: vec3<f32>, index: u32) -> f32 {
    let a = params.critter.pairs[index * 2u];
    let b = params.critter.pairs[index * 2u + 1u];
    return capsule_distance(p, a.xyz, b.xyz, (a.w + b.w) * 0.5);
}

fn critter_distance(p: vec3<f32>) -> f32 {
    let count = u32(params.critter.tint_count.w);
    var distance = one_capsule(p, 0u);
    for (var index = 1u; index < count; index = index + 1u) {
        distance = blend_capsule(distance, one_capsule(p, index));
    }
    return distance;
}

fn eye_distance(p: vec3<f32>) -> f32 {
    let left = length(p - params.critter.eyes[0].xyz) - params.critter.eyes[0].w;
    let right = length(p - params.critter.eyes[1].xyz) - params.critter.eyes[1].w;
    return min(left, right);
}

fn critter_normal(p: vec3<f32>) -> vec3<f32> {
    let epsilon = 0.08;
    return normalize(vec3(
        critter_distance(p + vec3(epsilon, 0.0, 0.0)) - critter_distance(p - vec3(epsilon, 0.0, 0.0)),
        critter_distance(p + vec3(0.0, epsilon, 0.0)) - critter_distance(p - vec3(0.0, epsilon, 0.0)),
        critter_distance(p + vec3(0.0, 0.0, epsilon)) - critter_distance(p - vec3(0.0, 0.0, epsilon)),
    ));
}

fn roster_capsule(member: u32, index: u32, p: vec3<f32>) -> f32 {
    let a = roster.poses[member].pairs[index * 2u];
    let b = roster.poses[member].pairs[index * 2u + 1u];
    return capsule_distance(p, a.xyz, b.xyz, (a.w + b.w) * 0.5);
}

fn roster_distance(member: u32, p: vec3<f32>) -> f32 {
    let count = u32(roster.poses[member].tint_count.w);
    var distance = roster_capsule(member, 0u, p);
    for (var index = 1u; index < count; index = index + 1u) {
        distance = blend_capsule(distance, roster_capsule(member, index, p));
    }
    return distance;
}

fn roster_normal(member: u32, p: vec3<f32>) -> vec3<f32> {
    let e = 0.08;
    return normalize(vec3(
        roster_distance(member, p + vec3(e, 0.0, 0.0)) - roster_distance(member, p - vec3(e, 0.0, 0.0)),
        roster_distance(member, p + vec3(0.0, e, 0.0)) - roster_distance(member, p - vec3(0.0, e, 0.0)),
        roster_distance(member, p + vec3(0.0, 0.0, e)) - roster_distance(member, p - vec3(0.0, 0.0, e)),
    ));
}

fn bounds_span(eye: vec3<f32>, direction: vec3<f32>, bounds: vec4<f32>) -> vec2<f32> {
    let offset = eye - bounds.xyz;
    let projection = dot(offset, direction);
    let radius = dot(offset, offset) - bounds.w * bounds.w;
    if (projection > 0.0 && radius > 0.0) {
        return vec2(1.0, -1.0);
    }
    let discriminant = projection * projection - radius;
    if (discriminant < 0.0) {
        return vec2(1.0, -1.0);
    }
    let root = sqrt(discriminant);
    return vec2(
        max(-projection - root, 0.05),
        min(-projection + root, params.camera.far),
    );
}

fn trace_critter(eye: vec3<f32>, direction: vec3<f32>) -> f32 {
    if (params.critter.tint_count.w < 0.5) {
        return -1.0;
    }
    let span = bounds_span(eye, direction, params.critter.bounds);
    if (span.x > span.y) {
        return -1.0;
    }
    var travel = span.x;
    for (var step = 0; step < 48; step = step + 1) {
        let distance = critter_distance(eye + direction * travel);
        if (distance < 0.02) {
            return travel;
        }
        travel = travel + max(distance, 0.015);
        if (travel > span.y) {
            break;
        }
    }
    return -1.0;
}

struct RosterHit {
    t: f32,
    member: u32,
};

fn trace_roster(eye: vec3<f32>, direction: vec3<f32>) -> RosterHit {
    var best = RosterHit(-1.0, 0u);
    let members = min(roster.count.x, u32(ROSTER_MEMBERS));
    for (var member = 0u; member < members; member = member + 1u) {
        if (roster.poses[member].tint_count.w < 0.5) {
            continue;
        }
        let span = bounds_span(eye, direction, roster.poses[member].bounds);
        if (span.x > span.y) {
            continue;
        }
        if (best.t > 0.0 && span.x > best.t) {
            continue;
        }
        var travel = span.x;
        var found = false;
        for (var step = 0; step < 48; step = step + 1) {
            let distance = roster_distance(member, eye + direction * travel);
            if (distance < 0.02) {
                found = true;
                break;
            }
            travel = travel + max(distance, 0.015);
            if (travel > span.y) {
                break;
            }
        }
        if (found && (best.t < 0.0 || travel < best.t)) {
            best = RosterHit(travel, member);
        }
    }
    return best;
}

fn shade_body(normal: vec3<f32>, tint: vec3<f32>, direction: vec3<f32>) -> vec3<f32> {
    let sun = normalize(vec3(0.4, 0.8, 0.3));
    let light = clamp(dot(normal, sun), 0.0, 1.0);
    let rim = pow(1.0 - clamp(dot(normal, -direction), 0.0, 1.0), 2.0) * 0.35;
    return tint * (0.4 + 0.6 * light) + vec3(rim * 0.6);
}
