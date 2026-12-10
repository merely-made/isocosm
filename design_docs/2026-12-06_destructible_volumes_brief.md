# Hunks: oriented voxel volumes and a destructible board

**Status:** 2026-12-06. Cases 1305 to 1309 rule the renderer, orientation in
authority, living parts, the board's fixed lattice and the names. The same
day the brief was reviewed against the stack, read at `949b1e3` and Seiche at
`552ee68`, and cases 1310 to 1313 settled the four forks that review found:
rest on the grid, stored conditions, deviation bricks, and the kiss3d fork's
retirement. On 2026-12-07 cases 1314 to 1317 settled what that left open:
the names, the fourth class's name, lifted water and what a peer draws
between admitted placements. This revision carries all of them and the
review's corrections. §15 lists what is still open, §16 the settings and
their defaults, §17 what Seiche owes. The implementation plan is
`2026-12-07_hunks_plan.md`.

**For:** Mark's question on Teardown's voxel framework, "What would that
require?", and his follow-up on a destructible battle map. It says what the
code already holds, specifies loose voxel volumes (hunks) over the world
grid, and specifies the destructible board and the table side over them. It
writes as the implementer: types, invariants, boundaries and edge cases.

Sources read: `doctrine.md` (Stack 5 to 9 and 15, Presentation 1, 2, 5, 6,
World 6 and 7, Bodies 2, 12, 13, Processes 2, 4, 15, 17, 18, Schema 4 and
12, VTT 1 to 4 and 8, Naming 3), cases 26, 27, 471, 476, 606, 1059, 1179,
1298 and 1299, the field substrate brief
(`mesocosm/design_docs/2026-12-03_field_substrate_brief.md`), the body
geometry brief and Mark's answers in it
(`2026-11-15_body_geometry_brief.md`), the creature lineages brief §7, the
place-graph plan's SP6, Seiche's `tenant`, `conatus`, `modulus` and `nisus`,
the article named in §1, and the code named in §3.

## 1. The ask, in Mark's words

On 2026-12-06 Mark shared [How beautiful voxels laid the way for Teardown's
heist-y framework](https://www.gamedeveloper.com/design/how-beautiful-voxels-laid-the-way-for-i-teardown-s-i-heist-y-framework):

> "quite interesting and a wonderful game aesthetic! The treating volumes as
> the base unit instead of voxels, fascinating. The rest, the raytracing too"

and asked "What would that require?" The article's technical claims, as the
article states them: thousands of small volumes instead of one large one,
each axis-aligned within itself; debris as separate volumes; voxel-versus-voxel
collision on the CPU; primary rays by rasterising each object's bounding box
and marching its grid in a fragment shader; a separate occlusion-only voxel
structure; an indexed palette per object.

On the answer's four rulings he said "Yeah, I'm good with those", and went
on:

> "I'm also intrigued with the idea of a destructible battle map,
> understanding that spacing would remain the same, so we could determine
> relative movement across a destructible environment. Players could do
> things like blow up a wall to get through, you know? Of course, that would
> have impacts on the NPCs around them. They maybe wouldn't like that if it's
> the wall of a tavern or something, but just being able to edit a VTT map in
> real time, I mean, suddenly Create Earth is much more plausible, you know,
> or a big wall of fire or tons and tons of water. Yeah, it just seems like it
> creates a lot of opportunities for environmental gameplay."

Asked whether to implement or review the plan first, he asked for a review
of "how that fits in, what do we have already, where can we simplify, deal
with redundancies, improve things". Its four forks went to him as cards; his
choices are cases 1310 to 1313.

## 2. Rulings

| Case | Ruling | Doctrine |
| --- | --- | --- |
| 1305 | Bodies and hunks draw by box raster with a fragment march, joined to traced terrain by depth; body parts join that pass. Its "under `tenant`" is amended by 1313 | Refines Stack 8 |
| 1306 | Hunks are loose voxel volumes beside the world grid; orientation is a free fixed-point quaternion while moving and a cube rotation at rest; cube-only is a world setting | New, Stack 15 |
| 1307 | Living parts are never carved; wounds show through a presentation mask; a severed part lies as hunks | Applies Bodies 12, refines Bodies 13 |
| 1308 | The board's squares are a fixed lattice over the volume; spells and actions edit the volume; destroying owned matter is a deed | Refines VTT 1 |
| 1309 | The names (§4) | Applies Naming 3 |
| 1310 | A resting hunk is on the grid, always: a cube rotation on whole cells. Nothing rests leaning | Refines Stack 15 |
| 1311 | Stored conditions are a fourth field class; cell-grain state sits in the sim's witness; fluid amounts are held in ledger units | Applies Processes 4, Stack 5 |
| 1312 | A changed site volume is kept as deviation bricks in the nisus store (SP6); edits stay as provenance | Refines Stack 5 and World 7 |
| 1313 | The kiss3d fork retires. The march joins isometer's shared body pass; the skinned rung is a native pass; glTF stays for animation and interchange. Its "`tenant` leaves" is amended by 1314 | Refines Stack 8 and Bodies 2 |
| 1314 | "March" is the box pass and the lens's older pass becomes the heightfield pass; `tenant` stays as the plain-data crate's name; the type names of §5 to §12 | Applies Naming 3, refines Stack 8 |
| 1315 | The fourth field class is `Stored` | Applies Naming 3 |
| 1316 | Lifted water is a level the site holds; poured, conjured and settled water is finite | Refines World 7 |
| 1317 | Between admitted placements each peer shows its own simulation, eased at admission | Refines Stack 7 |

## 3. What the code holds

The world grid, bodies, physics, the shared body pass, seats, custody and
lots exist. Hunks, free rotation, splitting, a stored volume, cell-grain fire
and fluids do not.

| Part of the stack | Where | What it gives | Gap |
| --- | --- | --- | --- |
| World grid | `isometer-core/src/ground.rs`, `ground/brick.rs` | 8³ bricks of `u8` world-local materials (max 63), y-major, one revision, dirty-brick drain | Only holder of solid matter |
| Edits | `isometer-space/src/edit/` | `Edit { op: Carve or Fill(u8), shape: Sphere, Box or Route }`, exact in doubled integers, a cell inside when its centre is | `Ground` only; no shape by content |
| The volume | `cosmograph/src/edits.rs`, `isometer-space/src/volume.rs` | `Simulation::volume` lifts a window and replays every `Edited { tick, site, edit, by }` in `state.edits`; `edit` uses the dev source, `edit_by` an actor's ledger | Nothing is stored, so an island, a weld or a burn has nowhere to live (§6) |
| Store | seiche `nisus` | `VoxelChunk<T>` with revision-gated `apply_edits`, `VoxelPatch` holding each cell's previous value, dirty regions, `occupancy_edits` | Not under isometer yet (SP6) |
| Places | `isometer-space/src/places/` | Patches, passages, walk cost, voxel sight ray (Stack 6); each cell read as air, water or solid | Re-derive from `Ground` only |
| Body geometry | `isometer-core/src/body.rs` | Part tree; a part is a `VolumeRef` (32-byte content address), half-extent, pivot and `Attachment { parent, offset, yaw }`, integers and quarter turns | No free rotation; parts exist only in bodies |
| Part voxels | `isometer-mesh/src/volume.rs`, `isometer/src/volumes.rs` | `Volume { size, voxels }`, `VolumeMap`, solid or generated fill per declared extent | Presentation palette, resolved presentation-side; the sim's documents carry `UNDRAWN` |
| Rotation | `isometer-core/src/legs/rotation.rs` | `Rotation { cosine, sine }` at `1 << 30`, rounded half away from zero | One axis |
| Sim pose | `cosmograph/src/spatial.rs`, `spatial/embodiment.rs` | `Pose { at, yaw, feet }` (feet at 1/1024); part boxes checked against terrain and residents; minute handback | Rigid quarter-turn poses, boxes |
| Physics | seiche `conatus`; `eponym-motion/src/solver.rs`; `mesocosm-runtime/src/tactile.rs` | Rapier inside conatus; the ground a voxel collider; `VoxelGrid` colliders on `Dynamic` bodies fall, stack and sleep (probe, §9); f32 outcomes quantized at 65 536 before admission | No joints, no shared shape, one density per collider |
| Terrain render | `isometer-lens/src/tracer.rs`, `bricks.rs` | Fragment-only tracer over `modulus::BrickMap` and Seiche's atlas; `examples/resident_ground.rs` has conatus patch an atlas allocation the tracer reads without a CPU upload | One grid in world axes |
| Body render | `isometer-render/src/live_body*`, `isometer/src/scene/body_pass.rs` | Since case 1179 voxel bodies draw in isometer's shared body pass: a cache keyed by `VolumeRef`, pose and tint as instance data, the depth join, the hybrid sprite bake, `pick_bodies` | Greedy meshes, sun and ambient only |
| kiss3d | seiche `tenant`; `eponym-client/src/gpu/body.rs` | Draws Eponym's room and body. Mesocosm takes only `HostDevice` and `LightBlock` from it | The kiss3d wrapper retires (case 1313); the plain types stay (case 1314) |
| Board | `isocosm-core/src/encounter_board.rs`, `map.rs`, `event.rs` | `EncounterBoard { cells_per_square, cells, tokens }` in base cells; the sim-off map's tile layers, props among them | Reads terrain only |
| Spells | `isocosm-system/src/active_effects/` | Definitions with range, duration and edition; procedures that charge, project and expire | Emit sheet changes only |
| Seats | `isocosm-native/src/native/seats.rs` | Case 1059's grants: `Seats { gms, claims, revision }`, the GM grant, the player grant, claims by consent | No edit scope |
| Custody | `cosmograph/src/custody*` | `Action { Carry, Drop, Equip, Unequip }`, providers with a capacity expression, mounts and `MountPose { at, yaw }` | Items have no voxels |
| Lots | `cosmograph/src/projects/` | Ownership by entity, site or place; owner consent with electorates | No reader for carves |
| Session | `isonetry/src/session/` | DM-authority ordered log, pure `apply`, ownership checked per token on every peer message | Tokens only |

## 4. Names

Case 1309 holds the names Mark chose in the round. "Volume" already names
`isometer_mesh::Volume` (a part's voxels), `isometer_space::Volume` (a site
window, which `embodiment` checks bodies against) and the world's matter in
World 7, so the new thing takes its own word. "Turn" is not used: it is an
initiative turn.

| Name | Sense |
| --- | --- |
| hunk | A loose voxel volume beside the world grid: a crate, a door, rubble, lifted rock, a severed part |
| orientation | A hunk's rotation: a cube rotation or a quat |
| cube rotation | One of the 24 rotations of the cube, exact as a signed axis permutation |
| quat | A unit quaternion in fixed point |
| placement | A hunk's pivot position and orientation |
| footprint | The world cells a resting hunk occupies |
| occupancy view | `Ground`, every footprint and every fluid cell, read as one grid |
| rubble | A hunk under a voxel-count threshold that neither blocks nor splits places |
| weld | Stamping a resting hunk back into `Ground` |

Case 1309 gave footprint two senses, solid and contact. Under case 1310 a
resting hunk's cells are one exact set, so the two are the same set and the
contact sense has no reader.

Case 1314 settles the rest. "March" is this brief's box pass, as case 1305
and Stack 8 use it; `isometer-lens`'s older pass (`march.wgsl`,
`MarchParams`), a heightfield raymarch that one example still uses, becomes
the heightfield pass. The crate holding `HostDevice`, `LightBlock` and
`Camera` keeps the name `tenant`. The type names are `MOTION_SCALE`,
`SiteStore`, `EditBy`, `MatterTo`, `EditRight` and `SectionKey`. Case 1315
names the fourth field class `Stored`.

