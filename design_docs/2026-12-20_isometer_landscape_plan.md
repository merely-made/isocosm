# Isometer: voxel landscapes from hand to horizon

**Status · 2026-12-27:** in progress across Seiche (`modulus`), Isometer, Isocosm, Mesocosm and Eponym. D16 to D18 (cases 1466 to 1468) settle seeded sub-cell visual micro-voxels over physical base cells, cost-gated merged far faces bounding a hierarchical classed-brick near raymarch, optical water, physical sky, unified ground/body voxel AO, voxel-silhouette body shadows, and articulated `FORM_GRAMMAR_V2` bodies with pattern streams. D19 to D22 settle full retirement of `TerrainBands` and Eponym `StableResidency`/`PAGE_RANGES` onto `i64`-keyed D2 horizon residency, the D6 crisp voxel-aligned sightline opening, opt-in shared-device CubeCL occlusion + `table_map` hybrid R0/R1, and `streams[3]`/`legs::Stride` 4-joint skinned motion with rigid-gear exclusion.

**Status · 2026-12-26:** §A implements material surfaces, daylight, branching trees and dressed figures on the table map. The wider contract for carrying forms and marks across crafts (1452 to 1457, 1460 to 1462) is proposed.

**Status · 2026-12-24:** §A keeps physical scale and puts enlarged landmarks on the map or minimap (1442). Procedural appearance and its acceptance comparisons are proposed. The shell comparisons below apply 1446 to 1448. The regional contract adds proposed path wear (1450).

**Status · 2026-12-22:** in progress for the Isocosm table, Mesocosm and Eponym.
Playable scale, memory priority, terrain inhabitants, a shared 3D look,
sea height, a local follow cut, established ranges and the connections
between landforms, water, weather and regional starts are ruled.
The replacements below are engineering recommendations.

## Decisions

- **D1, the world is playable at scale (2026-12-20), refines world.1.** Mark: "Require actual 2³⁰-cell playable worlds too. Include generator, topology, editing and save changes wherever needed." The span is per axis in base cells. Test a founded campaign, not just a renderer with large addresses.

  Links: area World generation · draws on 11, 12, 13, 73, 124, 998, 1258 · summary Playable worlds must span 2³⁰ base cells per axis through generation, navigation, edits and save/restore.

- **D2, protect both ends of the view (2026-12-20), refines presentation.5.** Mark: "Protect examined ground and reserve a coarse horizon, sacrificing middle-distance detail first. Report when both cannot fit."

  Links: area Presentation · draws on 296, 425, 368, 369, 372, 374 · summary Reserve examined ground and a coarse horizon together, reduce intermediate detail first and report the deficit.

- **D3, inhabiting terrain and acting in it (2026-12-20), refines bodies.1.** Mark: "So: some entities maybe inhabit/paint terrain, and behave more cheaply like cellular automata, following simple trait-based rules. Others make decisions as individuals or groups, or share a collective self." Also: "I would like overgrowth" and "waiting retained and able to be acted upon in a reactive manner". A terrain inhabitant can change its environment, supply cover and be harvested. Its visible foliage can be a lineage-driven reading of an extent that also includes roots. Being present does not imply a decision every tick.

  Links: area Bodies and anatomy · draws on 1216, 1218, 1219, 1228, bodies.2, processes.6, stack.5, directing.1 · summary Terrain inhabitants can use cheap local trait rules and remain reactive at rest. Individuals, groups and collective selves can decide.

- **D4, one principal look across cameras (2026-12-20), refines presentation.1.** Mark: "Make the Bonsai-like treatment the principal shared 3D look across cameras. Keep the 2:1 default and selectable alternative styles." Clarified: "i'm ok with a different aesthetic, just that I would like a principal shared 3d look across cameras regardless of bonsai or not". The shared look is required; the aesthetic is open.

  Links: area Presentation · draws on 18, 382, 387, 1131, presentation.2 · summary A principal shared 3D look across cameras, with a 2:1 default view and selectable alternatives. Bonsai is a reference, not a required aesthetic.

- **D5, sea height at founding (2026-12-20), refines world.6; promoted to case 1403.** Mark: "Let me set sea height instead. Show the resulting area, but let the seed and terrain decide how much floods."

  Links: area World generation · draws on 1403 · summary Set height and report wet area rather than fitting the terrain to a percentage.

- **D6, a local opening in the overview (2026-12-20), refines presentation.1; promoted to case 1408.** Mark: "Cut a small opening along the sightline to the creature. Keep the surrounding landscape intact, even though the opening moves as you follow it."

  Links: area Presentation · draws on 1408 · summary Clear the followed creature's sightline locally. Preserve manual cuts, cover and knowledge limits.

- **D7, suggested sea height (2026-12-20), refines D5; promoted to case 1413.** Sample one seed-chosen site's smoothed elevation on the final grid. Leave a supplied level alone.

  Links: area World generation · draws on 1413 · summary Suggest a local height, independently of flooded area.

- **D8, founding density (2026-12-21), refines D1; promoted to cases 1414, 1416 and 1417.** Use each lineage’s suitable area, independent of site boundaries. Doubling both dimensions quadruples the budget at equal suitability. Flooding can favour swimmers and leave a land lineage absent. Expose density and the resulting count.

  Links: area World generation · draws on 1414, 1416, 1417 · summary Habitat and player-set density determine starting lives.

- **D9, inherited suitability (2026-12-21), refines D8; promoted to cases 1418 and 1419.** Generate and edit gas exchange, support and tolerance of immersion. Derive which habitat the lineage can use. A sea edit cannot change its biology.

  Links: area Bodies and anatomy · draws on 1418, 1419 · summary A body's traits determine suitable habitat rather than a separate label.

- **D10, origins of relief (2026-12-21), refines world.4; promoted to case 1426.** Mark: "Give the range a cause, age, underlying rock and present activity as starting facts. A collision, a volcanic chain or a living world’s spine can shape the land without replaying its entire formation."

  Links: area World generation · draws on 1426 · summary Found the cause, age, rock and activity of a range.

- **D11, ocean access (2026-12-21), refines world.6 and world.7; promoted to case 1427.** Mark: "Only flood from an actual ocean connection. Rain, rivers, groundwater and losses determine whether an isolated basin holds a lake, marsh or dry ground. Cutting a pass can let the sea in."

  Links: area World generation · draws on 1427 · summary Require an ocean connection for sea flooding. Account for inland water separately.

- **D12, regional moisture (2026-12-21), refines world.4; promoted to case 1428.** Mark: "Yes. Let regional moisture carried by wind respond to water and living cover. Enough clearing, irrigation or overgrowth can change rainfall elsewhere and feed back into the ecology."

  Links: area World generation · draws on 1428 · summary Let water and living cover affect rain downwind and the ecology it supports.

- **D13, regional starts (2026-12-21), refines world.1; promoted to case 1429.** Mark: "Found the connected country. Give the river a real source and let relevant upstream water, habitats and populations act in aggregate. I can travel there. Unrelated continents needn’t be settled yet."

  Links: area World generation · draws on 1429 · summary Found a region with the sources and populations that affect it. Preserve them on arrival.

- **D14, worn paths (2026-12-24), refines world.12; promoted to case 1450.** Mark: "Let repeated traffic wear paths where the ground permits, and let them fade. Deliberately improved roads still require work."

  Links: area World generation · draws on 1450, world.7, world.12 · plans isometer-landscape, sim · summary Passage can wear a recoverable trail. Deliberate road improvements take work.

- **D15, suggested looks (2026-12-26), refines vtt.5; promoted to case 1464.** Mark: "Use the grown body and ruleset ancestry for a suggested look. Keep explicit player choices, and leave the character’s stats and physical reach alone."

  Links: area The VTT · draws on 1464 · summary A body and edition suggest an editable appearance.

- **D16, visual sub-cell micro-voxels over physical base cells (2026-12-27), refines presentation.1; promoted to case 1466.** Mark: "(Recommended) Subdivide visual micro-voxels over physical base cells: keep world/edition base cells authoritative, and trace deterministic seeded sub-cell geometry (4x4x4 or 8x8x8 bevels, tufts, mortar courses, wear within declared envelopes) near the camera".

  Links: area Presentation · draws on 1466, stack.5, isometer-landscape D4 · summary Keep base cells authoritative and trace deterministic seeded sub-cell micro-voxel relief near the camera within declared envelopes.

- **D17, cost-gated far faces and hierarchical near raymarch (2026-12-27), refines stack.8; promoted to case 1467.** Mark: "(Recommended) Cost-gated far faces + hierarchical near raymarch (Svet ADR-0095 / landscape plan §D): rasterize merged coplanar faces for stable coarse pages into a depth/hit prepass that bounds grazing rays, and hierarchically ray-march near, edited, and sub-cell pages".

  Links: area Stack and engine · draws on 1467, presentation.5, isometer-landscape D2 · stack · summary Rasterize merged coplanar far faces into a depth/hit prepass bounding grazing rays and hierarchically trace classed near, edited and sub-cell pages.

- **D18, unified micro-voxel engine across landscape, water, sky, AO and articulated bodies (2026-12-27), refines presentation.1, presentation.6 and stack.8; promoted to case 1468.** Mark: "(Recommended) Unified micro-voxel engine: hierarchical landscape ray-tracing, optical water (refraction + depth absorption + riverbed) and physical sky/voxel AO, plus articulated FORM_GRAMMAR_V2 micro-voxel bodies and pattern streams across Mesocosm and Isocosm".

  Links: area Presentation · draws on 1468, bodies.2, presentation.1, presentation.6, stack.8, isometer-landscape D4 · summary Optical water, physical sky, unified ground and body voxel AO, voxel-silhouette shadows, and articulated FORM_GRAMMAR_V2 bodies with pattern streams across Isocosm and Mesocosm.

- **D19, full retirement of `TerrainBands` and Eponym `StableResidency` / `PAGE_RANGES` (2026-12-27), refines D2 and presentation.5.** Mark: "Migrate all three product paths and retire Eponym's StableResidency / PAGE_RANGES: [40, 88, 128] tests onto the new D2 sparse residency too".

  Links: area Presentation · draws on 296, 425, isometer-landscape D2, isometer-landscape D17 · summary Replace TerrainBands in Mesocosm, single-band GroundTerrain in Isocosm table_map and Eponym borrowed, and Eponym StableResidency/PAGE_RANGES with i64-keyed D2 HorizonResidency.

- **D20, crisp voxel-aligned sightline aperture in the 2:1 overview (2026-12-27), refines D6 and presentation.1.** Mark: "(Recommended) Crisp voxel-aligned capsule/cylinder along the sightline (margin = subject radius + 2 cells) stopping at the followed subject's depth; on by default whenever following a disclosed subject in 2:1 overview, with a user toggle to disable".

  Links: area Presentation · draws on 1408, isometer-landscape D6 · summary Default-on, toggleable crisp voxel-aligned cylinder along the sightline to the disclosed followed subject, stopping at subject depth without altering cover, shadows or knowledge.

- **D21, opt-in shared-device CubeCL occlusion and `table_map` hybrid R0/R1 (2026-12-27), refines presentation.2 and stack.8.** Mark: "(Recommended) Keep cubecl behind an opt-in Cargo feature (enabled in isometer tests and optional in hosts) sharing Scene's existing wgpu::Device/Queue with bit-exact CPU fallback; wire hybrid R0/R1 into table_map and keep BodyMode::Hybrid opt-in in mesocosm-genet (case 1175) until zoom-dither frame time is measured inside 16.7 ms".

  Links: area Stack and engine · draws on 1161, 1169, 1170, 1171, 1175, stack.8 · summary Gate CubeCL occlusion behind an opt-in feature on Scene's shared wgpu device with CPU parity fallback; enable R0/R1 hybrid in table_map and keep Mesocosm Hybrid opt-in per case 1175.

