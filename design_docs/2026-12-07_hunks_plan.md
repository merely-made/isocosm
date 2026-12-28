# Hunks and the destructible board: implementation plan

**Status · 2026-12-20:** H21–H22 replace H7/H15/H19 scheduling and lifetime rules, not their accounting, snap or admission checks. H22 fidelity is ruled in D12. Both targets remain open.

**Status:** 2026-12-13: H20 connects the 5e procedures and the Family
board under cases 1367–1371. H1 to H19 are built and D1 to D11 are
answered (Decisions); Seiche's S1 to S5 have landed (Progress). H19 is the
table's own wiring that Mark asked for on 2026-12-10, built on the option
D10 then chose. No question is open. The design is
`2026-12-06_destructible_volumes_brief.md` (the brief), ruled by cases 1305
to 1317, with no design fork open. Read at `b90a2dd`, Seiche at `552ee68`.

**For:** building the brief whole: hunks over the world grid, the stored
site volume, splitting and islands, physics and admission, the march in
isometer's shared body pass, the skinned pass, the kiss3d fork's removal,
the destructible board, world effects, fire and fluids, the table side and
what peers draw. It is written for an implementer working without this
project's conversation, under Mark's workflow of 2026-12-03: decisions are
made in the project, the implementer builds from a plan, the work is
reviewed in the project.

Not here: Seiche's own changes, which need a plan in that repository
("What Seiche lands" states what this plan requires of it); the field
substrate's column, site and region grains (the field substrate brief); the
content of creature lineages (the creature lineages brief), which only
meets this plan at the skinned pass.

No name is coined (Naming 3). Names come from cases 1309, 1314 and 1315 and
from the brief. A name the work turns out to need goes to Questions.

## Constraints

- **The brief is the specification.** Types, invariants and edge cases are
  in its §5 to §14 and are not restated here. Where code and brief disagree,
  stop and write a finding; where the brief is silent on something that
  changes behaviour, write a question (`hunks D<n>`) and leave it for Mark.
  The implementer writes no case and edits no doctrine statement.
- **Authority is integer.** No `f32` or `f64` in `isometer-core`,
  `isometer-space` or `cosmograph` hunk code. Floats live in conatus and the
  render crates.
- **Purity.** `isocosm-core` takes no `wgpu`, `iroh`, genet crate or file
  I/O. `isometer-core` and `isometer-space` stay wgpu-free. `cosmograph`
  takes no render crate (World 6). No rule reads a render structure.
- **Hashes.** Hunk content is hashed in house brick order (y-major, then z,
  then x). Anything that changes a save bumps the schema and loads older
  saves (Schema 9).
- **Seiche is a git dependency on its `main`.** A phase that needs a Seiche
  change names its seam (S1 to S5) and starts when that seam is on Seiche's
  `main`. No product patch goes in `.cargo/config.toml`.
- **Licences.** Shared crates are MPL-2.0 and the `isocosm-*` crates MIT OR
  Apache-2.0. Code does not move between them by copying (Licensing 3).
- **Files stay under 600 lines**, split along seams the code already has.
- **Tests are draws** (case 15): a done-condition is checked over seeded
  draws from a generator under a seed nobody chose, never over a hand-built
  instance alone.
- **Feature-gated code.** Every campaign feature is `default = []`. Run
  `cargo check --workspace --all-features --all-targets` in each touched
  workspace, and `prek run --all-files`, before each landing.
- **Git.** Commit to `main` and push. No pull requests, no attribution
  trailers.
- **Every value in the brief's §16 is a world setting** or, where marked, a
  per-peer setting. None is a constant in code.

## What Seiche lands

These are requirements on another repository. Its plan is written there:
seiche `design_docs/seiche_docs/implementation_strategy/2026-12-08_hunk_seams_plan.md`.
Each seam is done when it is on Seiche's `main` with its own tests.

| Seam | Crate | What this plan needs from it |
| --- | --- | --- |
| S1 | `nisus` | A sparse brick store keyed by brick coordinate under one revision: read a brick, write cells under `apply_edits(expected_revision, ..)` returning a `VoxelPatch` with previous values, drain a dirty set. `VoxelChunk` is dense today |
| S2 | `conatus` | Joints in the body vocabulary and `BodyCommand`: fixed, hinge with an axis and limits, ball. Spawn, remove, and report broken |
| S3 | `conatus` | A voxel shape handle shared across bodies, built once per content. Mass by material: either colliders per material under one body or explicit mass properties on `BodyDesc` |
| S4 | `modulus` | A pointer base in `BrickTraceSpace` and `BRICK_DDA_WGSL`, so one atlas serves many pointer grids. A second slot key space for content beside `BrickMap`'s `[i16; 3]` grid, with eviction |
| S5 | `tenant` | `HostDevice`, `LightBlock` (sun, ambient, points) and `Camera` as plain data with wgpu the only dependency. `Tenant`, `PaletteMesh`, the frame encoder and the kiss3d dependency removed |

The nested 4×4×4 path (Mark, 2026-11-16) is Seiche's later work. This plan
stores parts and hunks as 8³ bricks and does not wait for it.

## Phases

Each phase names what it needs. Nothing else orders them.

### H1. Hunk types and integer arithmetic

In `isometer-core`, a `hunk` module beside `ground` and `body`: `HunkId`
with its two ranges, `CubeRotation`, `Quat`, `Orientation`, `Placement`,
`HunkContent`, `Hunk`, `Rest`, `Support`, `Joint` (brief §5). `MOTION_SCALE`
is defined here and `eponym_play` re-exports it. The guarded division,
remainder and shift helpers get one module here, and
`legs::rotation::Rotation` shares its rounding helper with the quat.

Done when, over drawn inputs:

- The 24 cube rotations close under composition, each has its inverse, and
  every `Yaw` maps to one without loss.
- Quat compose and rotate match an exact rational reference to within one
  unit per operation, and the canonical sign is stable under a round trip.
- The nearest cube rotation of each cube rotation's own quat is itself, and
  ties resolve to the lowest index.
- A content's `VolumeRef` is the same on every target the workspace builds
  for, checked against one digest recorded in the test.
- A resting hunk's footprint equals its voxel set mapped cell for cell.
- `eponym_play::MOTION_SCALE` still resolves for its 20 present users.

### H2. Edits by content and the new shapes

In `isometer-space/src/edit/`: `Op::Stamp`, `Shape::Content`,
`Shape::OrientedBox`, `Shape::Wall` (brief §6.2), each producing the
per-column runs `edit/shape.rs` already produces, by the
centre-in-doubled-integers rule.

Done when every edit serialized before this phase still deserializes to the
same value; a `Carve` then a `Stamp` of the same content at the same place
restores drawn ground byte for byte; and an oriented box at a cube rotation
selects the same cells as the equal `Box`.

### H3. The site store

Needs S1. `isometer-space` reads a site's volume from a `SiteStore`: a brick
is its deviation or else the baseline the lift derives. Writes go through
the revision and return a `VoxelPatch`; a brick equal to its baseline is
dropped. `Simulation::volume` stops replaying `state.edits`, which stays as
provenance. A save holds deviation bricks; an older save's edit list builds
them once at load (brief §6.1). This is the place-graph plan's SP6.

Done when, for drawn worlds with drawn edit histories, the stored volume
equals the replayed volume cell for cell (the replay is kept as the test's
oracle and nowhere else); an edit followed by its patch's inverse leaves no
deviation; a save round trip preserves the volume's hash; and an older save
loads to the same volume it had.

### H4. The hunk table and the occupancy view

Needs H1, H3. The site record holds stored hunks, deviations of derived
ones, content by `VolumeRef` with a count of holders, and joints. The
occupancy view composes the store, resting footprints and fluid cells read
through a trait the sim implements (empty with the sim off). Places, the
sight ray and `embodiment` read the view where they read `Ground` today
(brief §6.3, §6.4).

Done when a resting hunk is standable and blocks the sight ray in drawn
sites; a move re-derives only places whose bricks are dirty, and the result
equals a full re-derivation; a derived hunk costs no stored bytes until it
is disturbed and loses its deviation when returned; and admitting two
overlapping resting footprints is refused.

### H5. Carving, splitting, islands and welding

Needs H2, H4. Components by union-find over 6 neighbours, the id-keeping
rule, children with cropped content and kept world positions, joints
following anchors, the size-cap division, island detection at the carve
against the site with the flood budget, cuts recorded as `Carve` over
`Shape::Content`, weld as `Stamp`, the rubble threshold and cap
(brief §7). `MatterTo` names where each carve's matter goes.

Done when, over drawn carves, ids and content hashes are identical across
runs and across the order bricks were visited; an island found through one
lifted window equals the island found through any other; a flood that
reaches its budget leaves the ground anchored; a component over the cap
divides into pieces within it joined `Fixed`; weld then lift returns the
same content; and voxel counts per material are conserved across every
operation.

### H6. Books, sources and deeds

Needs H5. In `cosmograph`: books by account held against a hunk's id; the
split's sum-preserving division; the four `MatterTo` destinations;
`Edited.by` grown to `EditBy`, an old `None` reading as `Dev` and an old
`Some(id)` as `Actor`; deeds for debited owned lots and none where
`projects/consent.rs` finds authorization; conjured fills from a source
account, with expiry as a cut by content; holding through custody's `Carry`,
`Drop`, `Equip` and `Unequip` (brief §7, §8, §11.4, §11.6).

Done when the sim's conserved total is unchanged across drawn sequences of
carve, split, lift, weld, burn, rubble pooling and conjuration with expiry;
a split's children sum to the parent in every account; a carve of an owned
lot yields exactly one deed per owner and none with consent; a table hand's
edit yields none; and a carried hunk appears in no footprint while its
bounds block its holder's path.

### H7. Physics, the snap and admission

Needs H4, H6, S2, S3. One collider per content, mass from books, joints,
buoyancy as `ApplyForce`, held bodies kinematic. Quantize at handback, snap
at rest, the geometric half of admission in `isometer-space` and the ledger
half in `cosmograph`, moving admissions, the integer settle, the speed
bound (brief §5, §9). `mesocosm-runtime`'s tactile adapter
(`voxel_profile.rs`, `tactile.rs`) moves to a shared crate both hosts reach.

Done when, over drawn collapses, every resting admission is a cube rotation
on whole cells and the resting invariant holds after each; a snap with no
clear candidate is refused and recorded, and the hunk settles from its last
admitted placement; a site that leaves view mid-collapse reaches the same
admitted state on every run; and no admitted displacement exceeds the
bound.

### H8. Severed parts in authority

Needs H5, H6. The authority's integer fill for a part's voxels by case
1299's rule, the tissue-to-material mapping in the world's material table,
severing into hunks at posed placements with `Ball` joints, books from the
part's ledger, carcasses carvable (brief §8).

Done when the authority's fill for drawn parts is identical on every
target; a severed subtree's hunks hold books summing to the parts' ledgers;
living parts are refused as carve targets; and a regrowing fragment lies as
hunks until the arrival search places a seedling.

### H9. The march in the shared body pass

Needs H1, S4. First the rename case 1314 rules: `isometer-lens`'s
`march.wgsl` and `MarchParams` become the heightfield pass. Then, in
`isometer-render`'s `live_body` and `isometer/src/scene/body_pass.rs`:
content uploaded as bricks with a pointer grid per content ref, counted by
instances; the instance buffer; the box pipeline whose fragment stage walks
with modulus's WGSL and writes `frag_depth`; mips; the sprite bake rendering
through the pass; the damage mask; eviction with the mip and sprite
fallback; picking in the hit thing's local frame (brief §10).

Done when, for drawn bodies and hunks at drawn placements, coverage and
depth equal the greedy-mesh pass they replace on the reference adapter;
hunks, bodies and traced terrain occlude each other per pixel in a drawn
scene; identical content draws from one upload; the pass runs within the
WebGL2-class limits the tracer already holds; and a pick returns the same
voxel the CPU walk finds.

### H10. One light block and the occlusion volume

Needs H9, S5. `TraceLight`, `BodyLight` and Mesocosm's
`section::light::Block` are replaced by `tenant::LightBlock`. The tracer,
the march and the sprite bake shade point lights. The occlusion volume is
rebuilt on the CPU per dirty brick, with a CubeCL kernel as its cache where
compute exists (brief §10).

Done when a point light shades terrain, bodies and hunks alike in a drawn
scene; the kernel's volume equals the CPU rebuild bit for bit over drawn
edits; and no crate under `cosmograph` or `isocosm-system` can name the
volume's type.

### H11. The skinned pass and the glTF exporter

Needs H9. One pipeline in `isometer-render`: position, normal, palette
index, four joints and four weights; weights from part membership with a
blend band at joints; a per-body bone matrix buffer; clips sampled from the
motor. An exporter writes glTF from the part tree and the same buffers
(brief §10, creature lineages brief §7.1).

Done when the skinned pass at rest pose covers the same pixels as rigid
parts for drawn bodies; every vertex's weights sum to one; and an exported
file reads back with the same joints, weights and clip samples.

### H12. kiss3d leaves the build

Needs H9, H10, S5. Eponym's client draws its room and body through the
shared body pass; `eponym-client/src/gpu/body.rs` no longer wraps a
`Tenant`.

Done when the `room`, `crossing` and `d1_depth` bins and the `rg3c` test
run on the shared pass; `cargo tree -i kiss3d` finds nothing in the
Mesocosm and Eponym workspaces; and both `duplicates.toml` files have lost
their kiss3d rows.

### H13. The lattice and square readings

Needs H4. `Lattice`, `Square`, `Spot`, `SquareReading` in `isocosm-core`;
readings filled by `isocosm-system` per edition pack (5e SRD and PF2e
today) from the occupancy view; cover and line of effect through
`isometer-space`'s sight ray; stale moves; height (brief §11.1).