## 5. Hunks

A hunk is immutable content plus an integer placement. Everything
authoritative is integer; floats live only in conatus and the renderer.

```rust
// isometer-core: pure, integer, no wgpu.

/// Sub-cell units per base cell for hunk placements and body motion.
/// Defined here (case 1314); eponym_play re-exports it.
/// Body feet at legs::UNIT (1/1024) embed exactly: 65_536 = 64 * 1024.
pub const MOTION_SCALE: i64 = 65_536;

/// Stable within a site, never reused. The top bit names the range:
/// clear, allocated by the site counter; set, derived from the low 63 bits
/// of SHA-256 over (world seed, site, generator ordinal).
pub struct HunkId(pub u64);

/// The 24 rotations of the cube, applied as a signed axis permutation.
pub struct CubeRotation(u8); // 0..24

/// Unit quaternion in Q2.30 (1.0 = 1 << 30), canonical sign: w > 0, or
/// w == 0 and the first non-zero of x, y, z positive.
pub struct Quat { pub w: i32, pub x: i32, pub y: i32, pub z: i32 }

pub enum Orientation { Cube(CubeRotation), Free(Quat) }

/// Pivot in base cells at 1/65_536.
pub struct Placement { pub at: [i64; 3], pub orientation: Orientation }

/// The same 8³ `Brick` type `Ground` uses, with the same material ids.
pub struct HunkContent {
    pub size: [u32; 3],     // each axis <= the size cap (§16)
    pub bricks: Vec<Brick>, // ceil(size / 8) grid; y-major, then z, then x
}

pub struct Hunk {
    pub id: HunkId,
    pub content: VolumeRef,  // hash of HunkContent
    pub pivot: [i64; 3],     // local, 1/65_536 voxel; centre of mass at creation
    pub placement: Placement,
    pub rest: Rest,
    pub cause: Option<ActId>, // the act that set it moving, kept until it rests
    pub origin: Option<u64>,  // opaque product tag (Stack 5)
    pub revision: u64,        // bumps on content or placement change
}

pub enum Rest {
    Resting { on: Support },
    Moving,
    /// Custody's Carry or Equip, read geometrically (§8).
    Held { by: (BodyKey, PartId), grip: [i64; 3] },
}
pub enum Support { Ground, Hunk(HunkId), Body(BodyKey), Joint }

pub struct Joint { pub a: Anchor, pub b: Anchor, pub kind: JointKind }
pub enum Anchor { Ground([i64; 3]), Hunk(HunkId, [i64; 3]) }
/// Angles in 1/65_536 of a full turn.
pub enum JointKind { Fixed, Hinge { axis: CubeRotation, min: i32, max: i32 }, Ball }
```

**The resting rule (case 1310).** `Rest::Resting` implies
`Orientation::Cube(r)` and a local origin on whole cells:
`(at − r · pivot) mod 65_536 == 0` on each axis. Every voxel of a resting
hunk is then exactly one world cell. A free quat and a sub-cell position
exist only on `Moving` and `Held` hunks. A hinge rests at quarter turns
within its limits; a door ajar is moving or held. A thing meant to lean (a
ladder, a fallen beam) is content voxelized at the lean.

**Snap at rest.** When conatus reports a hunk asleep, or the integer settle
(§9) ends, the proposed placement is put on the grid before admission:

1. Orientation becomes the cube rotation whose quat has the largest absolute
   dot product with the proposed quat, in `i64`; ties go to the lowest
   `CubeRotation` index. Any orientation is within 62.8° of one.
2. The local origin's image `at − r · pivot` rounds per axis to the nearest
   whole cell, half away from zero, and `at` is rebuilt from it.
3. If the footprint is not clear (§9), candidates are tried in increasing
   squared whole-cell distance from that origin, ties by (y, z, x)
   ascending, inside the snap search radius (§16); each needs clearance and
   support. The first that passes is admitted.
4. With none inside the radius the admission is refused, the refusal is
   recorded, and the hunk takes the integer settle from its last admitted
   placement.

