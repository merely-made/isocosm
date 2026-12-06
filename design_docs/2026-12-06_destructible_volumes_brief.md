# Pieces: oriented voxel volumes and a destructible board

**Status:** 2026-12-06. Cases 1305 to 1308 rule the renderer, orientation in
authority, living parts and the board's fixed lattice. The names in §4 are
before Mark in a naming round. The rest is the specification those cases sit
in; §15 lists what is still open.

**For:** Mark's question on Teardown's voxel framework, "What would that
require?", and his follow-up on a destructible battle map. It says what the
code already holds, specifies loose voxel volumes (pieces) over the world
grid, and specifies the destructible board and the table side over them. It
writes as the implementer: types, invariants, boundaries and edge cases.

Sources read: `doctrine.md` (Stack 5 to 9, Presentation 1, 2, 5, 6, World 6
and 7, Bodies 2, 12, 13, Processes 2, 15, 17, Schema 4, VTT 1 to 4 and 8,
Naming 3), the field substrate brief
(`mesocosm/design_docs/2026-12-03_field_substrate_brief.md`), the article
named in §1, and the code named in §3.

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

## 2. Rulings

| Case | Ruling | Doctrine |
| --- | --- | --- |
| 1305 | Bodies and pieces draw by box raster with a fragment march under `tenant`, joined to traced terrain by depth; body parts join that pass | Refines Stack 8 |
| 1306 | Pieces are loose voxel volumes beside the world grid; orientation is a free fixed-point quaternion while moving and snaps to a cube rotation at rest; cube-only is a world setting | New, Stack 15 |
| 1307 | Living parts are never carved; wounds show through a presentation mask; a severed part lies as pieces | Applies Bodies 12, refines Bodies 13 |
| 1308 | The board's squares are a fixed lattice over the volume; spells and actions edit the volume; destroying owned matter is a deed | Refines VTT 1 |
| Pending | The names (§4), in a naming round | Naming 3 |

## 3. What the code holds

The world grid, bodies, physics and both render paths exist. Pieces, free
rotation, splitting, cell-grain fire and fluids do not.

| Piece of the stack | Where | What it gives | Gap |
| --- | --- | --- | --- |
| World grid | `isometer-core/src/ground.rs`, `ground/brick.rs` | 8³ bricks of `u8` world-local materials (max 63), one revision, dirty-brick drain | Only holder of solid matter |
| Edits | `isometer-space/src/edit/` | Sphere, box and route carve or fill, exact in doubled integers, a cell inside when its centre is; mass to the carver (World 7) | `Ground` only |
| Places | `isometer-space/src/places/` | Patches, passages, walk cost, voxel sight ray (Stack 6) | Re-derive from `Ground` only |
| Body geometry | `isometer-core/src/body.rs` | Part tree; a part is a `VolumeRef` (32-byte content address), half-extent, pivot and `Attachment { parent, offset, yaw }`, integers and quarter turns | No free rotation; parts exist only in bodies |
| Part voxels | `isometer-mesh/src/volume.rs`, `isometer/src/volumes.rs` | `Volume { size, voxels }`, `VolumeMap`, solid or generated fill per declared extent | Presentation palette, not world materials |
| Sim pose | `cosmograph/src/spatial.rs`, `spatial/embodiment.rs` | `Pose { at, yaw, feet }` (feet at 1/1024); part boxes checked against terrain and residents; minute handback | Rigid quarter-turn poses, boxes |
| Physics | seiche `conatus`; `eponym-motion/src/solver.rs`; `mesocosm-runtime/src/tactile.rs` | Rapier inside conatus; the ground already a voxel collider; f32 outcomes quantized at `MOTION_SCALE` (65 536) before admission | No dynamic voxel bodies |
| Terrain render | `isometer-lens/src/tracer.rs`, `bricks.rs` | Fragment-only tracer over `modulus::BrickMap` and mere's atlas; `examples/resident_ground.rs` has conatus patch an atlas allocation the tracer reads without a CPU upload | One grid in world axes |
| Body render | `isometer-render/src/live_body*`, kiss3d under `tenant` | Lit raster bodies on a transparent target layered over traced colour | Replaced by case 1305 |
| Board | `isocosm-core/src/encounter_board.rs`, `map.rs`, `event.rs` | `EncounterBoard { cells_per_square, cells, tokens }` in base cells; the sim-off map's tile layers, props among them | Reads terrain only |
| Spells | `isocosm-system/src/active_effects/` | Definitions with range, duration and edition; procedures that charge, project and expire | Emit sheet changes only |
| Session | `isonetry/src/session/` | DM-authority ordered log, pure `apply`, ownership checked per token on every peer message | Tokens only |