Done when distances between drawn squares are unchanged by drawn edits;
only squares over dirty bricks are re-read and the result equals a full
re-read; each edition's cover rule agrees with its printed examples; and a
move planned at an older revision stops at the last reachable spot.

### H14. World effects, sections and conjured matter

Needs H6, H13. `WorldEffect` emission from Rust procedures and pack Lua;
section damage under `SectionKey`; strikes that end in carves with
`MatterTo::Heap`; conjured stamps and their expiry (brief §11.2 to §11.4).
The catalog is whole: every spell, feature and action in the 5e SRD and
PF2e packs is classified as editing matter or not, and each that does emits
its effect.

Done when the classification covers both packs with no entry unread; a
section's damage moves and turns with its hunk and divides at a split;
emptying a section leaves its matter as hunks and rubble with the conserved
total unchanged; and a conjured wall cut before expiry returns only its
remaining cells.

### H15. Fire and fluids

Needs H4, H6. The `Stored` class and the `Cells` grain in the field schema;
heat, the burning flag and fluid amounts as sim state inside the witness,
sparse by brick; the fire rule; the fluid rule in ledger units; baseline
water as a level the site holds (case 1316); sleeping bricks and the join
with store water; conversions; component-local transfer and sleeping (H21);
cell-grain kernels equal to the CPU reference. H21 supersedes the cap and
view-dependent timing in brief §11.5.

Done when, over drawn sites, the sum of cell amounts equals the site's
fluid account after every tick; a space dug below the water level floods to
the level and stops; dropping every device plane rebuilds the same planes
from state; each kernel equals its reference bit for bit; and an exact
world reaches the same state whether or not the site was in view.

### H16. The table side

Needs H6, H13. `EditRight` on case 1059's grants in
`isocosm-native/src/native/seats.rs`; edit, placement and split events on
the DM-authority log, checked against a seat's rights in `isonetry`;
brushes, selection, lift and weld, prefabs, pour and ignite, previews
admitted against their revision, undo by the kept `VoxelPatch`; the sim-off
path (brief §12).

Done when a command outside a seat's rights is refused on the host for
drawn rights and commands; two GMs' colliding commits resolve by log order
with the later refused as stale; undo of any drawn edit restores the prior
volume hash; and the same edits with the sim off produce the same volume.

### H17. What peers draw

Needs H7, H16. Per hunk an admitted placement and a shown pose; local
conatus bodies spawned from logged edits, splits and pushes; easing at each
admission; the two per-peer settings (case 1317, brief §9).

Done when two peers fed the same log hold equal admitted state while their
shown poses differ; the shown pose's type lives in a presentation crate
that `cosmograph` and `isometer-space` cannot depend on; a late joiner
converges at the next admission; and with simulation off a peer shows only
admitted placements and the ease.

### H18. Settings and their measurements

Needs the phase each setting belongs to. Every row of the brief's §16 is a
world or per-peer setting with its default. Each provisional default is
measured as its row says, and the number and its measurement go to
Findings.

Done when no value from §16 is a literal in code outside the defaults
table, and each provisional row has a finding or a question.

### H19. The table steps its hunks and lands edition effects

Needs H7, H14, H16, H18. Added 2026-12-10 on Mark's word that both gaps of
the H18 report "can be addressed": only Mesocosm's round stepped hunks, and
nothing read an edition's emissions.

- **Stepping** (brief §9, §11.7). The table's clock stands between the
  spans a table agrees to and an encounter's rounds, so every admitted
  input that leaves a hunk moving settles it within the world's step
  budget, and every clock advance steps its hunks at each tick: table
  edits, every other native input, edition actions, downtime spans,
  encounter rounds and host command batches. H22 replaces the original viewed-site switch
  with a contact and consequence test independent of seats.
  The placements are commands of the native suffix, so a replica steps
  nothing.
- **Emissions** (brief §11.2 to §11.4). An emission is aimed on its user's
  site and instantiated by the pack's world records on the site's lattice.
  A strike is read into section hits by the pack's section rules, over the
  sections it has line of effect to, and issued as `Command::Strike`;
  every other effect as `Command::Effect`. The 5e attack's resolution and
  the 5e and Ars cast receipts are admitted this way. A record no built
  procedure resolves is used by a GM seat's ruling (D10).

Done when a table edit that heaps rubble leaves nothing moving within its
own admission, by commands a replica replays to the same state, beside the
bare command that leaves it moving; a span steps each tick a hunk moves,
replays by the journal's rule (one advance to each entry's tick) to the
span's own state, and is one advance when nothing moves; every record a bundled pack classifies as
editing matter lands through a ruled use in a world that holds what it
names; a strike breaks the sections it sees and not the wall in their
shadow; and a ruled use is refused to a player seat, for an unclassified
record, and for a strike with no dice.

### H20. Resolve the two 5e spells and show accepted motion (2026-12-13)

The Family table supplies one disclosed site picture to the portable board
and the shared 3D pass. Only the GM authors edition grants, composition
and exceptions. Offers bind the actor, grant, slot and creature identity;
a point or object must belong to the offered site picture. Recheck on
admission. Keep all D10 rulings available with their pack option and dice.

Done when Fire Bolt hits one object or one creature, Shatter uses the same
damage roll for saves and sections, and a support lost through the edition
action leaves inspectable, targetable rubble at its admitted coordinates.
Show the travel without a second simulation or a clock advance. Check
hidden objects, misses, stale cuts, slots, replay and the other editions.
Measure the display against the motion interval on the actual host.

### H21. Connected work and local change

