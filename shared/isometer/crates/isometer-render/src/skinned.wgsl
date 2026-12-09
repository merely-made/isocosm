// The skinned rung's vertex stage (hunks plan H11). `live_body.wgsl`'s
// `VertexOut` and `fs_main` finish it, so a skinned body takes the same
// tissue marks, light block, slab, sprite hand-off and style as rigid parts.
// `SKIN_JOINTS` is prepended.

struct Bone {
    // Rows of the 3x4 skinning matrix, body space at rest to posed.
    x: vec4<f32>,
    y: vec4<f32>,
    z: vec4<f32>,
    // The joint's part appearance, as rigid parts carry it per instance.
    tint: vec4<f32>,
    expression: vec4<f32>,
    expression_tail: vec4<f32>,
};

struct Skin {
    // World from body space: origin, scale and the body's yaw.
    model: mat4x4<f32>,
    // Sprite coverage, then the style lane.
    lanes: vec4<f32>,
    bones: array<Bone, SKIN_JOINTS>,
};

@group(2) @binding(0)
var<uniform> skin: Skin;

// `material_colour` for every material, for a body with no table entry.
@group(2) @binding(1)
var<uniform> fallback: Palette;

struct SkinIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) palette: u32,
    @location(3) joints: vec4<u32>,
    @location(4) weights: vec4<f32>,
};

fn bone_apply(bone: Bone, p: vec4<f32>) -> vec3<f32> {
    return vec3<f32>(dot(bone.x, p), dot(bone.y, p), dot(bone.z, p));
}

// `geometry::face_shade` at each axis, blended by the normal's squares
// between them.
fn fixed_shade(n: vec3<f32>) -> f32 {
    let q = n * n / max(dot(n, n), 1e-12);
    let x = select(0.66, 0.78, n.x > 0.0);
    let y = select(0.45, 1.0, n.y > 0.0);
    let z = select(0.58, 0.86, n.z > 0.0);
    return q.x * x + q.y * y + q.z * z;
}

@vertex
fn vs_skin(input: SkinIn) -> VertexOut {
    let p = vec4<f32>(input.position, 1.0);
    let n = vec4<f32>(input.normal, 0.0);
    var at = vec3<f32>(0.0);
    var normal = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let bone = skin.bones[input.joints[k]];
        at = at + input.weights[k] * bone_apply(bone, p);
        normal = normal + input.weights[k] * bone_apply(bone, n);
    }
    let own = skin.bones[input.joints.x];
    let world = skin.model * vec4<f32>(at, 1.0);
    let shade = fixed_shade(normal);
    var base = fallback.entries[input.palette].xyz;
    let entry = palette.entries[input.palette];
    if (entry.w > 0.5) {
        base = entry.xyz;
    }
    return VertexOut(
        frame.clip_from_world * world,
        base * shade * own.tint.xyz,
        world.xyz,
        input.position,
        own.expression,
        vec4<f32>(own.expression_tail.x, skin.lanes.x, skin.lanes.y, 0.0),
        own.tint.w,
        u32(skin.lanes.x),
        vec4<f32>(normalize((skin.model * vec4<f32>(normal, 0.0)).xyz), shade),
    );
}