## 4. Names

These are the names put to Mark in the round, each with the recommended
word; until he answers they are working labels. "Volume" already names
`isometer_mesh::Volume` (a part's voxels), `isometer_space::Volume` (a site
window, which `embodiment` checks bodies against) and the world's matter in
World 7, so the new thing takes its own word. "Turn" is not used: it is an
initiative turn.

| Name | Sense |
| --- | --- |
| piece | A loose voxel volume beside the world grid: a crate, a door, rubble, lifted rock, a severed part |
| orientation | A piece's rotation: a cube rotation or a quat |
| cube rotation | One of the 24 rotations of the cube, exact as a signed axis permutation |
| quat | A unit quaternion in fixed point |
| placement | A piece's pivot position and orientation |
| footprint | The world cells a piece occupies: solid (centre sampled) or contact (conservative) |
| occupancy view | `Ground` and every footprint and fluid cell, read as one grid |
| rubble | A piece under a voxel-count threshold that neither blocks nor splits places |
| weld | Stamping a resting piece back into `Ground` |

## 5. Pieces

A piece is immutable content plus an integer placement. Everything
authoritative is integer; floats live only in conatus and the renderer.

```rust
// isometer-core: pure, integer, no wgpu.

/// Stable within a site, never reused; the site's record allocates it.
pub struct PieceId(pub u64);

/// The 24 rotations of the cube, applied as a signed axis permutation.
pub struct CubeRotation(u8); // 0..24

/// Unit quaternion in Q2.30 (1.0 = 1 << 30), canonical sign: w > 0, or
/// w == 0 and the first non-zero of x, y, z positive.
pub struct Quat { pub w: i32, pub x: i32, pub y: i32, pub z: i32 }

pub enum Orientation { Cube(CubeRotation), Free(Quat) }

/// Pivot in base cells at 1/65_536 (MOTION_SCALE, shared with eponym-play).
pub struct Placement { pub at: [i64; 3], pub orientation: Orientation }

/// The same 8³ `Brick` type `Ground` uses, with the same material ids.
pub struct PieceContent {
    pub size: [u32; 3],     // each axis <= a world setting, 256 by default
    pub bricks: Vec<Brick>, // ceil(size / 8) grid, z-major
}

pub struct Piece {
    pub id: PieceId,
    pub content: VolumeRef,  // hash of PieceContent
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
    Held { by: (BodyKey, PartId), grip: [i64; 3] },
}
pub enum Support { Ground, Piece(PieceId), Body(BodyKey) }

pub struct Joint { pub a: Anchor, pub b: Anchor, pub kind: JointKind }
pub enum Anchor { Ground([i64; 3]), Piece(PieceId, [i64; 3]) }
/// Angles in 1/65_536 of a full turn.
pub enum JointKind { Fixed, Hinge { axis: CubeRotation, min: i32, max: i32 }, Ball }
```

Arithmetic lives in shared guarded helpers that the CPU reference and any
kernel call alike: raw `/`, `%` and variable shifts are undefined on some
CubeCL paths (field substrate brief §7).

- **Compose:** the Hamilton product in `i64` (each term Q60), summed, shifted
  30 with rounding, then renormalized: `n = isqrt(Σ c²)`, `c' = (c << 30) / n`
  in `i128` with rounded division, then the canonical sign.
- **Rotate:** a 3×3 Q30 matrix built from the quat, applied in `i128` to
  pivot-relative local offsets only, rounded half away from zero; the
  translation is added after. Offsets stay under 2²⁴ units at the default
  size cap, so one rotation's rounding stays under one unit (1/65 536 voxel).
- **Cube path:** `Cube` applies as a signed permutation and is exact. Body
  `Yaw` quarter turns map onto `CubeRotation` without loss.
- **Snap (case 1306):** at admission of a resting placement, a `Free` quat
  within the snap angle (world setting) of a cube rotation becomes `Cube`.
  With the cube-only setting, every admitted placement is `Cube`: a moving
  piece is admitted at its nearest cube rotation and conatus is re-seeded
  from it.