**Replace the two site-wide switches.** Neither a busy site nor a camera
determines the laws of motion. Spatial pages locate data. Connected water,
a burning edge, a load path and a collision neighbourhood have different
boundaries and can cross the same page. Borrow connectivity from the
[Factorio fluids treatment](https://factorio.com/blog/post/fff-416), not
instant equalization for a moving flood. Borrow separation margins and
reconnection from [Folia](https://docs.papermc.io/folia/reference/region-logic/),
not independent campaign times.

**Cells.** In `cells/step.rs` replace the all-awake site window with
component-local work. Index hydraulic openings and frontiers between bricks,
including dry neighbours reachable on the next transfer. Join on a new
opening; recheck connectivity at a closed cut, freeze the old generation
while repartitioning, and invalidate both ends. Crossing a rotated border
transforms direction and position, not the amount. Exchange each boundary
flux once at its due tick. Read opening state; reserve the outgoing amount
and receiving room; commit paired debits and credits in deterministic order.
Keep case 1316's held level distinct from finite pours and finite resting
water. An amount in transit belongs to neither spendable endpoint.

Keep elapsed time and the next input or threshold with a sleeping component.
A changed support, heat source, opening, upstream transfer or pending act
wakes the affected neighbourhood. Fast-forward only across a proven quiet
interval. Use a basin answer for equilibrium, not to erase travel time.
Allow sparse fronts and dense sweeps to realize the same transfer law.
Under pressure batch and defer work; never advance the committed frontier
past an unresolved interaction. Expose blocked advance and outstanding
work. A player changing a graphics setting cannot change the flood.

**Invalidate what was read.** Replace the global terrain digest as the
authority for the Eponym volume memo. A read records a consistent spatial
root and scoped generations for shape, material, permeability, fluid, heat,
support, light, cover or access as consumed. Include negative reads and
neighbour margins. Cover removal and a threshold for wading have different
dependants. Dirty both sides of a doorway, the old and new hunk footprints,
and every affected coarse summary. Never reuse a generation after page
eviction, branch or restore. Retain unchanged subtrees; a wide global version
is a publication barrier, not a reason every reader must rebuild. Consumers
refresh from the current root if they missed changes. See
[Isometer B–D](2026-12-20_isometer_landscape_plan.md) for scene readers.

**Done when** adding one isolated pour either side of the old active-cell
limit changes neither another pool's arrival curve nor damage or eligibility
downstream, at the default and altered budgets. Repeat with fire, multiple
views and different worker counts. Check a dry breach, resealing, sleeping
baseline, a changing border and an intervention while a transfer is due.
Material changes force fresh volume/places, collision and pick results;
unrelated distant changes do not. Intentionally omit the receiving debit
or one changed generation; each fails even with visually similar water.
Account for active bricks, incident faces, backlog, changed reads, GPU
transfers and end-to-end committed work separately.

### H22. Motion without spectator effects

**Remove** `viewed_sites` as the branch between `AdmitHunks` and
`SettleHunks` and the whole-site ground build in
`cosmograph-host/src/drive/hunks.rs`. Preserve native admission and
recorded outcomes. In collaboration with
`seiche/design_docs/seiche_docs/implementation_strategy/2026-12-20_local_spatial_work_plan.md`,
keep persistent Conatus islands covering swept bounds, joints, supports,
moving terrain, attached loads, possible interactions and a margin until
the next check. Apply integer topology transforms before local conversion.
Rebuild dirty shapes, not the world. Merge before potential contact; split
only after separation is known. A rebase preserves identities, velocities,
sleep and contact continuity. Share this ownership with
[Eponym J2](../eponym/design_docs/2026-10-28_eponym_overlay_plan.md#j2-keep-a-collision-neighbourhood-alive).

D12 permits a simpler path only with a conservative bound through the next
event. Establish the unobstructed sweep, landing support and snap candidates,
arrival interval and absence of consequential changes to heat, fluid,
occupancy or exposure. If the interval straddles an action, the landing could
change a support, an intervening contact is possible, or data is missing,
extend coverage and solve in detail. Re-evaluate on an intervening edit.
Make authority record what it admitted, not a peer's interpolated path.
A rendering lease cannot pin an island into physical activity.

Creatures are not in the islands yet, so the hidden victim below cannot be hit.
[Falling debris](2026-12-28_falling_debris_plan.md) puts them there, on the
solver as it stands or on these islands, whichever lands first.

**Done when** the same requests with zero, one and several spectators yield
the same admitted records, including a viewer arriving during collapse.
Check bridge, hidden victim, deflected rubble, unsupported tower, isolated
fall, changing water, and a moving carrier on a flipped seam. Compare allowed
shortcuts against detailed landing, time and effects; deliberately put an
unseen obstruction in the swept margin to force refusal. Demand the same
outcome on resume and replay. Count rebuilds, queries, bytes and retained
contacts as active sites grow independently of total map area.

## Questions

A question raised during the work takes the next `hunks D<n>`. Each states
what was built meanwhile, so a ruling either confirms it or names the change.

D5 to D9 were answered on 2026-12-10 and D10 and D11 on 2026-12-11
(Decisions). None is open.

## Decisions

Answered by Mark on 2026-12-08, in answer order, all four at once: "agreed
with the recommendations." Each was built as recommended on 2026-12-07
(commit `2024934`), so the code stands as it is.

- **D1, content across a flipped border (2026-12-08):** "agreed with the
  recommendations." The frame relation across a `flipped` border is a
  mirror (ruling 414), and a mirrored hunk is not one of the 24 cube
  rotations, so `Shape::Content` carries `flipped: bool`: false wherever a
  shape is made, set only by `Shape::across`, and content cell `v` is
  mirrored in `x` before the rotation. Offered against a 48-element signed
  permutation type in place of `CubeRotation`, which would need a name.

  Links: area Stack and engine · draws on 414, 1309, stack.5 · summary A content edit read across a flipped border is mirrored by a flag beside its cube rotation, set only by the frame relation.

- **D2, an oriented box across a quarter-turned border (2026-12-08):**
  "agreed with the recommendations." Across a border whose frames differ by
  a quarter turn, the box's quat is turned by the rounded product, since a
  quarter turn's quat has components of √½; no turn, a half turn and a
  mirror stay exact. A cell whose centre lies within about 2⁻²⁹ of a face
  may differ from its home reading. Offered against carrying the frame's
  cube rotation in the shape beside the quat.

  Links: area Stack and engine · draws on 414, stack.5 · summary An oriented box read across a quarter-turned border takes the rounded quat product; other borders stay exact.

- **D3, the wall's reading (2026-12-08):** "agreed with the
  recommendations." A cell is inside a `Wall` when its centre lies within
  `thickness / 2` of a segment across the ground (round joints and ends,
  inclusive, so an odd thickness on a grid line takes the cells either
  side) and its height is at or above the segment's height at the nearest
  point, linear between points, and under that plus `height`.

  Links: area Stack and engine · draws on 1308, stack.5 · summary A wall is the cells within half its thickness of the path across the ground, from the path's height up by its height.

- **D4, `ActId` and `BodyKey` (2026-12-08):** "agreed with the
  recommendations." Brief §5 names both and neither existed;
  `isometer-core` cannot name cosmograph's ids, which are `u64`. Both are
  opaque `u64` newtypes in `isometer_core::hunk`, as an origin tag is opaque
  (Stack 5), and keep the brief's names.

  Links: area Naming · draws on 1314, naming.3, stack.5 · summary ActId and BodyKey keep the brief's names as opaque u64 keys in isometer-core.

Answered by Mark on 2026-12-10, each by its card. D5, D6 and D7 had been
built the other way and were changed that day; D8 chose the form grammar
over the stand-in; D9 confirms what H8 built.

- **D5, where a weld's books go (2026-12-10):** "Out of the total, ground
  holds it." A weld stamps the hunk's content into the site and its books
  leave the conserved total, as a dev carve's do: the ground holds the
  matter once, and a later carve of it credits from the ground as any
  carve of ground does. Rubble welded past the cap goes the same way. With
  welding off, rubble past the cap still passes to the site's rubble
  account with its books, since nothing is stamped. Amends brief §7's
  "its books returning to the place's ledger". Offered against the
  brief's reading, under which a stone welded and carved again entered
  the total twice.

  Links: area World generation · draws on 1310, 1312, world.7 · summary A welded hunk's books leave the conserved total and the ground holds the matter once.

- **D6, an owned lot across a split (2026-12-10):** "Divide by the book
  shares." When a carve splits a hunk, each lot on it divides over the cut
  and the children by the shares of the lot's account in their books
  (largest remainder, seeded ties, as the books divide). The child keeping
  the parent's id keeps the lot's key; each other child gains a lot keyed
  `key#<hunk id>` with the same owners and collectives, its source that
  hunk. Only the cut's share is debited, and only it makes a deed. A hunk
  that goes whole (welded, pooled, taken) debits its lots to what its id
  still holds. Offered against the lot staying on the id and every
  departing child debiting it.

  Links: area Processes and rules · draws on 1305, processes.2 · summary An owned lot divides over a split hunk's pieces by their book shares, and only the cut is debited.

- **D7, deeds toward a polity (2026-12-10):** "A deed toward each
  electorate member." A debited lot owned by a polity records one deed
  against the actor toward each living member of its electorate: the
  lot's representatives where its decision policy names them, else the
  constitution's members. An ended polity yields none, and the actor is
  never a victim of the actor's own act. Offered against a polity gaining
  no deed.

  Links: area Processes and rules · draws on 1305, processes.2, schema.4 · summary Damage to a polity's lot records a deed toward each living member of its electorate.

- **D8, a severed part's primitives (2026-12-10):** "Build the form
  grammar in H8." The creature lineages brief's `express` and `voxelize`
  (§5, §10; cases 1298, 1299, 1303) are built now, and a severed part
  fills from its lineage's own form: primitives from the scoped genes of
  its role and shape, unioned by case 1299's rule. The inscribed
  ellipsoid stays only as `inscribed`, no longer what a part lies as.
  Offered against keeping the ellipsoid until the lineages work.

  Links: area Bodies and anatomy · draws on 1298, 1299, 1303, 1307 · summary A severed part's voxels come from the form grammar's primitives, built in the hunks work.

- **D9, what holds a dead fragment (2026-12-10):** "Keep the entity, hunks
  read it." A severed subtree stays a fragment entity, the ecology's
  carrion, and its parts lie as hunks whose books are its part ledgers
  read in place; a carve debits that ledger, and the hunk goes when the
  part's matter is gone. Built so in H8. Offered against moving the matter
  into hunk books and rot onto the carve path.

  Links: area Ecology · draws on 1307, world.7 · summary A dead fragment stays an entity and its hunks read its part ledgers in place.

- **D10, how a record with no built procedure reaches the world
  (2026-12-11):** "A use for every world record." The packs classify 72
  records as editing matter (70 in `5e-srd`, 2 in `pf2e-srd`), and the
  table resolves weapon attacks, Magic Weapon and Ars self-casts only.
  Every classified record is usable at the table: what a built procedure
  emits is admitted as it resolves, and a GM seat rules the use of any
  record no procedure resolves, aimed on the user's site, with dice where
  the record's strike rolls (`Action::RuleUse`), and maps a pack's
  material names to the world's (`Action::MapMaterial`). Built so in H19.
  Offered against admitting only what procedures emit, and against
  building the 72 casting procedures.

  Links: area The VTT · draws on 1305, vtt.5 · summary Every world effect record a pack classifies is usable at the table, by a GM seat's ruling where no procedure resolves it.

- **D11, the naming round (2026-12-11):** "Take the list." The
  provisional names listed in Progress, with H19's, stand as built: the
  types, commands, keys, crate, features, shader files and constants of
  H3 to H19 and D5 to D9, among them the names that reach saves and the
  wire (the lot key form `key#<hunk id>`, the form gene keys,
  `Command::{Conjure, AdmitHunks, SettleHunks, Strike, Effect, Form}`,
  `Action::{RuleUse, MapMaterial}`). Offered against a round on the names
  that reach saves, packs and the wire, and against a round on every word
  a GM, player or pack author reads.

  Links: area Naming · draws on 1314, naming.3 · summary The hunks build's provisional names stand as built.

- **D12, unattended collapse (2026-12-20), refines stack.15; promoted to case 1388.** Mark:
  "Resolve hazards and possible contacts in detail. Allow simpler paths for isolated debris when landing, timing and downstream effects are bounded. Pay for detailed motion when unsure."
  A camera never selects the physical law.

  Links: area Stack and engine · draws on 1388 · summary Fidelity follows possible contacts and bounded consequences, never a viewer.

## Findings

**2026-12-20 · Conservation missed the time error.** In an isolated
reproduction of the [site switch](../shared/cosmograph/src/cells/step.rs)
with the [cell kernels](../shared/isometer/crates/isometer-space/src/cells/mod.rs),
adding a disconnected pour across the default limit made the first pour
reach the floor immediately. Holding the local stepping law fixed restored
the original height in the enlarged window. All three conserved the amount.
Separately, excluding entirely disconnected inert bricks preserved the
active fields and total accounts. The latter assumes a known active set;
it does not measure wake discovery, preparation, publication or whole-game
throughput.

- **2026-12-20.** `shared/cosmograph/src/cells/step.rs::step_site` chooses basin settling from the length of the laid amount plane. A remote disconnected pour can change local travel time with mass conserved. `operations.rs` and `eponym/crates/eponym-play/src/contract/mode/memo.rs` do not distinguish every material change after a pour. `cosmograph-host/src/drive/hunks.rs::hunk_boundary` selects by viewed sites; `ground` asks for the full footprint. The camera dependency is a code path, not a measured trajectory difference.

- 2026-12-06: `conatus` accepts `ColliderShape::VoxelGrid` on
  `BodyKind::Dynamic`. A scratch probe at Seiche `552ee68` dropped a tilted
  4³ grid onto a fixed 32 by 32 slab and a second onto the first, 600 steps
  at 60 Hz: both slept by step 300, each within 4° of a cube rotation.
- 2026-12-06: `Simulation::volume` replays every `Edited`
  (`shared/cosmograph/src/edits.rs`); uncarved ground is outside the
  conserved total, and `edit_by` adds carved mass to it.
- 2026-12-06: since case 1179 voxel bodies draw through
  `isometer-render::live_body`; kiss3d draws only through
  `eponym-client/src/gpu/body.rs`. No crate calls `add_gltf` or `exports()`.
- 2026-12-07: default materials (`shared/cosmograph/src/map/mod.rs`) have no
  density and no account, so only the dev source edits them. A fluid that
  flows needs both declared.
- 2026-12-07: `isonetry`'s `NetMessage` has no presentation traffic;
  `Whisper` is the only message outside the log.
- 2026-12-07: `nisus` depends on serde alone, so `isometer-space` can take
  it and stay wgpu-free.
- 2026-12-07, H1: compose as the brief specifies it (the product shifted 30
  with rounding, then renormalized from a floored `isqrt`) is within two
  units of the exact normalized product over 400 drawn pairs, and past one
  unit in some: one unit per rounding step, two steps. Rotate stays within
  one unit.
- 2026-12-07, H2: an oriented box's centre is in doubled base cells as its
  half-extents are. With the centre in base cells a box of odd size could
  not equal any `Box`, which H2's done-condition requires.
- 2026-12-07, H2: `Shape::extent` and `Edit::check` take the `Atlas`, which
  answers content by address (`Atlas::content`, none by default), since a
  content shape's cells are its content's. Cosmograph's `View` answers none
  until H4's content table, so the sim refuses edits by content until then.
  Cosmograph's operation geometry, Isocosm's physical map and Eponym's
  terrain input refuse the three new shapes until H14 and H16 route them.
- 2026-12-07: `cargo check --all-features` in the isometer workspace fails
  in `conatus` at Seiche `552ee68`, reached through `isometer-lens`'s
  `resident-ground-receipt` feature: `Tensor::from_primitive` is absent from
  the resolved burn. Conatus does not depend on isometer, so the hunks work
  did not cause it; every other crate in the workspace passes with all
  features. Eponym's workspace does not resolve against branch heads
  (`icu_segmenter` between genet's parley and netrender's), and resolves
  from the recorded lock (`house resolved show <commit> --write`).

- 2026-12-09, H6: a split divides an account by voxels × density over the
  materials it is the account of, falling back to voxel count where none
  are (a severed part's ledger). With one material per account this is the
  brief's voxel share; with two materials in one account it divides as the
  ground filled it.
- 2026-12-09, H6: a moving rubble hunk past the cap waits until it rests
  to weld, since a weld needs a footprint; with welding off it pools at
  once. H7's admission at rest holds the cap again.
- 2026-12-09, H6: a hunk table's contents are saved as a list, each
  address read back from its content, since a save's JSON maps take string
  keys and `VolumeRef` is bytes.
- 2026-12-09, H7: at the default base unit (1 000 µm, a millimetre a
  cell) real gravity stepped at 60 Hz falls through the voxel ground, CCD
  or not: drawn drops sank thousands of cells at 1 mm, one drop of the
  third seed's five sank at 1 cm, and none sank at 10 cm. Hunks therefore step in scaled time:
  gravity is 9.806 65 cells per scaled second², and a scaled second is
  `√(unit / 1 m)` real seconds. Uniform gravity with rigid contact and
  Coulomb friction is unchanged by `x → λx, t → √λ t`, so the motion is
  the real one, and conatus's absolute tolerances hold at every unit as at
  a metre a cell. Sixty steps per scaled second is about 1 900 per real
  second at a millimetre a cell; a drop sleeps within a few hundred.
- 2026-12-09, H7: the brief names support as part of the resting rule but
  no path released a resting hunk whose support was cut. Every edit now
  releases, after islands, each resting hunk of a touched site with no
  support left, as moving with the edit as its cause, until nothing more
  falls (`isometer_space::hunks::unsupported`). A hunk resting on a body is
  the host's to release.
- 2026-12-09, H7: "out of view" is read from the sim: a participant's
  viewed sites are its camera frames' sites and its played bodies' sites.
  At each tick boundary a host hands back each viewed site's moving hunks
  (`AdmitHunks`) and settles every other site holding one (`SettleHunks`),
  both logged, so a headless world settles its rubble and a replay admits
  the same placements. Mesocosm's round runs this after the clock, so the
  minute's walks are checked against the geometry they planned on.
- 2026-12-09, H7: the speed bound at a minute tick and a millimetre a cell
  is about 17.6 million cells, so it binds only short ticks and held turns.
- 2026-12-09, H7: the ground profile reads fluids as unoccupied
  (`GroundVoxelProfile::with_fluids`), since a body floats in water rather
  than stands on it; picks through water now reach the bed.

- 2026-12-09, H8: a part lies as the ellipsoid inscribed in the box it
  stood in, read with `spatial::embodiment::part_boxes`, unturned and on
  whole cells. Quarter-turn yaws give the same voxels as turning the
  part's own fill; an articulated part (legs with joint angles) lies in
  its posed box's bounds, so a bent leg lies straight across its box until
  the form grammar gives it primitives (D8). A part whose box passes the
  size cap, or whose class the world maps to no material, lies as nothing.
- 2026-12-09, H8: a severed part lies as hunks only where its body stood
  at a spatial pose and the world maps tissue (`WorldTraits::tissues`,
  keyed `dead:litter`, `dead:wood`, `dead:carrion`, the classes
  `ecology::categories` reads). Unset, nothing is laid and every world
  founds and hashes as before.
- 2026-12-09, H8: the arrival search a living fragment waits on is birth
  placement under the fragment trait's own process (`growth:fragment`): a
  world that profiles a birth by that process places fragments as it
  places births; one that does not leaves them lying as hunks. Severed
  parts' hunks never weld and are not taken as rubble, since their matter
  is their body's.

- 2026-12-09, H9: the march keeps its own content atlas and pointer pool
  (modulus `ContentMap` from row 0, 8 MiB and 64³ pointer cells by
  default, `MarchSettings`) rather than rows above the tracer's: the
  tracer's atlas is `isometer-lens`'s, and the body renderer also runs
  with no tracer (each sprite atlas's baker, Eponym's client). A body's
  content and its mips are addressed by content, so a scene with both
  holds each brick of terrain once and each content once. A sprite
  atlas's baker is a renderer of its own and holds a second atlas of the
  same budget.
- 2026-12-09, H9: residency is coarsest level first, nearest first, then
  finer levels nearest first; a content draws at its finest resident
  level. A level is kept only while it spans fewer bricks than the one
  above it, so a content of one brick has no mip. Contents a frame does
  not want stay resident behind its own at the lowest priority and are the
  first evicted, so one that leaves and returns, or the next sprite bake's,
  loads nothing while the atlas has room. A content with no level resident
  draws by its greedy mesh that frame and is listed; under hybrid
  settings its body takes its sprite for `HybridSettings::starved_frames`
  frames (60 by default), then tries the march again.
- 2026-12-09, H9: on the reference adapter (lavapipe here) the march's
  coverage and depth equal the greedy mesh's under orthographic and
  perspective cameras over 12 drawn frames, but for 5 pixels whose ray
  meets a voxel edge (raster snapping and the walk's exact crossing pick
  different faces there), with depth within 3·10⁻⁷. A drawn scene of a
  sunk hunk, a body standing through it and traced terrain, off the cell
  grid, equals the mesh's frame pixel for pixel; on the grid, faces in the
  terrain's plane and edges through pixel centres are ties either pass
  may win.
- 2026-12-09, H9: the walk takes the damage mask; the pick
  (`LiveBodyRenderer::pick_marched`) does not, so a pick may land on a
  voxel the mask hides. The live body pipeline's palette binding is now
  visible to the vertex and fragment stages, since the march reads it in
  the fragment stage. Every `SceneBody` carries `damage` (empty hides
  nothing), and a sprite's appearance revision hashes it.
- 2026-12-09, H9: the `isometer` crate had not built standalone at
  `fd591ee`: `webcue` takes `document-session-api` from crates.io while
  inker takes genet's, which the Isocosm root and Mesocosm patch. The
  isometer manifest now carries the same patch row.
- 2026-12-09, H10: the scene's light block is in world units. The tracer
  takes it in its cells (each point's position and radius divided by the
  cell, its intensity by the cell squared), and a sprite bake in its
  body's own frame (`isometer_render::light::local`). A frame keeps the
  `LIGHT_POINTS` (16) points nearest the camera; a bake keeps those
  nearest its body that reach it. Each image keys its own share of the
  light, quantized by `light_step`, so a torch moving by one body rebakes
  that body's image alone. A block of more points than a pass holds is
  refused by the pass, not truncated. The trace uniform grows from 9 664
  to 10 208 bytes, 62.3% of WebGL2's 16 KiB binding.
- 2026-12-09, H10: `SceneHost::body_light` returns a `LightBlock`; `None`
  keeps the fixed face shade, so Eponym's and Isocosm's hosts, which set
  none, draw as before. Mesocosm's `--body-light` scales every term of
  the sky's block (sun, ambient and points), and its `section::light`
  module now makes blocks (`fixed`, `from_sim`, `scaled`, `daylight`);
  the kiss3d form with its π went with the kiss3d body path. The soft
  lens keeps its sky term (0.82 + 0.48·n.y) on the ambient and adds each
  point.
- 2026-12-09, H10: the occlusion volume (`isometer::occlusion`) is
  defined in integers: cell centres and mover origins at 1/16 cell, turns
  at 1/16384 rounded from the quat's Q30, packed relative to the ring's
  low corner, so every product stays under 2³¹ for movers up to 256 cells
  a side and rings up to 4096 bricks. A hunk moving at a grid placement
  covers exactly its footprint; a posed part is its oriented box. The
  kernel (CubeCL 0.12.0-pre.3, Seiche's version, a thread a word) equals
  the definition bit for bit on lavapipe over drawn edits and movers. No
  host feeds it yet and no pass marches it: shadows and ambient occlusion
  wait on Presentation 6's testing pass, and bits nothing reads would be
  paid for each frame.
- 2026-12-09, H10: three `isometer-lens` draws fail at `fd591ee` as they
  do here, before any of this work: the unbound palette's habitat soil
  (the habitat path encodes sRGB and the draw expects linear), the level
  section's per-channel ladder, and the unlit floor's gate; so does
  `isometer`'s `scene::bands` chart camera draw. They were left as found.
- 2026-12-13, H10 follow-up. The habitat draw now expects the lit
  material encoded once as sRGB (red 142, formerly expecting 69);
  classic and empty-palette controls stay. The per-channel and unlit
  draws admit either adjacent byte only for the exact 127.5 tie. Both
  had passed here even before that change; lavapipe was not retested.
  The chart camera now aims at the seam surface relative to the root
  datum, which a deep cliff can lower well below the seam. All 61
  active lens tests and the chart round trip pass on Windows.
- 2026-12-09, H10: three files left over the line ceiling were split
  along seams they had: `SceneHost` to `isometer/src/scene/host.rs`,
  Mesocosm's section output (`withdraw`, `capture`, `draw`) to
  `section/capture.rs`, and the tracer's camera tests to
  `tracer/types/camera_tests.rs`.
- 2026-12-09, H11: a joint is a placed part, its frame at the part's
  pivot turned by its quarter yaw, built from `Yaw::rotate` and not
  `from_rotation_y`, so every bind is exact in f32. Weights are whole
  multiples of 2⁻¹⁶ (`WEIGHT_UNIT`), so each vertex's four add to
  exactly one in f32 and, at rest, every bone is the identity and the
  shader's blend returns each vertex unchanged. A vertex takes its own
  part at 1 and each joined part (parent or child) at `1 − d / band`
  within the band, `d` its distance to that part's box; the top four are
  kept. Greedy quads are cut at each joined box's faces and band edges, so
  a joint bends across the band and not a whole face. `band` is a
  setting (`SkinSettings`, 2 voxels by default).
- 2026-12-09, H11: the pass binds one uniform slot a body by dynamic
  offset: the body's world matrix, its lanes, and 128 bones (`MAX_JOINTS`)
  each with its part's tint and expression, 12 368 bytes within WebGL2's
  16 KiB. It reuses `live_body.wgsl`'s fragment stage, so tissue marks,
  the light block, the slab, the sprite hand-off and the style are the
  rigid parts'. Unlit, a skinned face takes the face shade blended by its
  posed normal's squares, so a part turned a quarter shades by its body
  axis where the rigid pass shades by its own; a palette entry or
  `material_colour` gives its colour. Picking stays the rigid parts'
  (exact at rest).
- 2026-12-09, H11: at rest the skin covers the rigid parts' pixels on
  lavapipe except where a pixel centre lies within 1/100 voxel of a voxel
  edge, where the rasterizer's subpixel snap of two triangulations (band
  cuts against the greedy quads' T-junctions) picks the other face of a
  corner: 3 of 5 237 pixels over the draws, none elsewhere, depth within
  3·10⁻⁷. The draw excuses edge ties as H9's does.
- 2026-12-09, H11: the glTF file is binary glTF 2.0 written by hand with
  `serde_json`: node *i* is joint *i* at its rest offset, the node after
  them holds the skinned mesh, inverse binds are exact, and each clip is
  an animation of a linear sampler per joint and path. The palette index
  rides as `_PALETTE`, beside `COLOR_0` from `material_colour`. The
  `gltf` crate (1.4, `utils` and `extras`) reads it back in the draw, as
  a dev-dependency only.
- 2026-12-09, H12: Eponym's triangle lists (the room, the body, the
  crossing's props and bodies, the D1 pillars) draw through H11's skinned
  pipeline, each as one mesh with a single joint at rest, so nothing in
  the pass is special to them. The pass applies a face's shade itself, so
  each vertex colour is divided by its face's shade and kept as a
  display-encoded palette entry; past 256 colours a vertex takes the
  nearest entry. The target is `Rgba8Unorm` holding display bytes, as the
  tracer's target does, where kiss3d drew into `Rgba8UnormSrgb` through a
  linear view. Light comes from the stack's light block (`scene::torch`),
  so the room and body are lit as every body is: brighter than kiss3d's
  tonemapped picture at the same torch. With a depth pre-pass the pass
  draws into the tracer's depth directly rather than copying it first.
  The pass submits nothing of its own, so the receipts' internal
  submission count is gone with it.
- 2026-12-09, H12: `d1_depth`'s receipt fails with either path (run on
  lavapipe), the pre-H12 kiss3d tenant included, at the same pillars. Its
  witnesses sit in the room's rock: the carve is a sphere of radius 4
  about the room's centre, so the pillar "standing before the wall" has
  its face flush with the wall for two cells of its height (the
  raster and the trace fight there), and the "buried" pillar's open span
  and the third pillar lie wholly in rock. `scene::d1_pillars` places them
  by fixed offsets from the centre and the radius, unchanged since
  `3f26671`, as are `ROOM_RADIUS` and the sphere's cells. The bin runs and
  draws on the shared pass; the receipt needs witnesses placed from the
  carved ground.
- 2026-12-13, H12 follow-up. D1 places its pillars at measured column
  floors, checks their west neighbours and tests rock on each sightline.
  The 64-frame run on the RTX 4060 Laptop GPU judged tick 1: the two
  exposed probes saw 9/9 cyan each, both covered probes 0/9. This checks
  depth and replay, not a host's moving-hunk frame cost.
- 2026-12-09, H12: both `duplicates.toml` files lose exactly the rows
  that only kiss3d's subtree brought in (49 each), read from each lock
  before the change.
- 2026-12-09, H13: the SRD states 5e's cover by examples only (a low
  wall, a narrow trunk or a creature for half; a portcullis, an arrow slit
  or a thick trunk for three-quarters). The rule built is the common grid
  method carried into three dimensions: lines from each of the eight
  corners of the attacker's space (the attacker's choice) to the eight of
  the target's, at most four blocked for half and more for three-quarters
  while a line of effect remains. A creature on the lines gives half and
  no more, as the SRD says of creatures. The draws pin the low wall, the
  narrow trunk, a creature of any size and the arrow slit; the thick trunk
  and the portcullis are not pinned, the slit standing for three-quarters.
- 2026-12-09, H13: PF2e's centre-to-centre line would give an archer
  standing at an arrow slit cover against its own target, which Player
  Core's example rules out. Terrain within a cell of the attacker's space
  shields nobody from it, so the archer at the slit shoots out at none and
  a target behind the slit has greater cover from afar. A wall half a
  Medium band high lies with its top on the centre line (half the band up)
  and the segment walk passes a grazed face, so it reads no PF2e cover;
  Take Cover against it is the table side's (H16).
- 2026-12-09, H13: the segment walk (`isometer_space::places::segment`)
  is exact in integers: points in 1/scale cells, each crossing of a cell
  boundary found as a rational step in i128, and each piece of the line a
  region of one, two, four or eight cells (on a face, edge or corner) the
  caller judges. A grazed face or edge passes unless every cell beside it
  is solid. `ray` is unchanged.
- 2026-12-09, H13: native Stride (`isocosm-native`'s encounter board and
  PF2e sheet) still measures with `pf2e::combat::feet`, not the lattice
  and its readings; moving them over is the table side's (H16).
- 2026-12-09, H14: the classification read every record of both packs:
  of 1,400 in the 5e pack (319 spells, 841 monster actions keyed
  `monsters/<monster>/<action>`, 237 items, 3 effect procedures) 70 edit
  matter, and of 241 in the PF2e pack 2 do (flint and steel, the torch).
  The line drawn: an effect edits matter when it damages, moves, makes,
  unmakes, reshapes or ignites objects or ground, changes a fluid, or
  stands a field the world carries over cells (gas, fog, fire, heat, wind,
  slick ground, growth, spikes, ink). Effects only on creatures, senses or
  minds, illusions, light and darkness, carried items, and force or energy
  that only hinders creatures (blade barrier, black tentacles, prismatic
  wall, a resilient sphere around its target) are none. Barriers of force
  that stand on the board (wall of force, tiny hut, forcecage) are fills
  of a `force` material that takes no damage. Breath weapons are none as
  the SRD writes them (no object clause); generic weapon attacks against
  objects are the table side's (H16).
- 2026-12-09, H14: provisional, from no table: 5e's tier ladder (a
  section under 1 inch of mean thickness reads as a fragile Medium
  object, under 12 inches a resilient Medium one, else a resilient Large
  one); PF2e's thin stone (hardness 4, 16 hit points), soil in both,
  mithral, adamantine and web in PF2e; the 1 and 12 inch thresholds in
  both. `world:soil` reads as soil and any material whose key's last
  segment names no substance reads as stone.
- 2026-12-09, H14: templates the edition text leaves open: a cone's and a
  line's squares stand as boxes from the caster's floor, a cone as tall
  as the edition's spread makes it (half its length in 5e, its length in
  PF2e); a cylinder is a one-point wall; a dome (tiny hut, the ice devil's)
  stands as its bounding box's faces, since no hollow shape exists; a
  push is the area's speed in feet a second as an impulse in
  1/`MOTION_SCALE` cells a second; ignition is the `fire` channel for one
  tick, for the fire rule (H15) to read; gallons become ledger units by
  the cell's volume and the fluid rule's units a cell. Mending, wall of
  stone's permanence after a full concentration, enlarge or reduce on an
  object, control weather and a digging rate for the pick and shovel
  (carved a cubic foot a use) are not expressed by a world effect:
  mending needs a weld effect, permanence a lifecycle ruling, scaling
  breaks rest on the grid (case 1310), and weather is `climate`'s.
- 2026-12-09, H14: a strike reaches only resting hunks and the ground;
  a moving hunk is struck when it comes to rest. Fill with
  `DisplaceLoose` lifts loose hunks clear before the fill and sets them
  moving.
- 2026-12-09, H14: emitters, section damage and waiting pushes, and
  severed parts since H8, entered neither witness nor the journal's undo
  snapshot; all four now do, each absent while empty, so digests of worlds
  without them are unchanged.
- 2026-12-09, H15: the CPU reference is `isometer_space::cells`, not
  cosmograph: the kernel crate (`isometer-fields`, provisional) cannot
  depend on cosmograph, and cosmograph depends on isometer-space. The
  field brief's boundary bends accordingly: `FieldSchema` and admission
  are cosmograph's (`schema::fields`), the passes isometer-space's, and
  `cosmograph::cells` drives them as state transitions.
- 2026-12-09, H15: `FieldSchema` is built at the cell grain only.
  `Meaning` holds `Account` and `Condition`; a channel at another grain is
  refused as unbuilt, so a world cannot declare a field nothing runs.
  Heat and burning are `Stored` channels naming `cell:heat` and
  `cell:burning`, which the rules must declare; fluid amounts are
  `Conserved` channels naming a flowing material's account, which no other
  material may share.
- 2026-12-09, H15: the cell grain stands at every tick between events:
  the scheduler runs its tick `t` after `t`'s events and before `t + 1`'s,
  and an idle grain only moves its clock. So an advance cut anywhere
  reaches the same cells, stores and edits, and the view never gates it:
  an exact world steps every site every tick it has work, and the run to
  quiescence on leaving view has nothing left to do. No statistical world
  exists in cosmograph, so the coarse burn-out and basin terms are unbuilt.
- 2026-12-09, H15: an emitter's heat is signed (the plane holds it over
  `EMIT_ZERO`), so a snuff takes heat; a burning cell goes out below its
  ignition heat. The kernels changed with the reference and stay
  bit-equal. The edition's ignite emits 255 for its tick (`IGNITES`),
  certain to catch whatever is seven past its ignition.
