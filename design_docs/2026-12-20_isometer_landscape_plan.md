# Isometer: voxel landscapes from hand to horizon

**Status · 2026-12-20:** plan. Shared by the Isocosm table, Mesocosm and
Eponym. The implementation described below is proposed. Findings distinguish
the code in use from work still due.

## What the picture must do

The edge of a stair, the grain of the stone, the outline of a wood and the
profile of the mountains behind it should be legible in the **same frame**.
Moving in changes which detail we draw. It must not change which mountain
we were looking at, give a player knowledge, or cause a population to acquire
individual bodies. Zooming out to a flat map is useful, but does not meet
the landscape requirement.

Mark: "aesthetically and scale-wise, that bonsai was what I had in mind
originally. i like the idea of different aesthetic, stylistic projections
from the data, but if i was gonna pick one, that seems like a ringer."

Use the [Bonsai gallery](https://github.com/scallyw4g/bonsai#gallery)
as art direction. These are visual tests of **our** generated and authored
worlds. The links identify qualities, not assets to bring into a pack.

| View | Read in the reference | Require in Isometer |
| --- | --- | --- |
| [Room](https://github.com/scallyw4g/bonsai/blob/master/screenshots/abandoned_workshop.png) | Fine relief on masonry and wood, clustered colours, light in recesses | Mortar, edges and wear at a smaller grain than a game tile. Contact darkening grounds props without outlining every cube. A door still reads as an opening in shade. |
| [Figures](https://github.com/scallyw4g/bonsai/blob/master/screenshots/3_skele.png) | Few large value groups, distinct poses, small bright accents | Body, equipment and terrain take the same light. A facing, the hand holding a tool and a detached part survive the change between posed voxels and a baked image. |
| [Cover](https://github.com/scallyw4g/bonsai/blob/master/screenshots/grass.png) | Broad quiet surfaces interrupted by tufts, small colour breaks and long shadows | Distinguish soil, vegetation, exposed stone and wet margins by shape and value at play distance. Avoid uniform noise and a repeated grass stamp. |
| [Relief](https://github.com/scallyw4g/bonsai/blob/master/screenshots/ridgeline.png) | Stepped near edges, broad slope colour and a skyline several ridges deep | Keep recognizable peaks, saddles, shorelines and settlements in place through approach, turn and retreat. Haze separates distances; it must not conceal a streaming cutoff. |

## Scope of the proposal

**Reading, not ruled.** The [doctrine](doctrine.md) remains in force.
These are the four choices put to Mark. The middle column is the design
evaluated below, not a change to policy.

| Question | Proposed target | Alternatives and consequences |
| --- | --- | --- |
| Range (World 1, Presentation 5) | Continuous visible terrain on each supported world, plus a 2³⁰-cell-per-axis address and streaming test. | Requiring playable worlds of that span also changes founding, topology, persistence and edit qualification. A horizon-only requirement drops the absolute stress target. |
| Look (Presentation 1–2) | Principal shared voxel treatment across 3D cameras, retaining the 2:1 dimetric default and selectable alternative styles. | Give table and section their own defaults, or keep the new treatment opt-in. Neither requires changing cameras. |
| Detail (Directing 1, Stack 5) | Permit seeded enrichment inside known material or population envelopes. Anything that reads as real cover, harvest or a target needs world backing. | Restrict invented detail to texture, or allow explicit distant scenery with a defined transition at examination. |
| Pressure (Presentation 5) | Reserve examined ground and a coarse horizon together, reducing intermediate detail first. | The standing nearest-first rule can omit the horizon. Coverage-first would sacrifice near grain and require a separate exact interaction view. |

**What “continuous” means.** Cover every permitted, potentially visible
terrain interval out to the real world boundary or occluding horizon.
Unknown is not air. An intentionally hidden region, a physical occluder
and an exhausted budget must have distinguishable causes. A flat map, an
opaque fog wall and an unrelated backdrop do not count as coverage. A
walk toward a distant peak must meet the same terrain that drew the
skyline, including modifications made while away.

For the proposed large-span test, address a sparse 2³⁰-cell cube from
opposite corners. Place a near edit one cell from the observer and a
distant edited ridge in the same frustum. Pan across a local origin, turn
back, jump to the ridge and inspect its base cells. Test both signs and
a negative boundary. Compare to a translated small-coordinate reference.
At 8 cells per brick, 27 halvings span that cube. Its root must come from
a bounded recipe, not 27 levels of eager child construction. Distinguish
this address test from a founded campaign: repeat the travel, edit and
return on real generated worlds. Never infer metres from cell counts.

## Findings

**2026-12-20 · Where the work belongs.** Paths below are relative to
[shared/isometer/](../shared/isometer/) unless rooted at a product or
repository. These are the interfaces to extend, not a proposal for another
world engine.

- [Cosmograph's terrain view](../shared/cosmograph/src/terrain/mod.rs)
  supplies the site skeleton and material IDs to Isometer. The
  [volume](../shared/isometer/crates/isometer-space/src/volume.rs) reads a
  derived baseline and Nisus deviations; [occupancy](../shared/isometer/crates/isometer-space/src/hunks/occupancy.rs)
  adds resting hunks and fluid. Moving and held hunks have separate poses.
  Save, conservation, history and admission stay there. Seiche's Conatus
  proposes motion. Its Modulus supplies the shared CPU/shader walk, dense
  8³ R8 atlas slots and pointer volume; Tenant carries lighting and device
  data. See `seiche/crates/conatus/{nisus,modulus,conatus,tenant}/`.
- [Chart](../shared/isometer/crates/isometer-space/src/volume/chart.rs)
  unfolds square sites with edge transforms and cuts. [TerrainBands](../shared/isometer/src/scene/bands.rs)
  frames a fine square and an outer band at twice its cell size. If either
  overflows, **both** coarsen. Coordinates narrow to signed 16-bit brick
  keys. [Column sampling](../shared/isometer/crates/isometer-space/src/volume/paged.rs)
  keeps the top material in each vertical interval but the band samples just
  one horizontal column per coarse cell. A narrow crest between samples can
  vanish. The [existing seam test](../shared/isometer/src/scene/bands_tests.rs)
  checks actual emitted cells across two sites; extend it, including edits.
- [Scene](../shared/isometer/src/scene.rs) already joins bodies and traced
  ground by depth. [Shadows](../shared/isometer/src/scene/shadows.rs),
  [ambient occlusion](../shared/isometer/src/occlusion.rs), perspective
  [views](../shared/isometer/src/camera/views.rs), [hybrid images](../shared/isometer/src/hybrid.rs)
  and [frame queries](../shared/isometer/src/query.rs) exist. Today an
  [outer map](../shared/isometer/src/scene/outer.rs) has a second tracer;
  [query capture](../shared/isometer/src/scene/query_terrain.rs) knows those
  two maps. Multiplying that arrangement by every distance level would
  multiply passes, pointers and query copies.
- [Pack styles](../shared/isometer/crates/isometer-core/src/style.rs)
  currently change body display. [TerrainPalette, TerrainAppearance and
  Grade](../shared/isometer/crates/isometer-lens/src/lib.rs) and the
  [terrain shader](../shared/isometer/crates/isometer-lens/src/tracer.wgsl)
  separately handle materials, fog and colour steps. A camera is independent
  of both. A style switch alone cannot create the missing scenery or range.
- [Bonsai's world](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world.h)
  can address 2²⁴ chunks across at 64 cells per chunk. It [chooses detail by
  distance to a region and draws its parent until children are ready](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world.cpp#L1047-L1078).
  Its [GPU terrain dispatch](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world_gen.cpp)
  knows each chunk's resolution. This is a scale mechanism, not a measured
  frame rate or a requirement to store a dense cube. Our [rectangular grid
  generator](../shared/cosmograph/src/map/grid.rs) accepts up to 16 sites
  across and up to 2²⁰ base cells per site edge. This is one generator's
  domain, not a limit on every Cosmograph topology.

**2026-12-20 · Donor findings.** The existing offline comparison exercised
Svet 0.98.0 against generated Cosmograph site windows, the Watchtower tree
and the pack's hood. Mixed ground bricks round-tripped in less payload;
uniform bricks already have a compact form here. Soil placement survived
reversed tile requests. On the tree, keeping any occupied child enlarged
the silhouette, a half threshold kept it closer at intermediate distances
and porous reduction lost too much at the coarsest level. These are CPU
findings. They establish neither displayed quality nor a GPU memory saving.
The consumer and its controls live under `Code/testing/isocosm/`.

## What to take from Svet

[Upstream](https://github.com/IgorKonovalov/Svet) paths below refer to the
inspected source. “Callable” means a CPU interface worked independently in
the comparison. “Adapt” describes the operation to bring across our own
boundary. Nothing here adds a dependency.

| Source | Disposition and destination | What must differ |
| --- | --- | --- |
| [Brick classes](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/packed/format.rs) | Adapt for cold, mixed CPU pages and transfers; compare to [Ground](../shared/isometer/crates/isometer-core/src/ground/brick.rs). | Keep uniform and air shortcuts. Try mask plus sorted non-air palette and bit planes; fall back to 512 raw bytes when cheaper. Svet's wide case holds 16-bit IDs. Keep native 8-bit IDs, y/z/x memory order, content addresses and save bytes. Decode before Modulus upload. |
| [Reduction rules](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/mips.rs) | Callable reference for [content fallback mips](../shared/isometer/crates/isometer-render/src/live_body/march/mip.rs) and terrain summaries. | Distinguish load-bearing silhouettes from porous cover. Compare occupied-any, half with exposed-face voting and seeded coverage. Preserve thin features explicitly. A coarse opening cannot certify physical fit. |
| [Scatter](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/scatter.rs) and [growth](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/grow.rs) | Callable spacings and attraction-point branch construction. Use as references for plant and surface appearance. | Map site axes and scale; anchor to stable world data, honour boundaries and actual damage. [Canopy capture](../shared/cosmograph/src/trophic/canopy_light.rs) still reads living tissue. Never derive growth, harvest, food or cover from drawn leaves. |
| [Streaming](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/stream/mod.rs), [GPU mirror](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-render/src/gpu_world/mod.rs), [far faces](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-render/src/far_mesh.rs) | Adapt incremental window shifts, dirty feeds, prioritized uploads and material-preserving face merging. | The mirror reads a Svet World. Replace that input with disclosed chart pages. Its three coarse levels and roughly kilometre-scale demonstration are neither the depth nor the geometry of our worlds. Treat rasterized far faces as a candidate against the traced reference, not a change to Stack 8 by implication. |
| [Light baking](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-render/src/bake/mod.rs) and [sky](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-render/src/sky.rs) | Adapt surface-only work, coarse light while finer data is pending and directional sky response. | Key caches by the permitted scene and environment. Take sun and weather from the game, not an independent Earth clock. Bound work separately from geometry. |
| [VOX import](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-assets/src/scene.rs) | Callable parser; adapt scene flattening for multi-model props in [isometer-mesh](../shared/isometer/crates/isometer-mesh/src/bake/vox.rs). | Test parent transforms, pivots, mirrors, hidden layers and palette indexing. Transform z-up to y-up once. Round-trip the existing single-model assets. Refuse unsupported remaps explicitly. |
| [Failure reduction](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-dst/src/shrink.rs) | Borrow the method: minimize a failing pan, edit, disclosure or eviction trace. | Keep the same failing invariant and triggering action; compare the incremental scene to a fresh rebuild, not two repetitions of the same cache. |

Keep Svet's world, renderer, controller, entity hierarchy and network log
out of the runtime authority path. Even the [renderer dependency](https://github.com/IgorKonovalov/Svet/blob/main/Cargo.toml)
requires exactly wgpu 30.0.1 against [our 30.0.2 floor](../shared/isometer/crates/isometer-render/Cargo.toml);
a clean joint resolution fails. Fixing that would still leave a second
world mirror. The [headphone mixer](https://github.com/IgorKonovalov/Svet/tree/main/crates/svet-audio)
worked offline. Its material runs and reflection taps belong with Firewheel
under [one product](2026-11-28_one_product_plan.md), outside visual acceptance.

Before importing code, identify source path, revision, license, notices,
dependencies and a local comparison for the specific operation (Licensing 3).
For callable CPU tools compare using upstream unchanged behind an adapter
against implementing the operation in the owning crate. Check transitive
features, portability, maintenance and conformance before choosing. Preserve
the reference input and output tests either way. Do not transplant either
project's assets or require a second device.

## Shared contracts

**Reading, not ruled.** These are schema proposals, not Rust declarations
or new persisted types. Keep the public game seam small. A host supplies a
permitted scene, camera, looks, limits and a borrowed device. Isometer
returns colour and depth, the corresponding query snapshot and cost/coverage
statistics. The producer publishes or discards them together.

| Proposed value | Contents and invariant | Owner |
| --- | --- | --- |
| View input | World/branch, authorized site and body data, observation time, view and section mask, disclosure generation, allowed detail per subject, source revisions. Unknown, remembered, known-empty and live are distinct. | The game's host over [overlay](../shared/cosmograph-overlay/src/lib.rs). Never pass an unfiltered atlas to a client to hide with a shader. |
| Region address | Stable site ID, integer local origin, level and extent in base cells. A placement adds chart transform and view-relative origin. Wrapped copies share content, never placement. | `isometer-space` for native addressing and seams; Isometer scene for placement. |
| Page summary | Solid/empty/mixed bounds, surface and water ranges, exposed material weights, coverage, retained features and error bound. References to finer pages or a lazy recipe. No population IDs manufactured by sampling. | Derived from the permitted volume. Keep the recipe and conservative bounds independent of display colour. |
| Page generation | Address, world branch, permitted input identity, relevant site/store, resting hunk, fluid, neighbour and population revisions, reducer version. Separate placement, look, light and GPU-device generations. | Scene cache, derived and disposable. A missed revision range triggers a fresh read, never a partial patch. |
| Draw set | Non-overlapping page ranges, local transforms, level, valid slot generation, seam ownership, permitted body poses and cut geometry, frame and view identity. | Immutable until the last GPU reader and query release it. Destruction or withdrawal invalidates stale picks immediately. |
| Resolved look | Per-scene grade and atmosphere, material response and detail recipe, body tag, water, shadow, outline and mark treatment. Keep output pixel scale, camera and quality budget independent. | Pack data resolved by the host into shared presentation data. Changing it never reruns founding or changes a save, replay digest, edition rule or simulation tick. |

The cache key for **appearance** must include what generated it. The seed
for **placement** must not: derive placement from stable site coordinates,
layer and the established subject or population patch. A camera, cache slot,
frame number or unrelated edit must not reshuffle a hillside. Apply a changed
density as a threshold against stable priorities. Use an independent display
draw domain; drawing a frame consumes no simulation randomness.

## Implementation by feature

The letters identify work and tests, not a release order. A and B define
what C and D can draw. E and F use the same addresses and draw set. G checks
the actual products against all six. These refine the work described by
[the style brief](../mesocosm/design_docs/2026-11-08_per_type_styles_brief.md),
[L10, PR3 and PR4](../mesocosm/design_docs/2026-10-28_orthographic_voxel_presentation_plan.md),
[passage fit and PG5](../mesocosm/design_docs/2026-10-28_place_graph_engine_plan.md)
and [hunks H9–H11 and H17–H20](2026-12-07_hunks_plan.md).

### A. A coherent look across scales

Extend the existing style resolver. Propose a scene look with explicit
material and class overrides rather than a renderer per style. Resolve world
material keys to local IDs once; keep body palette indices separate. Resolve
the chosen scene, its table of material responses and the product's matching
body rule before drawing. Missing optional fields inherit the current look;
refuse unknown declared tags at pack load. Preserve older packs' colours.
Expose a preview and reset for scene look, material variation, atmospheric
depth and shadow strength. Store presentation choices outside the world.

- Shape the large colour masses first. Derive rock strata, soil transitions,
  snow where supported, moisture and sparse surface accents from disclosed
  elevation, slope, exposure and material. Where a fact is absent use the
  base material, not a guess about the world. Use stable clusters across
  neighbouring cells and discrete top/side values. Stop small features
  aliasing by reducing coverage before quantizing colour.
- Distinguish **base cells**, **visible grain** and **screen pixels**. A
  fine bevel, chip or tuft can use a local detail grid or face mask without
  scaling the physical cell. Keep non-solid relief within its declared
  visual envelope. Changes to navigable shape, line of fire or inventory
  belong to an admitted world edit.
- Bind the same linear-light material response to traced ground, moving
  hunks, posed parts and the sprite bake. Grade once into the chosen output
  transfer. Keep the exact-sRGB path, alternative grades, skinned/implicit
  looks, and flat board and map readings. A look is not a camera mode.
  A changed response invalidates affected pictures, not all geometry.

**Done when** the same world, time, camera and disclosed subjects can
switch looks and back with identical native state, selected IDs and
interaction. Compare live and baked views at all four facings under the
same light. Catch a stale sprite after a palette edit, a double transfer
curve and a surface pattern that swims during a one-pixel pan.

### B. Address the horizon without materializing it

Use the site's lifted volume as the finest source. Retain square-site edge
profiles and the existing integer transforms. A region covers a half-open
box: at level `L` a sample spans `2^L` base cells per axis; an 8³ brick
spans `8 × 2^L`. Split along native boundaries; adjacent drawn levels
differ by at most one at a shared edge. Horizontal patches can carry a
sparse vertical stack. Subdivide mixed vertical space around cliffs, cuts,
caves and constructed interiors; a height field alone cannot answer these.

1. Derive conservative bounds and homogeneous ranges directly from column
   recipes, sparse exceptions, deviation indices and disclosed overlays.
   Build a parent without visiting every descendant. Keep vertical intervals
   and cross-edge samples where the top surface alone is ambiguous. If an
   error bound cannot be established, mark it uncertain for refinement.
2. Reduce exposed surfaces, not buried material counts. Carry top and
   bottom extrema, edge profiles, water fraction and the location of a
   significant crest through reduction. Estimate geometric error against
   the represented surface. A level-zero read must agree with the stored
   volume at the same revision. Keep passages exact for movement, sight and
   edition cover even if their image is smaller than a pixel.
3. Address in signed wide integers, with checked shifts, floor division
   for negatives and explicit units per axis. Subtract the local origin
   **before** casting to floats. Map only bounded, level-local coordinates
   into Modulus keys. Rebase camera, lights, bodies, cuts, rays, shadow
   samples and picks together. Rebase depth calculations too: do not add a
   tiny ray-entry epsilon to a planet-sized float and expect it to survive.
4. Traverse actual adjacency. At a wrap, rotation or pole, map the border
   and halo through its native orientation. Re-root the chart before an
   unfolding cut enters play. Use separately transformed surface patches
   where one flat chart cannot cover the visible horizon. Reject unrelated
   seams and cull the far side of a closed world. A flat world ends at its
   real boundary. The world map retains its own projection.
5. An admitted edit dirties intersecting leaves, ancestors, neighbour halos,
   derived light and decoration. Include both ends of a moved hunk. On
   split or weld, remove old footprints before showing replacements.
   Recompute reductions on the newly disclosed state. Avoid scanning the
   world or replaying the edit log. GPU generation, where useful, evaluates
   the same bounded display recipe; keep a CPU reference. Gameplay never
   reads back a terrain shader to learn what exists.

**Done when** samples agree at both sides of rotated and wrapped borders,
including a carved tunnel, a thin soil cap, a shoreline, a welded structure
and an underground cut. Travel to a distant landmark, cross its seam, edit
it, retreat and return. Verify the same native coordinates and an updated
skyline. Break origin subtraction, skip a neighbour invalidation and erase
a thin ridge in separate controls. Measure pages touched versus visible
work as the world grows with the view held fixed.

### C. Keep the right detail resident

Replace the fixed pair of [bands](../shared/isometer/src/scene/bands.rs)
with an adaptive hierarchy under [residency](../shared/isometer/src/scene/residency.rs).
Keep the power-of-two grains and examined region. Vary which parts of
each ring refine. Use conservative bounds to reject invisible regions.
Compute error in **output pixels**: for an orthographic camera multiply
world error by pixels per unit; for perspective multiply by focal length
in pixels and divide by nearest positive depth. A bound crossing the near
plane needs close handling. Account for per-axis scale and the producer's
render scale. Use different split and merge thresholds and stable address
tie breaks. Distance alone cannot select detail in an orthographic view.

A page moves from requested through built and uploaded to drawable only
when its source, placement and disclosure generations still match. Hold a
valid parent until all replacing visible children and edge data are ready;
swap coverage atomically. Coarsen by the reverse handoff. Never retain a
revoked or edited parent for continuity: replace from current permitted
data or show an explicit gap. A cut, teleport, camera switch, branch change
or device loss cancels obsolete work. An old completion must not repopulate
a reused slot. A stationary camera must still request a frame when a
better page becomes ready.

For the proposed pressure rule, cost the visible root cover and the exact
examined footprint before issuing discretionary splits. Reserve both the
parent and its replacements during the swap. Spend remaining capacity on
the largest visible error removed per byte, with age to prevent starvation.
Reclaim optional transitions before either guarantee. If the minimum
cannot fit, report the deficit and use the standing nearest-first overflow
rule. Never let an approximate view silently become precise enough to aim at.

Track separate ceilings for terrain atlas, pointer tables, CPU summaries
and decoded pages, pending jobs, upload bytes per frame, lighting,
body/content atlases, sprite colour/depth and transition scratch. Include
the overlap of old and new generations and all live cameras. A slot is
charged until retirement. Split a large upload across frames without
publishing partial pages. Packing CPU pages changes neither the 512-byte
GPU slot nor the number of slots the device accepts. Compare a cold packed
cache to today's [uniform/dense representation](../shared/isometer/crates/isometer-core/src/ground/brick.rs)
including directories, decode time, edits and peak memory, not just payload.

**Done when** the selected cover has one owner per visible sample and
converges to the same result after a cold open, incremental pan, fast turn,
teleport or reversed worker completion order. Exercise L10's 8 MiB and
1 MiB terrain budgets, device edge clamps, two cameras, full queues and
insufficient space for a handoff. Count reserved slots per atlas, including
zero; two half-atlases do not have a single atlas's usable capacity. Reject
overcommit, stale results and holes from early eviction. Report exactly
which detail or coverage could not be supplied and why.

### D. Make visibility, depth and interaction agree

Have `Scene` consume the committed draw set instead of a primary and
optional outer map. Traverse visible page bounds front to back, skip empty
space, then enter Modulus's shared local walk. Keep a bounded page directory
and a CPU equivalent for queries; avoid walking base cells to the horizon,
a world-sized pointer texture or a full-screen trace per level. A hierarchical
skip must distinguish unknown from empty and exhausted traversal from sky.

At seams, give half-open ranges one owner. Evaluate both sides against a
shared edge profile and constrain finer boundary samples to meet the coarse
edge until neighbours refine. Keep the native terrain untouched. Disjoint
coverage prevents double hits but alone cannot bridge mismatched heights.
Test silhouettes from below and above, including diagonals, cliff faces,
hollows and the underside of overhangs. Do not seal a real opening with a
blanket skirt. Compare a far-face mesh only if it preserves these conditions,
depth and the same query result; a change to terrain tracing needs a ruling.

Use one depth convention for terrain, body parts, live hunks, cached sprites,
section faces, water and marks. Use level-local ray math with a common
monotone depth mapping; test near-clip discrimination at maximum range.
Keep the existing stable winner for ties. Replace the pair of captured maps
with immutable references to the exact page set, transforms and revisions
used for the accepted image. A coarse hit returns a region and its precision,
not a fabricated base cell. If authorized, refine for inspection and
revalidate the exact action through the host at the current revision.
Selection of the landscape does not select every occupant. A marker for a
known small passage is a separate PG decision.

**Done when** CPU and device agree on the nearest displayed subject and
page at seams, corners and ties. A staged frame that is discarded cannot
change the active pick. The same aim through smoke, a cutaway or a water
surface cannot acquire an undisclosed target. A stale edit, turn, device
recreation and seat switch all invalidate the old answer. Disabling the
page-generation check or treating a coarse hit as an exact target fails.

### E. Give the world detail without creating another ecology

Read the site's disclosed cover, stems, ages, damage, rock, wetness and
built features through the host. Distinguish a named body's actual part
tree from the appearance of aggregate cover. Never place one decorative
stand-in for each member of a population. Draw population patches at their
permitted grain, with a coverage budget, and remove a promoted individual's
contribution from the aggregate before drawing its live form. A change in
population or season should change density and composition, not the phase
of every unrelated patch.

- Use a world-anchored candidate lattice with a priority and spacing halo
  for each cover layer. Query through the real neighbouring site transform,
  resolving edge ties by canonical address. Restrict a halo to inputs this
  seat may know. Compare a whole region with separately paged subregions,
  different request order and different chart roots.
- Constrain branch construction to the known form's envelope, attachment
  and growth direction. Vary branching, crown density, ground cover and
  dead material by the permitted traits and habitat. Keep real wounds,
  missing limbs and clearings across reductions. Authoring a multi-model
  prop yields transforms and materials for the existing pack binding;
  animation and body IDs still come from the game.
- Separate **whether a coarse cell is occupied** from **which material
  wins**. Test half occupancy for broad masses, anchored porous sampling
  for leaves and grass, and retained structure for limbs, landmarks and
  narrow walls. Seed coverage in canonical space, not page-local space.
  Carry sparse canopy coverage and dominant colour into distant patches.
  A coarse leaf cloud must neither become a solid cube nor silently erase
  the last legible tree. Measure several facings and projected sizes.
- Keep [R0/R1](../shared/isometer/src/hybrid/settings.rs) live and cached
  poses and the held-detail bounds through R2 individuals, R3 groups and
  R4 maps. Terrain detail and body identity are separate choices. Position
  and depth remain current as image updates slow. Dither distinct
  representations with one owner per pixel and hysteresis, never double
  their shadows or markers.

**Done when** the same declared population yields the same placement
through load order and a border crossing. A harvested, burned or cleared
patch stays changed from either side. Assert that styling and camera
movement cannot affect [population activity](2026-12-14_cosmograph_simplification_plan.md),
light capture, sight, traversal or replay. Test dense and sparse crowns,
isolated trunks, bare soil, flooded ground, changed seed and malformed
asset axes. Reject a shifted palette, a regenerated severed branch, false
cover and camera-dependent placement.

### F. Carry light, air and water across the whole view

Use the shared light block and the world's field for sun direction, colour
and time. Compute direct light, ambient sky, local emitters, shadow and
recess darkening before the common grade. Keep the existing optional
shadow and ambient controls. Preserve hard readable face changes under
soft sky fill; prevent several occlusion terms from blackening the same
corner. Relight cached poses on the relevant light stamp. A cutaway cap
is a display surface, not a new sunlit floor.

The near [occlusion volume](../shared/isometer/src/occlusion.rs) resolves
moving silhouettes. For distance, derive directional blockers and sky
openness from the same permitted page hierarchy. Use finer data only in
its valid range and blend the lighting estimate, not two copies of the
geometry. Invalidate neighbours and affected receivers when a wall opens,
a light moves, a tree falls or knowledge changes. Bound stale lighting;
on revocation clear it immediately. Use distance, elevation and disclosed
conditions to separate layers of air and sky. Keep a readable treatment
for dark interiors and underground sections.

Give water its own visible surface, banks, depth response and underwater
view. Use the world's distinction between held level and finite fluid.
A ripple does not move a cell. Keep opacity, refraction if enabled, fog,
transparent sorting, submerged silhouettes and the host's pick-through
policy consistent. Do not infer a new body of water by averaging across
a dam or filling an empty cavern.

**Done when** opposing views of a door, ridge, moving hunk and shoreline
agree under sun, night, local light and a changing water level. Verify
body-on-ground and ground-on-body shadows across detail boundaries with
each effect on and off. A hidden wall, light or creature must leave the same
permitted image, pick, reflections and shadows as its absence. An old
light bake finishing after withdrawal is a required failure control.

### G. Carry the same scene through the products

| Consumer and actual entry | Integration and done-condition |
| --- | --- |
| [Isocosm native board](../crates/isocosm-views/src/scene/board/native/source.rs) | Extend the authorized FamilyTable/VttEndpoint picture beyond the current `GroundTerrain` when the seat may see farther. Bind styles through the [board's](2026-10-28_board_on_isometer_plan.md) existing appearance classes. Under four quarter turns, pan and scale, a tile, a measured range, an admitted hunk and a legal target agree with the edition grid. Compare DM and restricted seats. Keep flat board and overlay legibility. |
| [Mesocosm section](../mesocosm/crates/mesocosm-genet/src/section.rs) and [staging](../mesocosm/crates/mesocosm-genet/src/borrowed_section/producer.rs) | Replace the equal budget split on charted views and retain the local section path. Carry a followed organism through overview, terrarium cut, neighbouring habitat and return; verify habitat continuity, examination bounds, exposed layers and population marks. Exercise publish, discard and withdrawal. |
| [Eponym borrowed scene](../eponym/crates/eponym-client/src/borrowed/source.rs) and [residency](../eponym/crates/eponym-client/src/residency.rs) | Bridge the close `GroundTerrain` picture and moving view to the same pages. Check [E3/E4](../eponym/design_docs/2026-10-28_eponym_overlay_plan.md) overview, shoulder and eye views, rapid yaw, doorway clearance and contact. A distant silhouette cannot change a reach or collision answer. |
| [Shared producer](../shared/isometer/src/producer.rs) and bench | Carry look, page readiness, disclosure and light generations in the frame signature. Use the host's device and targets. Exercise simultaneous main and overview cameras, resize, suspend, restart and branch restore. Document the settings, reset, quality limits and meaning of reduced coverage for players and pack authors. |

### Acceptance across features

1. Keep a comparison set of the same authored room, generated populated
   sites and wide landscapes across the cameras above. Record pose, view,
   display scale, time and disclosure with local captures. Compare stills
   and motion against the art criteria, including an unstyled control.
   Include slow zoom across thresholds, a fast reversal and a stationary
   camera during streaming. Require an explicit visual review of grain,
   silhouettes, contact, palette and horizon stability. CPU counts cannot
   stand in for that review.
2. In automated tests compare incremental pages with freshly derived
   pages after each operation. Count missing and overlapping samples,
   wrong IDs, visible seams, stale work and exposure of private facts.
   Require zero unintended occurrences. Include empty space, negative
   origins, off-axis rays, rotated borders, overhangs, stacked interiors,
   split/weld, save/reload, branch divergence and two seats with different
   knowledge. Every deliberately broken control must be detected.
3. Test native GPU output and interaction in all three hosts. Compare
   matched scenes against the current path at equal viewport, render
   scale, settings and hardware. Report cold fill, steady movement, edits
   and worst transitions separately: CPU preparation, GPU pass time,
   p50/p95/p99 frame times, slowest frame, time to restore refinement,
   uploads, page churn, peak resident and transient bytes and visible
   omissions. Include the old ground and body paths as controls. A
   profile passes only inside its declared limits; name unqualified
   adapters and profiles. A target on one GPU is not a fleet guarantee.
4. Keep the world revision, knowledge, material accounts, physical
   handbacks and edition outcomes identical for the same admitted inputs
   across preferences, camera paths and rendering disabled. Verify the
   draw schedule does not advance game time. Keep captures and heavy
   measurements under `Code/testing/isocosm/`, outside the repository.

## Progress

- 2026-12-20: Compared the current host paths, terrain, style and query
  contracts with Bonsai and Svet. Recorded the implementation and checks;
  renderer work is outstanding.