- **Quantize from conatus:** position × 65 536 rounded, quat × 2³⁰ rounded,
  renormalized, canonical.
- **One material space:** piece bricks hold `Ground`'s world-local ids, so
  lifting rock into a piece or welding rubble back is a byte copy. Colour per
  object is presentation, keyed by origin.

## 6. Footprints and the occupancy view

A footprint is computed from (content, placement) and never stored. Every
reader that consults `Ground` today consults the occupancy view.

- **Solid footprint:** world cell `c` is in it when `c`'s centre, mapped to
  local space by the inverse placement, lands in a solid voxel (half-open
  `[0, size)` after floor). This is the edit rule, so carving and occupancy
  agree. Standing, places and sight read it.
- **Contact footprint:** cells whose box intersects any solid voxel's
  oriented box, by separating axes in fixed point on surface voxels only. It
  closes the gaps centre sampling leaves in a one-voxel plank at 45°.
  Blocking and clearance read it. Solid ⊆ contact.
- Both come out as per-column `[y0, y1)` runs tagged with material, the shape
  `edit/shape.rs` already produces, and are cached by (content, placement).
- **The view:** `isometer-space` holds `Ground`, the footprints and the fluid
  cells (§11.5) with one revision, the tuple (ground revision, piece-set
  revision, fluid revision). A move, split or flow marks dirty every brick its
  old and new contact footprint touches; places re-derive from those as they
  do for carves today. A resting crate is a surface to stand on and climb.
- **Resting invariant:** resting solid footprints are disjoint from each other
  and from `Ground` solid; contact footprints may touch (a cup on a table).
  Moving pieces are not checked; admission checks the end state.
- **Rubble:** a piece under the rubble threshold (world setting) neither
  blocks nor splits places. Places read it as roughness; the board reads it as
  difficult terrain.

## 7. Destruction and splitting

1. **Carve a piece.** An edit stays a shape in site frame. Each voxel whose
   world centre lies in the shape becomes air; the doubled-integer shape test
   generalizes to the 1/65 536 scale. Removed mass goes to the carver (World
   7). The record keeps the edit as an asserted fact keyed by
   `(PieceId, revision)`.
2. **Components.** Face-connected (6-neighbour) components of the remaining
   solid, by union-find seeded from the bricks the carve touched, flooded
   only when the cut reaches across; 18 and 26 are settings.
3. **Who keeps the id.** The component holding the joint anchors or the
   support contact; else the largest by voxel count; ties to the smallest
   minimum voxel index in (z, y, x). Others take new ids from the site counter
   in that order.
4. **Children.** Each is cropped to its bounding bricks with new content. Its
   pivot is the mass-weighted centroid, in integers from per-material masses
   the sim supplies (Stack 5). Its placement keeps every voxel's world
   position: `at' = at + R · (crop_offset + pivot' − pivot)`. The sim's ledger
   splits the parent's lots by voxels per material, exactly.
5. **Joints.** A joint whose anchor voxel was carved goes; one whose anchor
   sits in a child moves to it.
6. **Velocity** is inherited at each child's pivot, in conatus only.
7. **Cause.** Children inherit the parent's `cause`, or take the carving act
   when the parent was resting.

**Islands in `Ground`.** After a `Ground` carve, a flood over solid from the
cells bordering the cut, under a cell budget (world setting), finds
components touching neither the site datum nor a non-resident chunk. Each
becomes a piece: its cells leave `Ground`, its bytes become content, its lots
move with it, and its `cause` is the carving act. A flood that reaches the
budget counts as anchored, so a search limit never makes a collapse.

**Strength** is connectivity only. Load rules (span, material strength) enter
as declared matter processes (Processes 15) writing voxels to air through the
same path.

**Weld.** A resting piece in a cube rotation with its pivot on whole cells may
weld into `Ground` (world setting); its lots go with it.

**Rubble cap.** Past a per-site count of rubble pieces (world setting) the
smallest weld where they lie, or, with welding off, pass to a site rubble
account with their lots.

## 8. Bodies (case 1307)

- **Rest pose as built.** Parts keep `VolumeRef`, half-extent, pivot and
  quarter-turn attachments; centre of mass, boxes and balance stay exact.
- **Posed placement.** A living part's placement is the root's composed down
  its chain with the articulation's joint angles (joint ball, case 1298).
  Authority keeps `spatial::Pose` and box checks in `embodiment`; per-part
  fixed-point placements are computed where a reading needs one: a held
  piece, a severed part's drop, the march pass's instances.