- 2026-12-09, H15: a burning cell puts its smoke in the first open cell
  beside it with room (up, the four sideways in the tick's order, down);
  with none it is smothered and goes out. Ground gives its smoke from
  outside the total; a resting hunk's cell spends its hunk's books (or
  its severed part's ledger) in its material's account, and at burn-out
  is carved with `MatterTo::Products`, its share of the books leaving the
  total into the ground, its ash stamped as ground. A neighbour site's
  hunk lying across the border reads as unburning matter in this site.
  Burn-outs are recorded under the act that lit the region.
- 2026-12-09, H15: conversions run on full cells only, so a film of water
  on lava never quenches it; they are recorded under the dev source,
  since no hand stands for the world's own processes (one would be a new
  `EditBy` and a ruling).
- 2026-12-09, H15: only water settles into the store: the hunk code reads
  water alone as not solid, so another fluid's full cells sleep in their
  brick. Water settled where the baseline holds water is dropped by the
  store as equal to it and becomes held: a room under the level joins it.
- 2026-12-09, H15: a fill over fluid cells buries their amounts, which
  leave the total into the ground with no hand credited; the cells an
  island's lift opens do not wake the grain (only the edit's written cells
  do). A pour fills a cell to full at a time, nearest first; a drain takes
  topmost first and gets nothing from held water.