- **D22, organic joint blending with rigid gear pinned single-joint (2026-12-27), refines bodies.2 and stack.8.** Mark: "(Recommended) Organic joint blending (band = 2.0) between skeletal body parts, with rigid gear, weapons, armor plates, and held items pinned to a single parent joint (weight = 1.0, zero bending), driven by streams[3] Motion + isometer_core::legs::Stride across Mesocosm creatures and walking Isocosm tokens".

  Links: area Bodies and anatomy · draws on 1263, 1299, 1300, 1305, 1313, 1468, bodies.2, stack.8 · summary Blend organic skeletal joints within band 2.0 while pinning rigid gear, plates and held items to one joint; drive gait and idle poses from FormGenome streams[3] and legs::Stride.

## Which architecture to build

**Replace the two-band terrain engine.** Its unit of work is everything the
camera might frame at two chosen resolutions. The right unit is a region
that needs to change. A camera should change requests for detail, a shovel
should change pages of matter and a fire should schedule work on its
front. None should require visiting the rest of the world.

Use a **sparse spatial index for discovery**, addressed in the world's
native coordinates. Reject a universal tree of live regions. The page where
a root is found does not determine which plant it feeds. Hydraulic openings,
living connections, mobile contact islands, alliances and witness chains
can all cross different boundaries. Keep those relations with their
owners. At any instant three different sets matter:

- **What has changed:** durable deviations from a versioned generator, plus
  actual state and history. Its size depends on what has happened.
- **What is active:** places and processes due to act, including those out
  of sight. Its cost depends on causal work, not camera distance.
- **What can be seen:** a set of non-overlapping regions covering the view,
  coarse to the horizon and exact on examined ground. Its cost depends on
  output resolution, visible complexity and the device budget.

These sets can share addresses without sharing partitions or lifetimes. A burnt forest can be asleep,
unloaded and still burnt. A river can be moving outside every camera.
Looking at the far shore does not wake its soil or create its inhabitants.

| Where to spend engineering effort | Replace | Why this wins |
| --- | --- | --- |
| Essential for scale | Enumerated map, whole-world chart and copied site stores → coordinate-addressable regions with indexed changes and shared immutable roots | A remote edit or a larger map must not increase the work of looking at an unchanged room. |
| Essential for scale | Repeated framing, equal band allocation and global coarsening → Bonsai's independently refinable terrain with a joint foreground and horizon reservation | Spend detail where it removes visible error. An expensive valley should not reduce the detail in a doorway. |
| Essential for sustained motion | Discovering changes by rescanning, rebuilding pointer boxes and copying maps → Svet's change cursors, moving frontier and bounded queues | A one-page step mostly reuses the previous view. Workers must produce the pages the GPU will actually show. |
| Essential for play | Whole-space copies for rollback and replay from genesis for routine opening → touched-page transactions, sleep/wake scheduling and resumable snapshots | Simulation and history can make a sparse renderer irrelevant if each tick or load still pays for the past. |
| Proposed hit generation | One visibility result. Reuse merged faces for stable pages where they save work. Retain the hierarchical walk for dense projections, changing regions and exact close work. | At the same output size, drawing more tiny faces can cost more than tracing the covered pixels. Count projected area, faces and rebuilds together (§D). |
| Worth taking for density and appearance | Dense mixed brick transfers, single-column distant samples and uncorrelated decoration → classed brick payloads, feature-preserving summaries and stable seeded detail | Spend bytes on material variation and silhouettes. Compression and foliage cannot fix an unbounded search. |

**What to retire.** Remove `TerrainBands` as the policy and address space,
`framed_bricks` as the world-scale planner, the second world tracer and
two-map query captures. Retire eager site walks, whole-store copies and
replay from the start as requirements for routine play. Local array walks
remain appropriate **inside** a bounded page. Keep one world, one mutation
path and one visibility result across the products. A permanent wrapper
that runs the old pipeline beside the new one fails this design.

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
to study legibility at different scales. The examples below are a candidate
treatment, not a style mandate. Judge the principal look on our generated
and authored worlds. Keep the same material, light and silhouette language
when changing cameras. The links identify qualities, not assets to import.