- **Never carved.** Physiology never writes geometry and a part keeps its
  lost cells (Bodies 12). Damage shows through a presentation mask per part:
  a seeded choice of voxels, keyed by (body, part, wound count), hidden in the
  march pass. No document changes.
- **Severing.** When a part loses every cell its subtree is tombstoned as now,
  and each part in it becomes a piece at its posed placement, joined to its
  neighbours by `Ball` joints mirroring the attachments, origin `(body, part)`.
  A carcass stays pieces and can be carved (butchering is a carve). A fragment
  of a lineage that regrows from fragments (Bodies 13) re-roots as a seedling
  body once the arrival search places it; until then it lies as pieces, and a
  refused placement never undoes the native act (Mesocosm 4, Method 8).
- **Held pieces** take their placement from the holding part and the grip.
  They leave the occupancy view while held; their contact footprint joins the
  holder's blocker set, so a carried pole still blocks a doorway.

## 9. Physics and admission

- **Colliders.** One voxel collider per content ref, shared across instances,
  built from its bricks; mass and inertia from the sim's per-material masses.
  Joints map to conatus joints. Buoyancy reads submerged voxels against the
  fluid cells.
- **Stepping.** In view, the foreground steps conatus at 60 Hz as for bodies
  (`spatial/handback.rs`). At a tick boundary, or when an act resolves in held
  turns, each moved piece is quantized and handed back.
- **Admission.** Content revision matches; the solid footprint is clear of
  `Ground` solid and other resting footprints; a resting piece has the support
  it names; displacement since the last admitted placement is within a speed
  bound (world setting). Accepted placements are facts; a refused one leaves
  the piece at its last admitted placement and the refusal is recorded.
- **Peers.** Admitted placements, edits and splits ride the DM-authority log;
  peers replay them without physics.
- **Out of view** nothing steps. A piece still moving when its site leaves
  view drops in whole cells along −y, orientation kept, until its solid
  footprint has support, in integers on the CPU, and that is admitted.
- **Sim tier.** A piece is matter in the sim's lots, so rot, burning and decay
  run as declared processes and write voxels to air through the carve path.

## 10. Rendering (case 1305)

Teardown's primary pass is a raster pass, so it joins the traced terrain by
depth the way bodies do today.

- **Storage.** Piece and part content lives as 8³ bricks in mere's atlas
  beside terrain. Each content ref gets a pointer grid (`ceil(size / 8)³`
  slots) and its bricks, refcounted by instances, so identical crates share
  one upload. A split uploads only the children; the parent frees at zero.
  GPU-proposed carves patch allocations as `resident_ground` already does.
- **Instances.** Per piece or living part per frame: the world-to-local 3×4
  f32 matrix, built from the fixed-point placement relative to the camera
  origin, the size, the pointer-grid base, a tint index and the damage-mask
  seed. Only this buffer changes while things move.
- **The pass.** An instanced unit cube scaled to each box, depth-tested
  against the traced terrain's depth. The fragment shader starts at the front
  face (or the camera, if inside), walks the pointer grid then voxels with the
  tracer's WGSL walk, and on a hit writes colour, the entered face's normal
  rotated to world, and `frag_depth`. Writing depth turns off early depth
  rejection, so instances are drawn front to back. The 2:1 dimetric camera is
  orthographic: rays are parallel, as in the terrain walk.
- **Ladder (Presentation 2).** Content mips by 2³ reduction (the most massive
  material wins), matching terrain grains. Below a projected size a piece or
  body draws as a baked sprite through the existing sprite path.
- **Occlusion.** A one-bit-per-cell world volume over the examined ring (64
  bytes a brick) holds `Ground` solid, solid footprints and posed part boxes,
  rebuilt per dirty brick by a CubeCL kernel. Shadow and ambient-occlusion
  rays, and the board's line of sight, march it under the one light block.
  Presentation 6 still gates shadows on their testing pass.
- **Picking** (Stack 7): a pick ray tests instance boxes, then runs modulus's
  exact CPU walk in the hit thing's local frame.