- 2026-12-09, H15: three settings beside the brief's table, provisional:
  `cooling` (1 a tick), `fluid_depth` (a cell at half full reads as its
  fluid to places and the board) and `fluid_ceiling` (a fluid's bricks
  reach 64 cells over the highest ground beneath them, so smoke pools
  under a lid rather than rising without end).
- 2026-12-09, H15: hunks float when lighter than the fluid they displace
  (brief §11.5) is in no phase's row: it is buoyancy in the host's
  physics (H7's tactile world reading the fluid cells), not the cell
  grain. Left for the table side or a row of its own.

- 2026-12-09, H16: an edit's whole geometry (the carve, the store write
  less resting cells, heap, islands, unsupported hunks) and the rubble cap
  are `isometer_space::hunks::{apply, cap}`; the sim's edit work and the
  sim-off `Board` call the same two, so the same acts make the same volume
  and the same receipts. Turning the sim on replays the board's acts as
  `Command::Table`, which books each hunk as it is made; nothing adopts a
  board's tables directly.
- 2026-12-09, H16: the brief's `Scope::Hunks(BTreeSet<HunkId>)` is keyed
  by `(SiteId, HunkId)`, since hunk ids are a site's own. It covers an act
  on those hunks alone, with the cells it reaches by its own placement
  (where an arrangement rests, what a weld writes back); an act that makes
  a hunk or names none is outside it.
- 2026-12-09, H16: what each act needs: a carve brush, a lift and an
  ignition need carve; a fill brush and a pour need fill and the material;
  a stamp needs carve, fill and its content's materials; a weld needs fill
  and its hunk's materials; arrange, spawn (with its content's materials)
  and remove need theirs. An undo needs what its receipt writes back:
  carve where the act filled, fill with the previous materials where it
  opened, remove for hunks it made, spawn for hunks it took and arrange
  for hunks it moved or changed.
- 2026-12-09, H16: `Owned` reads lots at `StockSource::Hunk` and
  `StockSource::Place` whose owners name a body the participant plays;
  places are derived from the table window and place rules of that body's
  position binding on the site, and with no binding there the scope
  covers no cell. The drawn rights test leaves `Places` and `Owned` out
  (the table fixture's characters own nothing and hold no position
  binding), so neither scope has a test yet.
- 2026-12-09, H16: whether an initiative runs: the shared endpoint reads
  the ruleset state's encounter; isonetry reads the table's turn list,
  records it in `NativeEditResolved`, and each peer refuses a result whose
  record differs from its own turn list. Where a caller cannot say (the
  standalone table dispatch), a player holds only its granted rights.
- 2026-12-09, H16: arrangements and prefabs rest where placed or drop by
  the integer settle; they are refused on overlap, outside the site, or
  with no support inside the snap radius. Severed parts are neither
  welded, removed nor undone by a table hand. Store revision logs are not
  saved (S1), so an undo or a commit previewed before a reload is refused
  as stale after it.
- 2026-12-09, H16: the session protocol is v26 (ALPN
  `isocosm/session/v26`) for `NetMessage::NativeEdit` and
  `GameEvent::NativeEditResolved`. No isonetry test drives a native table
  input end to end (items have none either: no isonetry fixture admits a
  native table); the host's path is `Campaign::with_table_edit`, which the
  drawn rights test drives through `submit_edit`.

- 2026-12-09, H17: the shown pose lives in `isometer-tactile`
  (`tactile::shown`), the projection every host reaches, beside the
  conatus bodies it draws from; `cosmograph`, `isometer-space` and
  `isometer-core` reach it through no path dependency (a test walks their
  manifests, with `cosmograph-host` as the control that does).
- 2026-12-09, H17: the brief's "eases the shown pose to the admitted
  placement" is built as a correction: at an admission a moving body is
  re-seated at its admitted placement with the velocity it had and a
  resting one fixed there, and what carried the admitted placement onto
  where the hunk was drawn eases away over the ease time (smoothstep) while
  the body moves on. A first build blended from the drawn pose toward the
  moving body, which hid motion shorter than the ease: at a small base unit
  a pushed hunk's whole flight falls within two real frames.
- 2026-12-09, H17: a split's parent is in no log entry (`Carved::children`
  is the edit's result, not state), so `peer_entry` names none and a
  split child starts from rest on a peer; `Admitted::from` takes a parent
  where a caller has one. A waiting push is applied once, in the entry it
  first waits in; the host's admission empties the list.
- 2026-12-09, H17: `PeerSettings` (`simulate`, `ease_ms`) are the peer's,
  beside the shown view, not in the world's `Settings`. A peer steps at the
  host's `HUNK_STEPS_PER_SECOND` in scaled time from its real frame time.
- 2026-12-09, H17: no host draws a hunk layer yet: Mesocosm, Eponym and
  Isocosm's genet host feed no hunk to the march pass (H9). `peer_view`
  and `peer_entry` are what a host's frame loop feeds `Shown` from when it
  does, and `Shown::pose` is what it draws.

- 2026-12-09, H18: every row of the brief's §16 is read from
  `isometer_core::hunk::Settings` (the world's) or `isometer_tactile::
  PeerSettings` (the peer's). The square shares reach the board through
  `Edition::rule`, which now takes the settings; the settle budget reaches
  the host through `hunk_act`, which steps an act's hunks for it as
  `hunk_minute` steps a tick's. A search by value over the hunk, cell,
  table, tactile and lattice modules finds no §16 value outside the two
  defaults tables. The release measurements below are `#[ignore]` tests
  named `measure_*`, run on the cloud build machine (4 cores, lavapipe as
  the only adapter).
- 2026-12-09, H18: the snap radius and settle budget, on collapsing walls
  (`cosmograph-host`'s `tests::hunks_act`): 16 drawn walls of rock, 16 to
  31 long and 12 to 21 high, leaning a cell every 2 to 4 rows over a
  trench dug along their front, divided by 1 to 3 full-height slots and
  cut free at the foot, 66 hunks in all. At radius 2, 14 of 66 snaps are
  refused (each falls back to the integer settle from its last admitted
  placement); at 4, 8 and 16, none. A snap moves a hunk 2 cells at the
  median, 4 at the 95th percentile and 5 at most. Steps to sleep: 344 at
  the median, 550 at the 95th percentile, 615 at most, past the brief's
  600, so the default is 900 (15 s at 60 Hz), and the brief's row says so.
  Every wall rested in one boundary.
- 2026-12-09, H18: the island flood (`isometer-space`'s
  `hunks::tests_h18`): no world generates a town into the store, so the
  measurement takes the worst case the budget allows, a block floating
  over a site's interior columns (62 by 273 by 62, 1 049 412 cells) walked
  from a cut beneath it until it anchors at the budget. 2^14 cells in 12
  ms, 2^16 in 52 ms, 2^18 in 231 ms, 2^20 in 1.03 s, from 0.7 to 1 µs a
  cell as the visited set grows. The visited cells are a tree set, not the
  brief's 128 KiB bitmap; the times are that set's.
- 2026-12-09, H18: the active-cell cap (`isometer-fields`): 512 bricks of
  drawn held water, rock, wood, water, smoke and heat, 262 144 cells. A
  tick's fall, rise, level and spread take 54 ms through the kernels on
  lavapipe and 52 ms in the CPU reference, with the planes equal after 16
  ticks; the upload takes 10 ms. Lavapipe runs the kernels on the same
  CPU, so the device time says nothing of a card's.
- 2026-12-09, H18: the rubble cap (`isometer-render`'s
  `live_body::march::rubble_tests`): 4 096 drawn pieces (a 3 a side block
  less 1 to 4 cells, each its own content) march in one draw. The first
  frame loads 2.06 MiB of content and 704 KiB of instances (176 bytes a
  piece) in 206 ms; a steady frame uploads nothing and takes 113 ms against
  0.67 ms for one piece, at 96 by 96 on lavapipe. A card's frame cost waits
  for a host that draws hunks (H17).
- 2026-12-09, H18: rows with no measurement named stand as the brief has
  them: the rubble threshold (the drawn walls made no rubble, the foot
  cut's heap being a whole course), weld on (D5 asks where a weld's books
  go), the settle count of 8 ticks, and the player hand (`arrange`; H16
  found `Owned` untested). The ease time cannot be judged by eye until a
  host draws a hunk layer (H17), and stays 200 ms.
- 2026-12-09, H18: the square shares. Neither edition prints a share: the
  5e SRD and PF2e name blocked and difficult terrain by examples (walls,
  rubble, undergrowth, ice). H13's draws read walls as blocked, rubble
  over a floor as difficult, bridges open and water as water at 1/2 and
  1/4. No pack overrides a share by size, since neither edition gives one
  to override with; `Edition::rule` reads the world's shares for every
  size.
- 2026-12-09, H18: two paths stop short of the VTT. Isocosm's native
  table runs no hunk boundary and no act's settle: only Mesocosm's round
  calls `hunk_minute`, and `hunk_act` has no caller, so a hunk set moving
  in VTT play stays `Moving` until a host steps it. And the emissions in
  `Resolution::world` and `Receipt::world` are read by nothing: no host
  instantiates them on a lattice into `Command::Effect`. H14's row ends at
  emission and H16's at the table's edits, so both are wiring past this
  plan's rows.
- 2026-12-10, D5: `hunks::weld::welded` takes a welded hunk's books and
  adds their mass to the work's `left`, where `pool` (rubble past the cap
  with welding off) still credits the site's ledger. The draw: a weld
  lowers the conserved total by the hunk's mass and leaves the site's
  ledger as it was, and an actor's carve of the welded stone restores the
  total with the carver credited.
- 2026-12-10, D6 and D7: `Worked::debited` holds a `Debit` per changed
  hunk: its books before, and the children with their shares.
  `debit_lots` divides a lot by `books::divide` over `[cut, children]`
  weighted by the lot's account, then caps each child's piece by its books
  in key order, so two lots on one hunk never claim more than it holds. A
  lot whose kept total fell makes a deed unless the owners authorized the
  act or the hand is outside the fiction. A piece's key is the parent's
  with `#<hunk id>`, so a piece of a piece reads `key#7#12`.
- 2026-12-10, D6: a lot's `at` on a child with a new id is
  `LotAt::Source` over `StockSource::Hunk`, as an asserted lot's is;
  when no child keeps the parent's id, the lot's own key moves to the
  first child holding any of it (`LotAt::Held`), and with none it closes.
- 2026-12-10, D8: the grammar is `isometer_core::form`, not
  `isometer-mesh` as the lineages brief sketched it: Cosmograph hashes a
  severed part's content into state and depends on `isometer-core` alone.
  `isometer_mesh::form` re-exports it and adds `voxelize` to a `Volume`;
  the material slots 240 to 245 moved to the core, one definition.
- 2026-12-10, D8: `Prim` gained `Plate`, a triangle with a thickness. Its
  distance is the triangle's nearest point by Voronoi region in `i128`,
  region tests exact and weights rounded at 1/65 536; coordinates are read
  to 256 voxels so the products stay in range. H8's pinned fill digest did
  not move.
- 2026-12-10, D8: `express` holds sixteen blocks, written in the part's
  own proportions (axes ranked long, mid, thin; coordinates at 1/4096 of a
  half-extent), so one block serves every box. Radii are held to
  `hunk::THIN`. At their defaults every block fills one 6-connected solid
  over drawn boxes with nothing dropped, and every voxel centre inside the
  joint ball is solid. Under drawn genes the largest component is kept,
  which is the guard, not the rule.
- 2026-12-10, D8: a voxel's slot and domain are those of a primitive it
  lies inside, trim over feature over bulk. The fill's own lead (the
  primitive adding most) ties wherever two primitives are both deeper
  than the blend, which left a lens, a nose or a rib unseen inside the
  bulk. Severed parts read neither: every voxel is the tissue's material.
- 2026-12-10, D8: the tube and the shell carry no joint ball. A ball of
  the thinnest half-extent at the centre would plug the hollow their name
  declares (ruling 494). A tube too slim for a bore fills.
- 2026-12-10, D8: a severed part's content is its own frame (`2 · half`
  a side), placed with the cube rotation of the pose's yaw over the
  part's composed yaw, its centre on the middle of the box it stood in. A
  rigid part's voxels land inside that box exactly. An articulated part's
  box is its posed bounds, so its rest form is centred there on whole
  cells and may pass the bounds: a bent leg lies straight, as before, now
  in its own shape. A joint's anchors are read back through the turn.
- 2026-12-10, D8: over ten drawn severings, 44 of 45 parts with two
  half-extents of three or more took other voxels under a genome (girth
  a half, two levels) than under the grammar's defaults. Parts of one
  voxel's half-extent fill whole either way: the thin floor is the size of
  the box.
- 2026-12-10, D8: the fill's time at the size cap
  (`form::tests::measure_fill_time_at_the_size_cap`, release, one core):
  a part 64 a side fills in 39 ms as a lump, 80 ms as a wing, 82 ms as a
  tube and 125 ms as a shell; 32 a side takes 5 to 15 ms and 8 a side
  under half a millisecond. Before each primitive was bounded the tube
  took 906 ms and the shell 607 ms: `Prim::reach` gives the box outside
  which a primitive adds nothing at a blend, and the fill skips it there.
  Drawn points outside a reach are all at least the blend away, and both
  pinned digests stand.