| View | Read in the reference | Require in Isometer |
| --- | --- | --- |
| [Room](https://github.com/scallyw4g/bonsai/blob/master/screenshots/abandoned_workshop.png) | Fine relief on masonry and wood, clustered colours, light in recesses | Mortar, edges and wear at a smaller grain than a game tile. Contact darkening grounds props without outlining every cube. A door still reads as an opening in shade. |
| [Figures](https://github.com/scallyw4g/bonsai/blob/master/screenshots/3_skele.png) | Few large value groups, distinct poses, small bright accents | Body, equipment and terrain take the same light. A facing, the hand holding a tool and a detached part survive the change between posed voxels and a baked image. |
| [Cover](https://github.com/scallyw4g/bonsai/blob/master/screenshots/grass.png) | Broad quiet surfaces interrupted by tufts, small colour breaks and long shadows | Distinguish soil, vegetation, exposed stone and wet margins by shape and value at play distance. Avoid uniform noise and a repeated grass stamp. |
| [Relief](https://github.com/scallyw4g/bonsai/blob/master/screenshots/ridgeline.png) | Stepped near edges, broad slope colour and a skyline several ridges deep | Keep recognizable peaks, saddles, shorelines and settlements in place through approach, turn and retreat. Haze separates distances; it must not conceal a streaming cutoff. |

**Art recommendation.** Seed fine detail within known surface or population
bounds. Cover, resources and targets require real world backing. The renderer
can vary the leaves; it cannot invent the tree's ability to stop a shot.

**What “continuous” means.** Cover every permitted, potentially visible
terrain interval out to the real world boundary or occluding horizon.
Unknown is not air. An intentionally hidden region, a physical occluder
and an exhausted budget must have distinguishable causes. A flat map, an
opaque fog wall and an unrelated backdrop do not count as coverage. A
walk toward a distant peak must meet the same terrain that drew the
skyline, including modifications made while away.

## Findings

- **2026-12-27 · Audit of built-but-unwired capabilities and live renderer gaps.**
  Eight capabilities already built in `seiche`, `shared/cosmograph` and
  `shared/isometer` had zero live gameplay callers:
  1. `seiche`'s `modulus::pages` (`Encoding::{Missing, Empty, Uniform, Packed, Dense}`, `Directory`, `PAGE_DDA_WGSL`) was only exercised by `modulus` tests while `isometer-lens` and `isometer-render` bound dense `texture_3d<u32>` slots via `BRICK_DDA_WGSL`.
  2. `seiche`'s `conatus::resident::chunk::pages::PagedView` and `PlaneBundle` were only called by `isometer-lens/examples/resident_ground.rs`.
  3. [`isometer_core::form`](../shared/isometer/crates/isometer-core/src/form.rs) (`FORM_GRAMMAR_V2`, 16 procedural shape blocks with `DOMAIN_CORE..DOMAIN_TRIM` and `MATERIAL_BODY..MATERIAL_EDGE`) was called only for severed hunk carcasses and `figure.rs::mass`, while live Mesocosm creature skinning in [`isometer/src/skin.rs`](../shared/isometer/src/skin.rs) still called `VOXEL_GRAMMAR_V1` with flat averaged part colours.
  4. [`cosmograph::lineage::form`](../shared/cosmograph/src/lineage/form.rs) (`FormGenome` 4-stream `Form`, `Color`, `Pattern`, `Motion` seeds and `Simulation::part_form`) was never called by [`cosmograph::attention::spatial::skin_parts`](../shared/cosmograph/src/attention/spatial.rs), which passed empty `shape`, empty `variation` and zero seeds (now wired via `Simulation::skin_parts`).
  5. [`isometer::occlusion::kernel::Cache`](../shared/isometer/src/occlusion/kernel.rs) (CubeCL GPU occlusion composition) was never called by [`scene/shadows.rs`](../shared/isometer/src/scene/shadows.rs).
  6. [`isometer_render::skinned`](../shared/isometer/crates/isometer-render/src/skinned.rs) (4-joint weight-blended skinned voxel pass and `.glb` exporter) was unwired (`LiveBody::skin` always `None`).
  7. [`LiveBodyRenderer::set_mip_weights`](../shared/isometer/crates/isometer-render/src/live_body/march.rs) was never configured by product hosts and `mip::reduce` used `AnySolid`, bloating distant crowns and limbs compared with exposed-face half-threshold voting.
  8. [`isometer::hybrid`](../shared/isometer/src/hybrid.rs) (`R0`/`R1` adaptive pose cache, case 1161) was unwired in both `table_map` and `mesocosm-genet`.
  In addition, five live rendering deficits accounted for the visual gap against Bonsai, Svet and `procedural-pixel-creatures`: (a) single-voxel stepping with a 1,024-step cliff across `brick_dda.wgsl`, `march.wgsl` and `shadow.wgsl`; (b) a 1:8 voxel grain mismatch between 48-voxel characters and 1-ft flat-faced terrain cells; (c) two fullscreen `[i16; 3]` tracer passes cutting off at map bounds in perspective follow views; (d) opaque top-face water (`kind == 2u`), `ambient_open` returning `1.0` for `SHADOW_BODY`, and `Mover::part` passing `cells: None` (solid AABB shadows); and (e) monolithic 1-part `figure.rs` statues on the table map alongside `BodyMode::Smooth` untextured defaults in Mesocosm.

- **2026-12-26.** The [site board](../crates/isocosm-native/src/native/standing.rs)
  used the top solid cell for its walking level. A pitched roof hid the
  entrance and walls. Read the accessible floor below the roof and loft,
  retaining solid walls and distinguishing foliage from walking surfaces.

- **2026-12-26.** A [table brush](../shared/cosmograph/src/history/dispatch.rs)
  records the cells it must restore on undo. Retaining that outcome for
  each *founding* tree duplicated the forest in the command history.
  The founding entry now remembers the versioned planting inputs. Replay
  expands the same stamp; a later player stroke retains its undo record.

- **2026-12-26.** [Mill Ford](../shared/cosmograph/datasheets/quickstart/mill-ford.toml)
  grows the [people recipe](../shared/cosmograph/datasheets/foundings/people.toml)
  with zero variance. The table was dressing an independent set of boxes,
  even giving the wolf a human body. A different dye cannot change that outline.

- **2026-12-25.** A map edit could cast a shadow while the visible ground
  still showed the previous image. Each [table projection](../crates/isocosm-views/src/table_map/shown.rs)
  writes a fresh ground once. The [renderer](../crates/isocosm-views/src/table_map/scene.rs)
  must pass the projection serial to the brick map so a same-size replacement
  reaches the GPU. [The table tests](../crates/isocosm-views/src/table_map/tests/finer.rs)
  compare repaints without resizing. The [cutaway](../crates/isocosm-views/src/table_map/cutaway.rs)
  also needs to allow for gaps between disclosed faces on the riverbed,
  the underside of the crossing and the walking surface.

- **2026-12-25.** On the native table, constructing the shadow volume
  could exceed the frame deadline both at map open and during a house
  preview. [Shadow preparation](../shared/isometer/src/scene/shadows.rs)
  can read the rows of the selected terrain brick directly.
  [Grid-aligned parts](../shared/isometer/src/occlusion.rs) only reach
  between their endpoints on each aligned axis. The [table host](../crates/isocosm-views/src/table_map/scene.rs)
  now excludes the preview from shadow casters. Its bounding boxes had
  been blocking light as if the building already existed.

- **2026-12-25.** The native campaign and three quick-start tests rejected
  the first roof slopes. Normalizing a short integer quaternion rounds its
  length before rescaling. Supply the same 4:1 ratio at the hunk's Q30
  precision so the result meets the existing oriented-box unit check.

- **2026-12-25.** All 15 existing mesh bake tests passed, including [palette and silhouette, layer composition and round trips](../shared/isometer/crates/isometer-mesh/src/bake/tests.rs). The palette control preserves an existing silhouette. This does not establish a shared grammar for making new shapes.

- **2026-12-24.** [Isometer passage fit](../shared/isometer/crates/isometer-space/src/places/route.rs) checks width, height, step and wading and uses passage cost. The 23 tests under [places](../shared/isometer/crates/isometer-space/src/places/mod.rs) passed, including local rederivation after edits and a cliff blocking travel. Routing over passages alone does not identify every contacted surface.

- **2026-12-24.** The [table house](../crates/isocosm-core/src/table_map/pieces.rs) steps each roof layer in from both sides. The roof shape is decided before the [appearance recipe](../shared/isometer/crates/isometer-mesh/src/bake/recipe.rs) can choose layers and colours.

- **2026-12-24.** The [mesh recipe](../shared/isometer/crates/isometer-mesh/src/bake/recipe.rs) carries layers, a palette and clips. [Glyph anchors](../shared/isometer/src/anchors.rs) and [spatial glyphs](../shared/isometer/src/glyphs.rs) already supply placement and three stroke choices. Those are distinct from the proposed material rules and illustrated surface cache. The scale calculation in A uses [Mill Ford](../shared/cosmograph/datasheets/quickstart/mill-ford.toml)'s base unit and plot width.

- **2026-12-22 · Connectivity and flow cost different things.** The
  [regional comparison](../mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#incremental-connectivity-and-timed-transfers)
  used the [grid recipe](../shared/cosmograph/src/map/grid.rs) at maximum
  planar site count. Rejoining four children whenever their area changed
  reached the root on most edits to connected ground. Keeping the
  child-to-parent membership reduced structural work to four root joins
  in the same 4,096 edits. A different water level on the same relief
  had a very different cost. Small checks had missed a bad merge;
  the independent full-size count exposed it. In a separate routing
  comparison dense rain reversed the benefit of a sparse queue.

- **2026-12-21 · A changed brick is not the affected country.** With
  Seiche at `a6bb190`, a cut under an intact roof changed ocean access
  in fourteen tiles without changing any surface height. Only one brick
  was dirty. The [comparison](../mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#regional-models-and-edited-ground)
  measures connectivity at one water level, not the rate or volume of
  flooding. A rendering page and an edit notification both give the
  wrong boundary for tracing consequences.

  [SiteRule](../shared/isometer/crates/isometer-space/src/edit/replay.rs)
  bakes the site's water height into the same material lookup as rock.
  [Cosmograph](../shared/cosmograph/src/cells/window.rs) distinguishes
  held from stored water using the presence of a stored cell. Nisus
  returns the whole changed brick, including unedited cells. Brick
  presence alone cannot say whether a cell has an ocean supply.

- **2026-12-21 · Sea and map edges.** A site-scale comparison of the
  [grid recipe](../shared/cosmograph/src/map/grid.rs) at `8f977530`
  used 64 planes of 128 × 128 sites, seeds 0 to 63, each with its own
  suggested sea height. Test two definitions: all sites whose elevation
  is strictly below that height, or just those linked through four-way
  low neighbours to a low site on the outer boundary. The second is a
  test assumption about where the ocean is. It excludes 159,107 of
  441,818 low sites. In 1,828 of the 2,304 non-overlapping interior
  windows of 16 × 16 sites, applying that rule to the window boundary
  instead changed at least one answer.

  This compares site elevations, not lifted shorelines, actual flooded
  area or the amount of water in a lake. The independent sampler matched
  all 131,072 native elevation and relief pairs from the regional check
  below. [SeaArea](../shared/cosmograph/src/map/water.rs) bounds low
  columns, while the [cell solver](../shared/isometer/crates/isometer-space/src/cells/basin.rs)
  finds connected open cells inside a window. Neither determines which
  distant water source a basin reaches. See [the geography references](../mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#geography-from-the-world-to-a-site).

  As a separate check, use the [RichDEM](https://docs.rs/richdem/latest/richdem/)
  depression fill on the same elevations. Threshold the filled heights,
  leaving the actual ground intact. On seed 35 at height 944, the four-way
  result matched the boundary search at all 16,384 sites (3,114 reached).
  Allowing diagonal neighbours reached 7,911. A corner touch in a raster
  is not evidence of an open passage through the volume.

- **2026-12-21 · Regional structure.** [Grid::smooth_at](../shared/cosmograph/src/map/grid.rs)
  averages independent site draws over the centre and four neighbours on
  an interior plane. Two sites three steps apart along a row share none
  of those inputs. Across 32 east-west lines of 4,096 sites (four per
  full-span plane, seeds 0 to 7, revision `69b73189`), mean within-line
  elevation correlation at one, two and three sites was 0.401, 0.198 and
  0.003. Relief gave 0.400, 0.199 and −0.002. These are founding site
  conditions, not individual voxel heights. Finer surface detail cannot
  supply the missing regional structure to [settlement](../shared/cosmograph/src/generate/density.rs).

- **2026-12-21.** The D1 span hit three independent enumerations:
  [grid layout](../shared/cosmograph/src/map/grid.rs), one inert entity
  per address in [founding](../shared/cosmograph/src/generate.rs), and
  [chart construction](../shared/isometer/crates/isometer-space/src/volume/chart.rs).
  Require the same site recipe for the founding window and remote sites.
  Reading a remote chart must not create a resident or change a witness.
  Check the edited far bank on a fresh history load and across a wrap.
  Measure the number of requested sites independently of the number saved.

**2026-12-20 · A distant page can be cheaper to trace.** A fixed-output
comparison using [Isometer's greedy mesher](../shared/isometer/crates/isometer-mesh/src/greedy.rs)
and a two-level brick walk reversed the winner for the same tree geometry
as it occupied fewer pixels per instance, on both graphics adapters. Plain
ground continued to favour faces. The comparison checked cell, face and
material against an independent walk, including after an edit. It isolates
opaque hit generation. It does not establish a production crossover in
wgpu, the cost of a seam, the cost of streaming or a frame budget.

**2026-12-20 · Following a creature.** The [board control](../crates/isocosm-views/src/state/play.rs)
cycles a single elevation. The [board test](../crates/isocosm-views/src/scene/world_tests.rs)
compares the whole camera ceiling between steps. The [camera](../shared/isometer/src/camera.rs)
accepts a box or plane. Neither specifies a small moving aperture.

**2026-12-20 · Failures to remove.** A CPU check through `Founding`,
`terrain::View`, `Volume::charted` and `TerrainBands::frame` reproduced
the first three defects below on a generated rectangular map. They arise
before any GPU work. Keep them as regression cases in the feature checks.

1. **A supported map can fail to open.** [Grid::lay](../shared/cosmograph/src/map/grid.rs)
   accepts rectangular grids up to 16 sites across with sides up to 2²⁰.
   [Founding](../shared/cosmograph/src/generate/helpers.rs) caps the total
   at 256 sites. The [surface lattice](../shared/isometer/crates/isometer-space/src/lift/lattice.rs)
   requires a multiple of [16](../shared/isometer/crates/isometer-space/src/lift/profile.rs)
   **at most 2¹⁶**. The rectangular path through both therefore tops out at
   2²⁰ cells across, a factor of 1,024 short of D1. Increasing the grid
   constant alone would not produce a playable world.
2. **Position changes detail.** [TerrainBands::frame](../shared/isometer/src/scene/bands.rs)
   tests the entire prepared tiles' bounds against signed 16-bit keys
   before clipping to the inner view. With 8 cells per brick the positive
   limit is reached near 2¹⁸ cells from the chart origin. Changing only
   the chart root for a view of the same site changes its foreground grain
   with almost the whole atlas free. The address representation, not the
   camera or available memory, is deciding what can be seen.
3. **The wrong work is bounded.** [Framing](../shared/isometer/src/scene/residency/framing.rs)
   visits columns and layers, collects candidates and, on overflow, sorts
   and truncates. The caller can discard that work, double **both** grains
   and repeat. An outer shortfall reduces foreground detail irrespective
   of spare inner slots. The slot cap bounds the result, not the search.
   Each coarse cell also samples only one horizontal column. A crest
   between samples can vanish regardless of budget.
4. **View scans, partly resolved.** The original check copied store
   contents and scanned deviations. By 2026-12-21 [Chart::over](../shared/isometer/crates/isometer-space/src/volume/chart.rs)
   takes stores for placed sites, their roots share payloads and
   [deviating](../shared/isometer/crates/isometer-space/src/store.rs)
   uses range reads. A narrow window can still read edits at every depth.
5. **An active brick can carry the costs of sleeping ones.** In a journaled
   [cell step](../shared/cosmograph/src/cells/step.rs), [Space::of](../shared/cosmograph/src/journal.rs)
   can clone the entire spatial state before the awake-site filter.
   [Worked::empty](../shared/cosmograph/src/hunks/work.rs) also starts a
   carve with copies. The old all-site scan in [island detection](../shared/isometer/crates/isometer-space/src/hunks/islands.rs)
   now uses touched columns, as recorded under local terrain reads. The
   [history load](../shared/cosmograph/src/history.rs) replays from genesis;
   its checkpoints are witnesses, not restart states.
6. **A small move can be a big transfer.** [Retargeting](../shared/isometer/crates/isometer-lens/src/tracer/residency.rs)
   can reuse brick slots but still uploads the full pointer volume on a
   projection change. [Query capture](../shared/isometer/src/scene/query_terrain.rs)
   clones a changed map. [Outer terrain](../shared/isometer/src/scene/outer.rs)
   runs another tracer. Extending this layout to many levels multiplies
   passes, pointer traffic and snapshot work.

**2026-12-20 · Sea share does not measure flooding.** The [founding control](../mesocosm/crates/mesocosm-genet/src/app/bench/founding/view.rs)
changes a share in steps of 250‰. [Grid::lay](../shared/cosmograph/src/map/grid.rs)
sorts site elevations and takes one as the water level. The [column rule](../shared/isometer/crates/isometer-space/src/lift/chunk.rs)
only fills above solid ground. With four equal heights even 100% leaves
all four dry; with four distinct heights the highest stays dry. Counting
sites also loses partial coastlines within a site.

**2026-12-20 · The structural difference between the donors.**

[Bonsai](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world.h)
gives a node a fixed sample domain and a variable extent in the world.
Its largest declared region spans 2²⁴ chunks of 64 cells per axis.
[Splitting and collapsing](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world.cpp#L540-L598)
change the resolution locally. [A branch with a mesh can stand in until
its eight children initialize](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world.cpp#L990-L1086).
Its [generation path](https://github.com/scallyw4g/bonsai/blob/master/src/engine/world_gen.cpp)
passes resolution into a batch, reads back GPU results and builds exposed
faces. Take the independent subdivision, direct generation at the requested
scale and parent handoff. Reject distance alone for orthographic views,
a global Cartesian topology for folded worlds and the GPU round trip as
a dependency of world generation. A region constant proves neither playable
saves nor frame throughput.

[Svet](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/stream/mod.rs)
bounds a moving working set around points of interest. Its [three far levels](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/clip.rs)
use fixed-size windows rather than arbitrarily deep subdivision. It solves
a different problem: how to change only the boundary on a short move,
control work in flight and propagate real edits to coarse representations.
Use its scheduling inside the adaptive view. Do not stack a second set of
fixed-radius volumes on top of the tree.

The important correction in [Svet's fill-order review](https://github.com/IgorKonovalov/Svet/blob/main/docs/adrs/0116-the-far-field-fills-coarsest-level-first-and-in-view-first-and-draws-no-face-beside-an-absent-clip-chunk.md)
was that prioritizing uploads could not fix workers generating the wrong
pages first. Treating absent neighbours as empty also produced bogus
vertical faces. Apply one priority policy from demand to display and
distinguish missing, hidden and empty at every edge.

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

The highest-value imports are **algorithms and invariants**, in particular
how work gets admitted and how changes reach independent readers. The
callable asset tools are much less consequential for world size.

[Upstream](https://github.com/IgorKonovalov/Svet) paths below refer to the
inspected source. “Callable” means a CPU interface worked independently in
the comparison. “Adapt” describes the operation to bring across our own
boundary. Nothing here adds a dependency.

| Source | Disposition and destination | What must differ |
| --- | --- | --- |
| [Change cursors](https://github.com/IgorKonovalov/Svet/blob/main/docs/adrs/0106-the-world-is-written-through-a-writer-it-was-moved-into-and-each-reader-follows-its-changes-by-its-own-cursor.md) and [stream workers](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/stream/workers.rs) | Adopt independent revisions per reader and a common priority order through build, transfer and retirement. | Read from the committed branch and permitted changes. A slow minimap cannot drain a main view's feed or retain unlimited history. |
| [Coarse generation](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/source.rs) and [moving shells](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/stream/clip.rs) | Require a direct coarse answer, a cheap empty or uniform answer and sparse overlays. Update the entering and leaving regions. | Derive frontier changes across arbitrary chart transforms. A source with unsupported coarse queries cannot qualify for D1. |
| [Brick classes](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/packed/format.rs) | Adopt uniform tags, occupancy masks and palette bit planes where cheaper than [dense bytes](../shared/isometer/crates/isometer-core/src/ground/brick.rs). | Compare total allocated size, including headers and alignment. Keep a 512-byte native fallback instead of Svet's 16-bit wide case. Pack derived data independently of the save encoding, retain y/z/x order and native IDs. |
| [Reduction rules](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/mips.rs) | Callable reference for [content fallback mips](../shared/isometer/crates/isometer-render/src/live_body/march/mip.rs) and terrain summaries. | Distinguish load-bearing silhouettes from porous cover. Compare occupied-any, half with exposed-face voting and seeded coverage. Preserve thin features explicitly. A coarse opening cannot certify physical fit. |
| [Scatter](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/scatter.rs) and [growth](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/grow.rs) | Callable spacings and attraction-point branch construction. Use as references for plant and surface appearance. | Map site axes and scale; anchor to stable world data, honour boundaries and actual damage. [Canopy capture](../shared/cosmograph/src/trophic/canopy_light.rs) still reads living tissue. Never derive growth, harvest, food or cover from drawn leaves. |
| [GPU mirror](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-render/src/gpu_world/mod.rs) and [far faces](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-render/src/far_mesh.rs) | Take stable reusable slots, size classes, dirty ranges and merged coplanar faces of a single material. | Drive them from disclosed regions. Stage oversize uploads across frames rather than exceeding a hard byte cap by one chunk. Include seam, cut and visibility ownership in face merging. |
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

### Regional geography and voxel edits

**Reading, not ruled.** Share addresses and facts, not a universal grid.
Use [regional models and spatial libraries](../mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#regional-models-and-edited-ground)
to propose or query facts. Files belong at exchange boundaries.

For [one world at several resolutions](2026-12-14_cosmograph_simplification_plan.md#one-world-at-several-resolutions),
Isometer answers **where and through what**. Cosmograph answers **who,
how much and when**. The same top surface can be a roof to one passage,
rooted ground to another, and a rain collector. Project the contributing
parts into each process's units. The projected area of a crown may affect
rainfall and concealment; those are two effects of one plant. The crown's
edible mass is a claim on the original tissue, never a second stock.

For a boundary changing under a coarse population, resolve the affected
support before applying its ecological effect. Preserve any established
occupants on their actual side. Allocate only unresolved shares over
accessible ground, carrying condition and material together. A storage
split just partitions the index. A newly cut channel can change the
partition for walking without disconnecting the roots below it. Wake
those readers separately. The [scheduler](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit)
must see the world change even when every affected render page is absent.

| Owner | Information crossing the boundary | Invariant |
| --- | --- | --- |
| Cosmograph, regional geography | Feature key, chart and extent, age, rock layers, current activity, drainage divides, source locations and agreed edge crossings | Freeze the accepted starting facts with their units and generator identity. Neither visiting a site nor editing it reruns regional erosion. |
| Isometer space over Nisus | Solid spans and openings, material key, terrain revision, face intervals and which openings communicate inside the region | Refine against those features and exact edits. Match faces in the neighbour's orientation. Preserve separate passages above and below the same ground coordinate. |
| Cosmograph, processes | Connected sources, storage by basin, transfer amounts, destinations and arrival times, living cover and water returned to air | The geometry permits a transfer. Only the process moves the stock. An amount belongs to one store or one pending transfer, including when a region changes resolution. |
| Spatial queries and presentation | Source revisions, coverage, coordinate transform, bounds and derived fields | Index features in their own charts. An index suggests candidates. Exact geometry and topology decide contact. Keep simulation coverage separate from disclosed maps and visible pages. |

**On a cut or fill.** Stage the solid edits. Recompute affected openings
and storage capacity from the candidate volume, including neighbouring
faces. Compare their old and new connections. A change inside a tile can
join its two outlets without changing either border. Batch changes that
take effect together. Distinguish three kinds of work:

- **Connections.** For each region, group its open face intervals by
  which can reach one another inside it. Include internal sources and
  keep enclosed storage even if it has no outlet. Match touching faces
  of children to form the parent's groups. Retain the assignment of
  each child group to its parent or to an enclosed component. Rebuild
  the touched leaf and rejoin siblings from their summaries. This works
  on a closure too: the surviving path can leave and re-enter the leaf.
  Keep the new local assignments even when the exterior is unchanged.
  Compare the exterior partition in stable boundary order, independent
  of temporary group numbers. Stop structural work at equality.
- **Quantities.** When membership is stable, pass differences in area,
  capacity by height and other additive values up the existing assignments.
  On a split or join, repartition actual stock once. A changed connection
  can affect many places without rewriting all their cells. Trace a
  location's membership on demand. Notify active recipients of a change
  to their supply. Check conductance, head, support and outstanding
  journeys separately. Losing a second route can change rates and arrival
  times even when every destination remains reachable.
- **Time.** Dispatch changed outflows to actual receivers at their due
  times. Compare old and new amounts, contents, destinations and arrival
  times. Combine equal-due contributions before solving the receiver.
  A recurring process can schedule its own next change. A loop carrying
  material takes time; do not recursively traverse it to equilibrium
  within a tick. Recheck pending transfers at changed crossings without
  losing their matter. Use a queue for sparse work and a contiguous
  pass when an active region is dense. Both must give identical results.

The height of the tree bounds the number of ancestors on a single
path, not their cost. A broken coastline can present many distinct
openings on one face. Charge for the intervals actually joined. The
fixed-level test does not settle the cost of multiple heads, 3D faces
or a live cascade. Use the spatial hierarchy for physical connections;
wind, routes and feeding have their own directed dependencies.

Publish the new ground with the corresponding connectivity, matter
accounting and scheduled work. Reaching the sea is not instantaneous
delivery of its water. Keep held supply distinct from finite water and
from the solid baseline. Update actual soil, habitat and cover from
the arriving water. The prevailing climate can be calculated from the
seed and date; moisture in transit and available for rain has history.
On refinement replace the coarse claim with its parts exactly once.

**Acceptance.** At fixed inputs, compare tile partitions and a direct
volume search. Include a blocked passage with the same height map, a
folded seam and a basin with two supply routes. Seal one route, then
both. Preserve the remaining water, downstream arrivals and populations
through sleep, save and reopen. An aborted edit must change none of them.
Measure tiles relabelled, graph edges revisited and real recipients
separately. A fresh world flood per shovel stroke fails the cost test.

#### Traffic and worn paths

**Case 1450.** Repeated passage can wear a path on susceptible ground
and disuse can let it fade. Improvement still takes work. A road known by
a traveller, a right to cross, a worn strip and a constructed surface are
different things. [Settlement growth](../mesocosm/design_docs/2026-10-28_sim_plan.md#recursive-settlement-growth)
reads their effects separately.

**Reading, not ruled.** Isometer identifies the actual supporting surface
and the strip in contact with the mover. Key it by source feature, face or
ground patch and local interval, with the revision used to locate it.
Distinguish a bridge deck from the bank below. Cosmograph owns passage
counts, load, elapsed time, material response and recovery. Charge a
crossing once, only as far as travelled. Queries, rejected proposals, a
remembered course and a camera following a journey contribute nothing.

A proposed update per patch and simulation interval, in pack units:

```text
exposure = sum(actual contacts × load factor × share on patch) / patch area
response = surface rule(material, moisture, cover, condition, exposure, elapsed)
return   = new condition, visible trace, change in travel cost, affected stocks
```

Split a contact across patches by area once. In a coarse passage use
committed flow on the actual corridor, not the volume predicted by a planner.
If alternatives remain geographically unresolved, retain only the supported
reach totals until the allocation matters; resolve before any path-specific
consequence. Carry the time and surface evidence needed for recovery.
Refinement replaces an aggregate by its shares and never replays a second
set of contacts. A group that only knows two site names cannot wear a
precise diagonal across a farm. Use the [settlement clocks](2026-12-24_daily_settlement_plan.md)
and the same dated changes for a region that nobody visits.

Let firm ground become easier to cross, saturated ground turn to ruts or
a rock face show little change, according to the material rule. Record
cover loss, soil displacement or an actual height change through the
owning processes and [edit accounting](#regional-geography-and-voxel-edits).
A visual trace by itself cannot remove stock or change clearance. Apply
simultaneous contributions together. Publish changed travel costs even
where connectivity stays the same. Bound recovery by the current conditions;
a lost topsoil layer cannot simply appear as a timer expires. A path can
fade while an embankment or grant of passage remains.

**Done when** repeated travel and a control that only queries the same
route diverge on susceptible ground. Compare dry, wet and resistant patches,
the deck and bank, a journey cut short, two equal destinations by different
routes and an idle season. Preserve contact totals, surface condition,
stocks and travel choices across border splits, off-screen travel, changes
of detail, save and replay. Check a cheaper but still impassable path and
a faded trail with a surviving right to cross.

### Exchange and presentation

**Voxel exchange (16, reading not ruled).** Keep the region addressed
by world, local frame, integer origin, axis directions, cell size and
extent. Map file indices to stable material keys. Distinguish solid,
known empty and outside the supplied coverage. Applying a changed
volume uses ordinary edits against the exported revision: a missing
cell outside coverage cannot erase a hill. Return changed spans to
drainage, collision and habitat as well as rendering. A picture of a
body cannot create another life. See [formats and measured losses](../mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#exchanging-voxel-worlds).

**Reading, not ruled.** These are schema proposals, not Rust declarations
or new persisted types. Keep the public game seam small. A host supplies a
permitted scene, camera, looks, limits and a borrowed device. Isometer
returns colour and depth, the corresponding query snapshot and cost/coverage
statistics. The producer publishes or discards them together.

| Proposed value | Contents and invariant | Owner |
| --- | --- | --- |
| View input | World/branch, authorized site and body data, observation time, view and section mask, disclosure generation, allowed detail per subject, source revisions. Unknown, remembered, known-empty and live are distinct. | The game's host over [overlay](../shared/cosmograph-overlay/src/lib.rs). Never pass an unfiltered atlas to a client to hide with a shader. |
| Region address | World, topology chart or face, level and signed integer region coordinates. A region may span sites. A fine page also resolves to native site and local cell. A placement adds chart transform and view-relative origin. Wrapped copies share content, never placement. | Cosmograph for topology, `isometer-space` for native addressing and seams, Isometer scene for placement. |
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

The letters identify work and tests, not a release order. B defines the
world, C manages work, D resolves visibility. A, E and F define appearance
over the same addresses and draw set. G checks the actual products against
all six. These refine the work described by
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
- Bind the same linear-light material response to far faces, traced ground, moving
  hunks, posed parts and the sprite bake. Grade once into the chosen output
  transfer. Keep the exact-sRGB path, alternative grades, skinned/implicit
  looks, and flat board and map readings. A look is not a camera mode.
  A changed response invalidates affected pictures, not all geometry.

**Done when** the same world, time, camera and disclosed subjects can
switch looks and back with identical native state, selected IDs and
interaction. Compare live and baked views at all four facings under the
same light. Catch a stale sprite after a palette edit, a double transfer
curve and a surface pattern that swims during a one-pixel pan.

#### Procedural appearance

**Tree and character silhouettes.** Done when planted trees fork and break
into irregular crowns in the editable terrain, the riverside stands trail
leaves, the table's core figures have distinct anatomy and layered dress,
and the same figure reaches preview, map and follow. Check replay, appearance
overrides, equipment and a native walk through the ford. A visual choice
does not grant a character gear.

The [tree mask](../shared/isometer/crates/isometer-core/src/tree.rs)
branches in local integer cells. The [builder](../crates/isocosm-core/src/table_map/pieces.rs)
and [founding brush](../shared/cosmograph/src/quickstart/ground.rs) resolve
wood and foliage to the map's materials. The mask is ground, not a living
plant or a second render-only forest. Keep the V1 expansion stable for
recorded trees; earlier sphere edits still replay as spheres.

The [seat's view](../crates/isocosm-native/src/map/view.rs) compares the
grown trunk's breadth with standing height. The [edition](../crates/isocosm-native/src/ruleset.rs)
can suggest a more specific frame: Pathfinder's dwarf uses the stocky
frame, human keeps the grown proportions, and matching 5e creature records
can suggest goblin, orc, skeleton or wolf. Only the suggested appearance
travels here, not a draft or sheet. The [editor](../crates/isocosm-views/src/appearance/creator.rs)
applies it to the picture separately from saved choices. The
[core pack](../crates/isocosm-system/examples/packs/core/appearance.toml)
selects [sculpted layers](../shared/isometer/crates/isometer-mesh/src/figure.rs).
They use the shared form solid for rounded masses and fitted cross sections
for clothing. The older layer frame still locates imported voxels and gear.
These are static figures, not a translation of arbitrary anatomy, movement,
wounds or a full monster catalog.

**Table map implementation, 2026-12-25.** The [table palette](../crates/isocosm-views/src/table_map/palette.rs)
chooses a surface for each material. The [brick tracer](../shared/isometer/crates/isometer-lens/src/surface.wgsl)
uses the hit face and position plus the map origin modulo 256 cells.
The surface ID and three offsets fit in unused components of existing
uniforms. Fine marks fade with the projected cell size. Other palettes
default to plain colour. The table lights bodies and ground together.
The [Mill Ford pack](../shared/cosmograph/datasheets/quickstart/mill-ford.toml)
opts into gables on four plots. [Quick start](../shared/cosmograph/src/quickstart/ground.rs)
emits ordinary edits for the windows, roofs, ridge caps and chimneys.
They belong to newly founded ground; loading an old save preserves its edits.
When founding a campaign the [desktop](../crates/isocosm-genet/src/start.rs)
also fills missing founder looks from the [appearance editor](../crates/isocosm-views/src/appearance/creator.rs).
These are saved, editable choices. Project names from the same height in
feet as the bodies, including on maps with several cells per foot.

**Done when** crops of the same ground agree at a window shift, terrain
and bodies read together in sun and shade, water, grass, masonry, timber
and leaves are distinct, and the untreated controls, picking and cutaway
still work. Inspect the rendered campaign as well as the shader tests.

**Reading, not ruled.** Generate a view of the *particular* place that was
made. Its skyline, gaps, crossings and large masses come from geography,
growth and [settlement](../mesocosm/design_docs/2026-10-28_sim_plan.md#settlement-and-manufactured-form).
A scene look can change how those read. It cannot move a building or
plant an unrecorded tree to improve a composition. Use one grammar of
visible features for bodies, terrain, loose objects and works.

**Proposed input.** From the authorized view take a source and revision,
material, exposed face or part, local frame and extent, disclosed neighbours,
make, age or condition where known, and stable variation key. Resolve the
shape, material, finish, style, wear, variation and explicit overrides in
[the existing order](doctrine.md#vtt-7-a-look-is-derived-in-layers). A display
pack can reinterpret a join, not invent the join's structural effect. Give
each rule a domain, required facts, geometric operator or surface pattern,
physical spacing and variation bounds, maximum relief, colour/value ramp,
projected-size range, cost and coarser substitute.

| Source | Shape at distance | Form nearby | Surface at inspection |
| --- | --- | --- | --- |
| Rock, earth and cuts | Ridge, scarp, terrace, talus apron and breaks in slope | Intersect the exposed face with the same bedding planes on both sides of a page; break faces along recorded contacts | Layer bands, chipped edges, bedding grain and damp margins. Expose the section through a new cut. |
| Water and banks | Connected reach, floodplain and shoreline | Follow the wetted edge, bars, banks and obstructions at the current level | Directional glints, foam at actual drops, stains where recorded. Do not infer a flowing stream from blue material. |
| Living cover | Distinct stands, glades, canopy heights and edges from E | Trunks, branch order, crown lobes and gaps from the held growth or patch description | Organ clusters follow shoot frames and exposure. Thin by persistent priority while retaining aggregate cover. |
| Built work | Roof profile and pitch, yards, street gaps, bridge spans and towers | Expose bays, eaves, ridges, openings, framing and patched sections from [the construction](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#from-a-design-to-occupied-space) | Lay courses from the wall datum, boards along grain and shingles down the pitch. End courses at openings, continue over page boundaries and distinguish replacements by actual make. |
| Bodies and goods | Pose, outline and carried masses | Attached panels, limbs, fastenings and moving joints | Grain, seams, markings and wear follow the part through motion, detachment and rebaking. |

**Keep variation correlated.** Choose a range of stone and soil responses
per geological source, a construction vocabulary per tradition and a
compatible family of crowns per lineage. Vary a particular face, piece or
shoot inside those bounds. For masonry, measure height above the wall datum,
divide by the chosen course height and offset joints by course. Derive a
block's tint from wall, course and position in that course. Clip its visible
face where a window was cut without restarting the bond on the far jamb.
For strata, intersect the underlying geological surface instead: a course
follows the wall, a bed of rock continues across unrelated cuts. If the
relevant datum is unknown use the base response.

**Composition at each scale.** Give a region related material ramps and large
light and dark groups. Within them vary the rhythm of edges and the balance
of open and occupied ground according to local use and growth. Keep windows,
paths and water legible by value before adding hue variation. Allocate fine
contrast to boundaries, joins and accents rather than every face. Review
silhouette, flat values and lit colour separately. A poor silhouette in every
lighting condition is a question for the source grammar; random surface
noise will not fix repeated boxes.

**Reading a generated shell (1446 to 1448).** The
[family](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#building-shell-growth)
owns the actual silhouette. **Reading, not ruled.** Keep its named masses,
bays, roof edges, through cuts and material boundaries addressable in the
realization. Isometer can return projected outlines and intervals from
specified directions at a fixed scale for design review. Do not depend
on the active viewer, camera or display pack to choose world geometry.

Compare a straight run, return and court with identical finishes. Hold the
footprint fixed and exchange high and low roof joins. Hold the masses fixed
and exchange regular, paired and interrupted openings. In silhouette check
the dominant ridge, subordinate steps and visible gaps. At flat values
check whether the accent survives the neighbouring run. At street distance
check that paired openings remain pairs where pixels permit. At smaller
sizes combine marks by bay or run, preserving the larger breaks. Inspect
both the whole group and each approach. A court can be occluded from one
side without being filled in the construction.

**Done when** a failure can be located: a lost gap in occupied spans is a fit
failure; a gap lost only by a coarse mesh belongs to simplification; contrast
lost only with a finish belongs to that look. Compare the same revision
before and after an extension, rotating the view and changing the look.
Check stable part correspondence and unchanged physical dimensions across
views. Include broken controls for a roof crossing a window, repeat marks
sliding after a repair and a false doorway painted over a blank wall.

**Realization.** Generate stable feature positions in terrain coordinates or
a moving part's frame. Clip against exposure, actual openings and the view's
disclosure mask before baking or aggregating. One owner emits a boundary
feature. Use solid geometry for anything affecting clearance, collision,
support or actual cover; route that change through the world. Bound visual
relief by the nearest opening and the declared envelope. Give visible detail
its source's pick and depth treatment under D. A discarded twig never removes
a trunk from a movement query.

Reduce the same features by projected footprint. Merge close bands into
coverage and mean material response, preserve voids and the dominant outline,
then quantize. Use C's budgets and Presentation 2's hysteresis. Under pressure
drop fine variation before the large planes. A far bake depends on the source
revisions it reduced, the look and the disclosure under which it was made.
A camera pan may change sampling but not where a course begins.

**Isometer and Netrender.** Isometer owns geometry, depth, occlusion, cuts,
anchors and world picks. Netrender can draw lettering, linework, heraldry,
patterns and illustrated marks into reusable transparent surfaces. Key them
by admitted artwork, resolved look, size class and any disclosed content.
Bind an in-world sign to its face and depth; place a map label in the map
layer. Neither a texture nor an annotation adds a world object. A missing
surface falls back to the underlying material or a permitted plain mark.

**A tradition in several crafts (1452 to 1457, 1460 to 1462).** [S5](../mesocosm/design_docs/2026-10-28_sim_plan.md#faction-and-polity-aesthetics)
distinguishes a custom, an adopted device and an observer's recognition.
[F6](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#translating-a-tradition-across-crafts)
binds a pattern to parts in the work. **Reading, not ruled.** Give
Isometer the realized parts, material and finish, occurrence anchors,
local frames and field divisions. A profile that changes a silhouette
belongs to geometry. A painted border follows a surface, a seam follows
the posed garment and an engraved figure can be partly worn away. Use
the corresponding revision of the realized mark, not the issuer's current
preferred design. Apply cuts, wear, lighting and occlusion to it there.

A clasp made to an authorized simplified pattern is different from a
shield reduced to a handful of pixels by the camera. The former is a
choice in the world. The latter is a projection. At distance retain the
large divisions as sampling permits. Never substitute a legible emblem
or reveal a faction from private provenance. A map key or an inspector's
close view obeys its own disclosure. Recolouring the view cannot authorize
a use, teach the method or repair a missing figure.

**Done when** gate roofs, shoulder panels, guard ends and shield figures
can show one relation through different parts. Compare a change of profile
with a change of palette at fixed camera and pose. Cover the badge, remove
colour, pose the coat, chip one figure and compare live, cached, cut and
distant views. A forged device can look identical to an authorized one.
Varying hidden provenance alone must leave the visible work unchanged.

**Landmarks on the map or minimap (1442).** A 75-cell-wide mill at 10.16 cm
per cell spans 7.62 m, about nine pixels at 116 pixels per 100 m. Keep the
physical scene to scale. Use a recognizable enlarged drawing on the map or
minimap at the disclosed location. This is a projection of the same world,
not another map for building.

**Reading, not ruled.** Derive the mark from a permitted silhouette, roof
profile or other identifying feature. Keep the world anchor, graphic bounds
and physical extent separate. Resolve competing marks by grouping or
decluttering, preserving anchors. Selecting the mark locates its subject;
ranging, firing and navigation use the actual geometry. A remembered place
uses only remembered features. Check crowded marks, a hidden alteration,
a changed landmark after rediscovery and the return to a near view.

**Done when** review sheets from a fixed, varied seed set show the same
places at regional, site, street, interior and hand scales in all principal
facings. Include sparse country, dense settlement, cut rock, water, a mixed
canopy and a repaired ruin. Compare unlit silhouettes, value groups and
finished frames. Check an identical source after changing only style, then
change the source with style held fixed. Cross a page seam, open a roof,
replace a beam, drain a reach, prune a crown and revoke knowledge. Compare
cold and cached draws. Reject swimming patterns, plugged openings, phantom
stock, stale shadows or marks that disclose the withdrawn feature. Report
cost by feature family and size class against C's configured limits.

### B. Generate, play in and reopen a 2³⁰-cell world

#### Native addresses and founding

For D1, require a founded world with legal base coordinates from −2²⁹
through 2²⁹ − 1 on each axis. That is 2⁹⁰ addressable cells, **not**
2⁹⁰ cells allocated, updated or loaded. Use signed 64-bit components,
checked arithmetic and wider intermediates for products, moments and
squared distances. Do not flatten the space into a 64-bit voxel index.
Keep physical units independent of the count. A volume, edit, ray or
allocation that exceeds its arithmetic domain fails before mutation.

Use a plane of 2¹⁴ by 2¹⁴ addressable sites of side 2¹⁶ as the full-span
rectangular case. That is 268,435,456 possible sites. Allocating even
64 bytes per site would take 16 GiB before any terrain. Neither a giant
site stretched over 16 lattice spans nor hundreds of millions of generated
site objects is a solution. Vertical coverage is a sparse stack within
the same world, not another grid of simulated sites. Exercise ordinary
worlds and real interactions near both vertical limits, including material,
collision and traversal deep underground and high above the datum.

- **Cosmograph founding and topology.** Replace mandatory `Grid::lay`
  enumeration, the complete `Atlas::sites` list and chart-wide traversal
  in the runtime path with a versioned world descriptor: seed, generator
  and rules versions, unit, extent, shape, adjacency recipe, authored
  exceptions and regional facts. Answer site, neighbour, coordinate,
  region bounds and scoped iteration by key. A site ID is independent of
  discovery order. Validate the intersection of founding, lift, address,
  edge and save domains at founding. Make a wrapping neighbour an integer
  transform, not a copy. For a sphere use face-local addresses and the
  actual folded-edge transform; for authored connections index explicit
  exceptions. Bound chart expansion by demand. Preserve each world's
  native topology instead of forcing every shape into one global cube.
- **Regional relief (D10).** Replace independent site draws with features
  keyed in world space: extent, cause, age, rock layers and current
  activity. Use these facts for uplift, resistance to erosion, fractures
  and the material exposed at depth. Fit local relief to shared divides,
  channels and crossings. An overhead map is a projection. A single
  elevation cannot stand for a bridge, a cave roof and the floor below.
- **Connected country (D12–D13).** At a regional start, resolve the
  supplying basins, wind paths and relevant ranges beyond the playable
  window. Represent flows across their shared edges by source, receiver,
  amount and arrival time. Retain stores and transfers in flight. The
  receiving region can use them without visiting the entire catchment.
  Refinement replaces the aggregate contribution with its parts once.
  Changing a sill or living cover changes the affected flows, not the
  seed. The [sim plan](../mesocosm/design_docs/2026-10-28_sim_plan.md#s9-worlds-that-demand-different-strategies)
  owns their effect on life and the return of moisture to the wind.
- **Starting ranges (1425).** Give [Cosmograph](../mesocosm/design_docs/2026-10-28_sim_plan.md#s9-worlds-that-demand-different-strategies)
  the same conditions and crossings used to refine the ground. It owns
  suitability, dispersal and the established populations. Neither the
  rendering page nor a sampling bin is a population boundary. Allocate
  exact population totals to children on refinement. Opening a page in
  a different order cannot change a range, create a member or advance
  time. Water coverage is never a quota (D5).
- **Sea height (D5).** Let the founder set a signed height relative to
  the world's datum, shown in world units. Store the resolved height in
  base units with the generator version. Use it to initialize site water
  conditions. Changing height on a fixed seed must not reroll the relief,
  reshape a coast to fit a target or silently select a different seed.
  On reopen respect subsequent site changes and finite water (1316).
- **Ocean access (D11).** Identify actual sea sources in the world.
  On a closed surface there is no outside. Even on a plane a page edge
  has no bearing on that choice. For surface flow find the lowest barrier
  over all paths to a source: the least of the highest crossings along
  each path. Sea level must exceed that height. Retain the
  original depressions. For multiple openings at one location, connect
  open volumes at their actual heights. Refine uncertain passages before
  committing flow. A tunnel can admit water under an intact ridge.
  Invalidate affected connections on edits, including closures. Charge
  water cut off from its source to inland storage exactly once.
- **The resulting area.** Show flooded surface area and share beside
  the height. Distinguish sea from inland water. Count a horizontal
  footprint once, including partial sites and folded edges. Exclude
  underground water. Use solid ground, not the [display surface](../shared/isometer/crates/isometer-space/src/volume.rs)
  that includes water. Height bounds can exclude high ground but cannot
  certify flooding. Use confirmed reach for a lower bound and include
  unresolved connections for an upper bound. Label estimates. A map
  request cannot create a source, change the level or spend water.
- **Isometer space.** A coarse request returns an empty, uniform or mixed
  region with bounded error directly, even when none of its children has
  been visited. Carry regional bounds and locally evaluable residual detail
  down to the exact lift. At a site side of 2¹⁶ the old 16 spans are 4,096
  cells apart. Add finer anchored relief that respects the declared mean,
  edge heights, cliffs and water. Generate caves and structures through
  spatially indexed features with conservative bounds. A display summary
  cannot replace an exact column for a body, an edit or a fluid.

**Founding checks.** A flat, ocean-connected plain at zero is dry at
zero and covered one base unit higher. Its isolated twin stays dry
without inputs. On fixed relief with fixed sources, raising sea height
cannot reduce sea coverage. Compare the preview bounds to an exact
small volume. Open a pass, let the sea in, close it and account for
the remaining water. Repeat with a tunnel, across a seam, on a closed
world and after reopening. Ask downstream first and verify source,
arrival time and stocks when visiting upstream. Bound full-span preview work
without a global walk or sort.

#### Editing and active work

- **Nisus and Isometer space.** Use the existing shared roots, staged
  edits, range reads and subscriptions in
  `seiche/crates/conatus/nisus/src/store/reads.rs`. A root compares by
  pointer within a process. Save the durable content and branch identity,
  not that pointer. A missed revision rebuilds the subscribed range.
  Build support and connectivity summaries over these reads.
  A single store's commit does not publish
  the other sites, hunks, water or accounts. Publish those together at
  the world boundary described [above](#regional-geography-and-voxel-edits).
  An abort drops the pending root and reverses the same transaction's other
  effects. A repeated or straddling placement cannot debit matter twice.
  Proportional work for a real landslide is legitimate; walking unrelated
  old edits to find whether anything moves is not.
- **Cosmograph simulation.** Use a due-time queue for regions and a set of
  awake bricks per process. A local step consumes changed faces, flux,
  contacts, emitters and timed events. Wake neighbours only for causal
  changes. Sleep settled pages with their state and next event; carry
  boundary transfers exactly once across sleeping or remote regions.
  At larger scales advance populations, stocks, hazards, routes and
  environmental processes on their own schedules. Refinement partitions
  existing totals and preserves named individuals, obligations and history.
  Keep deterministic ties and backpressure: if an exact cascade exceeds the
  work allowance, continue the same uncommitted step before advancing its
  clock. Camera eviction must not suppress physical work.
- **Hot data layout.** Keep due-brick IDs in contiguous batches by process,
  with per-brick bit sets for activity and changing faces. For a sparse
  front visit set bits; for a dense fire or flood sweep the active brick's
  contiguous material, amount, heat and velocity arrays. Read a stable
  neighbour halo, accumulate transfers per canonical boundary face, then
  commit in a deterministic order. Do not allocate entities per voxel or
  perform a tree lookup per cell in the inner loop. Repack on sleep.
  Compare sparse and dense kernels on identical state, including a face
  where both sides wake in the same tick. A device kernel must reproduce
  the same accounting and ordering as the CPU reference.
- **Change propagation.** Commit a branch revision and affected region
  ranges with before/after identities. Each display, physics reader and save
  writer follows its own cursor. Incrementally update coarse ancestors from
  touched children and cached sibling summaries or bounded recipes. A lagging
  reader outside the retained range compares subtree identities from its
  last root or reacquires its working set. Recompute from current facts,
  never from the order jobs happened to finish.

#### Durable state

Give [history](../shared/cosmograph/src/history.rs) a versioned resumable
snapshot alongside the ordered record. Store the generator descriptor,
branch and tick, spatial and simulation roots, RNG or draw state, pending
events, conservation accounts, knowledge, history position and witness.
Persist immutable changed pages and index paths before atomically publishing
their manifest. Bound the replay tail by checkpoint policy. Open by reading
the verified roots and tail and fault pages in as needed. Keep full replay
as an independent check, including the [labelled witnesses](../shared/cosmograph/src/simulation/witness.rs)
of old save versions. Use content addresses for identity and integrity,
not the equality witness. Bound in-memory dirty state, write it back before
eviction and retain data referenced by undo, another branch or a reader.
An unavailable edited page is an error, not permission to regenerate it.
[Svet's spill files](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-world/src/persist.rs)
are a cache design, unsuitable as the campaign record.

**Done when** a normal campaign can found, inhabit, travel across seams,
inspect, build, dig, move matter and run agents at remote coordinates in
the same 2³⁰ span. Travel continuously across origin and site boundaries
and use legal distant relocation to test opposite extremes. Save, end the
process, cold-open the other end, return, undo and fork. Compare state,
site identities, crossings, witnesses and matter to independent replay.
Fault an incomplete write and a missing edited page; recover the prior
commit or report the exact error. Test signed extremes, corners, folds,
deep cuts, remote fires, a river crossing a sleeping boundary and the same
inputs under reversed region request orders. A locally elevated region
that fails to open after successful founding fails D1.

#### Geometry and the horizon

Use the site's lifted volume as the finest source. Retain square-site edge
profiles and the existing integer transforms. A region covers a half-open
box: at level `L` a sample spans `2^L` base cells per axis; an 8³ brick
spans `8 × 2^L`. There are 27 halvings from a 2³⁰ root to an 8-cell
brick. Descend only branches that need splitting. A surface region can
split four ways horizontally with vertical intervals, while a mixed volume
can split eight ways. Split along native boundaries; adjacent drawn levels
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

For D2, cost the visible root cover and the exact
examined footprint before issuing discretionary splits. Reserve both the
parent and its replacements during the swap. Spend remaining capacity on
the largest visible error removed per byte, with age to prevent starvation.
Reclaim optional transitions before either guarantee. If the minimum
cannot fit, report required and available bytes, the affected view,
regions and missing precision. Never present an underfilled frame as
complete or silently aim at an approximate hit.

Drive the workers and GPU with the **same** classes. Reserve both mandatory
sets before admitting refinements. Service examined ground and the visible
coarsest cover ahead of optional middle detail, then relevant shadow
casters, useful refinements and speculative work. Prioritize the last
missing child of a visible group over work that cannot yet improve the
view. Keep queues bounded by bytes and job count, including completions.
Apply backpressure at request time. Cancel obsolete requests before work
and recheck after completion. A burst of teleports cannot form a backlog
of abandoned landscapes.

Keep a persistent frontier per view. On a small translation visit entering
and leaving strips and nodes whose visibility or error threshold changed.
A turn can reprioritize jobs without changing content. On a jump rebuild
from coarse roots, retaining reusable pages. Coalesce repeated dirty
addresses, patch changed directory ranges and hold references to immutable
pages for picks. Evict unreferenced speculative and low-benefit pages
first, with a retention margin against back-and-forth movement. Time-limit
retirement work as well as creation. Once settled, a stationary unchanged
view issues zero terrain generation, meshing or upload jobs.

Track separate ceilings for terrain atlas, pointer tables, CPU summaries
and decoded pages, pending jobs, upload bytes per frame, lighting,
body/content atlases, sprite colour/depth and transition scratch. Include
the overlap of old and new generations and all live cameras. A slot is
charged until retirement. Split a large upload across frames without
publishing partial pages. Use empty and uniform tags inline. For mixed
near bricks use a size-class pool with a dense escape, plus occupancy
masks for skipping. Change the Modulus reader and CPU reference together
to understand tagged addresses. Packing bytes only to expand them into
the old fixed atlas saves **zero** GPU slots. Count directories, padding,
fragmentation, decode cost, edits and temporary copies. Keep the dense
layout as the cost control; select it when unpacking costs more than the
bandwidth saved. The mesh pool and seam data count against residency too.

**Done when** the selected cover has one owner per visible sample and
converges to the same result after a cold open, incremental pan, fast turn,
teleport or reversed worker completion order. Exercise L10's 8 MiB and
1 MiB terrain budgets, device edge clamps, two cameras, full queues and
insufficient space for a handoff. Count reserved slots per atlas, including
zero; two half-atlases do not have a single atlas's usable capacity. Reject
overcommit, stale results and holes from early eviction. Report exactly
which detail or coverage could not be supplied and why. Repeat the
8-by-2 flat-grid check with 65,536-cell sites and identical local views
at site 3 and site 4 relative to root 0. Re-root at site 4 without moving
the observer. All three must retain base grain with capacity to spare.
Make the middle budget insufficient without touching
the two reservations. Compare every incremental selection with a fresh
selection from the same world and camera, allowing only declared hysteresis.

### D. Make visibility, depth and interaction agree

**D6: keep the followed creature in view.** In the 2:1 overview, open
only the foreground along the camera's sightline to the followed creature.
Leave manual elevation and section controls in place. A presentation cut
does not change physical cover, light reaching a plant, what a character
can see, or where an attack can land.

**Reading, not ruled.** Apply the seat's disclosure and manual section
before computing the opening. Project the authorized subject's bounds,
clip intervening scenery only within a small margin of that silhouette
and stop at its depth. Use the same mask in terrain, moving pieces, foliage
and picking. A cut through a wall must not expose a second, undisclosed
resident. Drop the cut when the subject ceases to be disclosed; even a
moving hole would give away its position. Keep the mask local to the
camera, outside the terrain cache and world save.

**Done when** a followed creature passes under a crown and a roof and
behind a cliff in all four facings. Check a simultaneous untracked view,
a manual cut, loss of sight, a change of seat and a saved return. Away
from the opening the foreground remains intact. The creature can be
picked through the opening where permitted, but a shot through solid
cover remains blocked. A hidden companion must not be revealed or picked.

**Reading, not ruled: admit cached surfaces by cost, not distance.** This
would refine [Stack 8](doctrine.md#stack-8-marched-bodies-and-hunks-over-traced-terrain)
for distant terrain; that change is proposed, not ruled. Both Bonsai and
[Svet's far renderer](https://github.com/IgorKonovalov/Svet/blob/main/docs/adrs/0095-the-far-fields-clip-levels-are-rasterised-as-meshes-into-a-depth-prepass-that-bounds-the-compute-march.md)
extract surfaces. The compelling reason is the grazing ray: the cost of
drawing a distant rock face need not grow with the number of chunks of
air or uneven ground between it and the eye. Nearby, remeshing every
dig and fluid change is the wrong trade.

For each permitted page, estimate the work of the walk from covered
pixels and expected occupied steps. Compare that to emitting and drawing
the directional faces, charging for the probability of remeshing, uploads
and peak bytes including the outgoing generation. Bound the count before
allocating. Calibrate on the adapter, handle near-ties without oscillation
and require the same winning surface either way. If a face cache is too
expensive, the same page can still be traced. Coarsening the page is a
separate decision under the coverage budget.

1. Compile selected stable coarse pages to exposed faces. Merge rectangles only
   across identical material, normal, ownership and compatible lighting
   and cut boundaries. Cache by page and neighbour revisions, batch visible
   faces by direction and reject back faces. Rasterize once to depth and
   a compact hit record (page, primitive, material and normal). Shade later.
2. Trace the remaining regions, including exact near bricks and moving
   volumes, bounded by the closest admitted opaque hit. Skip empty ranges
   with the page directory and occupancy masks, then
   enter Modulus's local cell walk. Resolve the closest permitted surface
   into one hit record. Keep transparent water separate from opaque depth.
   Secondary lighting reads bounded blockers from permitted summaries,
   rather than duplicating the entire far world in a second GPU atlas.
3. Reconstruct a coarse pick from the winning primitive and its original
   page range. Match the actual displayed face in the CPU query snapshot.
   Produce the same depth, cut, selection and shadow ownership as the
   visible scene. A page becoming resident is not permission to show it.

**Cost to watch:** a solid isolated cube needs six rectangles but a
64³ checkerboard can expose 786,432 separate faces, 6 MiB at eight bytes
per face before metadata. Count the output before allocation. Reject a
discretionary refinement that would blow the mesh or vertex budget and
hold its valid coarser parent. Reserve a bounded coarsest representation
for adversarial content too. Svet reports a substantial subpixel vertex
cost and missed its predicted hit-pass ratio. Its result is evidence for
measuring this cost, not an Isometer speed claim. Compare the design with
hierarchical tracing at equal imagery, edits, memory and visibility, on
integrated and discrete GPUs. Include grazing hills, sparse forest, caves,
city roofs, an orthographic cut and checkerboard extremes. At fixed output
also vary page count, projected cell size and edit frequency independently.
Compare the chosen mix to each forced path, including classification,
rebuilding, upload, retirement and lookup. Replay a stale edited page as a
negative control. Keep performance controls in the bench, not as permanent
competing production engines.

At seams, give half-open ranges one owner. Evaluate both sides against a
shared edge profile and constrain finer boundary samples to meet the coarse
edge until neighbours refine. Keep the native terrain untouched. Disjoint
coverage prevents double hits but alone cannot bridge mismatched heights.
Test silhouettes from below and above, including diagonals, cliff faces,
hollows and the underside of overhangs. Do not seal a real opening with a
blanket skirt. A missing neighbour must not expose a temporary stone wall.
Keep the last valid parent over an incomplete seam.

Use one depth convention for terrain, body parts, live hunks, cached sprites,
section faces, water and marks. Use level-local ray math with a common
monotone depth mapping; test near-clip discrimination at maximum range.
Keep the existing stable winner for ties. Replace the pair of captured maps
with immutable references to the exact page set, transforms and revisions
used for the accepted image. A coarse hit returns a region and its precision,
not a fabricated base cell. If authorized, refine for inspection and
revalidate the exact action through the host at the current revision.
Preserve the selected identity separately from the frame resource. Once
translated, a gameplay request follows [H4](../mesocosm/design_docs/2026-10-28_sim_host_plan.md#h4-admit-the-action-the-player-chose)
(1409). An unrelated page change is not a reason to repick or reject it.
Selection of the landscape does not select every occupant. A marker for a
known small passage is a separate PG decision.

**Done when** CPU and device agree on the nearest displayed subject and
page at seams, corners and ties. A staged frame that is discarded cannot
change the active pick. The same aim through smoke, a cutaway or a water
surface cannot acquire an undisclosed target. A changed hit, turn, device recreation or
seat switch invalidates the old frame query. Remeshing a distant page
must not cancel a valid request already made. Disabling the
page-generation check or treating a coarse hit as an exact target fails.

### E. Give the world detail without creating another ecology

**D3 changes the world model, not just the scatter algorithm.** Treat
painting as a way of occupying matter and space, not a colour map. A
lichen mat, grass, roots and canopy may overlap at one ground address.
The surface's condition, physical occupancy and the agent making a
decision are different facts.

[Living terrain](2026-12-14_cosmograph_simplification_plan.md#living-terrain-and-separate-lives)
owns the independent-life test (1389), costs, propagation and competition.
This section defines the projection's obligations. Do not recover biology
from surface connectivity, material ID or a page key.

**Proposed contract.** A patch names a lineage, substrate or host,
occupied runs or fractional cover by layer, stores of matter, traits,
last settled time, incoming changes and next due transition. Link patches to their living source separately from any group or colony.
For a viable split preserve common descent without treating the two lives
as the same harvestable thing. A
colony's shared decision state is not implied by the number of cells
it covers. Keep an aligned movement, cover and harvesting description
for meaningful structures even if all fine foliage is evicted.

Apply local exchanges of moisture, light, nutrients and occupied space to
growth fronts and changed neighbours. An unchanging patch waits for an
event or its next threshold. Catch up predictable rates to that time
without skipping an intervening fire, cut or season. Cap expansion by
resources, competition and lineage traits, not a decorative radius.
Budget deliberation independently; an animal or colony may own decisions
while most of its body changes by cheap local rules.

Build on [territory and surface stocks](../shared/cosmograph/src/spread/stock.rs)
at site, place and host grain and [rooted beds](../shared/cosmograph/src/ecology/soil.rs).
Do not create a second biomass account in the terrain. A spatial index
locates a share of those stocks. Check that shares sum to the balance,
including mass in transit and any mass transferred to a distinct body.
The [canopy sampler](../shared/cosmograph/src/trophic/canopy_light.rs)
samples plates within one body. It cannot by itself tell whether the
neighbouring crown shaded the patch. Derive shared canopy and root effects
from actual occupied layers, not pixels in a shadow map. When a tree falls,
update the gap, exposed understory, available wood, cover and subsequent
growth from the same event. Split or join pages, change camera and replay:
the same light, biomass, viable regrowth, paths and claims must result.
Include an underground cut with a surviving crown, a visible cut with
living roots and an untouched dormant stand that schedules no per-cell
polls. Test the same population playing as a collective and as a member.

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

### Boundaries with spatial work

The [H21–H22 contract](2026-12-07_hunks_plan.md#h21-connected-work-and-local-change)
supplies the accepted generations, occupancy and movement. Seiche's page
and query lifetimes are specified in
`seiche/design_docs/seiche_docs/implementation_strategy/2026-12-20_local_spatial_work_plan.md`.
Use the same reader stamps across ground, living extent, cover and the
legal pick, or re-read before acting. A render region may overlap thousands
of dormant lives or several moving contact islands. It owns neither.
Compare a long grazing ray, dense discontinuous foliage and one hidden
moving target with the exact visible result. Charge for both resident and
retiring pages including the mesh alternative's worst-case geometry.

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
5. **Prove that ordinary work stays local.** Vary the world span by powers
   of two up to 2³⁰ at fixed camera, local content and active processes.
   Independently vary remote dormant edits, history length, awake cells,
   visible pages and churn. Count sites and index nodes visited, pages
   copied, cells stepped, jobs queued, quads emitted, stale jobs retired,
   durable bytes read/written and peak memory. Check these scaling laws:

   | Operation | Permitted work | Failing control |
   | --- | --- | --- |
   | Found or jump to a remote valley | Root recipes, requested regions, bounded local population and ancestor paths | Enumerate the map or generate all fine descendants |
   | Pan one page | Changed frontier, dirty strips, seam and visibility changes | Refill the viewport or upload a whole pointer box |
   | Cut one isolated block and abort | Touched pages, neighbours, actual support changes and ancestor paths | Clone every store or scan unrelated deviations |
   | Tick one isolated active volume | Due events, awake cells, actual transfers and required aggregate work | Walk sleeping bricks or step every offscreen base cell |
   | Save again, reopen and fork | Changed paths on save; bounded manifest, current working set and limited tail on open | Rewrite unchanged world data or replay the entire campaign |

   A larger coordinate range may add index depth. It must not multiply
   work by the area's or volume's growth. Separately saturate the active
   frontier: record sustained active cell updates per second by process,
   latency to commit a tick, queue age, time debt, peak working set and
   mass balance. A billion-cell span says nothing about how many cells
   can be **changing at once**. Publish both limits per hardware profile.

## Progress

- **2026-12-26.** The table grows editable crowns and limbs. Newly founded
  Mill Ford has weeping stands along the water. The figures use shaped bodies,
  fitted clothing and the appearance suggestions in D15. Checked the ford
  from four directions and on foot in the native application. The people
  still share a stiff standing pose, most evident in the follow camera.

- **2026-12-25.** Landed world-anchored material detail, shared daylight,
  contact shading and cast shadows on the campaign map. New Mill Ford
  campaigns get roofed buildings, riverside planting and distinct clothing.
  The [settled-place scenario](../testing/table/a-settled-place.scenario)
  exercises the map, building previews and following a character. Check
  the placed roof material in the disclosed terrain, not just completion of a click.

- **2026-12-25.** Added comparison conditions for related silhouettes, surface marks, simplified devices and distance. The cross-craft comparisons remain proposed.

- **2026-12-24.** Added the proposed contact, recovery and cost contract for case 1450. Existing routing tests do not verify wear.

- **2026-12-24.** Added controlled comparisons of massing, rhythm and finish to §A. This specifies checks, not an Isometer rendering result.

- **2026-12-24.** Specified §A's proposed visual rules from landscape masses to surface grain, their inputs, rendering responsibilities and comparison views. Applied case 1442 to landmark drawings. These are not render results.

- **2026-12-22.** The shared geography contract distinguishes geometric
  access for each process from the stocks and timing Cosmograph owns.

- **2026-12-22 · B.** Compared local relabelling, quantity updates,
  point queries and timed routing with full passes outside the game.
  Changing levels, live 3D transfers and integration with the world
  transaction remain open.

- **2026-12-21 · B.** Tested the distinction between physical edits
  and regional effects outside the game. Identified the existing Nisus
  operations to use. The coupled world transaction remains open.

- **2026-12-21 · B.** Cases 1426–1429 settle what the terrain must
  preserve, where the sea applies and how a regional start connects to
  other country. Checked ocean access on site elevations against an
  independent fill. The founding and running water models still need
  these rules.

- **2026-12-21 · B.** Measured the reach of the current site generator.
  Regional relief, drainage and the connection to founding ranges (1425)
  remain open. Addressing the full span does not establish these.

- **2026-12-21 · Cliff accounting.** [Cliff totals](../shared/isometer/crates/isometer-space/src/lift/cliff.rs)
  were walking 4,095 × 8,192 positions per cliff on a full-size site.
  Flat worlds missed the cost. The horizontal interior has constant
  width. The boundary row belongs to only two of the four orientations.
  Pair the integer heights at inward offsets corresponding to k and
  m−k on the ramp of run m. Each pair sums to the drop less one unless
  the division is exact; there are gcd(drop, m)−1 exact interior offsets.
  This gives the same correction to the site's mean without visiting the
  columns. Check against every column on small sites and the complete
  edge profile on a 65,536-cell side. With the same 1,050 groups in
  513 held sites (full-span seed 1403), spatial templates fell from
  1,241.57 to 12.39 seconds unoptimized. Settlement also stopped
  asking for an exact site classification before sampling. In all,
  founding fell from 1,432.93 to 14.61 seconds. These are single
  debug runs, not a frame-time or campaign target.

- **2026-12-21 · Shared ground.** The [generator](../shared/cosmograph/src/map/grid.rs)
  now builds the terrain by address. A 16,384 × 16,384 grid at 65,536 cells
  per site edge spans 2³⁰ cells horizontally. Vertical cell coordinates are
  −536,870,912 through 536,870,911. A grid crossing resolves one of four
  sides at the departure site. Opposite sides leading to the same place
  remain distinct. Graph worlds with authored destinations keep their
  actual routes. The [address tests](../shared/cosmograph/src/map/regions.rs)
  exercise folded, bounded and wrapping edges, remote edits at both vertical
  extremes, arrivals, two successive trips into unseen ground, bad edits,
  save, restore, undo and branching. A chart requests neighbours and a
  lattice halo; merely looking cannot add a site to the simulation.
  The test with 256 body founders retained 263–264 sites as the grid grew
  from 1,024 to 268,435,456 sites. A remote store and the journal still
  grow with edits. Travel retains visited records. This is not bounded
  eviction of the changed world, continuous long-distance navigation or
  a demonstration of a playable camera at every scale.

- **2026-12-21 · Using founding.** In Mesocosm, open **World conditions**.
  Set **Sites across**, **Sites deep** and **Site width** separately. A
  folded planet takes 3n by 2n sites. For the square full span use a plane
  or torus, 16,384 in both fields and double the width to 65,536 cells.
  **Sea height** is signed, in cells. **Project founding** applies the
  settings. **Show site map** offers an eight-by-eight neighbourhood and
  **Go to site** accepts a zero-based site number in row order. This
  founder's view is not the player's route knowledge.
  The [full-span editor test](../mesocosm/crates/mesocosm-genet/src/app/bench/founding/extent.rs)
  projects the map, visits 268,435,455 without changing the world
  witness, opens that site alone in the runtime from the saved game,
  rejects 268,435,456 and reopens the same recipe. It uses a fixed
  population, separate from the [density measurement](2026-12-14_cosmograph_simplification_plan.md#progress).
  **Founding density** specifies the number of bodies per area printed
  above it. **Lineage body maps** changes gas exchange, support and
  immersion independently. Read the resulting habitat and the previous
  projection's count before projecting again. A combination can have no
  usable habitat. An authored fixed count is distinct from a density.
  Surface colonies and terrain-shaping lineages are not body founders.
  Mixed regions use a deterministic sample, not exact coverage. The sea
  report gives rigorous limits and can be broad for unexamined terrain.

- **2026-12-21 · Atlas cost.** [Seiche be5f339](https://github.com/merely-made/seiche/commit/be5f33947fad12747e9a167e71c9cf7fe1b763fb)
  and [Isometer's retained reader](../shared/isometer/crates/isometer-lens/src/tracer/residency.rs)
  replace the whole-atlas copy. A four-byte edit with a live earlier
  reader now asks for 4,096 extra retained bytes, 4,096 scratch and 4
  upload (8,196 total), versus 393,216 retained before. On an RTX 4060
  Laptop Vulkan run, publication took 896 µs. The old image held; 184
  pixels changed in the new image, replay agreed and a stale epoch failed.
  Releasing the old reader returned growth to zero. These are operation
  costs, not driver high-water memory or sustained game frame time.
  [Band admission](../shared/isometer/src/scene/bands.rs) spends actual
  atlas rows jointly rather than splitting bytes in half. The pressure
  test reduced radius 48 to 16, from 3,276,800 + 917,504 bytes to
  131,072 + 131,072, with three sites still represented. Below the
  simultaneous minimum, admission reports the shortfall. The full retained
  region scheduler, material treatment and follow cut remain open.

- **2026-12-20 · resident-ground verification.** In the
  [device exercise](../shared/isometer/crates/isometer-lens/examples/resident_ground.rs)
  on Vulkan, RTX 4060 Laptop, a four-byte patch temporarily cost an
  additional 393,216 resident bytes, the full atlas, while an old read
  remained live. A fresh tracer on the old lease returned the original
  picture. The new picture changed 184 pixels, read 512 bytes of voxel
  data and matched replay. A mismatched epoch was refused. The next
  unchanged frame transferred zero atlas bytes. Live allocator growth
  after releasing the prior reader was zero, not the cost at publication.
  The retained front still needs independent page lifetimes and admission
  against peak overlap. This result does not qualify the horizon budget.

- **2026-12-20 · D7.** Sampling the raw height interval exceeded all
  six smoothed elevations for 1,504 of 4,096 small toroidal or rectangular
  starts (seeds 0–4095). In the walking fixture the raw draw was 470,
  the site elevations 138–325 and the scenario's water level 179. The
  two movement fixtures now set their actual heights, 179 and 411.
  The [parallel border tests](../shared/cosmograph/tests/border_arrivals_1057.rs)
  set 162 to keep the crossings dry. A different suggestion had removed
  the routes those tests were meant to exercise.
  Grid, starter planet and six-site generation share a single elevation
  rule. The suggestion uses the chosen site and its cardinal neighbours,
  without laying out or sorting the world. Its equality to the generated
  site's elevation is checked independently of the movement fixtures.

- **2026-12-20 · local terrain reads.** The
  [window reader](../shared/isometer/crates/isometer-space/src/store.rs)
  converts half-open horizontal cell bounds to signed brick ranges.
  [Island support](../shared/isometer/crates/isometer-space/src/hunks/islands.rs)
  asks Nisus for the lowest edit in each touched brick column once per
  search. Both use the same range index in Seiche `4c37026`. The exact
  cells still clip edge bricks. This removes two scans of remote edits
  within a site; it does not remove the site graph or the cost of reading
  every edit in a deep, busy column. The resident-ground path uses the
  renderer's device and queue and one Burn version for its tensors.

- **2026-12-20 · D5.** In Mesocosm founding, enter signed cells in Sea height,
  then project the world. Read the resolved height in metres and the flooded
  footprint for the last projection, not a prediction from the unsubmitted
  fields. [Grid](../shared/cosmograph/src/map/grid.rs) initializes a fixed
  height for new draws. Old ranked recipes resolve at founding, including
  generator 2. [SeaArea](../shared/cosmograph/src/map/water.rs) bounds
  submerged columns of the solid surface before water, refining mixed
  regions first. Counts are for the current grid and founding conditions,
  not later weather, edits, or the future sparse hierarchy in D1.

- 2026-12-20: Recorded D1 and D2. Reproduced the lift, addressing and
  coupled-budget defects. Specified replacements across founding, active
  matter, edits, saves, residency and rendering. Implementation is open.
- 2026-12-20: Recorded D3 and D4. Separated reactive terrain life from
  decision-making and the shared scene look from any particular aesthetic.
- 2026-12-20: Limited the common hierarchy to spatial discovery and detail.
  Linked H21–H22, independent lives and Seiche's page costs.
- 2026-12-20: D5 fixes the founding control and the area readout. The
  height-based generator, preview and save checks remain to implement.
- 2026-12-20: D6 settles the follow cut in the overview. Local clipping
  and its picking and disclosure checks remain open.
- **2026-12-28 · D19–D22 follow-up.** Replaced `TerrainBands` and Eponym's
  `StableResidency` / `PAGE_RANGES: [40, 88, 128]` with `i64`-keyed
  `HorizonResidency` (`D19`); added `SightlineCut` (`D20`) in `tracer.wgsl`,
  `far_faces.wgsl`, CPU `query/snapshot.rs`, and `table_map` (default on in
  2:1 overview with `Sightline` button and `g` toggle); gated shared-device
  CubeCL occlusion behind opt-in `cubecl` features with bit-exact CPU fallback
  and enabled `isometer::hybrid` R0/R1 in `table_map` (`D21`); wired
  `FormGenome.streams[3]` (`Motion`), `legs::Stride`, and 4-joint
  `isometer_render::skinned` with rigid-gear single-joint pinning (`D22`).
  Visual inspection of `06-following-wren.png` and `07-a-step-forward.png`
  caught `table_map/scene.rs`'s `hybrid_held` returning `BodyDetail::Sprite`
  for non-examined characters and forcing ~24 px sprites right next to the
  camera; fixed to `BodyDetail::Live` so `HybridPolicy` selects sprites only
  at small projected heights. Re-verified `a-settled-place.scenario` (`RESULT
  ok`, 2,877 frames, 8 captures) and `isocosm-views` `table_map` (44/44).
  Captures live under `Code/testing/isocosm/2026-12-27-microvoxel-followup/`
  (35.7 MB): Mesocosm voxel dimetric (`seed 12668529223995319570`,
  `mesh_builds: 3`, `mesh_bytes: 389704`) and terrarium-east
  (`seed 495342208812918451`), plus hybrid `m4-7`
  (`seed 2519144182934877168`, `RESULT ok`, 260 frames, 7 captures,
  `hybrid_frames: 38`, `hybrid_hits: 97`, `hybrid_misses: 60`,
  `hybrid_sprite_bodies: 157`, `hybrid_transition_bodies: 21`). In that
  unoptimized `dev` build, observed UI-thread wall time exceeded `16.7 ms`
  across all four windows (`zoom_out` `45.1 ms/frame` mean, bursts
  `53.7–812.4 ms`; `far_motion` `22.4 ms/frame`; `zoom_in` `128.4 ms/frame`,
  bursts `109.4–117.6 ms`; `mid_motion` `32.0 ms/frame`, bursts
  `54.1–192.4 ms`), so `mesocosm-genet` `BodyMode::default()` remains
  `Voxels` per D21 / case 1175. Release-profile hybrid timing and a live
  occluded-behind-roof D6 screenshot remain unrun.