- **The kiss3d fork.** Bodies draw through it today. What of it remains once
  bodies march is open (§15).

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
body-height band passes one threshold; difficult when rubble or pieces cover
the floor past another; water from fluid depth; hazards from field channels
(fire, cold, acid) at the spot. Cover comes from voxel rays over the
occlusion volume, drawn the way the edition draws lines (5e corner to square,
PF2e centre to centre). Only squares whose columns meet a dirty brick are
re-read.

**Height.** Climbing, jumping and falling read floor differences between
spots in the edition's terms (a climb speed or extra cost, a jump's reach,
falling damage per distance). A blown floor turns a spot into a drop: a body
standing there falls by the edition's rule and lands on the next spot below.

**Stale moves.** A planned move carries the view revision it was read at. If
an edit lands first, the remaining path is re-read; movement already spent
stays spent, and a path the change blocks stops at the last reachable spot.

**Pieces never snap.** They are terrain to the board. A body's square is its
edition size footprint anchored at the square holding its root pivot's column
(ties to lower x, then z). Calling initiative moves nobody; the first held
move walks from the real pose. A piece set moving by an act is stepped to rest
within that act's resolution under a step budget (world setting); one still
moving at the budget is admitted at its last placement and settles when the
round ends and the world advances (VTT 8).

### 11.2 Effects that edit the volume

Edition procedures (Rust procedures and pack Lua alike) emit world effects
beside their sheet deltas. The host admits them through the same edit path
GM tools use (§12), so a spell, an act and a GM brush all land as one kind of
event.

```rust
// isocosm-system emits; isometer-space and cosmograph resolve.
pub enum WorldEffect {
    /// Remove solid inside a shape, optionally only what a section's hit
    /// points no longer hold (§11.3).
    Carve { shape: Shape, limit: Option<u64> },
    /// Add matter. `source` names the account it comes from (§11.4).
    Fill { shape: Shape, material: MaterialKey, mode: FillMode, source: Source,
           expires: Option<Tick> },
    /// Move matter: a carve whose lots become the fill. Nothing is conjured.
    Shift { from: Shape, to: Shape },
    /// A field emitter for the effect's duration (a wall of fire, a fog).
    Emit { channel: Key, shape: Shape, rate: i64, expires: Option<Tick> },
    /// Fluid poured at a point (§11.5).
    Pour { material: MaterialKey, at: [i64; 3], units: u64, source: Source },
    /// Damage to sections of pieces or Ground in a shape (§11.3).
    Strike { shape: Shape, damage: DamageRoll, kind: Key },
    /// Force on pieces (a shove, a gust).
    Push { shape: Shape, impulse: [i64; 3] },
}
pub enum FillMode { AirOnly, DisplaceLoose, ReplaceSoft }
pub enum Source { Shifted, Conjured { effect: EffectId }, Gm { seat: SeatId } }
```

`Shape` extends the edit shapes (sphere, box, route) with an oriented box
and an extruded polyline (a wall along a path with thickness and height),
since edition walls and panels are those. Every shape is in site frame.

### 11.3 Sections and object damage

Editions give objects armour class, hit points or hardness by material and
size. A *section* is the unit an attack damages: the solid of a piece or of
`Ground` inside one square's box on the struck face, its material the most
massive in it. The pack maps material and thickness to the edition's
statistics; the world's material table supplies defaults. Section damage is
kept per (site, square, level) while partial. At zero the section's solid is
carved, then splits and islands follow (§7). An area effect strikes every
section in its template that it has line of effect to, by the edition's rule.
"Blow up a wall to get through" is a strike or a carve that empties a section
in the wall; the squares behind it re-read as open, rubble lands as pieces.

### 11.4 Conjured matter