- 2026-12-10, D8: the form genome is `cosmograph::lineage::form`, on
  `Lineage::form`, admitted against `WorldTraits::forms` and changed only
  by `Command::Form`, which draws its living members as a policy's
  adoption does (`Entity::drawn`, one draw serving both). A member's level
  in a linkage group is `draw(drawn, "form:<group>") % levels`. The budget
  `forms.shapes` bounds the product of levels over the groups whose form
  genes one kind of part reads, a kind being a role, a tagma and a shape
  name the schema scopes by; unset, it is one and every group is locked.
- 2026-12-10, D8: left for the lineages work, each outside this plan's
  rows: drift and crossing of form genes (lineages brief §5.3), morph odds
  on choice and flag groups (§11.2; those kinds take no step here), the
  parent's side of the joint ball at an attachment, a cache of filled
  shapes by `form::address`, and the presentation rungs. No world's
  generator writes a form schema yet, so a generated lineage's parts take
  the grammar's defaults until one is declared or a `Command::Form` lands.

- 2026-12-10, H19: stepping needed no question. The brief rules both
  paces (§9, §11.7), and the table's stopped clock between spans is the
  held pace, so a table edit's rubble falls within the edit's admission.
  Whose view steps a site is every seat's: `viewed_sites` over each
  participant, where Mesocosm's round passes its one.
- 2026-12-10, H19: a span cuts its advance only where it logs. The
  family journal replays a commit by one `advance` to each entry's tick,
  then the entry, then one to the final tick, and refuses a candidate the
  replay does not reproduce. `hunk_span` therefore makes every advance a
  single one from the session as its last entry left it: to the first
  tick that ends with a hunk moving, where `hunk_minute` logs the
  placements, or to the span's end. With nothing set moving that is one
  copy and one advance. A hunk set moving inside the span (harm laying a
  severed part, a conjuration expiring from under matter) is found by
  probes from the same start, doubling and then halving, each a copy and
  an advance. A hunk set moving and at rest again inside one advance was
  never stepped.
- 2026-12-10, H19: an advance is not the sum of its parts in the Ars
  founding world, against the sim's own rule (D41; `advance_expiring`:
  "the world is the same however an advance is cut"). In
  `tests/ruleset_ars.rs`, a season of 131 490 ticks from the founding
  reaches one state by a single advance and another by an advance of 1
  tick followed by the rest: the witness entries `events`, `next_action`,
  `notes`, `population`, `reach` and `sites` differ. Cuts after 60, 1 440,
  65 745 and 131 489 ticks agree with the single advance. The world holds
  no hunk, store, conjuration or cell state there, so the difference is in
  the sim's own advance, not in this plan's code. Measured once, not kept
  as a draw; not traced to a cause. The span above does not depend on it.
- 2026-12-13, H19 follow-up (case 1366). The admitted table alone
  agreed for the full season. Open the DM's VTT window: its care keeps
  one of six poses. Ending tick 1 unplaced five bodies and rebuilt
  site competition, while an uncut advance kept their physical feeding
  path and its initial counts. The first unequal witness was at tick 3,
  with 23 accepted acts either way. By tick 60 the totals were 450
  versus 440; by 131 490 they were 176 605 versus 176 595, with 46
  versus 11 arrivals. D41's paced Grouped rule did not cover this
  Individuals world. The repair belongs in Cosmograph, independent of
  how the journal chooses its entries. The regression must keep the
  DM window open.
- 2026-12-13, case 1366 verified. The scheduler settles the first
  spatial tick and subsequent due ticks, including arrivals, buffer
  expiry and frame retries. It shares one work budget and skips the
  intervening idle spans. With the identical downtime command on both
  sides, the uncut season and cuts at 1, 60, 1 440, 65 745 and 131 489
  all reached the same witness (176 595 actions). The retained Ars tests
  compare a season against 1 plus the remainder and a ten-tick span
  against individual ticks. The latter failed against the old binary.
  The sim tests also cover a billion idle ticks with a buffer expiry
  and rollback when the shared budget runs out.
- 2026-12-13, H19 world use. Dice now follow the option actually emitted:
  the storm mode of `spells/storm-of-vengeance` needs none while acid
  and lightning still need them. The pack draw covers 88 5e and 2 PF2e
  uses by GM ruling. Of those, 83 and 2 respectively issued commands.
  This does not exercise automatic emission by a bundled action or
  effect. The 70 and 2 world records are distinct from those bindings.
- 2026-12-10, H19: a use's lattice is the site's own once a strike has
  fixed its section grid (the sim refuses a second grid). Before that it
  stands at the site's origin on the table's calibrated cells a square,
  or, where the table declared none, on the world's physical measure of
  the edition's square (its feet over the base unit). The fixture worlds'
  base unit is a millimetre, which makes that measure 1 524 cells, so the
  tests calibrate.
- 2026-12-10, H19: a body's pose is its root pivot, above its feet by the
  body's stance. A use stands its user, and a procedure's target, on the
  first open cell over the solid under the pivot (ground or a resting
  hunk), searched a site's side down.
- 2026-12-10, H19: a strike is bounded as an edit is, to less than a
  site's side (`Edit::check`), since `sections_in` walks the shape's
  whole extent. On a 64-cell site at one cell a square that refuses one
  use of the catalog, storm of vengeance's acid (a 360-foot cylinder).
- 2026-12-10, H19: line of effect to a section is the straight walk of
  cells from the effect's origin to the section's nearest cell, crossing
  no other section's solid. The origin is the middle of the caster's
  square for a cone, a line or an area standing on the caster, else of
  the area's own point (`WorldRecords::emit_from` returns it). Solid
  outside the struck shape does not block, which is exact for a convex
  area holding its origin and loose for a wall's or a passage's.
- 2026-12-10, H19: a pack's material name reads as the world material the
  table mapped it to (`Action::MapMaterial`, kept in the edition state),
  else the one keyed by that name (`ice` as `world:ice`), else the first
  the pack's section rules read as that substance (`stone` for
  `world:rock`). A name the world holds nothing for refuses the use and
  says which.
- 2026-12-10, H19: a ruled use's matter is by `EditBy::Effect`, its
  caster the user and its effect id drawn from the world seed, the tick
  and the edition log's length under `vtt:use`, so conjured fills, pours
  and openings draw on a source account and expire; an attack's emission
  is by `EditBy::Actor`. An item's pour (an oil flask) is conjured the
  same way, since edition inventories are not native ledgers.
- 2026-12-10, H19: over both packs, 90 uses (each record under each of
  its options) run through a ruling in a furnished world at one cell a
  square: 89 are admitted and 85 land at least one command; the others
  find no matter in reach. In the default world (air, water, soil, rock,
  no flow, no heat, a minute's tick) 14 are refused for a material the
  world lacks, 4 for a world that runs no fluid, 5 for a duration the
  clock cannot hold, and 1 for soil with no density (measured once, not
  kept as a draw).
- 2026-12-10, H19: not built. No bundled action spec or effect definition
  names a world record yet, so the attack and cast paths admit nothing
  until one does, and no test drives them. Creatures in a use's area take
  no edition damage from it: that is each record's procedure (D10's third
  option). No window offers the ruling or the material mapping: both are
  edition actions (`Action::RuleUse`, `Action::MapMaterial`) with no card
  in `sheets` or `encounter_board`, as H16's table edits have none.

- 2026-12-13, H20. The new casts select the bundled records directly
  (`ruleset/spells.rs`). A creature hit bypasses the object path. The
  generic GM use still resolves only world effects. An authored position
  includes the whole terrain revision. Recheck the same admitted patch,
  eye and root after an edit; changing the stamp alone is insufficient.
  Settlement records do not contain the start of a newly detached piece.
  A severed pillar can settle in the same cells. Compare positions before
  drawing a fall; a true overhang loses height when its support goes.
  The native host requires staged frames. Publish the picking camera only
  when the host accepts the corresponding texture. A cold first draw
  can outlast the entire ease, so start it on accepted publication,
  not card decode. The Windows development host still presents too
  slowly to show the fall smoothly under load. The warm scene pass
  alone does not predict native presentation time. See the
  [H20 measurements](archive_docs/receipts/2026-12-07_hunks_plan_receipts.md).

## Progress

- **2026-12-20.** H21 and H22. [Cell stepping](../shared/cosmograph/src/cells/step.rs)
  separates face-connected awake brick sets. The cell setting packs
  independent work together. A connected set can exceed it. Neither
  overflow nor an unrelated pour authorizes equilibrium. Stores,
  revision, settling and material products commit at the site boundary.
  [Hunk motion](../cosmograph-host/src/drive/hunks/region.rs) takes moving
  pieces, joint links and nearby fixed shapes, expands and recomputes if
  a swept bound escapes, and submits native handbacks. The act, span and
  minute interfaces no longer take spectators. Outstanding: bounded
  work within a large connected set, cross-site flux, body hazards,
  indexed candidates and retained contacts. Detailed motion remains
  necessary where a cheaper trajectory cannot be certified.

- 2026-12-13: H20 connects Character sheets, Native operation authoring
  and the Family encounter card. See [the table guide](../README.md#cast-on-the-family-board).
  `HunkLayer` is the seat's occupancy reading. `vtt:board-motion:v1`
  holds a bounded last-action hint, not another authority. Bind it to
  the accepted suffix and current piece. Ignore missing or stale hints.
  The portable card carries at most 4,096 cells in a 16-cell radius,
  prioritizing objects. A marked player needs an admitted eye. Match
  both endpoints and the path to the visible cut before showing motion.
  Fire Bolt and Shatter use the settled target even during the ease.

- 2026-12-07: plan written from the brief at `b90a2dd` and cases 1305 to
  1317.
- 2026-12-07: H1 built. `isometer_core::hunk` (types, `CubeRotation`,
  `Quat`, `HunkContent`, footprints) and `isometer_core::guarded`;
  `eponym_play::MOTION_SCALE` re-exports it; `Rotation` rounds through
  `guarded::div_round`. Every done-condition is a test over draws; the
  content digest is recorded in `hunk/tests.rs` and checked on x86_64 only.
- 2026-12-07: H2 built. `Op::Stamp` and `Shape::{Content, OrientedBox,
  Wall}` in `isometer-space/src/edit/`, replayed and tallied per cell with
  each run's material; the pre-phase edits are kept as bytes in
  `edit/pre_stamp_edits.hex`. Decisions D1 to D3 come from it.
- 2026-12-07: H9's rename built (case 1314): `isometer-lens`'s
  `march.wgsl` is `heightfield.wgsl`, `MarchParams` is `HeightfieldParams`,
  and its pipeline, bindings and diagnostics say heightfield. The rest of
  H9 needs S4.
- 2026-12-07: blocked on Seiche. H3 needs S1, and H4, H5, H6, H8, H13,
  H14, H15, H16 and H17 need H3 through H4. H7 needs S2 and S3 besides.
  H9's pass needs S4; H11 needs H9; H10 and H12 need S5. H18 has no
  setting to bind until those phases land: the size cap reaches H1 only as
  `HunkContent::check`'s argument.
- 2026-12-08: Mark answered D1 to D4 as built; no code changes.
- 2026-12-08: Seiche's plan for S1 to S5 written and pushed (seiche
  `5646a62`, `2026-12-08_hunk_seams_plan.md`). S5 lands in two halves: S5a
  (the plain types alone, the kiss3d wrapper behind a default feature) is
  what H10 and H12 need; S5b (the wrapper deleted) follows H12, since
  Eponym's client resolves Seiche `main` by branch. The names that plan
  needs wait on its `hunk_seams D1`.
- 2026-12-09: Seiche's S1 to S4 and S5a built and pushed (seiche
  `5cc493a`). S5b waits on H12.
- 2026-12-09: H3 built. `isometer_space::store` (`SiteStore` over nisus,
  `Baseline`, write, undo, `put`, `cells_holding`, `tally`, `chunk`);
  `Volume::stored`, `paged_stored`, `charted_stored`. Cosmograph keeps
  `State.stores`; every edit writes them once and nothing replays edits;
  saves are v6, and an older save builds its stores from its edits at
  load, its witness read without stores, hunks and books. Mesocosm's scene
  and `site_geometry` read the store.
- 2026-12-09: H4 built. `isometer_space::hunks`: `HunkTable` (allocated
  hunks, deviations of derived ones, content by address, joints, the site
  counter), `Occupancy` (store, fluid cells and resting footprints laid
  into a volume, revision `[store, hunks, fluids]`), `admit`, the `Fluids`
  trait with `()` while fluids are off, `Atlas::hunks` for derived hunks.
  Cosmograph keeps `State.hunks`; `Simulation::volume` reads the occupancy
  view, so places, sight and embodiment stand on resting hunks, and the
  scene reads the store alone since hunks draw in the body pass.
- 2026-12-09: H5 built. `edit/point.rs` (the point test at any scale);
  `hunks/split.rs`, `islands.rs`, `carve.rs` (`carve`, `heap`,
  `lift_islands`, `lift`), `weld.rs` (`weld`, `over_cap`, `is_rubble`). Hunk ids are a
  site's own, so anything that skips a hunk keys it by (site, id).
- 2026-12-09: H6 built. Cosmograph `hunks/`: every edit goes through
  `Simulation::edit_as(site, edit, EditBy, MatterTo)` on copies of the
  stores, tables and books, kept whole or not at all: hunks carved and
  split, the store written with fill cells over resting footprints
  dropped, the ground's matter moved by hand and `MatterTo`, islands lifted
  and recorded as cuts, the rubble cap held. `State.books` holds each
  hunk's books and joins the conserved total; `StockSource::Hunk` holds
  lots; `deed:lot-debited` is recorded where the world declares it.
  `Command::Conjure` and `State.conjured` keep conjurations with a duration,
  and an advance stops at each expiry tick. Custody sets `Rest::Held` from
  an item hunk's origin; `walking_body` puts held hunks on their holder for
  step checks, routes and placement. `MatterTo::Products` is refused until
  H15 declares a burn's products, so the burn in H6's done-condition is
  checked there. An act's staged geometry keeps its stage pricing for the
  ground and goes through the same work for hunks and islands.