**Ids in two ranges.** A generator's crates, doors and furniture are derived
hunks (Schema 12): their ids, content and placements are a function of the
site's genesis, and nothing is stored for one until it moves, splits, burns
or is carved. Then the site record holds a deviation under the same id. Ids
the site counter allocates (splits, lifts, prefabs, severed parts) are
stored from creation.

**Arithmetic** lives in guarded helpers that the CPU reference and any
kernel call alike: raw `/`, `%` and variable shifts are undefined on some
CubeCL paths (field substrate brief §7). Their one home is `isometer-core`,
since cosmograph depends on isometer; the field brief's helpers move there.
`legs::rotation::Rotation` and the quat share one rounding helper.

- **Compose:** the Hamilton product in `i64` (each term Q60), summed, shifted
  30 with rounding, then renormalized: `n = isqrt(Σ c²)`, `c' = (c << 30) / n`
  in `i128` with rounded division, then the canonical sign.
- **Rotate:** a 3×3 Q30 matrix built from the quat, applied in `i128` to
  pivot-relative local offsets only, rounded half away from zero; the
  translation is added after. Offsets stay under 2²² units at the default
  size cap, so one rotation's rounding stays under one unit (1/65 536 voxel).
- **Cube path:** `Cube` applies as a signed permutation and is exact. Body
  `Yaw` quarter turns map onto `CubeRotation` without loss.
- **Cube-only (case 1306):** with the world setting on, every admitted
  placement is `Cube`, moving ones too: a moving hunk is admitted at its
  nearest cube rotation and conatus is re-seeded from it.
- **Quantize from conatus:** position × 65 536 rounded, quat × 2³⁰ rounded,
  renormalized, canonical.
- **One material space:** hunk bricks hold `Ground`'s world-local ids, so
  lifting rock into a hunk or welding rubble back is a byte copy. The space
  ends at 63 (`MAX_MATERIAL`, the tracer's 64-entry palette), and every
  tissue, ash, conjured solid and fluid draws on those 63. The world's
  material table declares the world material each tissue maps to (§8).
  Colour per object is presentation, keyed by origin.

## 6. The store, footprints and the occupancy view

### 6.1 The store (case 1312)

A site's volume today is a function of genesis and one list: every lift
replays every `Edited`. Islands, welds, burns, conjured expiry and section
damage are cell sets or per-cell state, which a sphere, box or route cannot
say and a replay would redo on every lift. So the volume is stored as
deviations from a derived baseline (Schema 12, Processes 18):

```rust
// The site store, in nisus (SP6); read through isometer-space.
pub struct SiteStore {
    pub revision: u64,
    /// Bricks that differ from the lifted baseline, content-addressed.
    pub deviations: BTreeMap<BrickKey, BrickRef>,
    pub dirty: BTreeSet<BrickKey>,          // drained by readers
}
```

- **Read.** A brick is its deviation when one is stored, else the baseline
  brick the lift derives from genesis. Nothing is replayed.
- **Write.** An edit resolves to cells, the touched bricks are rewritten
  under `apply_edits(expected_revision, ..)`, and a brick that comes to equal
  its baseline is dropped from `deviations`.
- **Provenance.** `state.edits` stays, as history: each `Edited` names its
  edit, tick, site and source, and is what deeds, the ledger and undo read.
  It no longer defines the volume.
- **Undo** is the `VoxelPatch` the write returned, kept with the edit's
  receipt: it holds each changed cell's previous value.
- **Saves** hold the deviation bricks, the hunk table, section damage and
  the cell-grain state. An older save's edit list is applied once at load to
  build deviations (Schema 9).
- **Sim off.** The store and every geometric rule below sit under the sim,
  in `isometer-space` over nisus. A sim-off board runs them over a `Ground`
  grown from its tile map through `grow_with`'s material sampler.

The site record beside the store holds the hunk table
(`BTreeMap<HunkId, Hunk>` for stored hunks and deviations of derived ones),
hunk content by `VolumeRef` with a count of holders, joints, section damage
(§11.3) and conjured stamps awaiting expiry (§11.4).

### 6.2 Edits by content

Lifting an island, welding a hunk and expiring a conjured wall are edits
shaped by voxels. `isometer-space`'s `Edit` grows to say them:

```rust
pub enum Op {
    Carve,
    Fill(u8),
    /// Write each solid voxel of the shape's content with its own material.
    Stamp,
}
pub enum Shape {
    Sphere { centre: [i64; 3], radius: u64 },
    Box { min: [i64; 3], max: [i64; 3] },
    Route { points: Vec<[i64; 3]>, radius: u64 },
    /// The solid voxels of `content`, its local origin at `at`.
    Content { content: VolumeRef, at: [i64; 3], rotation: CubeRotation },
    /// A box at any orientation: half-extents in doubled base cells.
    OrientedBox { centre: [i64; 3], half: [u64; 3], orientation: Quat },
    /// A polyline extruded to a thickness and a height (an edition's wall).
    Wall { points: Vec<[i64; 3]>, thickness: u64, height: u64 },
}
```

`Carve` over `Content` is a cut; `Stamp` over `Content` is a weld or a
prefab. `Stamp` is valid only with `Content`. The two new solid shapes keep
the centre-in-doubled-integers rule. Every shape is in site frame.

### 6.3 The footprint

A resting hunk's footprint is its solid voxels mapped through the cube
rotation and the whole-cell origin: one world cell per voxel, exact, with
the voxel's material. It is computed from (content, placement), cached by
that pair as per-column `[y0, y1)` runs tagged with material (the shape
`edit/shape.rs` already produces) and never stored. A moving or held hunk
has no footprint.

### 6.4 The view

Every reader that consults `Ground` today consults the occupancy view:

- `isometer-space` composes it from the store, the footprints of resting
  hunks, and the fluid cells. Fluid cells are the sim's state (case 1311,
  §11.5); the view reads them through a trait the sim implements, as the
  lift reads `Atlas`. Sim off, the trait is empty.
- A cell reads as air, solid of a material, or fluid of a material at an
  amount. Places already read air, water and solid.
- Its revision is the tuple (store revision, hunk-set revision, fluid
  revision). A move, split, weld or flow marks dirty every brick its old and
  new cells touch; places re-derive from those as they do for carves today.
- A resting crate is a surface to stand on and climb, read like any solid.
- **Resting invariant:** resting footprints are disjoint from each other
  and from store solid. Admission checks every resting placement.
- **Moving and held hunks** are outside the view. A held hunk's oriented
  bounds join its holder's blocker set (§8).
- **Rubble:** a hunk under the rubble threshold neither blocks nor splits
  places. Places read it as roughness; the board reads it as difficult
  terrain.

## 7. Destruction and splitting

1. **Carve a hunk.** An edit stays a shape in site frame. For a resting hunk
   the test is the cell test, since each voxel is a cell. For a moving or
   held hunk each voxel's world centre is tested at the 1/65 536 scale. The
   record keeps the edit keyed by `(HunkId, revision)`.
2. **Where the matter goes.** Each carve names it, and none is implied:

   ```rust
   pub enum MatterTo {
       Carver,   // digging: the actor's ledger, as edit_by does now
       Heap,     // breaking: rubble beside the cut (Processes 15)
       Source,   // a conjured cell expiring: back to its source account
       Products, // burning: the material's declared products
   }
   ```

   Under `Heap` the cells inside the shape are cut into hunks, split by
   component like any other, and released as moving; what falls under the
   rubble threshold is rubble. A strike that empties a wall section leaves
   the wall's matter on the floor, and nobody's ledger gains tonnes of stone.
3. **Components.** Face-connected (6-neighbour) components of the remaining
   solid, by union-find seeded from the bricks the carve touched, flooded
   only when the cut reaches across; 18 and 26 are settings.