Processes 15 keeps matter conserved and gives placements from outside the
total a labelled source. A conjured fill draws from a source account named by
its effect; the history carries the label. An effect with a duration keeps
the run list of cells it filled; at expiry each of those cells still holding
the conjured material returns to air and its mass to the source. Cells carved
or moved since are already debited and are skipped. A permanent conjuration
(an edition's instantaneous creation) has no expiry, and its lots join the
world with no owner until one is asserted (Processes 2).

### 11.5 Fire and fluids

Both are cell-grain channels: a new `Grain::Cells` beside the field
substrate's columns, sites and regions, held only in active bricks. Kernels
are integer and bit-equal to the CPU reference, which is the definition
(field substrate brief §7). Draws are SHA-256 keyed by (world seed, cell,
tick). Processes 17's hooks ("fire burning hotter near fire") attach here.

**Fire.** Per cell `heat: u8` and a burning flag. Materials declare an
ignition heat, a burn rate in mass per tick and their products (ash as a
solid fill, smoke as a gas fluid, heat to neighbours). A burning cell spends
its voxel's lots at the burn rate; at zero the voxel becomes its product or
air through the carve path. Spread sums neighbour heat with integer weights;
a cell ignites past its threshold when its draw passes. An effect's emitter
adds heat in its shape for its duration; whether it ignites what it touches
is the edition's rule, declared in the pack. Each connected burning region
carries the act that lit it.

**Fluids.** Per cell an amount in units of 1/1024 of a cell and one fluid
material. A tick moves fluid down into air or the same fluid, then levels it
sideways with integer splits over the four neighbours in an order that
rotates with tick parity, so no direction is favoured; gases move up by the
same rule. Transfers are integer, so mass is exact. A brick with no transfer
for a settle count of ticks sleeps until a neighbour changes. Two fluids
meeting, or a fluid on a reactive solid, run declared conversions (Processes
15): water on lava makes stone. A fluid cell past a depth threshold reads as
water to places (swimmable, not walkable) and to the board (§11.1). Pieces
float when their mass is under the fluid they displace.

**Scale and determinism.** A world rule caps active cells per site. Past it,
and whenever a site leaves view, fluids settle by a basin solve (fill the
connected basin to the level that holds the amount, in integers) and fire
burns out every connected flammable cell inside the region it reached, by the
same burn arithmetic without the per-tick spread. Both are rules, never load
dependent, so every peer settles alike. The basin solve also covers what the
per-cell rule cannot (water rising in a connected vessel).

### 11.6 Consequences for the people around

Destruction reaches residents through what the sim already keeps, by act.

- **Deeds.** A carve, strike or burn debits lots (Processes 2). Its receipt
  names the act, the actor and the owners of every lot debited. Each owner
  gains a deed against the actor, its magnitude read from the lots (mass, and
  worth where the world prices matter), folded into standing (Schema 4, the
  part already built). Ground with no asserted owner yields no victim.
- **Attribution.** Harm from a moving piece, a burning region or flowing
  fluid is the act of its `cause`, kept until the piece rests or the region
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
moving pieces reach the sim as per-tick batches (VTT 1). In held turns an
edit lands within its act's resolution, settles within the step budget, and
the next turn reads the re-read squares. Fire and fluids step on the world
clock in both paces; a held turn sees the state at its start, and the round's
end advances them once (VTT 8).

## 12. The table side

### 12.1 Two hands

```rust
pub enum Hand {
    /// In the fiction: a body does it, under the edition and the sim.
    Act { body: BodyKey },
    /// Outside the fiction: a seat edits the table.
    Table { seat: SeatId },
}
```

**Act.** A character picks up, pushes, drags, opens or breaks a piece as an
edition action (5e's object interaction, PF2e's Interact), within reach and
carrying limits read off the sheet. Lifting makes the piece `Held`; pushing
is a `Push` into conatus; breaking is a strike. Deeds follow.

**Table.** A seat's hand moves, spawns, deletes, carves or fills directly. It
writes no deed and no standing. Matter it makes or removes passes through a
GM source account with the seat in the label (Processes 15's dev-source
pattern), so conservation holds.

### 12.2 Grants

```rust
pub struct Grant {
    pub seat: SeatId,
    pub scope: Scope,
    pub ops: Ops,
    pub until: Option<Tick>,
}
pub enum Scope {
    Everywhere,
    Site(SiteId),
    Places(BTreeSet<PlaceId>),
    Pieces(BTreeSet<PieceId>),
    /// What the seat's characters own, inside places they own (Processes 2).
    Owned,
}
pub struct Ops {
    pub arrange: bool, // move and rotate pieces
    pub spawn: bool,   // stamp prefabs
    pub remove: bool,
    pub carve: bool,
    pub fill: bool,
    pub materials: Option<BTreeSet<MaterialKey>>,
}
```

GM seats hold every grant. A player seat's table hand starts with `Owned`
and `arrange` out of initiative (a world setting turns even that off); a GM
grants more (a builder decorating a keep). Isonetry checks a peer's command
against its grants as it already checks token ownership, and refuses what
falls outside. Visibility of pieces follows Directing 1 and Presentation 7.

### 12.3 GM tools

- **Brushes** are the shapes of §11.2 with carve, fill, shift and paint
  (material replace) modes, a material picker over the world table, and
  snapping to the lattice or to cells.
- **Selection** by box, by place or by piece. Lift cuts a selection out of
  `Ground` into a piece; weld stamps a piece back.
- **Prefabs** are piece content from packs (content-addressed bricks;
  MagicaVoxel import exists in `isometer-mesh/src/bake/vox.rs`), stamped at a
  placement.
- **Pour and ignite** run §11.5 from a point with a chosen amount.
- **Preview.** A brush computes locally and shows a ghost to its seat only.
  Commit sends the edit; the host admits it against the revision it was
  previewed at, refusing it as stale if a piece or brick it touches changed.
- **Fiction from the GM.** An edit the GM means as an in-world event (the
  ogre hits the pillar) is issued as `Hand::Act` for a body the GM controls,
  and deeds follow.
- **Undo** appends the inverse: a carve's receipt holds the removed material
  runs, so its inverse is an exact fill; a split's inverse merges the
  children into the recorded parent content. The log is never rewritten. A
  branch to try something is a fork (Record 4).
- **Several GMs** commit in log order; the stale rule settles collisions.
- **Sim off** (VTT 1): edits are assertions as always; pieces exist without
  lots, and turning the sim on replays them into the ledger.

## 13. Boundaries

| Crate | Holds |
| --- | --- |
| `isometer-core` | `PieceContent`, `Placement`, `Orientation`, footprints, components and split, guarded fixed-point helpers |
| `isometer-space` | The occupancy view and its revision, edit replay onto pieces, islands after `Ground` carves, place re-derivation, shapes |
| `cosmograph` | Piece ids, lots and sources, admission, deeds and attribution, edits as asserted facts, the cell-grain CPU reference for fire and fluids. No render crate (World 6) |
| `conatus` (seiche) | Voxel colliders per content, joints, buoyancy, f32 proposals |
| field substrate crate (name pending) | Cell-grain CubeCL kernels equal to the CPU reference |
| `isometer-lens` / `tenant` | Atlas allocations, instances, the march pass, the occlusion volume, picking |
| `isocosm-core` | `Lattice`, `Square`, `Spot`, `SquareReading`, `Hand`; pure |
| `isocosm-system` | Square readings per edition, section statistics, `WorldEffect` emission from procedures |
| `isonetry` | Grants, edit, placement and split events on the DM-authority log |

## 14. Invariants and edge cases

**Invariants**

1. One voxel pitch and one material id space across `Ground` and pieces.
2. Content is immutable and content-addressed; a change makes new content.
3. Authority holds integers only: 1/65 536 positions, Q30 quats, cube
   rotations, 1/1024 fluid units.
4. Rotation applies to pivot-relative offsets; translation is added after.
5. Resting solid footprints are disjoint from each other and from `Ground`.
6. Matter is conserved across carve, split, lift, weld, burn, flow, rubble
   pooling and conjuration, with sources labelled.
7. Ids are never reused; split order is deterministic.
8. Every reader stamps the view revision it read (Stack 6, owed with SP6).
9. Living parts are never carved (case 1307).
10. The lattice never moves (case 1308).
11. Settling rules depend on world rules, never on load.

**Edge cases**

- A piece over the size cap (a felled tower) lifts as several joined `Fixed`.
- A piece across a site border belongs to its pivot's site; its footprint is
  read across through the frame relation, as edits are (ruling 414).
- A footprint reaching a non-resident chunk defers those cells; admission
  refuses a move into one.
- A component of zero voxels after a carve is tombstoned.
- A conjured wall cut through before it expires returns only its remaining
  cells.
- A fluid poured into a space too small for it overflows by the basin solve
  into the next connected air; past the site edge it crosses through the
  border relation.
- A body inside a filled shape is displaced by `DisplaceLoose` to the nearest
  spot by the arrival search, or the fill refuses those cells.
- Old saves have no pieces, cell channels or grants and load with them empty
  under a schema bump (Schema 9).

## 15. Open

- What remains of the kiss3d fork once bodies march (case 1305).
- `Grain::Cells` joins the field substrate's grains; its crate's name waits on
  that brief's naming round.
- Default values for the world settings named here: size cap, snap angle,
  connectivity, island budget, rubble threshold and cap, step budget, square
  thresholds, active-cell cap, settle count.