- 2026-12-09: H7 built. `isometer_space::hunks` gains the snap, support,
  the integer settle, the speed-bound test and `unsupported`. Cosmograph
  `hunks/admission.rs`: `Simulation::admit_hunks` checks a handback's
  revision and the speed bound, snaps an asleep hunk (a failed snap is
  recorded and the hunk settles from its last admitted placement), admits
  a moving one as `Moving`; `settle_hunks` settles a site's moving hunks in
  id order; both keep the rubble cap. `Command::AdmitHunks` and
  `Command::SettleHunks` log them. `hunks/host.rs` gives a host the store
  alone as ground, a site's hunks and joints, a hunk's mass from its books,
  viewed sites and moving sites. The tactile adapter and the ground profile
  moved from `mesocosm-runtime` to the shared `isometer-tactile`
  (re-exported under their old paths): one shared voxel shape per content,
  mass and inertia from books and densities, joints, held hunks kinematic,
  a logged push, quantized handback. `cosmograph-host::drive::hunks` runs a
  tick boundary for any host; Mesocosm's round calls it. Buoyancy joins
  with H15's fluid rule; what a peer draws between admissions is H17's.
- 2026-12-09: H8 built. `isometer_core::hunk::fill` fills `Prim` sets by
  case 1299's rule in integers, `boxed` and `inscribed` give a part's
  ellipsoid; drawn fills hash to a pinned digest. Cosmograph
  `hunks/parts.rs`: `Simulation::laid` reads a severing's boxes, classes
  and attachments before the body lets go, `lay` puts each part as a
  moving hunk with its origin the fragment and `Ball` joints at the
  child's pivot, and `unlay_parts` takes each away once its matter, its
  fragment or its unplaced life is gone, after every wound, act and
  advance. `State.parts` links each to its fragment's part; `hunks::held`
  reads that ledger in place; a carve of a carcass debits it, the piece
  with the most voxels keeping the link and the rest taking books of their
  own; a carve meeting a living part is refused. Both wound paths lay
  (the command and a staged act), and a living fragment searches for its
  arrival where the world profiles `growth:fragment`. `WorldTraits` and
  `Material` moved to `schema/world.rs`.
- 2026-12-09: H9 built. `isometer-render`'s `live_body::march`: each
  part's voxels kept beside its mesh (`PartMesh::voxels`), bricks and
  mips (`march/mip.rs`, the most massive child by `set_mip_weights`) in a
  `ContentMap`, one instanced box per placement drawn front to back whose
  fragment stage walks modulus's `BRICK_DDA_WGSL` brick layout and writes
  `frag_depth` (`march.wgsl`, the shade shared with the mesh in
  `body_shade.wgsl`), the damage mask (`PartDamage`), and
  `pick_marched` in the hit content's local frame. `BodyGeometry::Mesh`
  keeps the greedy mesh. The sprite bake draws through the same pass. The
  scene: `SceneBody::damage`, `BodyLayer::{set_geometry,
  set_march_settings}`, the starved-body hold in the hybrid frame, and
  the march counters in `BodyFrameStats`; Mesocosm's and Eponym's upload
  receipts count the march's bytes. Draws: coverage and depth against the
  mesh under both projections, one upload per content and none on return,
  WebGL2-class limits, the coarser mip and the mesh fallback, the damage
  mask, the pick, the scene's per-pixel occlusion, and the sprite hold.
