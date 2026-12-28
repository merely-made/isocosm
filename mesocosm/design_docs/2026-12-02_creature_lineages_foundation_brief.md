# Voxel creature lineages: genome, form, learning and renderer

**Status:** 2026-12-27: `FORM_GRAMMAR_V2` (`isometer_core::form` and `isometer_mesh::form`), body-space seeded pattern streams (`DOMAIN_CORE..DOMAIN_TRIM`), and articulated multi-part micro-voxel bodies are wired into `isometer::skin` and `isometer-render` (`LiveBodyRenderer` march, greedy mesh and native skinned pass) across Mesocosm and Isocosm (case 1468); Seiche's `tenant` holds plain `Camera`, `HostDevice` and `LightBlock` types only (cases 1313, 1314). Earlier history: 2026-12-02 design brief, asked for by Mark after he found
[procedural-pixel-creatures](https://github.com/idlerunner00/procedural-pixel-creatures)
("this, with voxels, with something like an aggregatable neural learning
capacity (individual->group net), this is what I meant I think for
mesocosm's lineages"). It changes no code. It reads that project's
algorithm, says what the repo already holds, specifies the form genome, the
voxelizer and the pooling reducer, and compares renderers against the shared
device. Its questions were answered on 2026-12-02 as cases 1262 to 1264
(§8); Processes 14 was refined from 1262 the same day. Read at `5a554eb`.
Corrected the same day against a full read of the source's `Core/` and of
the repo's `lineage::drift`, `isometer-core::legs` and
`isometer-render::implicit`: §9 lists what changed and what that leaves open.
§10, added 2026-12-04, sets typed parts and a derived skeleton beside it,
with Mark's answers as cases 1296 and 1297. §11 holds his answers of the
same day to the review's open choices, cases 1298 to 1304.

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
holds an integer form genome on each lineage, `isometer-core::form` and
`isometer-mesh` turn it into content-addressed voxel parts, and bodies draw
through `isometer-render`'s shared `LiveBodyRenderer` (hierarchical voxel
march, greedy meshes, native skinned pass, and `.glb` export; Stack 8, cases
1179, 1305, 1313, 1468) and `isometer`'s sprite bake. Seiche's `tenant`
supplies the shared plain `HostDevice`, `Camera` and `LightBlock` types
after the `kiss3d` fork's retirement in case 1313.

procedural-pixel-creatures adds an expression layer the repo lacks: typed
genes in four independent seeded streams, bones carrying primitives that
fillet together within a group and stay distinct between groups,
linkage-group crossover, and a motor with gait modules. Its bones map onto
isometer parts, and its groups onto sets of parts that share a blend (§5.2).
It is reimplemented from its design, not ported (1263).

The learning half is mostly built. `LineagePolicy` (1051) is an integer net
per lineage; each member expresses it with a seeded perturbation plus its
own learned delta (M3.6), and young inherit a third (1058). The reducer that
pools members' perturbations back into the lineage net exists as well:
`lineage::drift::policy` (1208), committed as `Command::Policy` where a
world's `directing.drift` rule is on. As of December 13 the reducer carries
fractional changes and admits fresh learning once through culture (1340).
Separate branch baselines, rank weighting and band scope remain open (§6).

Four crates hold the runtime pipeline: `cosmograph` (form genome, the
reducer's extensions), `isometer-core` (`FORM_GRAMMAR_V2` shape blocks and
gait rows in `legs`), `isometer-mesh` (`voxelize`, articulated figures and
sprite bakes) and `isometer-render` (`LiveBodyRenderer` march with body-space
pattern domains, greedy meshes and native skinned pass, reading `tenant`'s
`LightBlock`).

## 3. What procedural-pixel-creatures does

A Godot 4.5 C# project (MIT) whose `Core/` is engine-free .NET: every stage
is designed as a pure function of genome and seed, and only the motor holds
state. Read from its `docs/ARCHITECTURE.md` and all of `Core/`. Its code
departs from that document in three ways that matter here:

- It has no 3D distance field. `Rendering/CreatureRenderer.cs` projects each
  primitive to a 2D distance in view space; within a group each primitive
  adds `0.5 - sd / (2k)`, clamped to (0, 1], and a pixel is the group's
  where the sum reaches 0.5. `DMath.SMin`, the polynomial smooth minimum, is
  never called.
- A part group is a blend class across many bones, and a primitive can span
  two or three bones. The quadruped's `body` group holds pelvis, spine,
  chest, neck, head and tail; each leg is one group across four bones.
- Its Core calls `System.Math` transcendentals in twelve places against its
  own rule (`Motion/SpringChain.cs`, `Motion/SerpentineLocomotion.cs`,
  `Families/AmorphousFamily.cs`, `Shapes/Gear.cs`, `Palettes/SurfaceSpec.cs`),
  and its goldens were generated on one platform, so the determinism it
  shows is same-machine.

| Stage | What it does | Determinism device |
| --- | --- | --- |
| Genome | Family id; a `GeneSchema` of typed genes (float, int, choice, bool; range, default, step, mutation sigma, inheritance mode, linkage group, stream); values; four stream seeds (anatomy, color, pattern, motion); generator version; lineage (origin, generation, parents, provenance per linkage group) | Genes quantized to 6 decimals; seeds derived as SplitMix64 over parent seed XOR FNV-1a-64(label); PCG32 draws |
| Anatomy | A family's `BuildAnatomy` makes a skeleton (bones with roles and rest pose), primitives on bones (ellipsoid on one bone, rounded cone across two, two-sided plate across three, each with material slot, pattern domain, flags), part groups with a blend radius, stamped features, and a `MotionRig` (legs by pair and side, wings, fins, tail chains) | Only the anatomy stream's seed and genes are read |
| Shape blocks | Legs with rest-pose IK, tails, heads with snout and jaw, ears, horns, wings (membrane, feather, insect, with a designed fold), fins, crests, pincers; gear fitted to the torso cross-section | Registered by id |
| Motion | Fixed 1/60 s motor: drive, facing with hysteresis, soft state weights, behaviours into `PoseParams`, `RigDriver` to bones, spring chains, two-bone IK with foot roll; modules legged (gaits by leg count), flight, swim, serpentine, hop, float | Pose depends only on step count and inputs |
| Raster | CPU per pixel, oblique 30 degree camera: an additive screen-space fillet inside a group, z-buffer between groups, body-anchored patterns, quantized light per material, contact shadows, outlines, into palette indices | Patterns placed by `StableHash.Hash01(seed, x, y, z)`; golden hashes per family |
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
| Part volumes | `isometer-core::form` (`FORM_GRAMMAR_V2`, 16 shape blocks, material slots `240..=245`, pattern domains `0..=2`) + `isometer-mesh::form::voxelize`, with `VOXEL_GRAMMAR_V1` retained only for legacy v1 snapshots | Built and wired in `isometer::skin` and `isometer-mesh::figure` (case 1468) |
| Template drift | `lineage::drift` (1208): integer mean of members' draws weighted by count plus offspring, ties toward the value held; grammar partitions skipped | Built for segments, absence odds and the policy; off unless `directing.drift` |
| Lineage net | `directing::policy::LineagePolicy` (1051): i16 drives per need in 64ths, priority, 8 hidden units over 8 inputs (i8), i8 out; `varied(seed, size)` | Built |
| Member learning | `schema::Learned`, `directing::learn` (M3.6; 1053, 1058): deltas on drives and per-act weights, fading by spans, pending-act credit, a third to each child | Built; drives and acts only |
| Boundary for nets | `policy::candidates`: members' varied policies ranked by matter held, one committed. `lineage::drift::policy`: each weight moved to the weighted mean of members' `varied` nets, committed by `drift::commands` before candidates are gathered | Draw pooling, fresh practice and fractional carry built; branch-local pools and rank weights pending |
| Leg planning | `isometer-core::legs`: fixed-point chains (`UNIT = 1024`), an integer two-bone solve, serial `Stride` stages, support hull and `balance`. `isometer-render::implicit::gait` draws what it admits and states that presentation must not plan another gait | Built; one foot per stage |
| Live draw | `isometer-render::live_body` (hierarchical brick/occupancy march with body-space pattern domains, greedy meshes by `VolumeRef`, native 4-joint `skinned` pass), `implicit` (rounded box, ellipsoid, capsule), `hybrid` (1161) | Built; principal 3D body pass across Isocosm, Mesocosm and Eponym |
| Lit bodies | `seiche::tenant` plain render data (`HostDevice`, `Camera`, `LightBlock` + `LIGHT_BLOCK_WGSL`) consumed by `isometer-lens` and `isometer-render` (`kiss3d` fork retired in case 1313) | Built across Isocosm, Mesocosm and Eponym |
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
shape name. `voxelize` decides each voxel centre in fixed point, with an
integer square root for ellipsoid and cone distances. The source gives no 3D
field to follow (§3), so the union rule is this grammar's own, and it is
additive (1299), the source's 2D rule lifted to 3D: each primitive at
distance `d` adds `clamp(k - d, 0, 2k)` and a voxel is solid where the sum
reaches `k`. A sum commutes, so a volume's bytes do not depend on primitive
order. A lone primitive is solid exactly where `d <= 0`. Three meeting
primitives swell by up to `2k/3`. Sums run inside a blend set; between sets
the union is hard. The polynomial smooth minimum was the alternative; chained
over more than two primitives it depends on their order.

No voxel or implicit-surface standard prescribes a blend (1299). The
voxelization literature adds a floor on thin parts: a primitive whose every
radius is at least half a voxel's diagonal fills each voxel its axis touches
and stays 6-connected, as `content::connected` demands. `express` clamps to it.

The content address digests grammar version, role, half-extent, the genes in
scope and the form seed, so relatives whose scoped genes agree share one
volume.

**As built, 2026-12-10 (hunks D8).** Mark chose to build the grammar with
the hunks work, so a severed part fills from its lineage's own form. It
differs from the sketch above in these places:

- The grammar is `isometer_core::form`, under the sim and the mesh both,
  because a severed part's content is hashed into state and Cosmograph does
  not depend on `isometer-mesh`. `isometer_mesh::form` re-exports it and
  holds `voxelize(part, half) -> Volume`. The material slots 240 to 245 are
  defined once, in the core.
- `Prim` is `isometer_core::hunk::Prim`, in `i64` at 1/65 536 of a voxel
  (the hunk fill's unit), and `FormPart::blend` is in the same unit. Genes
  stay `i32` at 1/4096.
- `express` takes `genes: &[(String, i32)]` and reads the last of a
  repeated key, so a caller lists the widest scope first. Sixteen blocks
  answer by name: the four roles' (lump, rod, sheet, point), branch, joint,
  tube and shell, and snout, jaw, ear, horn, wing, fin, crest and pincer.
  Each block's doc lists its genes with defaults and clamps.
- The fill is `form::solid`, with `form::content` for the sim's materials.
  It keeps the largest 6-connected component, and a voxel takes the slot
  and pattern domain of a primitive it lies inside, trim over feature over
  bulk, which is how a nose, a tooth or a rib is stamped.
- The joint ball sits at the part's centre, which is every Cosmograph
  part's pivot. The tube and the shell leave it out: their hollow is what
  their name declares (ruling 494). The parent's half of the invariant, the
  same ball at the attachment, is not built.
- `FormGenome` carries `levels` by linkage group and a half `steps` per
  gene (§11.2), and the world's catalogue is `WorldTraits::forms`
  (`schemas`, `shapes`). `Command::Form` admits a genome against it.
- Not built: drift and crossing of form genes (§5.3), morph odds on choice
  and flag groups (§11.2), the shape cache, and the presentation rungs.

### 5.2 procedural-pixel-creatures onto isometer

| procedural-pixel-creatures | Isometer and Cosmograph |
| --- | --- |
| Bone and rest offset | Part `pivot` plus `Attachment.offset`; continuous rest rotation baked into the part's voxels; posing stays presentation f32 |
| Part group (a blend class across many bones) | A set of parts that share one blend, declared on the form genome and read by the implicit rung and the skin |
| Z-buffer between groups | A hard minimum between blend sets |
| Primitive on one bone | `Prim` inside that part |
| Rounded cone across two bones | The child part's own segment, from its pivot to its child's pivot |
| Plate across three bones (membranes, fins, webbing) | No rigid part: generated per pose, as a presentation primitive at the live rung and voxelized per baked frame at the sprite rung |
| Material slot | Palette index bank (`MATERIAL_BODY` to `MATERIAL_EDGE`, plus ramps); recolouring is a palette swap |
| Pattern domain and stream | Evaluated at bake and draw from `StableHash(seed, x, y, z)` in body space, never written into the volume, so members share volumes and still differ |
| Feature (eyes, nostrils) | A `Role::Sensor` part's stamped cluster |
| MotionRig | Derived from roles and `legs::chains`, never stored |
| Motion stream | Gait rows read by `isometer-core::legs`, and presentation parameters: energy, weight, stiffness, tempo |

Joint invariant: a child's volume covers a ball of radius `j` about its
pivot and the parent covers the same ball at the attachment, `j` read from
the child's thinner half-extent, so a rigid rotation within the rig's limits
never opens a gap. Inside a blend set this leaves a crease where the source
shows a fillet, because the source re-evaluates its fillet every frame. The
fillet across a moving joint belongs to the implicit rung or the skin
(§7.1). A volume bakes none of its neighbour's primitives (1298), so its
address stays local to its part.

### 5.3 Accepted revisions

The form genome sits on `schema::Lineage` beside `development` and `policy`,
and changes only by a logged `Command::Form { lineage, genome }`: from
drift, a player's draft (Mesocosm 6), or a cross at hybridization. Members
express the template plus a draw from `drawn`, bounded by the lineage's
budget (1304; §11.2). The snapshot carries the generated `ContentPack` bytes, as v1
does, so restore validates old content instead of regenerating it.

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
and its learned delta (stored, sparse, fading). This is the fixed-structure
case. `Simulation::expressed` reads the applicable branch or lineage
and adds learned drive changes. `consider` separately adds learned act
bonuses. With personal structural growth (§6.4), resolve the supported
units and connections before applying deltas to matching origins. The
illustrative indices below are local to one compiled arrangement.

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
the population drift already weighs. `lineage::drift::policy` is `pool` at
`absorb = 0` and is built: it pools `varied(drawn, size)` over drives,
priority, hidden and out. `pool` generalises it with the learned term.

Case 1292 keeps the order in `boundary::adapt_since_using`. For an unplayed
lineage with drift enabled, the surviving population and its offspring set
the new baseline. The boundary commits it before gathering candidates.
Forward scoring compares staying with subsequent revisions from that same
baseline. A world's culture mechanism still governs the learned term (1262).

`mean` rounds to nearest, so shifts below half a unit drop at each boundary.
The lineage carries what is dropped (1301): `LineagePolicy` gains a
`residue` per weight, in `1/R` of a step. At a boundary
`q = mean(R * sum + residue * total, total)` is the pooled value in `1/R`
steps; the weight takes `q` rounded to a whole step and the residue keeps
the rest. A weight clamped at its bound clears its residue. Scoring reads
weights only, `Command::Policy` carries both, and a save without residues
loads them empty (Schema 9).

**2026-12-13, case 1340.** In the learned term above, count only fresh
settled practice since the last accepted absorption. Keep personal learning
after credit. A surviving response, a copy received at birth or the same
preview repeated cannot earn another contribution. See
[B3](../../design_docs/2026-12-13_biological_continuity_plan.md#b3-what-an-epoch-can-learn).

**2026-12-13, cases 1353, 1354 and 1357 (design).** In a branched
lineage resolve the inherited policy and pool evidence by descent before
normalizing. The fraction left over and the practice already credited
belong to that same branch. A group learning by contact is a different
set from a branch learning by descent. Deliberate shared behavior edits
reach only unspecialized inherited weights. Evaluate a branch's stay and
change options within that branch, shared edits across the lineage
(1359, 1365). See
[B5](../../design_docs/2026-12-13_biological_continuity_plan.md#b5-a-shared-recipe-with-independent-branches).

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
| Social contact | A member participates, observes, studies a record or takes a lesson (Processes 14) | What reaches this learner and what it can use, at the actual cost | The learner's own adjustment. Across lineages use L4. Complementary responses can sustain a practice without pooling (L6) |
| Lineage or ecological branch | The epoch boundary | Its members' `ε_m` and fresh practice where culture admits it | Its own pooled baseline (1292, 1340, 1354) |

`absorb` is zero unless a world enables that mechanism (1262). By
default only draws enter the pooled baseline. The separate birth
share (1058) and [learning through participation](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l6-how-a-group-keeps-a-practice)
do not depend on absorption. A nonzero share admits eligible new
learning once, under the world's rules (Schema 10). It does not
install a group's repertoire in its offspring.

### 6.4 Hidden units, hybrids, capacity

**Scope, 2026-12-28.** The boundary rule below governs the inherited
design. [Adaptive policies L](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l-adaptive-policies)
also permits paid additions and retirements during life. Distinguish an
inherited unit mark from a developed copy and a personal addition. The
fields and learning rule below are proposals, not the current save schema.
A common ancestor alone cannot align two unrelated units.

- In-life learning reaches hidden weights by a reward-modulated Hebbian
  step, `Δw[i][j] = sign(r) · x[j] · h[i] / LIMIT²`, using the inputs and
  activations `hidden_score` computes at choice time, kept in
  `Learned.hidden` and faded like drives.
- Hidden units are interchangeable, so averaging nets from unrelated lines
  mixes unrelated units. Pooling runs only within a line, where every delta
  is relative to one `θ_L`. Each unit carries a mark from the boundary that
  added it (1302): `LineagePolicy.marks`, index-aligned with `hidden`, drawn
  from the root lineage, the tick and the index, with the founding units
  marked at genesis. At a hybrid cross, units whose mark both parents hold
  are averaged weight by weight with drift's `mean`; a unit one parent
  holds, or an unmarked one from an older save, is a linkage block taken
  whole from A or B. Drives align by the world's need list and cross
  gene-wise.
- `hidden` is already a `Vec`, so a line's capacity grows at a boundary by a
  unit whose out weight is zero, which leaves every score unchanged;
  `policy.max_hidden` bounds it per world. Widening `INPUTS` to read the
  body (speed, reach, senses) changes the save format under Schema 9 and
  carries a version.
- A player's carried habits are a member's `δ_m` plus its line's ancestry.
  Distinguish porting a design from a lesson in the world. Within a
  lineage, match drives and acts by compatible catalogue key and hidden
  deltas by shared origin. Between lineages, teaching can convey a
  reproducible construction pattern, not the teacher's weights (L4).
  A matching label is not evidence of compatible support.

### 6.5 Size, and where burn fits

A line's net is about 100 bytes. Pooling ten thousand members is about a
million integer multiply-adds on one core. Burn and CubeCL stay out of the
authoritative path, because GPU float reductions do not replay bit for bit;
they fit dev-mode analysis of policies.

## 7. Renderers against the shared device

**Corrected 2026-12-06 (cases 1179, 1313).** This section was written as
though bodies drew through `tenant`. Since case 1179 (2026-11-08) voxel
bodies draw in isometer's shared body pass, and the kiss3d fork drew only
Eponym's room and body. Case 1313 retires the fork, and `tenant` keeps
only plain device, light and camera types (case 1314): the
stack-native row below is the body renderer, the skinned rung of §7.1 is a
native pass in `isometer-render`, and glTF is written by an exporter for
animation and interchange. Wherever this brief says the tenant gains or
runs something (§2, §3, §7.1, §11), read isometer's shared body pass. The
destructible volumes brief
(`design_docs/2026-12-06_destructible_volumes_brief.md`, §10) holds the
pass.

As first written: the tenant over the kiss3d fork is the one body renderer
that already meets every seam: the host's device, targets and encoder, the
tracer's depth, one light block.

| Option | Device and targets | Render graph | Voxel bodies | Cost | Standing |
| --- | --- | --- | --- | --- | --- |
| Stack-native: `isometer-render` live body and implicit, `isometer-lens` tracer, netrender composite | Caller's device and pass | Native; the lens is slated to become a netrender task | Greedy meshes by `VolumeRef`; SDF primitives; brick march | Flat-lit unless it grows the tenant's lighting; tracer roster capped at 256 capsules for the WebGL2 uniform budget | Terrain, the implicit option, picking |
| `tenant` over the kiss3d fork | `HostDevice` clones; caller's target and encoder; no internal submits | Transparent target netrender layers over traced colour | `PaletteMesh` by UV palette; glTF with skins and morph clips | Skinning needs five vertex storage buffers, else rest poses; no GPU-driven instancing yet | Retired by case 1313; it drew Eponym's room only |
| renderling as a second tenant | Its slab allocator and CubeCL's cannot share buffers: one device, two allocators, a publication copy | Its own depth join, built once (D1) and retired | Meshes in GPU slabs | Patch debt outside the repo, retired at `4d8bd703`; duplicates the tenant | Donor of GPU-driven slab instancing, taken by name with a license row |
| Stock kiss3d | Thread-local `Context`, wants a window | None | Meshes | The reshape exists to remove both | Superseded by the fork |
| vello | Shared device | netrender's 2D | None | n/a | Documents: genome editor, lineage tree, sheets in Cambium views |

### 7.1 Drawing a posed voxel creature

Each rung of Presentation 2 picks a technique by projected size; a quality
preset chooses among them and every threshold is a setting.

| Technique | How | Fidelity | Where it runs |
| --- | --- | --- | --- |
| Rigid parts | One greedy mesh per part volume, pose as per-part instance transforms | Exact between blend sets; a crease at each joint inside one, where the source fillets | Near rung, every backend including WebGL2 |
| Skinned body | One mesh from the part tree drawn by a native pass in `isometer-render` (case 1313): bone weights from part membership with a blend band at joints, a per-body bone matrix buffer, clips from the motor; the same buffers export as glTF (Bodies 2) | Smooth joints inside a blend set, near the source | Near rung |
| Implicit surface | `implicit` primitives from the same `FormPart`, snapped to the voxel grid in the shader; a blend-set id per primitive, since `implicit::Surface` holds one blend for all | The source's fillets at every pose | Examined subjects, capped by the roster |
| Baked sprite | `bake_facing` per facing per pose frame at 15 poses per second | The source's own output | Mid rung, crowds |

The pixel-art finish is the low-resolution target plus `isometer-lens`'s
grade pass (palette quantization, ordered dither) and an outline pass, both
as netrender tasks over the tenant's target. For motion, [W4](../../design_docs/2026-12-28_final_shape_plan.md)
supersedes the earlier division here. The sim admits the stand. The shared
motor runs developed coordination and solves the feet with `legs`. Gait
tables supply starting duty and phase. A propulsive wave is control;
a decorative trail is secondary motion. Presentation cannot move a
planted sole or the root.
Idle channels are allowed, behind a setting (1300; §11.1).

The shared body pass already draws instances keyed by `VolumeRef` (case
1179), so a herd of one lineage revision is one draw per part form. It
gains the skinned pass and a glTF exporter built from a `BodyDocument`
(case 1313). Neither needs a second renderer.

## 8. Questions, answered 2026-12-02

1. Should learned habits pass into a lineage's net? "Only via culture, per
   world" (1262).
2. Port the source's code or reimplement it from its design? "Reimplement
   from its design" (1263).
3. When do the new terms get names? "Keep the working labels" (1264): form
   genome, `FormPart`, `pool`, `absorb`, `FORM_GRAMMAR_V2`.
4. File this as a dated brief with cases? "File as brief with cases": this
   document.

## 9. Corrections, 2026-12-02

Mark, on the review of the source's code: "Correct it". Each correction is a
fact read from code; none is a new ruling, and cases 1262 to 1264 stand.

| Was | Is | Read from |
| --- | --- | --- |
| The source's bones carry signed-distance primitives that soft-union | The source has no 3D field; its fillet is an additive 2D screen-space sum, and its smooth minimum is dead code (§3, §5.1) | `Rendering/CreatureRenderer.cs`, `Math/DMath.cs` |
| A group maps one to one onto an isometer part | A bone maps onto a part; a group is a set of parts that share a blend; plates across three bones have no rigid part (§5.2) | `Families/QuadrupedFamily.cs`, `Shapes/Limbs.cs`, `Anatomy/AnatomyModel.cs` |
| Rigid parts match the source exactly | Exact between blend sets, creased at joints inside one (§7.1) | the same |
| Pooling members into the lineage net is not built | `lineage::drift::policy` pools members' draws and `drift::commands` commits it under `directing.drift`; it is `pool` at `absorb = 0` (§2, §4, §6.1) | `shared/cosmograph/src/lineage/drift.rs`, `drift_tests.rs`, `lineage/boundary.rs`, `rules/directing.rs` |
| The motor is reimplemented as presentation f32 | The shared W4 motor uses `legs`; presentation follows, Cosmograph admits (§7.1) | `isometer-core/src/legs/stride.rs`, `isometer-render/src/implicit/gait.rs` |
| Every stage of the source is a pure function | By design; its Core breaks the rule in twelve places and its goldens are same-machine (§3) | the files named in §3 |

Ecology 1 now records the built success-weighted average. Case 1292 settles
the order of behavioral drift and forward scoring (§6.1).

The corrections left six choices open, and §11 answers five. One remains:
concurrent swings (`Stride` stages hold one foot each; a stage holding a set
of swings is a format change).

## 10. Typed parts and a derived skeleton

Mark, 2026-12-02: "I suppose the alternative to skeleton is inverse
kinematics and describing body part types with math, then summing the parts
in some balanceable equation in which only some parts can connect to each
other."

Inverse kinematics needs a joint chain in either model, so the difference is
whether the chain is authored or read out of the connected parts. The source
authors it per family. The repo already reads it out:

| Question | The repo today | Gap |
| --- | --- | --- |
| Where the joint chain comes from | No bone type. Parts join by `Attachment { parent, offset, yaw }`, and `legs::chains` reads hip, knee and ankle out of the tree | One convention: terminal foot, upright shin, lateral thigh, all `Role::Limb` |
| Where a part goes | `BodyPlan.preferences` (a `Facing` per `Role`), `tolerance`, `Symmetry`; the recipe's `Tagma { socket, anchor, facing, chain }` | A socket is a facing on a box, with no position or type of its own |
| What may join what | `classify` reads a role from half-extents; `Affinity::verdict` returns `Native`, `Adapter` or `Refused` by lineage domain; a kingdom bounds operators and parts | Compatibility follows whose part it was, never what kind of part it is |
| Balance | `BodyDocument::centre_of_mass`; `embodiment::support` tests that centre against the bearing polygon; `legs::support::balance` | Tested when standing and stepping, never when a part joins a body |
| Part shape as math | `express(role, shape, half, genes) -> FormPart` (§5.1) | None |

### 10.1 Types

Illustrative, not compile-ready. Socket class and fit are names by 1303.

```rust
// isometer-core::body
pub struct Socket {
    pub at: [i32; 3],     // on the part's envelope, in its voxel space
    pub facing: Facing,
    pub class: Option<u8>, // None: read from shape (1296)
    pub joint: Joint,
}
pub enum Joint {
    Fixed,
    Hinge { axis: u8, min: i16, max: i16 }, // 1/4096 of a turn
    Ball { cone: i16, twist: i16 },
}
// Attachment gains `socket: Option<u8>`; None keeps today's convention.
```

`Joint` is Bodies 16's axis and angle range, drawn per lineage (1088). The
rest pose stays in quarter turns; a joint's range bounds posed motion in
`legs` and in presentation and never changes `Attachment.yaw`.

### 10.2 What may join

A part joins a parent at a socket when the socket is free, the child's
rotated box clears every other part outside the joint ball
(`graft/placement.rs` computes those boxes), the kingdom admits the kind
(Bodies 1), `Affinity::verdict` by domain does not refuse it, and the socket
fits the plug. The fit is read from shape (1296): the plug's cross-section
lies inside the socket's face on both face axes. A hand-made part may
declare a class, which overrides that reading for its socket. Growth rules
(`Rule::Branch`, `Tagma.socket`) then choose among admitted sockets, in the
order `BodyPlan::candidates(role)` gives.

### 10.3 The balance equation

The budget half is built: `Rule::Allocate { total }` and `Partition` share a
reserve, and the ledger makes mass add up. The mechanical half is integer
and divides nothing:

- `M = sum(m_i)` and `C = sum(m_i * c_i)` in i128, `c_i` each part's rest
  pivot in `legs::UNIT`, `m_i` from the ledger (`LineageBody::mass_mg`).
  `embodiment::support::centre_local` weighs by box volume today.
- `H = hull(rest soles)` over the feet of the derived chains; a body with no
  chain bears on the footprint of its lowest parts.
- The body is balanced where `C` lies inside `H` scaled by `M`, by at least
  `margin * M`. The same test against each stage's stance hull says which
  gait rows a body can hold.
- A leg's share of `M`, by lever arm along the body axis, is held against a
  strength proportional to its cross-section, so large bodies need thick
  legs.

By default the result is a reading: it bears on speed and on the rows a
body can hold, and the world selects on it. A world's rules may make it a
refusal in `Simulation::revisable` instead (1297).

### 10.4 With drift and the leg planner

- The mean of two balanced bodies can be unbalanced, as the mean of two
  legal allocations can be illegal. Under the default reading drift needs no
  guard. Under refusal, `drift::development` returns `None` through
  `revisable`, as it does for any illegal result.
- A socket choice is categorical and drifts by plurality over its linkage
  group, never by a mean.
- `legs::chains` generalises to a rule: a chain is a maximal path through
  joints that are not `Fixed`, ending at a leaf, and its kind is read from
  where it ends at rest. Only contact-bearing chains need the fixed-point
  solve; tails, necks and tentacles stay presentation chains.
- A severed leg (Bodies 12) changes `H`, so the rows a body can hold are
  read again.

Open: the rule that derives chains beyond the leg convention, and where a
generated part's sockets sit (v1's `attachment_skeleton` uses face centres).

## 11. Answers, 2026-12-04

Mark answered the review's open choices by number. The review stays a doc
and this brief carries its findings ("9. a").

| Choice | Answer | Case |
| --- | --- | --- |
| Fillets at joints inside a blend set | "a": the joint ball alone (§5.2) | 1298 |
| Union rule in `voxelize` | "a, unless, looking beyond ppc, there's a clear set of voxel standards we should be looking at": additive; none found (§5.1) | 1299 |
| Idle motion | "a, i suppose. presentation channels.": allowed, behind a setting (§11.1) | 1300 |
| The remainder `mean` drops | "a": a residue per weight (§6.1) | 1301 |
| Hybrid nets | "b": unit marks (§6.4) | 1302 |
| Names | "a unless they are no longer descriptive": blend set, gait row, unit mark, residue, socket class, fit and joint ball are names; "form variant" is dropped (1304) | 1303 |
| Member form variation | "Budget of levels per gene group" (§11.2) | 1304 |

### 11.1 Idle channels

Mark asked whether idle animation is customizable, or made outside and
imported. Prior art does both, on fixed rigs: Minecraft's packs key
expression-valued channels (Molang) to named bones and ignore missing ones,
and Live2D's breath is a sine on a standard parameter that authored motions
also write. A grown body has no fixed bone names, so a channel names a kind
of part. Placeholders:

```rust
// isometer-render::implicit, presentation f32
pub struct IdleChannel {
    pub target: Target, // Role(Role) | Tagma(Key) | Chain(ChainKind)
    pub axis: Axis,     // Pitch | Yaw | Roll | Swell
    pub wave: Wave,     // Sine | Triangle | Table(Vec<i16>)
    pub period_ms: u32,
    pub peak: i16,      // 1/4096 turn; for Swell, 1/4096 of the half-extent
    pub offset: i16,
    pub phase: Phase,   // Fixed(u16) | AlongChain(u16) | Member
    pub weight: Weight, // Always | Resting | Alert | Moving
}
```

Three sources, each overriding the one before: built-in defaults by role; a
content pack's or a world's `idle` table; the lineage's motion stream, whose
genes scale period and peak inside the pack's bounds and drift like any
gene. `Phase::Member` reads `draw(drawn, "idle", ..)`, so a herd does not
breathe in step. A channel whose target a body lacks is skipped. Channels
apply after `legs` has planted the feet: a contact chain is solved again
with its soles held, the root never moves, and each turn is clamped to its
`Joint` range (§10.1). The sim never reads a channel. `presentation.idle` is
`on`, `reduced` or `off`. Imported clips serve hand-made bodies: the
tenant's `add_gltf` and `play` run one on a fixed skeleton. A grown body
needs retargeting by role, not designed here.

### 11.2 Member form variation

Mark: "b is more interesting but i don't know how to do it. a, it seems like
the limitation/constraint on variation there would need to be expressive in
some way, like budgeting...? and that might end up b-ish anyway". Offered
the budget below, he chose it (1304). `levels` and `form.shapes` are
placeholders:

- Each linkage group on the form genome holds `levels: u8` and a `half` step
  per gene. A member's value is `template + (2l + 1 - levels) * half`, with
  `l = draw(drawn, "form", &[group]) % levels`, fixed at birth. One level
  locks the group. A Choice or Flag group's levels are its choices with
  nonzero odds, which is a morph.
- A world's `form.shapes` bounds the product of `levels` over the groups one
  part kind reads: the kind's distinct volumes per lineage revision. A fixed
  list of variants is the same budget spent without structure.
- Levels and steps are heritable. They cross with their group, and a
  boundary candidate moves a level from one group to another. This is the
  heterogeneity Ecology 1 says sets the lottery.
- Template drift moves in whole steps and carries a residue, so adjacent
  revisions share all but one level of volumes. A volume is counted by its
  living members and dropped at zero, so no eviction rule is needed.
- The additive union makes a part the sum of its shape blocks' field grids,
  thresholded at `k`: a cache holds the sum of the levels and reaches their
  product. Four roles at 16 shapes are 64 volumes and 65,536 bodies.
- The mid rung bakes sprites from the template, or from the nearest of
  `form.sprite_shapes` stand-ins; the near rung draws the member's parts.
- Form stays inside the envelope, so a gene is neutral under selection
  unless the schema gives it a reading the sim takes (a limb radius, §10.3).