4. **Who keeps the id.** The component holding the joint anchors or the
   support contact; else the largest by voxel count; ties to the smallest
   minimum voxel index in house order (y, then z, then x). Others take new
   ids from the site counter in that order.
5. **Children.** Each is cropped to its bounding bricks with new content. Its
   pivot is the mass-weighted centroid in integers. Its placement keeps every
   voxel's world position: `at' = at + R · (crop_offset + pivot' − pivot)`.
6. **Books.** A hunk's matter is books by account in the ledger's unit, which
   the sim holds against the hunk's id. Cut from `Ground`, an account is
   cells × density per material, as `edit_by` computes. For a severed part
   it is the part's ledger as it stood (§8), which voxels × density does not
   reproduce. A split divides each account by voxel share with the field
   brief's sum-preserving rounding: floor each share, then one unit each to
   the largest remainders, ties by a keyed draw over (site, parent id,
   account). Centroid weights come from the same books.
7. **Joints.** A joint whose anchor voxel was carved goes; one whose anchor
   sits in a child moves to it.
8. **Velocity** is inherited at each child's pivot, in conatus only.
9. **Cause.** Children inherit the parent's `cause`, or take the carving act
   when the parent was resting.

**Islands in `Ground`.** Islands are found once, at the carve, by the
authority, and recorded. After a carve of store solid a flood over solid
from the cells bordering the cut, under the flood budget, finds components
that touch neither the site's datum layer nor its lateral bounds. The flood
reads the store, paging baseline bricks on the CPU where they are not
resident (Stack 9), so its answer depends on the site and never on a
window, a view or a device. Each island is recorded as a cut
(`Carve` over `Shape::Content`) and a new hunk holding that content, its
books taken from the cells, its `cause` the carving act. A flood that
reaches the budget counts as anchored, so a search limit never makes a
collapse. A later read of the store never floods.

**Over the size cap.** A component larger than the cap on any axis divides
on brick-aligned planes into pieces within it, joined `Fixed` face to face.

**Strength** is connectivity only. Load rules (span, material strength) enter
as declared matter processes (Processes 15) writing voxels to air through the
same path.

**Weld.** Any resting hunk can weld (world setting): a `Stamp` of its content
at its placement, its books leaving the conserved total, since the ground
holds the matter and stands outside it (World 7; hunks D5). A later carve of
the welded cells credits from the ground as any carve does. Case 1310 is
what makes this total.

**Rubble cap.** Past a per-site count of rubble hunks the smallest weld where
they lie, their books leaving the total likewise, or, with welding off, pass
to a site rubble account with their books.

## 8. Bodies (case 1307)

- **Rest pose as built.** Parts keep `VolumeRef`, half-extent, pivot and
  quarter-turn attachments; centre of mass, boxes and balance stay exact.
- **Posed placement.** A living part's placement is the root's composed down
  its chain with the articulation's joint angles (joint ball, case 1298).
  Authority keeps `spatial::Pose` and box checks in `embodiment`; per-part
  fixed-point placements are computed where a reading needs one: a held
  hunk, a severed part's drop, the pass's instances.
- **Never carved.** Physiology never writes geometry and a part keeps its
  lost cells (Bodies 12). Damage shows through a presentation mask per part:
  a seeded choice of voxels, keyed by (body, part, wound count), hidden in the
  pass. No document changes.
- **A part's voxels in authority.** The sim's body documents carry `UNDRAWN`;
  part voxels are resolved presentation-side today. A hunk's content is
  hashed into state, so the fill that makes a severed part's content runs in
  the authority, integer and device-free: case 1299's rule (each primitive
  adds `clamp(k − d, 0, 2k)`, solid where the sum reaches `k`) with `d` an
  integer square root at `MOTION_SCALE`. Each voxel takes the world
  material its tissue maps to in the world's material table. The primitives
  are the form grammar's (hunks D8; creature lineages brief §5):
  `isometer_core::form::express` reads the part's role, its shape name and
  the genes its lineage's form genome scopes to it in that member, and the
  content is the part's own frame, turned as the part stood.
- **Severing.** When a part loses every cell its subtree is tombstoned as now,
  and each part in it becomes a hunk at its posed placement, joined to its
  neighbours by `Ball` joints mirroring the attachments, origin `(body, part)`,
  its books the part's ledger. A carcass stays hunks and can be carved
  (butchering is a carve with `MatterTo::Carver`). A fragment of a lineage that
  regrows from fragments (Bodies 13) re-roots as a seedling body once the
  arrival search places it; until then it lies as hunks, and a refused
  placement never undoes the native act (Mesocosm 4, Method 8).
- **Holding is custody.** A hunk whose origin tag names an item is that
  item's geometry, as a `BodyDocument` is a body's. Custody's `Carry`,
  `Drop`, `Equip` and `Unequip` say who holds it, its capacity expression
  says whether they can, and `MountPose` says where; `Rest::Held` is that
  state read geometrically, set and cleared only by custody. A hunk with no
  item (a boulder) gains an item record when first carried. A held hunk
  takes its placement from the holding part and the grip, and its oriented
  bounds, taken conservatively as whole cells, join the holder's blocker
  set, so a carried pole still blocks a doorway.

## 9. Physics and admission

A probe on Seiche `552ee68` (a scratch test, not committed): a tilted 4³
`VoxelGrid` on a `Dynamic` body dropped onto a fixed 32 by 32 voxel slab, a
second dropped on the first, 600 steps at 60 Hz. Both slept by step 300, the
first flat on the slab, the second stacked after a quarter-turn tumble, each
within 4° of a cube rotation. Voxel against voxel contact works as shipped.

- **Colliders.** One voxel collider per content ref, shared across instances,
  built from its bricks; mass and inertia from the hunk's books. Joints map
  to conatus joints. Buoyancy is `ApplyForce` per step from the fluid cells
  under the hunk. Held bodies are `KinematicPosition`. §17 lists what conatus
  lacks for these.
- **Stepping.** In view, the foreground steps conatus at 60 Hz as for bodies
  (`spatial/handback.rs`). At a tick boundary, or when an act resolves in held
  turns, each moved hunk is quantized and handed back.
- **Admission** has a geometric half in `isometer-space` and a ledger half in
  cosmograph. Geometric: the content revision matches; a resting placement
  satisfies the resting rule, its footprint is clear of store solid, other
  resting footprints and body boxes, and it has the support it names (a
  solid cell under one of its lowest voxels, or a joint to an anchored
  thing); displacement since the last admitted placement is within the speed
  bound (§16). Ledger: books, sources and deeds. Accepted placements are
  facts; a refused one leaves the hunk at its last admitted placement and
  the refusal is recorded.
- **Moving admissions.** A hunk still moving at a tick boundary is admitted
  as `Moving` with its quantized free placement (case 1306). It stays out of
  the view until it rests.
- **Peers (case 1317).** Admitted placements, edits and splits ride the
  DM-authority log, and a peer's physics decides nothing. Between two
  admitted placements each peer shows its own simulation; sim-host D4
  already holds that motion between facts is local colour.
  - Per hunk a peer keeps the admitted placement and an f32 shown pose, and
    draws the shown pose.
  - A logged edit, split or push spawns or wakes local conatus bodies from
    the admitted placements, with the logged impulse.
  - A logged admission eases the shown pose to the admitted placement over
    the ease time (§16). A resting admission also fixes the local body
    there.
  - No rule, footprint or occupancy read touches a shown pose. A command
    names `(HunkId, revision)` and the host checks it against its own
    state, so a pick made against a shown pose can be refused as stale and
    can do nothing else.
  - A late joiner starts each moving hunk at its admitted placement with
    zero velocity, since velocity is not in the log.
  - A per-peer setting turns the local simulation off: hunks stay at their
    last admitted placement and ease to the next.
  - Nothing is added to the wire. Peers on the CPU fallback agree step for
    step, since conatus builds Rapier with `enhanced-determinism`; others
    differ until the admission corrects them.
