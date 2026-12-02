# Voxel creature lineages: genome, form, learning and renderer

**Status:** 2026-12-02: design brief, asked for by Mark after he found
[procedural-pixel-creatures](https://github.com/idlerunner00/procedural-pixel-creatures)
("this, with voxels, with something like an aggregatable neural learning
capacity (individual->group net), this is what I meant I think for
mesocosm's lineages"). It changes no code. It reads that project's
algorithm, says what the repo already holds, specifies the form genome, the
voxelizer and the pooling reducer, and compares renderers against the shared
device. Its questions were answered on 2026-12-02 as cases 1262 to 1264
(§7); Processes 14 was refined from 1262 the same day. Read at `5a554eb`.

**For:** the engineering foundation of Mesocosm's lineages as bodies that
look and move like procedural-pixel-creatures' and nets that learn as
individuals and pool into their line. It cites the
[doctrine](../../design_docs/doctrine.md) by statement; where they disagree,
the doctrine wins and this brief is corrected.

## 1. The ask, in Mark's words

Mark, 2026-12-02: "ahh holy shit, I can't believe I wasn't going insane
trying to describe this, I thought i'd just imagined it, but this, with
voxels, with something like an aggregatable neural learning capacity
(individual->group net), this is what I meant I think for mesocosm's
lineages. At least this idea! The bigger question for me was the best
technical foundation for it either as an engine, reusing the stack's innate
renderer infrastructure (vello, netrender, wgpu) and/or using a tenant
renderer (like kiss3d or renderling, no?) w/rt the stack".

## 2. The answer

The foundation is the stack as it stands, with no new renderer. Cosmograph
holds an integer form genome on each lineage, isometer-mesh turns it into
content-addressed voxel parts, and bodies draw through seiche's `tenant`
(the reshaped kiss3d, Stack 8) and isometer's sprite bake. The kiss3d
tenant the question names already exists and already shares the host
device; renderling was weighed against it in case 471 and lost.

procedural-pixel-creatures adds an expression layer the repo lacks: typed
genes in four independent seeded streams, bones carrying signed-distance
primitives that soft-union within a group and stay rigid between groups,
linkage-group crossover, and a motor with gait modules. Its group model maps
one to one onto isometer parts. It is reimplemented from its design, not
ported (1263).

The learning half is mostly built. `LineagePolicy` (1051) is an integer net
per lineage; each member expresses it with a seeded perturbation plus its
own learned delta (M3.6), and young inherit a third (1058). The missing
piece is a reducer that pools members' perturbations back into the lineage
net at the boundary, as `lineage::drift` pools body templates. Learned
deltas enter that pool only through a world's culture mechanism (1262).

Three crates change: `cosmograph` (form genome, pooling reducer),
`isometer-mesh` (form grammar v2 voxelizer) and seiche's `tenant` (instanced
draws keyed by `VolumeRef`, glTF from a part tree). The VTT root takes
`tenant` as Mesocosm and Eponym already do.

## 3. What procedural-pixel-creatures does

A Godot 4.5 C# project (MIT) whose `Core/` is engine-free .NET: every stage
is a pure function of genome and seed, and only the motor holds state. Read
from its `docs/ARCHITECTURE.md` and `Core/Genetics`, `Core/Anatomy`,
`Core/Families`, `Core/Rendering`.

| Stage | What it does | Determinism device |
| --- | --- | --- |
| Genome | Family id; a `GeneSchema` of typed genes (float, int, choice, bool; range, default, step, mutation sigma, inheritance mode, linkage group, stream); values; four stream seeds (anatomy, color, pattern, motion); generator version; lineage (origin, generation, parents, provenance per linkage group) | Genes quantized to 6 decimals; seeds derived as SplitMix64 over parent seed XOR FNV-1a-64(label); PCG32 draws |
| Anatomy | A family's `BuildAnatomy` makes a skeleton (bones with roles and rest pose), primitives on bones (ellipsoid, rounded cone, two-sided plate, each with material slot, pattern domain, flags), part groups with a blend radius, stamped features, and a `MotionRig` (legs by pair and side, wings, fins, tail chains) | Only the anatomy stream's seed and genes are read |
| Shape blocks | Legs with rest-pose IK, tails, heads with snout and jaw, ears, horns, wings (membrane, feather, insect, with a designed fold), fins, crests, pincers; gear fitted to the torso cross-section | Registered by id |
| Motion | Fixed 1/60 s motor: drive, facing with hysteresis, soft state weights, behaviours into `PoseParams`, `RigDriver` to bones, spring chains, two-bone IK with foot roll; modules legged (gaits by leg count), flight, swim, serpentine, hop, float | Pose depends only on step count and inputs |
| Raster | CPU per pixel, oblique 30 degree camera: soft union with fillets inside a group, z-buffer between groups, body-anchored patterns, quantized light per material, contact shadows, outlines, into palette indices | Patterns placed by `StableHash.Hash01(seed, x, y, z)`; golden hashes per family |
| Genetics | Mutation: Gaussian per gene, three draws per gene always, so a lock never shifts another gene's draws; stream seeds re-roll at low odds. Crossover: per linkage group take A, B or a blend at t in [0.25, 0.75]; different families refused | Explicit seed combined with the parents' content hashes |

Its topology is fixed per family by hand-written body plans, and crossing
families is refused. Mesocosm's part tree already grows from recipes and
incorporation, so Mesocosm keeps topology and takes the form, pattern,
motion and crossover layers.

## 4. What the repo already holds

| Need | Where it lives | State |
| --- | --- | --- |
| Body geometry | `isometer-core` `BodyDocument`: integer part tree, `PartId`, `VolumeRef`, `half_extent`, `pivot`, `Attachment { parent, offset, yaw }` in quarter turns, `situs`, `shape`, opaque `origin` | Built; no floats (Bodies 2) |
| Lineage beside the body | `cosmograph::lineage::LineageBody`: species, a `Lineal { mass_mg, provenance }` per part | Built |
| Heritable plan | `isometer-core::plan::BodyPlan` and the recipe's `Development` (tagmata, segments, grammar) | Built; topology is grown |
| Part volumes | `isometer-mesh::content::ContentEntry::generate(role, slot, half_extent)`, `VOXEL_GRAMMAR_V1`, 4 roles by 4 slots per pack, 64 cubed voxel cap, palette-indexed `Voxels` | Built; fixed templates per slot |
| Template drift | `lineage::drift` (1208): integer mean of members' draws weighted by count plus offspring, ties toward the value held; grammar partitions skipped | Built for segments and absence odds |
| Lineage net | `directing::policy::LineagePolicy` (1051): i16 drives per need in 64ths, priority, 8 hidden units over 8 inputs (i8), i8 out; `varied(seed, size)` | Built |
| Member learning | `schema::Learned`, `directing::learn` (M3.6; 1053, 1058): deltas on drives and per-act weights, fading by spans, pending-act credit, a third to each child | Built; drives and acts only |
| Boundary for nets | `policy::candidates`: members' varied policies ranked by matter held, one committed | Selection built; pooling not built |
| Live draw | `isometer-render::live_body` (greedy meshes by `VolumeRef`, pose as instance data), `implicit` (rounded box, ellipsoid, capsule), `hybrid` (1161) | Built |
| Lit bodies | seiche `tenant` over the `mark-ik/kiss3d` fork: `HostDevice`, `PaletteMesh` by UV palette (736), `add_gltf`, `play`, `advance`, `LightBlock`, tracer depth pre-pass, caller's encoder | Built; Mesocosm and Eponym hosts |
| Sprites | `isometer-mesh::bake::bake_facing` at the locked angle | Built |
| Chains | `isometer-lens::critter`: follow-the-leader capsule chains, presentation f32 | Probe |
| Compute | `burn` 0.22 on wgpu and CubeCL behind `isometer-lens`'s `resident-ground-receipt` feature | Present, optional |

## 5. Genome, form and voxel bodies

The recipe keeps topology; the form genome on the lineage decides what each
part looks like inside its envelope. Both are integer, so a `VolumeRef`
hashes the same bytes on every peer.

### 5.1 Types

```rust
// cosmograph::lineage::form (MPL-2.0)
pub struct FormGenome {
    pub schema: Key,        // a FormSchema in the world's catalogue
    pub fingerprint: u64,   // schema digest; gene-wise crossing needs equal prints
    pub grammar: u16,       // isometer-mesh FORM_GRAMMAR version
    pub streams: [u64; 4],  // Form, Color, Pattern, Motion
    pub genes: Vec<i32>,    // index-aligned with the schema, fixed point
}
pub struct GeneDef {
    pub key: Key,
    pub linkage: Key,       // inherited whole at crossover and at drift
    pub stream: Stream,
    pub scope: Scope,       // which parts read it
    pub kind: GeneKind,
    pub sigma: u16,         // mutation step, per mille of range
}
pub enum GeneKind {
    Scalar { min: i32, max: i32 }, // 1/4096 units
    Turn,                          // circular, 4096 = one turn
    Count { min: u8, max: u8 },
    Choice(Vec<Key>),
    Flag,
}
pub enum Scope { Body, Role(Role), Tagma(u8), Shape(Key) }

// isometer-mesh::form (MPL-2.0; no wgpu, no floats)
pub const FORM_GRAMMAR_V2: u16 = 2;
pub enum Prim {
    Ellipsoid { c: [i32; 3], r: [i32; 3] },
    Cone { a: [i32; 3], b: [i32; 3], ra: i32, rb: i32 },
    Plate { p: [[i32; 3]; 3], thick: i32 },
}
pub struct FormPart {
    pub prims: Vec<(Prim, u8 /* material */, u8 /* pattern domain */)>,
    pub blend: i32,
}
pub fn express(role: Role, shape: &str, half: [i32; 3], genes: &[(Key, i32)], seed: u64) -> FormPart;
pub fn voxelize(part: &FormPart, half: [i32; 3]) -> Volume;
```

`express` holds the shape blocks, written from procedural-pixel-creatures'
design (1263): snout, jaw, ears, horns, wing membranes, fins, crests and
pincers as functions from scoped genes to primitives, keyed by role and
shape name. `voxelize` evaluates the signed distance at each voxel centre in
fixed point: integer square root for ellipsoid and cone distances, and the
polynomial smooth minimum `min(a, b) - h*h / (4k)` with
`h = max(k - |a - b|, 0)` for fillets. The content address digests grammar
version, role, half-extent, the genes in scope and the form seed, so
relatives whose scoped genes agree share one volume.

### 5.2 procedural-pixel-creatures onto isometer

| procedural-pixel-creatures | Isometer and Cosmograph |
| --- | --- |
| Bone and rest offset | Part `pivot` plus `Attachment.offset`; continuous rest rotation baked into the part's voxels; posing stays presentation f32 |
| Part group (soft union inside) | One part's volume |
| Z-buffer between groups | Separate parts, drawn rigidly |
| Primitive | `Prim` inside the part |
| Material slot | Palette index bank (`MATERIAL_BODY` to `MATERIAL_EDGE`, plus ramps); recolouring is a palette swap |
| Pattern domain and stream | Evaluated at bake and draw from `StableHash(seed, x, y, z)` in body space, never written into the volume, so members share volumes and still differ |
| Feature (eyes, nostrils) | A `Role::Sensor` part's stamped cluster |
| MotionRig | Derived from roles and `legs::chains`, never stored |
| Motion stream | Presentation motor parameters: energy, weight, stiffness, tempo |

Joint invariant: a child's volume covers a ball of radius `j` about its
pivot and the parent covers the same ball at the attachment, `j` read from
the child's thinner half-extent, so a rigid rotation within the rig's limits
never opens a gap.

### 5.3 Accepted revisions

The form genome sits on `schema::Lineage` beside `development` and `policy`,
and changes only by a logged `Command::Form { lineage, genome }`: from
drift, a player's draft (Mesocosm 6), or a cross at hybridization. Members
express the template plus a draw from `drawn`, quantized to the world's
`form.steps` so distinct volumes per lineage revision stay bounded; the
snapshot carries the generated `ContentPack` bytes, as v1 does, so restore
validates old content instead of regenerating it.

Drift extends `lineage::drift` per kind, weighted as there:

- Scalar and Count: the existing integer `mean`, ties toward the value held,
  clamped to range.
- Turn: mean of wrapped offsets from the held value, each in (-2048, 2048],
  added back modulo 4096.
- Choice and Flag: weighted plurality over the whole linkage group's tuple,
  so no member-less combination is reached; ties keep the held tuple.

Lineages with equal fingerprints cross gene-wise by linkage group (A, B or
a blend at a seeded t), recording provenance per group. Unequal schemas
cross only the linkage groups both declare with the same gene keys; the rest
come from the lineage whose `Development` the hybrid keeps.

## 6. Individual to lineage learning

Individual, group and lineage are one integer reducer run at three scopes,
and its result is committed as a logged `Command::Policy`, so replay reads
the weights and never reruns the reducer.

### 6.1 The member's net

A member chooses by `θ_m = θ_L + ε(drawn, size) + δ_m`: the lineage's
weights, a perturbation regenerated from its `drawn` seed (never stored),
and its learned delta (stored, sparse, fading). `Simulation::expressed`
computes this today, with `δ_m` on drives and acts only.

```rust
// cosmograph::directing::pool (MPL-2.0)
pub struct PolicyDelta {
    pub drives: BTreeMap<u32, i32>,
    pub priority: i32,
    pub hidden: BTreeMap<(u8, u8), i32>, // (unit, input)
    pub out: BTreeMap<u8, i32>,
    pub acts: BTreeMap<Key, i32>,
}
pub struct Contribution<'a> {
    pub weight: u64,             // drift's weights: count plus offspring
    pub drawn: Option<u64>,
    pub learned: Option<&'a PolicyDelta>,
}
pub fn pool<'a>(
    base: &LineagePolicy,
    size: i16,
    absorb: [u32; 2],            // share of learned deltas folded in; [0, 1] by default (1262)
    members: impl Iterator<Item = Contribution<'a>>, // in Id order
) -> LineagePolicy;
```

`pool` returns `θ_L + mean_w(ε_m) + absorb · mean_w(δ_m)`, with sums in
i128, drift's `mean` for rounding, and each weight clamped to its i8 or i16
bound. The weighted mean of perturbations is an evolution-strategy step on
the population drift already weighs; the boundary offers the pooled net
beside the member variants `candidates` offers now, and growing each
forward decides.

### 6.2 Determinism

- Members iterate in `BTreeMap<Id, _>` order; perturbations come from
  `Rng::from_seed(drawn)` in `varied`'s fixed order.
- Integer arithmetic only; ties round toward the value held.
- The committed command carries the full weights, so a later change to
  `pool` cannot alter a replayed history.
- A world setting `policy.weighting` picks `Raw` or `Rank`; rank weights
  stop one large cohort from swamping a line.

### 6.3 Scopes

| Scope | When it runs | Input | Output |
| --- | --- | --- | --- |
| Member | Each chosen act settles (`learn_from`) | Served or bettered, pressing needs, the act | `δ_m` |
| Group | A teaching or imitation act runs (Processes 14, 1053) | Band members' `δ_m`, weighted by trust | `δ_B`, which learners add at the act's cost |
| Lineage | The epoch boundary | Members' `ε_m`, and `δ_m` where the world's culture admits it | A pooled `θ_L` candidate |

`absorb` is zero unless a world turns on a culture mechanism (1262): by
default learning changes who prospers and only draws pass on. A nonzero
`absorb` is the named, costed mechanism the founding record requires before
learned technique becomes heritable, and a world setting as Schema 10
requires of new rules.

### 6.4 Hidden units, hybrids, capacity

- In-life learning reaches hidden weights by a reward-modulated Hebbian
  step, `Δw[i][j] = sign(r) · x[j] · h[i] / LIMIT²`, using the inputs and
  activations `hidden_score` computes at choice time, kept in
  `Learned.hidden` and faded like drives.
- Hidden units are interchangeable, so averaging nets from unrelated lines
  mixes unrelated units. Pooling runs only within a line, where every delta
  is relative to one `θ_L`. At a hybrid cross each hidden unit (its input row
  and out weight) is a linkage block taken whole from A or B; drives align
  by the world's need list and cross gene-wise.
- `hidden` is already a `Vec`, so a line's capacity grows at a boundary by a
  unit whose out weight is zero, which leaves every score unchanged;
  `policy.max_hidden` bounds it per world. Widening `INPUTS` to read the
  body (speed, reach, senses) changes the save format under Schema 9 and
  carries a version.
- A player's carried habits are a member's `δ_m` plus its line's ancestry.
  Applied to another line, drives and acts transfer by catalogue key;
  hidden deltas transfer only where `tree::common_ancestor` finds one.

### 6.5 Size, and where burn fits

A line's net is about 100 bytes. Pooling ten thousand members is about a
million integer multiply-adds on one core. Burn and CubeCL stay out of the
authoritative path, because GPU float reductions do not replay bit for bit;
they fit dev-mode analysis of policies.

## 7. Renderers against the shared device

The tenant over the kiss3d fork is the one body renderer that already meets
every seam: the host's device, targets and encoder, the tracer's depth, one
light block.

| Option | Device and targets | Render graph | Voxel bodies | Cost | Standing |
| --- | --- | --- | --- | --- | --- |
| Stack-native: `isometer-render` live body and implicit, `isometer-lens` tracer, netrender composite | Caller's device and pass | Native; the lens is slated to become a netrender task | Greedy meshes by `VolumeRef`; SDF primitives; brick march | Flat-lit unless it grows the tenant's lighting; tracer roster capped at 256 capsules for the WebGL2 uniform budget | Terrain, the implicit option, picking |
| `tenant` over the kiss3d fork | `HostDevice` clones; caller's target and encoder; no internal submits | Transparent target netrender layers over traced colour | `PaletteMesh` by UV palette; glTF with skins and morph clips | Skinning needs five vertex storage buffers, else rest poses; no GPU-driven instancing yet | The body renderer (Stack 8; 471, 606, 735, 736) |
| renderling as a second tenant | Its slab allocator and CubeCL's cannot share buffers: one device, two allocators, a publication copy | Its own depth join, built once (D1) and retired | Meshes in GPU slabs | Patch debt outside the repo, retired at `4d8bd703`; duplicates the tenant | Donor of GPU-driven slab instancing, taken by name with a license row |
| Stock kiss3d | Thread-local `Context`, wants a window | None | Meshes | The reshape exists to remove both | Superseded by the fork |
| vello | Shared device | netrender's 2D | None | n/a | Documents: genome editor, lineage tree, sheets in Cambium views |

### 7.1 Drawing a posed voxel creature

Each rung of Presentation 2 picks a technique by projected size; a quality
preset chooses among them and every threshold is a setting.

| Technique | How | Fidelity | Where it runs |
| --- | --- | --- | --- |
| Rigid parts | One greedy mesh per part volume, pose as per-part instance transforms | Exact: the source's groups are rigid against each other | Near rung, every backend including WebGL2 |
| Skinned body | Part tree exported as glTF (Bodies 2), one mesh, bone weights from part membership with a blend band at joints, clips from the motor | Smoother joints than the source | Near rung where storage buffers exist |
| Implicit surface | `implicit` primitives from the same `FormPart`, snapped to the voxel grid in the shader | Closest to the source's fillets | Examined subjects, capped by the roster |
| Baked sprite | `bake_facing` per facing per pose frame at 15 poses per second | The source's own output | Mid rung, crowds |

The pixel-art finish is the low-resolution target plus `isometer-lens`'s
grade pass (palette quantization, ordered dither) and an outline pass, both
as netrender tasks over the tenant's target. The motor reimplements the
source's `CreatureMotor`, locomotion modules and spring chains as
presentation f32 beside `critter.rs`, reading the rig from roles and
`legs::chains`; the sim's position stays authoritative.

The tenant gains instanced draws keyed by `VolumeRef`, so a herd of one
lineage revision is one draw per part form, and glTF built from a
`BodyDocument`. Neither needs a second renderer.

## 8. Questions, answered 2026-12-02

1. Should learned habits pass into a lineage's net? "Only via culture, per
   world" (1262).
2. Port the source's code or reimplement it from its design? "Reimplement
   from its design" (1263).
3. When do the new terms get names? "Keep the working labels" (1264): form
   genome, `FormPart`, `pool`, `absorb`, `FORM_GRAMMAR_V2`.
4. File this as a dated brief with cases? "File as brief with cases": this
   document.