- 2026-12-09: H10 built. `TraceLight`, `BodyLight` and Mesocosm's
  `section::light::Block` are gone; the tracer (`BrickFrameInput::light`),
  the body pass and the march (`FrameUniform`'s packed block and
  `body_shade.wgsl`'s `body_light`), the soft lens (`implicit::Frame::
  light`) and the sprite bake read `tenant::LightBlock` with its points
  through `LIGHT_BLOCK_WGSL`. `Scene::set_light` takes a block and
  refuses an invalid one. `isometer::occlusion`: the CPU volume laid per
  dirty box and composed per dirty brick, and its CubeCL cache behind
  `cubecl`. Draws: a torch three cells over the ground lights it by the
  window; a point light brightens traced terrain, a hunk and a body,
  alone and together, and darkens nothing, with a torch out of range
  changing no pixel; a point rebakes only the images it reaches; the
  dirty rebuild equals the whole one over drawn edits; a moving hunk on
  the grid covers its footprint; the kernel equals the definition bit for
  bit; and no crate under `cosmograph` or `isocosm-system` reaches
  `isometer` by any path dependency.
- 2026-12-09: H11 built. `isometer_render::skinned` reads joints out of
  a body's placements and attachments, weights one mesh from its greedy
  quads with a blend band at joints, poses it (`Pose::bones`, one 3×4
  matrix a joint), samples clips from a motor closure on the CPU, and
  writes glTF (`glb`). The live body pass draws a body whose `skin` is set
  through one indexed skinned pipeline beside its rigid parts and the
  march, caching each mesh by key and uploading only bones per frame.
  Draws: every vertex's weights sum to exactly one over drawn bodies,
  with the band blending at joints and none without it; the band reaches
  as far as it is set; at rest every bone is the identity and the skin
  lands on the rigid surface; a pose read from frames gives the frames
  back; a clip reads its own samples and between them as glTF's linear
  sampler; the skinned pass at rest covers the rigid parts' pixels under
  either projection, a posed skin moving 1 046 of 5 237; a skin whose
  bones do not match its mesh is refused; and a written file reads back
  through the `gltf` crate with the same joints, inverse binds, weights,
  palette indices and clip samples.
- 2026-12-09: H12 built. Eponym's `gpu::body::Tenant` keeps its calls
  (`set_room`, `set_body`, `light`, `look`, `set_background`,
  `set_depth_prepass`, `draw`) and draws through isometer's
  `LiveBodyRenderer`, each triangle list a single-joint `SkinnedMesh`
  (`SkinnedMesh::new` builds one from vertices). Mesocosm and Eponym take
  `tenant` without its `kiss3d` feature, so neither lock holds kiss3d and
  both `duplicates.toml` files lose its rows. `rg3c` passes on the shared
  pass; `room`, `crossing` (its smoke replays equal and moves) and
  `d1_depth` run on it under a virtual display; `d1_depth`'s receipt
  fails as it did before (Findings). The severance draw counts march
  loads beside mesh builds, which H9 had left out.
- 2026-12-09: Seiche's S5b built and pushed (seiche `ad56220`): the
  kiss3d wrapper is deleted from `tenant`, leaving the plain types.
- 2026-12-09: H13 built. `isocosm_core::lattice`: `Lattice` (origin,
  cells a square; squares by floor division, levels a square's side),
  `Square`, `Spot`, `SquareReading`, `SpotReading`, `Terrain`, `CoverMemo`,
  `OccupancyRevision`, `Diagonals` with the editions' plane distance and
  `distance3`, and templates (burst from a corner, emanation, cone by the
  edition's spread, line through square interiors). `isocosm_system::
  lattice`: `Edition` (from a pack's id) and its `ReadingRule` per size,
  `BoardView` over a `Volume` and the occupancy view, `read_square` and
  `Readings` (re-reading only squares meeting dirty boxes), cover in each
  edition through the segment walk with a memo by attacker spot, `step`,
  `fall` and `jump` by edition, and `walk` and `drop` for moves planned at
  an older revision. Draws: distances between drawn squares unchanged by
  drawn edits; the dirty re-read equals a whole read and reads only the
  squares the dirty boxes meet; bridges, walls, rubble and water read by
  the rule; cover against each edition's examples (Findings); a stale
  move stops at the last spot it reaches, blocked, unreachable or low,
  with the unchanged readings walking it to the end; a carved floor drops
  its body by the edition's fall.
- 2026-12-09: H14 built. `cosmograph::hunks`: sections on the site's
  grid and each hunk's own (`SectionKey`, `SectionGrid`, `SiteSections`,
  `Section`, `SectionHit`), `sections_in` and `strike` carving an emptied
  section with `MatterTo::Heap`, damage following carves and splits (each
  child takes the least hit points left among the parent sections it
  holds); `WorldEffect` (edit with matter, mode, limit and expiry; shift;
  emit; pour; drain; strike; push), `FillMode`, kept `Emitter`s and
  `Pushed` hunks the host's step applies, `Conjured::opened` for openings
  that fill back at expiry where still open, and `Command::Effect` and
  `Command::Strike`. `isocosm_system::world_effects`: each pack's
  `world-effects.toml` (declared as `world` records) listing every record
  as `none` or with templates in feet (strike, ignite, carve, fill, open,
  shift, emit, pour, drain, push over target, sphere, cylinder, cube,
  slab, cone, line, wall, panels, passage, shell or a drawn shape),
  instantiated on a `Lattice` and an `Aim` into world effects; section
  statistics per edition read by `read_strike`; `TargetSpec::
  world_on_hit` and `world_func` emitting into `Resolution::world`, and
  `Definition::world` into `Receipt::world`. Draws: a section's damage
  moves and turns with its hunk and divides at a split; an emptied
  section leaves hunks and rubble with the conserved total unchanged; a
  conjured wall cut before expiry returns only its remaining cells; an
  opening fills back only where still open; every record of both packs is
  classified once; every effect of every record instantiates under each
  option; strikes read each edition's statistics, immunities and
  hardness; an action naming a record emits on a hit and not on a miss or
  a closed gate.
- 2026-12-09: H15 built. `isometer_space::cells`, the CPU reference:
  `Window` (bricks, neighbours, ground, material, fluid, amount, heat,
  burning, emit), `CellRules`, `fall`, `level` (sideways in an order that
  turns with the tick), `spread` (heat, the SHA-256 ignition draw, signed
  emitters), and `basin` (filling to the held level first). The crate
  `isometer-fields`: `Kernels` running the same passes in CubeCL over
  `Planes` rebuilt from a `Window`. `cosmograph`: `FieldSchema` and
  material `Flow` and `Burn` with conversions, admitted with the world;
  `State.cells` (bricks of fluid, amount, heat and burning with the act
  and mass spent, a still count, a fluid revision) inside the witness and
  the undo snapshot; the grain stepped between events; held water
  crediting the site's account from the ground; conversions; burning to
  smoke and burn-outs as `MatterTo::Products` edits; settling into the
  store and waking; the basin solve past the active-cell cap; pours and
  drains admitted; the occupancy view laying fluid cells at depth. Draws:
  the device kernels equal the reference bit for bit and rebuild the
  same planes from state; a room dug under the water level floods to it
  through a cut wall and stops, its settled water waking into a hole dug
  beneath; G1 and the conserved total after every tick of floods, pours,
  drains and fires; wood burns to ash and smoke under the act that lit
  it while wood out of reach stands; a snuff puts a fire out and a
  smothered cell goes out; water on lava makes glass with the masses
  balanced; an advance cut three ways, and a watcher inspecting the site,
  reach the same cells, stores, edits and total; a world declaring no
  flow or burn holds no cell and serializes as before; flows, burns,
  conversions and channels it cannot run are refused.
- 2026-12-09: H16 built. `isometer_space::table`: `TableAct` (brush,
  lift, weld, arrange, spawn, remove), `act`, `Receipt` (store patches and
  each hunk's `Change`, made from the diff of the stores and tables),
  `undo` (previous values written back, made hunks taken, changed hunks
  put back under their ids, taken hunks under new ids, stale when changed
  since), `Seen` (store and hunk revisions a preview read; `admit`
  refuses a commit whose reach or patches changed since), `Reach`,
  `reach` and `reach_edit`; `isometer_space::board::Board`, the sim-off
  table. `cosmograph`: `Command::Table` and `Command::Undo` by a seat or
  the dev source, books for what an act makes, changes and takes, welds
  pooled to the site's ledger, `preview_table`, `table_needs`,
  `undo_needs` and `Session::table_receipt`. `isocosm-native`:
  `EditRight`, `Scope`, `Ops` on the seat grants with `SeatAction::
  {GrantEdit, RevokeEdits}`, the world's `PlayerHand` (arrange by
  default) out of initiative, `EditInput` with `TableEdit::{Act, Undo,
  Pour, Ignite}` and `submit_edit`; isonetry's `NativeEdit` and
  `NativeEditResolved`, re-admitted by every peer. Draws: the same acts
  with the sim off make the same volume and receipts while the sim books
  every hunk and keeps its total; the undo of any drawn act restores the
  volume it found, and its redo the volume after; of two GMs' commits
  from one revision the later is stale where they meet; a player's drawn
  edit under drawn rights (scopes, ops, materials, expiry, initiative) is
  refused exactly when no right covers it, leaving the session as it
  was, and otherwise has the GM's outcome.
- 2026-12-09: H17 built. `isometer_tactile::tactile::shown`: `Shown`
  (`admit` each entry's hunks and waiting pushes, `advance` by real
  seconds, `pose`, `admitted`), `ShownPose`, `Admitted`, `PeerSettings`
  (simulation on, 200 ms ease), and `TactileWorld::seat`;
  `cosmograph_host::drive::{peer_view, peer_entry, PeerEntry}`. Draws: a
  host's log of drawn collapses fed to several peers gives one admitted
  state on all while a simulating peer's shown poses differ from a peer's
  with its simulation off, two alike peers draw alike, the peer with its
  simulation off shows only admitted placements and the ease between
  them, and a late joiner holds the admitted state from its first entry
  and draws as the others once a hunk rests and its ease ends; a late
  joiner starts moving hunks at their admitted placements from rest; a
  waiting push wakes a resting hunk once; over a real sim, peers fed the
  log draw a logged push's flight and then the admitted placements.
- 2026-12-09: H18 built. `Edition::rule` takes the world's `Settings`
  for the square shares; `cosmograph_host::drive::hunk_act` settles an
  act's hunks within `settle_steps`; the settle budget's default is 900
  from the collapsing-wall measurement, and the brief's §16 records the
  measured rows. Draws: an act's hunks rest within the world's budget
  while a budget of one step leaves them moving. Measurements (Findings):
  the snap radius and settle budget on collapsing walls, the island flood
  at budgets up to the default, the cell passes at the active-cell cap,
  and 4 096 rubble pieces on the march.
- 2026-12-10: Mark answered D5 to D9. D5, D6 and D7 changed in code
  (`hunks/{weld, table, work, deeds}.rs`); D9 stands as built; D8's form
  grammar follows. Draws: a weld takes its books out of the total and a
  carve of the welded stone restores it; a lot divides over a split's
  pieces by book shares with only the cut debited; a carve of a polity's
  lot deeds toward its members, its representatives, or nobody once it
  has ended.
- 2026-12-10: D8 built. `isometer_core::form` (`express`, `solid`,
  `content`, `address`, the plate primitive), `isometer_mesh::form::
  voxelize`, `cosmograph::lineage::form` (`FormGenome`, `FormSchema`,
  `Command::Form`), and severed parts filling from them
  (`hunks/parts.rs`). Draws: each block at its defaults is one connected
  solid holding its joint ball; a gene moves the block that reads it and
  no other key does; a fill is the same in any primitive order and hashes
  to a pinned digest; a plate's distance agrees with a sampled triangle; a
  world admits a genome inside its ranges and budget and refuses each
  breach; a member expresses its group's level; a form changes only by
  its logged command, which replays; a severed part's hunk is its form's
  voxels, turned as it stood, inside its box, beside a line with no
  genome taking the defaults.
- 2026-12-10: H19 built on D10's first option. `cosmograph_host::drive`
  takes a list of viewers (`hunk_minute`, `hunk_act`) and gains
  `hunk_span`; `isocosm_native::native::hunks` (`settle`, `advance`) is
  called from table edits, the native input paths, edition actions,
  downtime, rounds and command batches; `isocosm_native::ruleset::world`
  aims and admits emissions, and holds the GM's rulings. Draws: the Done
  list of H19, in `cosmograph-host` (`tests/hunks_act.rs`) and
  `isocosm-native` (`tests/table_hunks.rs`, `tests/ruleset_world.rs`).
- 2026-12-11: D10 and D11 answered by card. D10 chose the option H19 was
  built on, so the build stands. D11 took the names list below as built;
  its names are no longer provisional.
- 2026-12-09: provisional names, for one naming round with Mark:
  `HunkTable`, `Occupancy`, `Fluids`, `Carved`, `Child`, `Split`,
  `EditBy::{Dev, Actor, Seat, Effect}`, `Books`, `StockSource::Hunk`,
  `Command::Conjure` with `lasts`, `Conjured`, `deed:lot-debited`
  (`LOT_DEBITED`), `HunkTable::gone` and `is_bare`; from H7, `Moved`,
  `Admitted`, `Command::AdmitHunks`, `Command::SettleHunks`,
  `unsupported`, the crate `isometer-tactile`, `GRAVITY`, `time_scale`,
  `TactilePick::Hunk`, `TactileError::Hunk`, `GroundVoxelProfile::
  with_fluids` and `occupies`, `TactileWorld::{set_frame, set_hunk,
  clear_hunk, set_joints, hold, push, moved}`, `HUNK_STEPS_PER_SECOND`,
  `hunk_steps`, `hunk_handbacks`, `hunk_minute`, and `Simulation::
  {store_volume, site_hunks, hunk_mass, voxel_weight, viewed_sites,
  moving_sites}`; from H8, `Prim` (the creature lineages brief's word),
  `fill`, `boxed`, `inscribed`, `WorldTraits::tissues`, `TISSUES`,
  `State.parts` and `Parts`, `Laid`, `Simulation::{laid, lay,
  unlay_parts, fragments_arrive}`, and the `fixtures` feature of
  `isometer-core` and `isometer-space`; from H9, `BodyGeometry`,
  `MarchSettings`, `PartDamage` (`seed`, `hidden`), `MarchHit`,
  `pick_marched`, `set_geometry`, `set_march_settings`,
  `set_mip_weights`, `last_unresident`, `PartMesh::voxels`,
  `SceneBody::damage`, `HybridSettings::starved_frames`,
  `HybridStats::starved_bodies`, the counters `march_upload_bytes`,
  `march_loads`, `marched`, `unresident` and `content_upload_bytes`, and
  the shader files `march.wgsl` and `body_shade.wgsl`; from H10,
  `LIGHT_POINTS`, `fixed_light`, `isometer_render::light::{quantized,
  stamp, local, nearest}`, `BrickTraceError::Light`, the WGSL
  `body_light`, Mesocosm's `section::light::{fixed, from_sim, scaled,
  daylight}`, and `isometer::occlusion` with `Occlusion`, `Mover`
  (`hunk`, `part`), `Packed`, `Bits`, `OcclusionError`, `kernel::Cache`,
  the constants `WORDS`, `SUB`, `TURN`, `SPAN`, `RING`, `RECORD`, and the
  `cubecl` feature; from H11, `isometer_render::skinned` with `Skeleton`,
  `Joint` (`bind`, `rest`), `SkinnedMesh` (`key`), `SkinnedVertex`,
  `SkinSettings` (`band`), `SkinError`, `Pose` (`rest`, `frames`, `bones`,
  `from_frames`), `JointPose`, `Bone`, `Clip` (`sample`, `at`), `glb`,
  `MAX_JOINTS`, `WEIGHT_UNIT`, `LiveBody::skin` with `SkinnedPose`,
  `LiveBodyError::InvalidSkin`, `BodyDrawStats::skinned`, the glTF
  attribute `_PALETTE`, and the shader file `skinned.wgsl` (`vs_skin`,
  `fixed_shade`); from H13, `SpotReading` (`floor`, `headroom`,
  `cover_from`), `Terrain::{Open, Difficult, Hazard, Water, Blocked}`,
  `CoverMemo`, `OccupancyRevision`, `Diagonals::{Uniform, Alternating}`
  and `plane`, `distance3`, `square_of`, `level_of`, `columns`,
  `squares_meeting`, `Facing8`, `burst`, `emanation`, `cone`, `line`,
  `places::segment`, `Edition::{Srd5e, Pf2e}` and `from_pack`, `Size`,
  `Share`, `ReadingRule` (`band`, `blocked`, `difficult`, `step`),
  `Cell`, `BoardView`, `body_box`, `read_square`, `Readings` (`reread`,
  `holds`, `clear_cover`), `BodySpace`, `Cover5e`, `CoverPf2e`, `Step`,
  `Damage`, `Fall`, `Jumper`, `Jump`, `PlannedMove`, `Stop`, `Walked`,
  `walk` and `drop`; from H14, `SectionGrid` (`ground`, `ground_box`,
  `of_voxel`), `SiteSections` (`left`), `Sections`, `Section`,
  `SectionHit`, `sections_in`, `strike`, `WorldEffect::{Edit, Shift,
  Emit, Pour, Drain, Strike, Push}`, `FillMode::{AirOnly, DisplaceLoose,
  ReplaceSoft}`, `Emitter`, `Pushed`, `world_effect`, `emitters`,
  `pushes`, `Shape::holds`, `Carved::offsets`, `Conjured::opened`,
  `Command::{Effect, Strike}`, `conjure_held`, the module
  `world_effects` with `Area::{Target, Sphere, Cylinder, Cube, Slab,
  Cone, Line, Wall, Panels, Passage, Shell, Drawn}`, `At`, `Way`,
  `Matter`, `Mode`, `Template::{Strike, Ignite, Carve, Fill, Open, Shift,
  Emit, Pour, Drain, Push}`, `Effect` (`option`, `count`), `Record`,
  `WorldFile`, `WorldRecords`, `Emission`, `Aim` (`drawn`), `Instancing`,
  `Scale`, `SectionRules`, `SectionStats`, `Substance`, `Tier::{Thin,
  Object, Structure}`, `read_strike`, `FIRE`, `TargetSpec::world_on_hit`
  and `world_func`, the pack record kind `world` and file
  `world-effects.toml`, and the channel names `fire`, `heat`, `fog`,
  `gas`, `wind`, `slick`, `overgrowth`, `spikes`, `hail`, `ink`,
  `tremor`, `parted`, `current`, `whirlpool`, `bearings`, `caltrops`,
  `oil`; from H15, the modules `isometer_space::cells` and
  `cosmograph::cells`, `Window`, `CellRules` (`full`, `gas`, `ignition`,
  `burn_heat`, `held`, `cooling`, `inert`), `Moved` (`credited`,
  `bricks`, `join`), `OPEN`, `SOLID`, `HELD`, `SIDE`, `BRICK`,
  `brick_of`, `cell_of`, `fall`, `level`, `order`, `spread`, `basin`,
  `IGNITE`, `ignition_draw`, `EMIT_ZERO`, the crate `isometer-fields`
  with `Kernels`, `Planes`, `RulePlanes` and `NONE`; `FieldSchema`,
  `Channel`, `Meaning::{Account, Condition}`, `Grain::{Columns, Sites,
  Regions, Cells}`, `Class::{Conserved, Pure, Advisory, Stored}` (the
  field brief's placeholders), `Flow` (`gas`), `Burn` (`ignition`,
  `rate`, `heat`, `ash`, `smoke`), `fields::Conversion` (`fluid`,
  `meets`, `makes`), `HEAT` (`cell:heat`), `BURNING` (`cell:burning`),
  `WorldTraits::{fields, conversions}`, `Material::{flow, burn}`,
  `Cells` (`stepped`), `SiteCells` (`revision`), `CellBrick` (`still`),
  `Burning` (`by`, `spent`), `Physics`, `Burns`, `FluidView`,
  `Simulation::{cells, cells_through, cells_waking, cells_touched, pour,
  drain, products, hand_ledger}`, `Settings::{cooling, fluid_depth,
  fluid_ceiling}`, and `IGNITES`; from H16, `Applied`, `cap`, the
  modules `isometer_space::table` and `board`, `TableAct::{Brush, Lift,
  Weld, Arrange, Spawn, Remove}`, `Acted`, `Change`, `Receipt`
  (`between`, `made_and_taken`), `Seen` (`of`, `admit`), `Reach`,
  `reach_edit`, `Board`, `Command::{Table, Undo}`, `TableNeeds`,
  `preview_table`, `table_needs`, `undo_needs`, `table_receipt`,
  `PlayerHand` and `Settings::player_hand`, `EditRight`, `Scope::{
  Everywhere, Site, Places, Hunks, Owned}`, `Ops`, `Hand`,
  `SeatAction::{GrantEdit, RevokeEdits}`, `Seats::edits`, `EditInput`,
  `TableEdit::{Act, Undo, Pour, Ignite}`, `submit_edit`, the input kind
  `vtt:edit`, `with_table_edit`, `NetMessage::NativeEdit` and
  `NativeEditResolved`; from H17, the module `shown`, `Shown` (`admit`,
  `advance`, `pose`, `admitted`, `ids`, `easing`), `ShownPose` (`of`),
  `Admitted` (the same word as `cosmograph::hunks::Admitted`, an
  admission's outcome), `PeerSettings` (`simulate`, `ease_ms`),
  `TactileWorld::seat`, `peer_view`, `peer_entry` and `PeerEntry`
  (`waiting`); from H18, `hunk_act`, `Edition::band`, and the private
  `hunk_boundary`, `stepped`, `SiteCells` (in `isometer_space::table`) and
  `Sited`; from D5 to D7, the private `Debit` (`at`, `before`, `left`),
  `welded`, `taken`, `owed`, `divided`, `piece_key` and `Debited::made`,
  and the lot key form `key#<hunk id>`, which reaches saves; from D8,
  `isometer_core::form` with `FormPart`, `express`, `solid`, `content`,
  `address`, `GENE_UNIT`, `DOMAIN_CORE`, `DOMAIN_FEATURE`, `DOMAIN_TRIM`,
  `Prim::Plate`, `Prim::{reach, reaches}`, `hunk::THIN`, the sixteen block
  names and every gene key
  (`form:blend`, `form:girth`, `form:taper`, `form:belly`, `form:lobes`,
  `form:lobe`, `form:bend`, `form:knob`, `form:width`, `form:thickness`,
  `form:rib`, `form:bead`, `form:lens`, `form:forks`, `form:spread`,
  `form:wall`, `form:open`, and the dotted keys of snout, jaw, ear, horn,
  wing, fin, crest and pincer), which reach saves through a genome's
  schema; `isometer_mesh::form::voxelize`; `cosmograph::lineage::form`
  with `Stream`, `Scope`, `GeneKind`, `GeneDef`, `FormSchema` (`template`,
  `fingerprint`), `FormCatalogue` (`schemas`, `shapes`), `FormGenome`
  (`levels`, `steps`, `levels_of`, `shapes`, `value`, `scoped`),
  `PartForm`, `Simulation::{part_form, adopt_form}`, `Lineage::form`,
  `WorldTraits::forms`, `Command::Form` and its outcome `formed`; and
  `LaidPart` (`bounds`, `form`, `half`, `turn`, `centre`); from H19,
  `hunk_span`, `native::hunks::{settle, advance}`, the module
  `ruleset::world` with `UseAim` (`to`, `points`, `drawn`, `option`),
  `Admitted` (`effects`, `struck`, `emptied`), `admit`, `emitted`,
  `standing`, `use_id` and its draw domain `vtt:use`,
  `Action::{RuleUse, MapMaterial}` and `State::materials`, which reach
  saves in the edition state, and `WorldRecords::{emit_from, rolls,
  materials}`.

- **2026-12-20.** H21 and H22 replace the site and spectator criteria. D12 records the motion requirement. Retained solver work is open.