- **The integer settle.** Out of view nothing steps. A hunk still moving when
  its site leaves view snaps (§5), then drops in whole cells along −y until
  it has support, in integers on the CPU, and that is admitted.
- **Sim tier.** A hunk is matter in the sim's books, so rot, burning and decay
  run as declared processes and write voxels to air through the carve path.

## 10. Rendering (cases 1305, 1313)

Teardown's primary pass is a raster pass, so it joins the traced terrain by
depth the way bodies already do.

**Where it lives.** In isometer's shared body pass (`isometer-render`'s
`live_body`, driven from `isometer/src/scene/body_pass.rs`), where voxel
bodies have drawn since case 1179. That pass already has the cache keyed by
`VolumeRef`, pose, tint, palette and part materials as instance data, the
shared depth attachment, the hybrid sprite bake and `pick_bodies`. The
change is the geometry and the fragment stage: a box and a march replace the
greedy mesh, and hunks join the same cache. The host owns the device and the
targets and lends them, as now.

- **Storage.** Hunk and part content lives as 8³ bricks in Seiche's atlas
  beside terrain. Each content ref gets a pointer grid (`ceil(size / 8)³`
  slots) and its bricks, counted by instances, so identical crates share one
  upload. A split uploads only the children; the parent frees at zero.
  `modulus` needs a pointer base in its trace space and a second slot key
  space for this (§17). Mark's answer of 2026-11-16 stands over it: modulus
  gains a nested 4×4×4 path beside bricks, bodies move first, and until then
  the tree is flattened to bricks.
- **Budget.** Presentation 5's default atlas is 8 MiB, 16 383 bricks. A solid
  hunk at the 64-cell cap is 512 bricks, 256 KiB. Terrain keeps its nearest
  bricks; hunk and part content is evicted farthest first, and content
  without a slot draws from its coarser mip, then as its sprite.
- **Instances.** Per hunk or living part per frame: the world-to-local 3×4
  f32 matrix, built from the fixed-point placement relative to the camera
  origin, the size, the pointer-grid base, a tint index and the damage-mask
  seed. Only this buffer changes while things move.
- **The pass.** An instanced unit cube scaled to each box, depth-tested
  against the traced terrain's depth. The fragment shader starts at the front
  face (or the camera, if inside), walks the pointer grid then voxels with
  modulus's WGSL walk, and on a hit writes colour, the entered face's normal
  rotated to world, and `frag_depth`. Writing depth turns off early depth
  rejection, so instances are drawn front to back. The 2:1 dimetric camera is
  orthographic: rays are parallel, as in the terrain walk.
- **Ladder (Presentation 2).** Content mips by 2³ reduction (the most massive
  material wins), matching terrain grains. Below a projected size a hunk or
  body draws as a baked sprite through the hybrid sprite path, whose bake
  renders through this pass.
- **One light block.** `isometer_lens::TraceLight`,
  `isometer_render::BodyLight` and Mesocosm's `section::light::Block` each
  carry sun and ambient and cannot hold a point light. They collapse into the
  stack's one block (case 472: sun, ambient, points), plain data, read by the
  tracer and this pass alike. A torch or a wall of fire lights nothing until
  both read points.
- **Occlusion.** A one-bit-per-cell world volume over the examined ring (64
  bytes a brick) caches the occupancy view's solid bit, with moving hunks and
  posed part boxes added. Shadow and ambient-occlusion rays march it.
  The CPU rebuild per dirty brick is its definition, since the lens is
  fragment-only on WebGL2-class devices; a CubeCL kernel is its cache where
  compute exists. No rule reads it (§11.1). Presentation 6 still gates
  shadows on their testing pass.
- **Picking** (Stack 7): `pick_bodies` tests instance boxes, then runs
  modulus's exact CPU walk (`BrickMap::trace`) in the hit thing's local
  frame.
- **Lenses.** A look is a lens over one body (Mark, 2026-11-16): cells, soft
  micro-voxels, function and matter maps, the flat sprite. This pass draws
  the cells lens and the maps. The soft lens stays
  `isometer-render::implicit`, on its own path as case 1179 left it.

**The kiss3d fork retires (case 1313).** Today it draws Eponym's room and
body and nothing else. No crate calls `add_gltf`, its shadow atlas, its
tonemap or `exports()`.

- Eponym's room and body draw through the shared body pass: the room as
  traced `Ground` and hunks, the body as marched parts.
- `tenant` keeps its name and becomes plain data (case 1314):
  `HostDevice`, `LightBlock` and `Camera`, which are what a host hands its
  tenants, with wgpu its only dependency. Its kiss3d wrapper (`Tenant`,
  `PaletteMesh`, `add_gltf`, the frame encoder) is deleted, and `kiss3d` and
  `kiss3d-macro` leave Mesocosm's and Eponym's builds and `duplicates.toml`.
  No import of `tenant::HostDevice` or `tenant::LightBlock` changes.
- **The skinned rung** (creature lineages brief §7.1) becomes one pipeline
  in `isometer-render`. A vertex is position, normal, palette index, four
  joint indices and four weights; weights come from part membership with a
  blend band at joints; bone matrices are a per-body buffer of 3×4 f32;
  clips are sampled from the motor on the CPU. It shares the body pass's
  instance data, depth join and light block.
- **glTF** stays the body's animation and interchange model (case 26,
  Bodies 2): an exporter writes it from the part tree and the same skinned
  buffers, with no renderer behind it.
- **Given up:** displaying third-party glTF (materials, textures, morph
  targets), kiss3d's shadow atlas, cascades, light clustering and tonemap,
  and case 476's lit 2D path.

## 11. The destructible board (case 1308)

### 11.1 The fixed lattice

When a battlemap is lifted from a site (VTT 1) its lattice is fixed: an
origin in site frame, `cells_per_square` base cells per square side, and a
level pitch of the same count. An edit never moves the lattice; it changes
what a square reads. Distance, reach and templates are lattice arithmetic in
the edition's rule (5e's diagonals, PF2e's alternating diagonals), so
movement across a changed map is measured exactly as before the change.

```rust
// isocosm-core: pure.
pub struct Lattice { pub origin: [i64; 3], pub cells_per_square: u32 }
pub struct Square { pub col: i32, pub row: i32 }
/// A standable surface inside a square's columns; a square may hold several
/// (a bridge over a ravine, a gallery above a hall).
pub struct Spot { pub square: Square, pub floor: i64 } // floor in base cells
pub struct SquareReading {
    pub spots: Vec<SpotReading>,
    pub revision: OccupancyRevision, // the view revision it was read at
}
pub struct SpotReading {
    pub floor: i64,
    pub headroom: u32,      // cells of clearance above the floor
    pub terrain: Terrain,   // Open, Difficult, Hazard(key), Water { depth }, Blocked
    pub cover_from: CoverMemo, // filled lazily per attacker square
}
```

`isocosm-system` fills each reading from the occupancy view with the edition
pack's rule and world settings: blocked when the solid fraction in the
body-height band passes one threshold; difficult when rubble or hunks cover
the floor past another; water from fluid depth; hazards from field channels
(fire, cold, acid) at the spot. Only squares whose columns meet a dirty
brick are re-read.

**Cover and line of effect** are rules outcomes every peer computes alike,
so they march the occupancy view with `isometer-space`'s integer sight ray
(`places/sight.rs`, Stack 6), drawn the way the edition draws lines (5e
corner to square, PF2e centre to centre). The render side's occlusion volume
holds f32 poses and is never read for them (World 6).

**Height.** Climbing, jumping and falling read floor differences between
spots in the edition's terms (a climb speed or extra cost, a jump's reach,
falling damage per distance). A blown floor turns a spot into a drop: a body
standing there falls by the edition's rule and lands on the next spot below.

**Stale moves.** A planned move carries the view revision it was read at. If
an edit lands first, the remaining path is re-read; movement already spent
stays spent, and a path the change blocks stops at the last reachable spot.

**Hunks and the lattice.** A resting hunk sits on whole cells, which need
not be whole squares; it is terrain to the board. A body's square is its
edition size footprint anchored at the square holding its root pivot's
column (ties to lower x, then z). Calling initiative moves nobody; the first
held move walks from the real pose. A hunk set moving by an act is stepped
to rest within that act's resolution under the step budget; one still
moving at the budget is admitted as moving, and settles when the round ends
and the world advances (VTT 8).

### 11.2 Effects that edit the volume

Edition procedures (Rust procedures and pack Lua alike) emit world effects
beside their sheet deltas. The host admits them through the same edit path
GM tools use (§12), so a spell, an act and a GM brush all land as one kind of
event: an `Edited` with its source.

```rust
// cosmograph: Edited.by grows from Option<Id>.
pub enum EditBy {
    Dev,                            // the dev source, as None is today
    Actor(Id),                      // a body in the fiction, under the rules
    Seat(Id),                       // a table hand, outside the fiction
    Effect { effect: EffectId, caster: Id }, // conjured, from a source account
}

// isocosm-system emits; isometer-space and cosmograph resolve.
pub enum WorldEffect {
    /// An edit of §6.2 with where its matter goes. `limit` carves only what
    /// a section's hit points no longer hold (§11.3).
    Edit { edit: Edit, matter: MatterTo, mode: FillMode, limit: Option<u64>,
           expires: Option<Tick> },
    /// Move matter: a carve whose books become the fill. Nothing is conjured.
    Shift { from: Shape, to: Shape },
    /// A field emitter for the effect's duration (a wall of fire, a fog).
    Emit { channel: Key, shape: Shape, rate: i64, expires: Option<Tick> },
    /// Fluid poured at a point (§11.5), an emitter of one tick.
    Pour { material: MaterialKey, at: [i64; 3], units: u64 },
    /// Damage to sections of hunks or Ground in a shape (§11.3); ends in
    /// edits when a section reaches zero.
    Strike { shape: Shape, damage: DamageRoll, kind: Key },
    /// Force on hunks (a shove, a gust): conatus's ApplyImpulse.
    Push { shape: Shape, impulse: [i64; 3] },
}
pub enum FillMode { AirOnly, DisplaceLoose, ReplaceSoft }
```

The source of a fill is its `EditBy`: an actor's ledger, a seat's GM source
account, or the account an effect names.

At the table (hunks plan H19) the host aims an emission on its user's site:
the user stands on the first open cell under its pose's pivot, the lattice
is the site's section grid once a strike has fixed one, else the table's
calibrated cells a square, else the world's physical measure of the
edition's square. A record no built procedure resolves is used by a GM
seat's ruling, which names the record, its user, the aim and the dice
(hunks D10). A pack's material name reads as the world material the table
mapped it to, else the one keyed by that name, else the first the pack's
section rules read as that substance.

### 11.3 Sections and object damage

Editions give objects armour class, hit points or hardness by material and
size. A *section* is the unit an attack damages: the solid of a hunk or of
`Ground` inside one square's box on the struck face, its material the most
massive in it. The pack maps material and thickness to the edition's
statistics; the world's material table supplies defaults.

Partial damage is kept in the site record under the thing damaged:

```rust
pub enum SectionKey {
    Ground { square: Square, level: i32 },
    /// A hunk's own section grid, cells_per_square voxels a side from its
    /// local origin, so damage moves and turns with the hunk.
    Hunk { hunk: HunkId, section: [u16; 3] },
}
```

A half-broken crate shoved to the next square keeps its damage. A split
gives each child the damage of the sections it holds. At zero the section's
solid is carved with `MatterTo::Heap`, then splits and islands follow (§7). An
area effect strikes every section in its template that it has line of effect
to, by the edition's rule. "Blow up a wall to get through" is a strike or a
carve that empties a section in the wall; the squares behind it re-read as
open, and the wall's matter lands as hunks and rubble.

### 11.4 Conjured matter

Processes 15 keeps matter conserved and gives placements from outside the
total a labelled source. A conjured fill draws from a source account named by
its effect; the history carries the label. An effect with a duration keeps
what it stamped as content and a placement (§6.2) in the site record. At
expiry a `Carve` over that content with `MatterTo::Source` returns to air each
cell still holding the conjured material, and its mass to the source. Cells
carved or moved since are already debited and are skipped. A permanent
conjuration (an edition's instantaneous creation) has no expiry, and its
lots join the world with no owner until one is asserted (Processes 2).

### 11.5 Fire and fluids (case 1311)

Both are cell-grain channels: a `Cells` grain beside the field substrate's
columns, sites and regions, held only in active bricks.

**Class.** The field brief's classes are Conserved (matter and members),
Pure (a function of rules, place and tick, nothing stored) and Advisory (no
reader in the sim). Heat has memory, is not matter, and the sim reads it. It
is a condition kept at cell grain (Processes 4 keeps the environment's
conditions on places), and it takes the fourth class case 1311 adds, which
case 1315 names `Stored`. A `Stored` channel is integer, stored, hashed,
defined by its CPU reference and held to K1's bit equality, and its meaning
names a condition key.

**State.** The field brief's witness covers ledgers and bands and never a
plane. Heat, the burning flag and fluid amounts are state, so they live in
the sim's state inside the witness, sparse by brick, as soil per column does
(Stack 5). A device plane of them is a cache that must rebuild from that
state. `conatus::resident::ChunkBounds` is already three-dimensional, and
the kernels read the material plane `resident_ground` keeps on the device.

**Fire.** Per cell `heat: u8` and a burning flag. Materials declare an
ignition heat, a burn rate in mass per tick and their products (ash as a
solid fill, smoke as a gas fluid, heat to neighbours). A burning cell spends
its voxel's books at the burn rate; at zero the voxel is carved with
`MatterTo::Products`. Spread sums neighbour heat with integer weights; a cell
ignites past its threshold when its draw passes. Draws are SHA-256 keyed by
(world seed, cell, tick). An effect's emitter adds heat in its shape for its
duration; whether it ignites what it touches is the edition's rule, declared
in the pack. Each connected burning region carries the act that lit it.
Processes 17's hooks ("fire burning hotter near fire") attach here.

**Fluids.** Per cell one fluid material and an amount in the ledger's own
unit, from 0 to the material's density, full at density. That satisfies the
field brief's admission rule 1 (a Conserved channel's unit is the ledger's,
with no scale factor) for any density. A cell's amount fits one `u32`, so
the channel declares that width where ledger channels use `(lo, hi)` pairs.
The pyramid invariant G1 reads at this grain as: per site and fluid account,
the sum over cells equals the site's account, the pyramid being brick sums
over the sparse set.

A tick moves fluid down into air or the same fluid, then levels it sideways
with integer splits over the four neighbours in an order that rotates with
tick parity, so no direction is favoured; gases move up by the same rule.
Transfers are integer, so mass is exact. A brick with no transfer for the
settle count sleeps until a neighbour changes. Two fluids meeting, or a
fluid on a reactive solid, run declared conversions (Processes 15): water on
lava makes stone. A fluid cell past a depth threshold reads as water to
places (swimmable, not walkable) and to the board (§11.1). Hunks float when
their mass is under the fluid they displace.

The cell amounts are the field. Case 28 and Processes 5 allow
nondeterministic water where a field directs it, since outcomes read the
field and never the particles: splashes and spray drawn over these cells are
presentation and reach no rule.

**One water (case 1316).** Lifted sea and lake water is the site's water
level: `SiteRule.water`, one world level kept per site as the
`terrain:water` condition, under which the lift fills every column with no
test of connection. It behaves as a water table, and the site holds it:

- A cell the baseline has as water always reads full. It is never in the
  cell state and no account counts it, as no account counts uncarved ground
  (World 7).
- Flow out of a baseline water cell into a neighbour credits the site's
  fluid account from the ground, as a carve credits its carver, and the cell
  stays full. Flow into one debits the account back to the ground.
- So a space dug below the level floods to the level and stops, and no
  channel drains the sea.
- Everything else is finite: poured and conjured fluid, and water that has
  settled. A full cell in a sleeping brick is written to the store as a
  deviation voxel and leaves the cell state; it wakes as a full cell amount
  when air opens beside it.
- G1 sums cell-state amounts only.
- Filling a baseline water cell with solid stores a deviation and moves no
  fluid account.
- When the site's water condition changes the baseline moves with it. That
  is the handle for a flood or a drought at site scale.

A fluid that flows needs a declared density and matter account, since its
amounts are in the ledger's unit. The default materials declare neither, so
a world that wants flowing water declares them for it.

**Scale and determinism.** A world rule caps active cells per site, and past
it fluids settle by a basin solve (fill the connected basin to the level
that holds the amount, in integers), which also covers what the per-cell
rule cannot (water rising in a connected vessel). The cap is a rule, never
load dependent, so every peer settles alike. Leaving view is different: a
burn-out or basin solve on departure would end the same world differently
according to who watched, which Directing 5 and the field brief's L4 forbid
in exact worlds. An exact world runs the per-cell CPU reference to
quiescence when a site leaves view. A statistical world may take the basin
solve and the burn-out (every connected flammable cell in the region
reached, by the burn arithmetic without the per-tick spread) as coarse
terms under the field brief's gate.

### 11.6 Consequences for the people around

Destruction reaches residents through what the sim already keeps, by act.

- **Deeds.** A carve, strike or burn debits lots (Processes 2). Its receipt
  names the act, the actor and the owners of every lot debited. Each owner
  gains a deed against the actor, its magnitude read from the lots (mass, and
  worth where the world prices matter), folded into standing (Schema 4, the
  part already built). Ground with no asserted owner yields no victim.
  When the carve splits the hunk, each lot divides over the pieces by the
  shares of its account in their books, a piece on a new hunk keyed from the
  lot's key and that hunk's id with the same owners, and only the cut's
  share is debited (hunks D6). A lot a polity owns yields a deed toward each
  living member of its electorate: the lot's representatives where its
  policy names them, else the constitution's members (hunks D7).
- **Consent.** Owners grant access to work on their lots, and
  `projects/consent.rs` checks it. A carve the owners authorized is work:
  its receipt names the authorization and it makes no deed.
- **Attribution.** Harm from a moving hunk, a burning region or flowing
  fluid is the act of its `cause`, kept until the hunk rests or the region
  burns out. A collapse that hurts a patron is the act of whoever blew the
  pillar.
- **Witnesses.** Who perceives the act (senses, the place graph) learns it
  directly; reports and reputation follow as Schema 4 owes them. Opinion
  reads the observer's tenets on the process: a culture that prizes a
  building and one that does not react differently to the same blast.
- **Needs.** A place that loses its roof or walls stops sheltering; residents
  whose shelter, stock or tools were lost feel it as needs, and strain builds
  (Processes 10).
- **Response** is each mind's own: its policy and learned delta choose among
  its legal acts (demand payment, call the watch, fight, flee). Nothing is
  scripted. Running arcs reach the DM as hooks (VTT 4).
- **Table-hand edits make no deeds** (§12): a GM brush is outside the
  fiction.

### 11.7 Clocked and held

In a clocked fight an edit lands when its act resolves on the clock, and
moving hunks reach the sim as per-tick batches (VTT 1). The table's clock
stands between the spans it agrees to and an encounter's rounds, which is
the held pace: every admitted input settles what it set moving, and an
advance steps its hunks at each tick, for the sites any seat views (hunks
plan H19). In held turns an
edit lands within its act's resolution, settles within the step budget, and
the next turn reads the re-read squares. Fire and fluids step on the world
clock in both paces; a held turn sees the state at its start, and the round's
end advances them once (VTT 8).

## 12. The table side

### 12.1 Two hands

An edit's `EditBy` (§11.2) says whose hand made it.

**Act** (`EditBy::Actor`). A character picks up, pushes, drags, opens or breaks
a hunk as an edition action (5e's object interaction, PF2e's Interact).
Picking up and putting down are custody's `Carry` and `Drop`, under its
capacity expression (§8); pushing is a `Push` into conatus; breaking is a
strike. Deeds follow.

**Table** (`EditBy::Seat`). A seat's hand moves, spawns, deletes, carves or fills
directly. It writes no deed and no standing. Matter it makes or removes
passes through a GM source account with the seat in the label (Processes
15's dev-source pattern), so conservation holds.

### 12.2 Grants

Case 1059 already makes a seat a grant: the GM grant and the player grant,
held in `Seats { gms, claims, revision }` and changed by claims. Edit rights
are fields on those grants, under the same revision and claim rules:

```rust
pub struct EditRight {
    pub scope: Scope,
    pub ops: Ops,
    pub until: Option<Tick>,
}
pub enum Scope {
    Everywhere,
    Site(SiteId),
    Places(BTreeSet<PlaceId>),
    Hunks(BTreeSet<HunkId>),
    /// What the seat's characters own, inside places they own (Processes 2).
    Owned,
}
pub struct Ops {
    pub arrange: bool, // move and rotate hunks
    pub spawn: bool,   // stamp prefabs
    pub remove: bool,
    pub carve: bool,
    pub fill: bool,
    pub materials: Option<BTreeSet<MaterialKey>>,
}
```

The GM grant carries every right. A player grant's table hand starts with
`Owned` and `arrange` out of initiative (a world setting turns even that
off); a GM grants more (a builder decorating a keep). Isonetry checks a
peer's command against its seat's rights as it already checks token
ownership, and refuses what falls outside. Visibility of hunks follows
Directing 1 and Presentation 7.

### 12.3 GM tools

- **Brushes** are the shapes of §6.2 with carve, fill, shift and paint
  (material replace) modes, a material picker over the world table, and
  snapping to the lattice or to cells.
- **Selection** by box, by place or by hunk. Lift cuts a selection out of
  `Ground` into a hunk; weld stamps a hunk back.
- **Prefabs** are hunk content from packs (content-addressed bricks;
  MagicaVoxel import exists in `isometer-mesh/src/bake/vox.rs`), stamped at a
  placement.
- **Pour and ignite** run §11.5 from a point with a chosen amount.
- **Preview.** A brush computes locally and shows a ghost to its seat only.
  Commit sends the edit; the host admits it against the revision it was
  previewed at, refusing it as stale if a hunk or brick it touches changed.
- **Fiction from the GM.** An edit the GM means as an in-world event (the
  ogre hits the pillar) is issued as `EditBy::Actor` for a body the GM controls,
  and deeds follow.
- **Undo** appends the inverse: an edit's receipt holds its `VoxelPatch`
  (§6.1), so its inverse is an exact write of the previous values; a split's
  inverse merges the children into the recorded parent content. The log is
  never rewritten. A branch to try something is a fork (Record 4).
- **Several GMs** commit in log order; the stale rule settles collisions.
- **Sim off** (VTT 1): the store, footprints, splits, islands and the
  geometric half of admission run as they do with the sim on (§6.1). Hunks
  have no books, and turning the sim on reads them into the ledger.

## 13. Boundaries

| Crate | Holds |
| --- | --- |
| `isometer-core` | `HunkContent`, `Placement`, `Orientation`, the footprint, components and split, the guarded fixed-point helpers, `MOTION_SCALE` |
| `isometer-space` | The occupancy view and its revision, edits and shapes, cuts and stamps, islands, the snap and the geometric half of admission, the sight ray cover reads, place re-derivation. Runs with the sim off |
| `nisus` (seiche) | The site store: baseline and deviation bricks under one revision, patches, dirty sets |
| `cosmograph` | Hunk books and sources, the ledger half of admission, deeds and attribution, edits as provenance, custody, the cell-grain state and its CPU reference for fire and fluids. No render crate (World 6) |
| `conatus` (seiche) | Voxel colliders per content, joints, f32 proposals |
| `modulus` (seiche) | The brick walk with a pointer base, atlas slots for terrain and for content |
| field substrate crate (name pending) | Cell-grain CubeCL kernels equal to the CPU reference |
| `isometer-render`, `isometer` | The shared body pass: instances, the box march, the skinned pass, the sprite bake, picking |
| `isometer-lens` | Atlas allocations, the occlusion volume, the tracer |
| `tenant` (seiche) | `HostDevice`, `LightBlock`, `Camera`; plain data |
| `isocosm-core` | `Lattice`, `Square`, `Spot`, `SquareReading`; pure |
| `isocosm-system` | Square readings per edition, section statistics, `WorldEffect` emission from procedures |
| `isocosm-native`, `isonetry` | Edit rights on seat grants; edit, placement and split events on the DM-authority log |

`mesocosm-runtime`'s tactile adapter (`voxel_profile.rs`, `tactile.rs`),
which syncs ground to a conatus voxel collider, moves to a shared crate so
the VTT host reaches it.

## 14. Invariants and edge cases

**Invariants**

1. One voxel pitch and one material id space, 0 to 63, across `Ground`,
   hunks, tissues and fluids.
2. Content is immutable and content-addressed in house brick order; a change
   makes new content.
3. Authority holds integers only: 1/65 536 positions, Q30 quats, cube
   rotations, fluid amounts in ledger units.
4. Rotation applies to pivot-relative offsets; translation is added after.
5. A resting hunk is a cube rotation on whole cells (case 1310). Resting
   footprints are disjoint from each other and from store solid.
6. Matter is conserved across carve, split, lift, weld, burn, flow, rubble
   pooling and conjuration, with sources labelled and every carve naming
   where its matter goes.
7. Ids are never reused; split order is deterministic.
8. Every reader stamps the view revision it read (Stack 6, owed with SP6).
9. Living parts are never carved (case 1307).
10. The lattice never moves (case 1308).
11. Settling rules depend on world rules, never on load, and in exact worlds
    never on who is watching.
12. The volume is read from the store and never replayed; islands are found
    once and recorded (case 1312).
13. No rule reads a render structure.
14. Baseline water is counted by no account and is never in cell state
    (case 1316).
15. A shown pose is presentation: nothing in the log, the view or a rule
    reads it (case 1317).

**Edge cases**

- A hunk over the size cap (a felled tower) lifts as several joined `Fixed`.
- A hunk across a site border belongs to its pivot's site; its footprint is
  read across through the frame relation, as edits are (ruling 414).
- A snap whose every candidate inside the search radius is blocked is
  refused; the hunk takes the integer settle from its last admitted
  placement.
- A snap can turn a hunk visibly, up to 62.8°. Box-like content rests within
  a few degrees unaided (probe, §9).
- A component of zero voxels after a carve is tombstoned.
- A space dug below the site's water level floods to the level and stops.
- A peer that joins while hunks are moving shows them from rest until the
  next admission.
- A derived hunk that returns to its generated content and placement has its
  deviation dropped.
- A conjured wall cut through before it expires returns only its remaining
  cells.
- A fluid poured into a space too small for it overflows by the basin solve
  into the next connected air; past the site edge it crosses through the
  border relation.
- A body inside a filled shape is displaced by `DisplaceLoose` to the nearest
  spot by the arrival search, or the fill refuses those cells.
- Old saves have no hunks, cell channels or edit rights and load with them
  empty under a schema bump (Schema 9); their edit lists build deviation
  bricks once.

## 15. Open

- **The field substrate crate's name**, which stays with that brief's
  naming round.
- **Provisional defaults** in §16, each with the measurement that fixes it.
- **Seiche's plan** for §17, in that repository.

## 16. World settings and defaults

Every value is a world setting. Three follow from arithmetic or a ruling,
two from measurement (the hunks plan's H18, with the rest's measurements in
its Findings); the rest are provisional.

| Setting | Default | Basis | Standing |
| --- | --- | --- | --- |
| Hunk size cap, cells a side | 64 | Worst case 512 bricks: 256 KiB, 3% of the 8 MiB atlas, and 262 144 cells. At 128 it is a quarter of the atlas; at 256, twice it. The cap is authority, since it decides where a tower divides, so it cannot follow a device | Derived |
| Connectivity for splits | 6 (faces) | Case 1299 holds part volumes 6-connected | By analogy |
| Cube rotations only, moving too | Off | Case 1306 names it as the setting | Ruled |
| Snap search radius, cells | 8 | Drawn collapsing walls (hunks plan H18): 14 of 66 snaps refused at 2, none at 4, 8 or 16; a snap moves a hunk 5 cells at most | Measured |
| Settle step budget within an act | 900 steps (15 s at 60 Hz) | Drawn collapsing walls (H18) slept within 615 steps, 550 at the 95th percentile and 344 at the median; the first probe's crate slept inside 200, a stacked pair inside 300 | Measured |
| Island flood budget, cells | 1 048 576 | Has to exceed the largest structure meant to fall whole. A flood at the budget takes 1.03 s on the cloud build machine, 0.23 s at 2^18 (H18); no world generates a town into the store yet | Provisional; measured on a floating block |
| Rubble threshold, voxels | Under 27 | Smaller than a 3³ block | Provisional |
| Rubble cap per site, hunks | 4 096 | 704 KiB of instances and 2 MiB of content at the cap, one draw; on a software adapter a steady frame takes 113 ms against 0.7 ms for one piece (H18) | Provisional; measure frame cost on a card once a host draws hunks |
| Weld | On | Case 1310 makes it total | Provisional |
| Square blocked | Solid fraction of the body-height band at or over 1/2 | Edition packs override per size | Provisional; check each edition's printed examples |
| Square difficult | Floor covered at or over 1/4 | As above | Provisional |
| Active cells per site | 262 144 | 6 bytes a cell across heat, amount and material: 1.5 MiB. A tick's passes at the cap take 54 ms on a software adapter and 52 ms in the CPU reference (H18) | Provisional; measured on a software adapter |
| Settle count, ticks | 8 | None | Provisional |
| Player table hand out of initiative | `Owned`, `arrange` | §12.2 | Provisional |
| Peer simulation between admissions, per peer | On | Case 1317 | Ruled |
| Ease time to an admitted placement, per peer | 200 ms | None | Provisional; judge by eye on a collapsing wall once a host draws hunks |

The speed bound on admission is not a setting: it is free fall over one tick
plus a margin, and follows from the tick length the host runs the site at.
The snap angle of the first draft is gone with case 1310.

## 17. What Seiche owes

These are another repository's changes and need a plan there, as the nested
path already does. Stack 5, 8 and 9 said "mere's" of `tenant`, the atlas and
nisus; all three have been Seiche's since the engine split of 2026-11-07.

| Crate | Addition |
| --- | --- |
| `conatus` | Joints (fixed, hinge, ball) in the body vocabulary and `BodyCommand`. A shared voxel shape handle: `ColliderDesc` owns `occupied: Vec<[i32; 3]>`, 12 bytes a cell, cloned per spawn. Mass by material: one collider per material under one body, or explicit mass properties on `BodyDesc` |
| `modulus` | A pointer base in `BrickTraceSpace` and `BRICK_DDA_WGSL` (a shader ABI change). A second slot key space with eviction beside `BrickMap`'s `[i16; 3]` grid. Later the nested 4×4×4 path |
| `nisus` | The site store of §6.1 over `VoxelChunk`'s revisions and patches |
| `tenant` | Its kiss3d wrapper deleted and the dependency dropped; `HostDevice`, `LightBlock` and `Camera` stay as plain data (case 1314) |
| `numen` | Nothing; the field crate is the wing's |
