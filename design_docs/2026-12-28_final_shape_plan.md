# Final shape: unifying workspaces, hosts, simulation, locomotion, bodies and rendering

**Status · 2026-12-28:** plan in progress across the root workspace, `shared/cosmograph`, `shared/isometer`, `shared/isomere`, `cosmograph-host`, `crates/*`, `mesocosm/*` and `eponym/*`. Cases 1545–1551 (D21–D27) govern editor entry, saved rules, authority, exterior disclosure, gaps in terrain and packaging. Cases 1541–1544 (D17–D20) govern time votes and full replicas. Cases 1533–1540 (D9–D16) settle snapshot migration and editable world histories. Cases 1489 to 1496 (`D1` to `D8`) settle the architectural cuts and unifications across all four pillars: one root Cargo workspace and one `isocosm-genet` player host over `.cosm` state-snapshot saves (retaining a slim single-process `mesocosm-genet` scenario CLI), awake-site Shipyard indexing and revision-counted runtime steps, readable subdivided `FORM_GRAMMAR_V2` micro-voxel creatures with 3D VTT wildlife and inspection-only organ stripes, one shared 60 Hz foreground motor circuit with 2-bone terrain-foothold IK handing back balanced stands to Cosmograph, and direct `modulus::pages::Pages` charted horizon rendering without dense `BrickMap` wrappers, per-frame texture churn or 5-step Bayer terrain quantization.

**For:** executing the consolidation ruled on 2026-12-28 so parallel migration wrappers, duplicate UIs, redundant walkers and per-step serialization taxes are deleted rather than carried beside the principal spine. Coordinates and supersedes overlapping open items in [one-product](2026-11-28_one_product_plan.md) (`P1`, `P2`), [isometer-landscape](2026-12-20_isometer_landscape_plan.md) (§A, §C, §D, §G), [tabletop-application](2026-12-24_tabletop_application_plan.md), [sim-execution](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md) (`E9`, `E10`, `D86`), and [bodies](../mesocosm/design_docs/2026-10-28_bodies_plan.md).

## Decisions

- **D1, three-layer locomotion split at `Handback` (2026-12-28), refines bodies.16, eponym.2 and stack.12; promoted to case 1489.** Mark: "Yes, yes, yes, and yes." Grown anatomy determines gait capability and Froude speed bounds; Cosmograph checks end-of-tick `Pose { at, yaw, feet }` stands and coarse `Places` routes; one shared 60 Hz foreground motor circuit plus 2-bone terrain-foothold IK drives multi-leg gaits across Mesocosm, Eponym and the VTT table, retiring the six partial walkers and float arenas.

  Links: area Bodies and anatomy · draws on 1489, 1084, 1123, 1263, 1300 · summary Split locomotion into body-derived gait capability, a shared 60 Hz foreground motor circuit with 2-bone terrain IK, and Cosmograph Handback stand checks.

- **D2, readable micro-voxel creature anatomy, inspection-only organ stripes, and 3D VTT wildlife (2026-12-28), refines bodies.2, bodies.4, world.8, presentation.1 and vtt.1; promoted to case 1490.** Mark: "Yes, yes, yes, and yes." Move the 72% diagnostic organ stripes behind an explicit inspection toggle, subdivide grown part volumes to match VTT micro-voxel stature grain, populate `FormGenome` and grow distinct head, sense and limb-chain topologies using all eight named `FORM_GRAMMAR_V2` shapes (`snout`, `jaw`, `ear`, `horn`, `wing`, `fin`, `crest`, `pincer`), unify static and skinned body shading, and draw VTT living-world wildlife as 3D bodies in `isometer::Scene` instead of 2D DOM scanlines.

  Links: area Presentation · draws on 1490, 1263, 1296, 1313, 1466, 1468 · summary Subdivide creature parts to micro-voxel grain with FormGenome and named shapes, gate diagnostic stripes behind inspection, and render VTT wildlife in 3D.

- **D3, resumable state snapshots, save-boundary digests, and awake-site Shipyard indexing (2026-12-28), refines schema.9, processes.6, processes.7, record.5 and host.5; promoted to case 1491.** Mark: "Yes, yes, yes, and yes." Save resumable world state alongside a bounded log tail instead of replaying from founding on load, check cryptographic digests on save and peer sync rather than JSON-hashing seven times per step in Mesocosm or double-simulating every VTT commit, replace whole-world `site_geometry` JSON hashes with per-site revision counters, and index active minute-tier lives by awake site in Shipyard so one watched site stops scanning sleeping sites 1,440 times a day.

  Links: area The sim's schema and saves · draws on 1491, 607, 975, 1463 · summary Save resumable state snapshots with a bounded log tail, verify digests at save and sync boundaries, and index awake-site individuals in Shipyard.

- **D4, retire duplicate hosts, body modes, UI drawers, Bayer terrain quantization, and dense `BrickMap` wrappers (2026-12-28), refines presentation.1, stack.8, stack.9, host.1 and vtt.1; promoted to case 1492.** Mark: "Yes, yes, yes, and yes." Delete Mesocosm's subprocess-spawning bench launcher and Vello raster `chrome.rs`, `BodyMode::{Smooth, Capsules, Boxes}`, `VOXEL_GRAMMAR_V1`, VTT's floating `.vtt-*` raw card and JSON drawer and duplicate `encounter.rs` 3D board, Mesocosm's `Grade::retro(3)` 5-step Bayer terrain quantizer, and the 8 MiB dense `BrickMap` sitting underneath `PageTracer`.

  Links: area Stack and engine · draws on 1492, 1253, 1313, 1437, 1467, 1468 · stack · summary Delete duplicate hosts, legacy body modes, floating raw VTT card drawers, duplicate fight boards, Bayer terrain quantization, and dense BrickMap wrappers.

- **D5, `Schema 9` snapshot retention and pre-snapshot migration boundary (2026-12-28), refines schema.9 and record.5; promoted to case 1493.** Mark: "(Recommended) Rewrite Schema 9 to resumable state snapshots plus a configurable log tail (default 1,440 ticks / 4,096 records), dropping pre-snapshot v1..v5 readers while keeping a one-time v6 / .cosm v1 migration reader for repo fixtures".

  Links: area The sim's schema and saves · draws on 1493, 975, 1438, 1491 · summary Rewrite Schema 9 around resumable state snapshots and a configurable log tail (default 1,440 ticks / 4,096 records), dropping v1..v5 readers.

- **D6, population qualification and `Places`-grain minute foraging (2026-12-28), refines processes.6, bodies.16 and stack.12; promoted to case 1494.** Mark: "(Recommended) Consolidate Processes 6 (<=18 lines) to matter conservation, multi-seed survival, and draw-out/fold-back invariance; route minute/unwatched foraging over Places clearance + Froude speed (Stack 12) and reserve limb solving for the 60 Hz motor + end-of-tick Handback stands".

  Links: area Processes and rules · draws on 1494, 1084, 1164, 1291, 1489, 1491 · summary Qualify populations by conservation, multi-seed survival, and draw-out/fold-back invariance; route minute foraging over Places clearance and Froude speed.

- **D7, fold VTT sheets, forms, and campaign views into `table_map` panels (2026-12-28), refines vtt.1 and host.2; promoted to case 1495.** Mark: "(Recommended) Keep typed character sheets and schema forms (sheet.rs + form.rs) in table_map's panels, fold Overmap, Journeys, Knowledge, and World tools into clean table_map sidebar tabs in player words, and delete the floating .vtt-* drawer, raw JSON box, and duplicate encounter.rs boards".

  Links: area The VTT · draws on 1495, 1433, 1437, 1492 · summary Host typed sheets, schema forms, and player-word campaign tabs inside table_map panels and delete the floating .vtt-* drawer and duplicate encounter boards.

- **D8, single root Cargo workspace, seat modes in `isocosm-genet`, and slim `mesocosm-genet` CLI harness (2026-12-28), refines stack.10 and host.1; promoted to case 1496.** Mark: "(Recommended) Merge isocosm, mesocosm, eponym, cosmograph-host, and shared/* into the root Cargo workspace, embed Mesocosm and Eponym as seat modes in isocosm-genet over .cosm saves, and retain a slim single-process mesocosm-genet CLI harness for --scenario suites (deleting app::bench subprocesses, JSON world folders, chrome.rs, and timed_action)".

  Links: area Stack and engine · draws on 1496, 442, 1253, 1268, 1285, 1492 · stack · summary Merge all product and shared crates into the root Cargo workspace, embed module seat modes in isocosm-genet over .cosm saves, and keep a slim mesocosm-genet CLI harness.

- **D9, one snapshot format for both kinds of world (2026-12-28), refines schema.9; promoted to case 1533.** Mark: "Use v8 for all snapshots. Upgrade v6 and v7 by replaying once, preserving the saved rules, including v7 with continuity off. (Recommended)"

  Links: area The sim's schema and saves · draws on 1533 · summary Write v8 snapshots. Migrate v6 and v7 once, deriving biological continuity from the rules, never the version.

- **D10, retiring pre-v6 saves (2026-12-28), refines schema.9; promoted to case 1534.** Mark: "Convert the shipped opening and replace old replay tests with explicit rejection tests. Drop the old decoders entirely."

  Links: area The sim's schema and saves · draws on 1534 · summary Convert Refuge before removing native v1 through v5 readers. Test explicit refusal of the old formats.

- **D11, a session reads an ordered world history (2026-12-28), refines record.4 and schema.9; promoted to case 1535.** Mark: "Hm. What if world saves were a serial chain; such that you could selectively remove, replace, or reorganize the links? And a session save would be a reading of that chain, such that to continue a save, you need the correct world link order for that save, and you accept that changes to prefigured future from where you choose to play will fork it (like a mod order conflict in rimworld or mount and blade, but for historical continuity?)."

  Links: area Record and history · draws on 1535 · summary A session identifies an ordered path through world history. Playing differently at an earlier point forks the path.

- **D12, the unit of historical editing (2026-12-28), refines record.4 and schema.9; promoted to case 1536.** Mark: "A named stretch between save points, with shorter checkpoints and commands inside. Split only at a verified point. (Recommended)"

  Links: area Record and history · draws on 1536 · summary Give each stretch a name. Only verified save points can divide it.

- **D13, which links a bookmark needs (2026-12-28), refines record.4 and schema.9; promoted to case 1537.** Mark: "Require the exact ordered links through the bookmark. Check the chain and restore the nearest snapshot. Later links are optional until you follow that future. (Recommended)"

  Links: area Record and history · draws on 1537 · summary Bind a bookmark to the exact ordered prefix. Do not demand or traverse its future.

- **D14, replacing the past (2026-12-28), refines record.4 and schema.9; promoted to case 1538.** Mark: "Treat a replacement as a new starting state. Discard the affected future on that path rather than trying to replay it."

  Links: area Record and history · draws on 1538 · summary A replacement starts from the chosen save point and drops the old suffix on the revised path. Preserve the source.

- **D15, keeping prior paths (2026-12-28), refines record.4 and schema.9; promoted to case 1539.** Mark: "Keep immutable shared links for saved paths and a bounded working tail. Removing a link from one path leaves it available to the others. (Recommended)"

  Links: area Record and history · draws on 1539 · summary Bound the working tail independently of immutable history referenced by other paths.

- **D16, where links live (2026-12-28), refines record.4 and schema.9; promoted to case 1540.** Mark: "1; but has relevance to eidetic, hagiography, i bet..."

  Links: area Record and history · draws on 1540 · summary Store shared history beside session bookmarks. Standalone traces and campaign files stay portable.

- **D17, replica advances (2026-12-28), refines host.5; promoted to case 1541.** Mark: "Accept a verified host checkpoint for long advances, bound to the accepted record and parent. Retain independent replay as an audit. (Recommended)"

  Links: area Host and network · draws on 1541 · summary A full replica checks the host result against its exact predecessor. Replay remains an independent audit.

- **D18, seats during downtime (2026-12-28), refines vtt.2; promoted to case 1542.** Mark: "Keep the existing seat rule through downtime. Make that simulation cheaper without changing its outcomes. (Recommended)"

  Links: area The VTT · draws on 1542 · summary Keep seated regions on minute turns throughout active downtime.

- **D19, checkpoint threshold (2026-12-28), refines host.5; promoted to case 1543.** Mark: "Use one world day or longer, including custom waits. Shorter advances replay. (Recommended)"

  Links: area Host and network · draws on 1543 · summary Measure the actual advance against a day on that world clock, including custom waits.

- **D20, delivery to late replicas (2026-12-28), refines host.5; promoted to case 1544.** Mark: "Include the checkpoint with the signed record on the full-replica stream when it fits. Late replicas benefit too. Replay if it was omitted for size. (Recommended)"

  Links: area Host and network · draws on 1544 · summary Include the result only on the signed full-replica stream within its byte limits. Replay a bare record.

- **D21, one founding editor (2026-12-28), refines host.1; promoted to case 1545.** Mark: "(Recommended) One full-window editor reached from New world and World tools. Return to the same table; editing an existing past forks its history."

  Links: area The VTT · draws on 1545 · summary New world and World tools open one full-window editor for World, Body, Watch and Play. Return preserves the table. Editing the past creates a separate path.

- **D22, the pathfinder encounter utility ships (2026-12-28), refines stack.10; promoted to case 1546.** Mark: "(Recommended) Restore it as the second bundled executable for the documented campaign and peer workflow."

  Links: area Stack and engine · draws on 1546 · summary Bundle pf2e_table beside isocosm-genet on macOS as a campaign utility.

- **D23, air is known, missing terrain is not (2026-12-28), refines stack.8; promoted to case 1547.** Mark: "(Recommended) Skip known air. Mark unknown terrain missing, fall back to charted terrain for display, and refuse exact picks through unknown ground."

  Links: area Stack and engine · draws on 1547 · summary Skip known air. Unknown terrain stops exact picks. A chart can fill a display gap without authorizing a pick.

- **D24, seat the verified projection (2026-12-28), refines host.1; promoted to case 1548.** Mark: "(Recommended) Seat the exact verified projection, preserving its tick and residents. Check new campaigns at founding and validate later entries against their own saved state."

  Links: area The VTT · draws on 1548 · summary Seat the verified projection at its saved tick with its residents. The opening check belongs to founding.

- **D25, keep the saved world rules (2026-12-28), refines vtt.2; promoted to case 1549.** Mark: "(Recommended) Honor the world’s saved rules. Offer the modes those rules support, with reasons for unavailable actions."

  Links: area The VTT · draws on 1549 · summary Honor the saved rules when switching modes. Explain unavailable actions rather than changing the world.

- **D26, show only the exterior (2026-12-28), refines stack.8; promoted to case 1550.** Mark: "(Recommended) Send visible exterior geometry and appearance only. Disclose internal parts through authorized inspection."

  Links: area Stack and engine · draws on 1550 · summary Wildlife sightings carry only visible exterior geometry and appearance. Inspection separately authorizes internal parts.

- **D27, authority to edit the world (2026-12-28), refines vtt.2; promoted to case 1551.** Mark: "(Recommended) Use the table’s authoring authority, normally a seated GM. Hosting alone grants nothing; other seats retain their permitted character and lineage tools."

  Links: area The VTT · draws on 1551 · summary Opening World tools checks table authoring authority. Hosting alone grants nothing. Character and lineage permissions stay separate.

## Integration with main

d959fee8 owns living lineage admission, deployment and observation (1497–1504).
fde4bbac owns v8, history and typed batch commits (D9–D16). Shared composition
starts at case 1505. Preserve one condition behind both priority views.
The motor-circuit checkout overlaps W4, table rendering and body presentation.
Integrate committed changes and verify both handback paths.

167d6df0 advances time votes once and checkpoints long advances for full
replicas (1541–1544). Its timing results cover votes and catch-up, not the
awake-site budget. Keep the remaining performance conditions below.

## Phases

### W1. Single root Cargo workspace and retired dead crates/binaries

Merge `mesocosm/*`, `eponym/*`, `cosmograph-host`, `crates/campaign-records/authority-guest`, and `shared/*` into the root `Cargo.toml` `[workspace]` (`D8`, `Stack 10`), removing nested `[workspace]` tables and unifying `[patch.crates-io]` onto the root wgpu / netrender-vello graph while keeping per-crate licenses (`MIT OR Apache-2.0` on VTT crates, `MPL-2.0` on module and shared crates) and `[profile.dev.package]` opt-level 1 on `cosmograph`, `mesocosm-runtime`, and `isometer-space`.

Delete dead and superseded subsystems in the same cut (`D1`, `D2`, `D4`, `D8`):
- `shared/isometer/crates/isometer-mesh/src/content.rs` (`VOXEL_GRAMMAR_V1`, 445 lines).
- `eponym/crates/eponym-motion/src/contact.rs` and `contact/*` (978 lines) plus `eponym/crates/eponym-client/src/bin/timed_action*` (1,199 lines).
- `mesocosm/crates/mesocosm-genet/src/chrome.rs` and `chrome/*` (1,262 lines of Vello offscreen HUD panels), `app/bench.rs` and `app/bench/*` subprocess-spawning light-mode launcher and `~/Mesocosm/worlds` JSON folder handoffs, and `BodyMode::{Smooth, Capsules, Boxes}` (`section/tenant.rs`, `section/smooth*`, `section/capsules.rs`).
- Retain both macOS binaries (D22). Audit from each product's packages
  inside the shared resolution, with a control that reaches two sources.
  Move the editor and its tests to the table window (D21). Retire only the
  subprocess entry path. Retain the public CampaignStore API.

- **Done when:** one root `Cargo.toml` workspace compiles `cargo check --offline --workspace --all-features --all-targets` against `C:\t\cargo-targets\isocosm` with zero nested workspaces remaining; `Cargo.lock` stays untracked; `VOXEL_GRAMMAR_V1`, `eponym-motion::contact`, `timed_action`, `mesocosm-genet::chrome`, `app::bench` subprocesses, and `BodyMode::{Smooth, Capsules, Boxes}` are deleted; all touched files stay `< 600` lines; and `prek run --all-files` passes.

### W2. Direct classed-page landscape rendering, texture recycling, hillside shading and charted horizons

Replace the dense `BrickMap` wrapper and fix the four live rendering defects (`D4`):

1. **Direct `modulus::pages::Directory` residency (`shared/isometer` + `isometer-lens`):**
   - Retire `BrickTracer` (`tracer.rs`) and `8 MiB` dense `modulus::BrickMap` allocations from `Scene` and `Residency`.
   - Stage sparse bricks as shared classed pages. Distinguish known air
     (Empty) from unknown coverage (Missing). Show the chart behind gaps;
     a missing near brick blocks precise picks even if a far surface exists.
     Far faces suppress unloaded skirts. Retain origin, scale, generation and
     sightline clipping with each query. Test air and gaps on the same ray.
     Directory::stage rebuilds a directory. Measure CPU work independently
     of upload counts and share its result across drawing and picks.
2. **Eliminate per-frame `wgpu::Device::create_texture` churn:**
   - Double-buffer `(staging_target, presented_target)` in `mesocosm-genet`'s `borrowed_section/producer/staging.rs`, `shared/isometer/src/producer/staging.rs`, and `crates/isocosm-views/src/table_map/scene.rs` so steady-size frames allocate **zero** textures or views after initial setup (`target_textures_created <= 2` across the 42-draw `m4-7` scenario).
3. **Fix sub-voxel self-shadowing and Bayer tread/riser banding:**
   - In `tracer.wgsl`, project `shade_surface` to the exited outer face of `hit_voxel` along `hit.normal` before `ambient_open` and `light_direct` (`shadow_lit`) so `4x4x4` micro-pits at `y = vy + 0.75` never self-intersect base cell `(vx, vy, vz)` on step 0 in `Shadows`.
   - Replace `Grade::retro(3)` in Mesocosm (`section.rs`) and Eponym (`borrowed/source.rs`) with coherent smooth `Grade::clay()` / principal 3D grading (`D4`), eliminating the 5-step Bayer `from_above` tread/riser quantizer flip, and move VTT's 5-ft grid cue from baked `slot + 32` material IDs (`table_map/palette.rs`) to shader evaluation so coplanar ground bricks merge as `Uniform` pages and greedy far quads.
4. **Enable charted multi-site horizons in Play and VTT:**
   - Build `Volume::charted_stored` (`volume.chart = Some(...)`) in Mesocosm Play (`played/scene.rs`) and supply surrounding site elevations/chart tiles to `table_map` so `HorizonResidency` projects continuous outer country instead of terminating at a 1-site shelf.

- **Done when:** `BrickTracer` and `8 MiB` `BrickMap` clones are gone from `Scene`; `m4-7` creates at most 2 target textures across 42 draws; sunlit sloped hillsides in Mesocosm render smooth micro-voxel relief free of pitch-black self-shadow pits and 5-step zebra bands; both Mesocosm Play and VTT follow views show charted outer terrain beyond the active site window; and `isometer` + `isometer-lens` tests and live PNG captures verify the result.

### W3. Readable micro-voxel creature anatomy, unified body shading and 3D VTT wildlife

Unify creature and character appearance on `FORM_GRAMMAR_V2` and `LiveBodyRenderer` (`D2`):

1. **Inspection-only organ stripes and unified `march.wgsl` / `skinned` fragment shading:**
   - Pass `materials: &[]` in normal play (`mesocosm-genet/src/section/bodies/materials.rs`), enabling `function_marks` / `tissue_mark` only when part/dev inspection is toggled on, and replace whole-body flat trophic multiplication with a subtle accent/rim or palette ramp that preserves dorsal-ventral value groups.
   - Carry `pattern_seed` through `skinned.wgsl` (`VertexOut`) into `live_body.wgsl`, sharing `body_pattern_factor` (dorsal-ventral countershading + bands/rosettes/saddle/spots) and vertex/local recess AO across both static marched and 4-joint skinned bodies.
2. **Micro-voxel part subdivision, `FormGenome` defaults, and articulated founding topologies:**
   - Subdivide `isometer::skin::form_v2` voxelization by a `3x` micro-voxel density factor (with matching `1/3` part render scale so physical `half_extent` envelopes stay identical while `[2,2,2]` parts sculpt at `12x12x12` voxels instead of `4x4x4` cubes).
   - Populate default `FormCatalogue` schemas and seeded `FormGenome` instances on founded lineages (`WorldTraits::forms`, `Founding`), preserve all 16 `FORM_GRAMMAR_V2` shape names (`snout`, `jaw`, `ear`, `horn`, `wing`, `fin`, `crest`, `pincer` alongside structural blocks) through `repertoire/lower.rs`, `datasheet/native.rs`, and `anatomy.rs`, and update `bodied.rs` / `bodied/catalogue.rs` consumer templates to emit a distinct elevated/anterior head with stamped dark-pupil eyes (`BO18`, `form:lens > 0`), forward snout/jaw, and bilateral 3-link leg chains (`upper` -> `lower` -> `foot`) instead of horizontal flush T-bars.
3. **3D VTT living-world wildlife:**
   - Retire 2D HTML scanline wildlife (`crates/isocosm-views/src/table_map/page/living.rs::figures`) and project `Shown` wildlife records directly into `table_map/scene.rs` as 3D `FORM_GRAMMAR_V2` `SceneBody` instances (with `R0`/`R1` hybrid sprite caching at distance).

- **Done when:** founded Mesocosm consumers develop living sense organs (`BO18`), distinct head/jaw/eye contrast, jointed legs, countershading and seeded surface markings at micro-voxel resolution without diagnostic stripe washout; `march.wgsl` and `skinned.wgsl` match in countershading and patterns; VTT living-world campaigns render wildlife in 3D `Scene`; and captured close-ups in Mesocosm and Isocosm verify clear front-to-back creature legibility.

### W4. Shared 60 Hz motor-circuit locomotion, terrain-foothold IK and `Places`-grain minute foraging

The end stand travels through eponym-play, not just eponym-motion.
MotionSolver is a function pointer and MotionOutcome carries no feet.
Carry per-actor support state through the clock driver and rounds handbacks;
both constructors currently default feet to empty. Check save/replay,
missing limbs and invalid stands against Cosmograph with the same inputs.

Unify the nine movement paths into the three-layer architecture (`D1`, `D6`):

```rust
// Illustrative cyclic preset and pose cache in shared/isometer/src/bodies/motor.rs.
// Partial view: per-occurrence bindings, signal delays and feedback live in M.
pub struct GaitRow {
    pub duty_factor: f32,        // fraction of cycle each foot stays planted (0.35..0.85)
    pub leg_phases: SmallVec<[f32; 8]>, // [0.0, 0.5] biped, [0.0, 0.5, 0.5, 0.0] trot, tripod, etc.
    pub step_height: f32,
    pub body_bob: f32,
    pub spine_wave: f32,
}

pub struct MotorState {
    pub phase: f32,              // wraps [0.0, 1.0) at cadence scaled by speed / leg_length
    pub heading_rad: f32,
    pub speed_cells_per_s: f32,
    pub planted_soles: SmallVec<[[f32; 3]; 8]>,
}
```

1. **Layer 1 (`cosmograph` capability & `Places`-grain minute routing):**
   - Derive supported gait classes and Froude speed bounds from the grown `BodyDocument` (`legs::chains`, `Balance`).
   - Route minute-tier and unwatched foraging (`shared/cosmograph/src/spatial/foraging/route`) over `Places` passage clearance and Froude reach (`Stack 12`) plus end-pose `check_pose` stand validation, removing 128-sample serial `plan_stride` capsule sweeps from A* edge trials.
2. **Layer 2 (Shared 60 Hz foreground CPG motor + 2-bone terrain IK in `shared/isometer/src/bodies/motor.rs`):**
   - Run [the developed circuit](2026-12-28_composition_and_behavior_plan.md#m-developmental-control). Growth binds local controllers, their neighbors, real senses and available actuators. Gait rows are inherited starting patterns where the parts fit: a spine wave for a propulsive trunk, alternating steps for two legs, walk or diagonal trot for four, alternating tripods for suitable six-legged forms. Count and Froude ratio alone cannot select a solution. Keep `FormGenome.streams[3]` (`Motion`) and role-targeted `IdleChannel`s; let feedback and practice adjust coordination within mechanical limits.
   - Keep force limits and placement here, including when a local controller asks for too much. Exercise odd counts, injury, non-foot contacts and forms that cannot move themselves. A drawing or an idle channel cannot establish traction.
   - Anchor planted soles to terrain height/footholds and solve `isometer_core::legs::Leg::solve` 2-bone IK into `Skeleton` bone matrices for `SkinnedMesh` (and rigid part transforms), feeding `Pose.feet` into Voxel and Hybrid draws alike.
   - Fix `mesocosm-genet/src/app/foreground.rs` to preserve `walk.at(step).fraction` for smooth 60 Hz sub-cell root and limb motion, turn `foreground_walks` on for watched play, tick wall-clock walk/idle animation on VTT `table_map` token moves, and upgrade `eponym-motion::solver` to hold a persistent local Conatus terrain collider neighborhood and emit valid IK-solved `Pose.feet` on `Handback`.

- **Done when:** minute-tier foraging routes without multi-second `plan_stride` stalls; watched creatures in Mesocosm, driven characters in Eponym, and walking tokens on the VTT table all animate smoothly at 60 Hz with planted non-skating IK feet and natural multi-leg gaits; `Handback` admits their end-of-minute `Pose { at, yaw, feet }`; and `critter.rs` + the old 6-joint hardcoded sine loop are retired into `bodies/motor.rs`.

### W5. Awake-site Shipyard cast, revision-counted handoffs and resumable state snapshots

Eliminate the per-tick scanning, hashing, cloning, and Genesis-replay taxes (`D3`, `D5`, `D6`):

1. **Shipyard awake-site active cast (`shared/cosmograph`):**
   - Add `shipyard = { version = "0.11", default-features = false, features = ["std"] }` to `shared/cosmograph/Cargo.toml`.
   - Maintain a synchronized `shipyard::World` + per-`SiteId` awake entity index for realized individuals and cohorts on `SiteTier::Minute` (`minute_places`), so `awake_births`, `Targets::awake`, `far_food_table`, `Filed::reconcile`, `Journeys`, and `Simulation::kept` visit **only awake sites and in-transit travelers** in `O(awake)` instead of scanning all sleeping world groups 1,440 times per day.
   - Key `SiteGeometry` (`site_geometry.rs`) by `(site, window, site_terrain_revision: u64)` bumped on site-local `stores`/`edits`/`hunks` mutations, and make `journal::Space::of` and `hunks::work::Worked` copy-on-write per touched `SiteId`.
2. **Revision counters in `mesocosm-runtime` and single-pass VTT commits in `isonetry`:**
   - Replace per-step `Continuation::seal` / `validate_session` JSON+SHA-256 digests and in-memory `put_section("mesocosm")` JSON round-trips with integer `(native_revision, physical_revision)` checks and reuse `cosmograph-host`'s persistent `Ticker` worker instead of spawning an OS thread per step, computing SHA-256 seals lazily on save/checkpoint/export.
   - In `crates/isonetry/src/family/journal.rs` (`before_publish`), remove synchronous `replay_suffix` double-simulation on trusted local host commits and compute the candidate witness once instead of five times.
3. **Resumable state snapshots (`Saved` v8 and `.cosm` checkpoints, `Schema 9`):**
   - [Across scales](2026-12-28_composition_and_behavior_plan.md#s-behavior-across-scales) specifies which acquired structures, support bindings, outstanding credit and personal histories must remain resumable when their causal records age out of the tail.
   - Native *Saved* v8 includes a required *Snapshot* (state, issued and conserved matter, integrity seal). The optional field on the Rust type exists for reading v6 and v7. Both migrate by replay once; biological continuity follows the saved rules. Refuse v1–v5 before replay. The .cosm v1 envelope stays in place.
   - Verify the founding digest, seal, matter and labelled state witness before resuming. Save at the current tick. Only a later suffix needs simulation; full replay remains an independent check. Keep the working tail distinct from the archive (D9–D16).

- **Done when:** 1 followed site in a 135-site world runs a world day within `3x` of an unfollowed day rather than `30x–70x` slower; `mesocosm-runtime` executes zero JSON+SHA-256 seals during ordinary ticks; VTT commits simulate once and hash once; saving and cold-loading a 1-month living campaign completes in `< 1 s` with identical `state_hash` to pre-save state; and draw-out / fold-back round-trip tests pass with exact matter conservation.

#### Saved paths

**Reconciliation, 2026-12-28.** Native v7 already identified a kind of
replay save and could carry continuity off. Making it also mean an image
would have left two readers disagreeing on the same file. Both kinds of
world now write v8. The independent host file version, campaign ledger
version and local bookmark version each describe their own envelope.

| Boundary | What happens |
|---|---|
| Cosmograph native | *Session::save* groups equivalent residents without coalescing protected members. The seal binds state to the founding, branch, movement, life-history clock, tick, commands and epoch witnesses. *load* installs the image with fresh derived caches. *replay_save* recomputes from founding. A corrupt v8 image is an error, never a request for migration. |
| Campaign | Validate the original checkpoint, resume its world, then apply accepted records in order. Preserve the original sequence and parent. The typed command batch exposes a read-only session to the planner. The host applies commands and elapsed time once and gives the journal the resulting cut. Callers with mutable session access still undergo independent suffix replay. |
| Local bookmark | *cosmograph-host::history* stores an ordered list of link addresses and a digest of that order. A named link binds its parent, any replacement and one or more verified save points. A point identifies the tick, command count, state witness and immutable image. A bookmark needs every link through its own end. Following an old point never requires the abandoned suffix. |
| Storage | Eidetic's *muniment* directory backend holds shared objects under *world-history* beside the bookmarks. Check both the stored blob and the SHA-256 content address. The FNV witness checks state equality, not authorship. Cosmograph's *hagiograph* record belongs to the saved state: achievements follow the selected history. |
| Retention | *Retention* defaults to 1,440 ticks and 4,096 rows per stream. The stricter cut applies to each of commands and checkpoint witnesses. Older rows are in shared pages. A portable trace or campaign checkpoint carries all rows. Current session APIs also materialize these rows on open for command order, causes, undo and continuation checks. The bound applies to the stored working tail, not total memory or file size. |

In *mesocosm-genet*, pass *--bookmark OUT NAME* to write a new bookmark,
optionally with *--watch BOOK* to continue from an existing one. An explicit
*--trace FILE* still writes a portable world. Each edit takes a new output
path in the same directory. Numbers start at one. Keep the directory with
its bookmarks; export to move a world by itself.

| After *--history* | Result |
|---|---|
| *list BOOK* | Names, identifiers, reset markers and ticks by link |
| *import OUT NAME TRACE...* or *append BOOK OUT NAME TRACE...* | One stretch with the supplied successive save points. A divergent continuation requires explicit replacement. |
| *at BOOK OUT LINK POINT* | End a new path at this point. Play from there to fork. |
| *split BOOK OUT LINK POINT NAME* | Split after this verified point. Name the nonempty remainder and preserve the following links on the revised path. |
| *remove BOOK OUT LINK* | Keep only the nonempty prefix before this link. |
| *replace BOOK OUT LINK OTHER* | End the prefix with the selected other bookmark's state. Drop the affected future on this path. |
| *arrange BOOK OUT LINK...* | Select links once each in the order supplied. A changed predecessor starts from that link's end state. It does not rerun old commands against different ancestors. |
| *export BOOK TRACE* | A self-contained host save including opaque mode sections. The original bookmark stays playable. |

#### Time votes and full replicas (D17–D20)

The [table vote](../crates/isocosm-native/src/native/time.rs) works on a
private candidate through [Recorded](../cosmograph-host/src/world/recorded.rs).
It exposes inspection, logged commands and the host's own advance and
settlement, never a writable session. Check consent, advance, settle edition
rules, restore stands and publish the section changes together. A stale cut,
failed command or failed journal admission leaves the prior state and consent
intact. The journal accepts the batch witness. Unrestricted mutable product
closures still have to demonstrate that their suffix reproduces the candidate.

A seated region stays on minute turns even for a year. For a full replica
compare the **actual** tick delta to one day converted by the world's clock.
Capture the result at that revision, before subsequent commands in the same
outbox. Attach the bounded, zlib-compressed checkpoint within the signed
body if the batch, wire and live frame budgets allow. Retain the bare
record in the ledger. Reject a bad attachment; only
absence selects replay. Keep the pre-vote state and the accepted suffix
available to an independent verifier. Projection-only seats never get the image.

**Vote checks:** one accepted revision and one scheduler pass for the month;
identical host, full replica, audit and restored saves; forged history, wrong
parent, incorrect section changes and damaged snapshots refused atomically.
Check the signed lane, an undersized batch, a custom wait, a short turn and
a later change sharing the same batch. See [measurements](archive_docs/receipts/2026-12-28_final_shape_plan_receipts.md).

### W6. Unified `isocosm-genet` host modes and `isomere`-styled UI panels

Finish the user-facing consolidation across VTT, Mesocosm, and Eponym (`D4`, `D7`, `D8`):

Use the same typed panels for the [priority table and its node view](2026-12-28_composition_and_behavior_plan.md#l3-priorities-delegation-and-choice)
where a seat can direct a creature. The two views edit one condition.
Seat disclosure and control of that sheet remain distinct from global
access to the world-authoring tools.

1. **Clean `table_map` UI on `shared/isomere` (`crates/isocosm-views`):**
   - Wire `shared/isomere` palette/chrome tokens into `isocosm-views`.
   - Move typed character sheet and schema-driven action form rendering (`sheet.rs` + `form.rs`) cleanly into `table_map/page/`, add concise player-word sidebar tabs for `Overmap`, `Journeys`, `Knowledge`, and `World tools` (plus `Drafts` when authoring is active), and delete `vtt_page.rs`'s floating `.vtt-*` raw key-value drawer, raw JSON `"Advanced"` payload box, `vtt_page/board.rs`, and `encounter.rs`'s duplicate 3D fight board.
   - Remove the dummy 4x3 `LocalMapProposal` and `(0, 0)` `MapDocument` shims between `isocosm-native` and `isocosm-system`.
2. **In-window Mesocosm and Eponym seat modes in `isocosm-genet` + slim `mesocosm-genet` CLI:**
   - Expose seat-mode switching in `isocosm-genet` over any living `.cosm` campaign: **Table** (`table_map`), **Lineage** (Mesocosm lineage priorities, expedition/deployment roster, pinned-member attention, inspectable response conditions, and round-boundary template/ability review), and **Character** (Eponym embodied third/first-person control, paper-doll part/technique bar, and journal leads).
   - Keep `mesocosm-genet` as a slim single-process `Assembly<Mesocosm>` CLI runner reading/writing `.cosm` saves and executing `--play --scenario` verification suites without `app::bench` or child-process spawning.

- **Done when:** `isocosm-genet` opens, founds, saves, and switches cleanly in-window between Table, Lineage, and Character seat modes on one `.cosm` file without spawning subprocesses or showing raw IDs, hashes, or JSON boxes; `a-settled-place.scenario` and `m4-7.scenario` pass; live screenshots confirm cohesive `isomere` UI and crisp 3D landscape/creature presentation across modes; all files stay `< 600` lines; and `prek run --all-files` and `responsa check` pass.

## Handoff, 2026-12-28

The [decisions above](#decisions) carry the rulings verbatim. In particular:
“Seat the exact verified projection, preserving its tick and residents.”
“Hosting alone grants nothing; other seats retain their permitted character
and lineage tools.” “Skip known air. Mark unknown terrain missing, fall back
to charted terrain for display, and refuse exact picks through unknown ground.”
Do not change the saved rules to turn a feature on. Keep the encounter utility
and the shared editor. The [phase gates](#phases) still apply in full.

**Reading, not ruled.** These decisions are outstanding:

- **Fight scale.** A five-foot square is 1,524 one-millimetre cells, bigger
  than many authored sites. Separate an adjustable tactical scale from
  physical units, require a GM calibration, or change new-world units?
  Projection entry currently passes the table constant, not a calibration.
- **Changed founding.** A regenerated population invalidates individual
  references. Keep a named fork with fresh seats, sheets and discoveries
  or require explicit reassignment? The original table must survive either
  way. A changed projection cannot yet replace the open table.
- **Table capabilities.** Add materials and notes before projection to both
  starter paths, or only to editor starts? Do not retrofit existing saves.
- **Clock.** Share the table vote from all modes, or allow a separately
  consented live clock? The module Step intents are excluded at the table
  while this is open. Check the loop continuation after a table time vote,
  not just after switching views.

**Open integration.** Reconcile the committed motor circuit with the table
scene, hybrid bodies and Mesocosm section before judging foot placement.
Check the composition work against the shared priority condition. Finish
the awake-site index and measure W5 against its unchanged budgets. The local
seat panels still need the full priorities, conditions, pinned expeditions,
paper doll, techniques and guest transport. Test a projected campaign through
editing, play, voting, save, reload and guest disclosure. Verify the visuals
and texture counters against W2, W3 and W6. Recheck case numbers against main
before integration; keep pins and the local evidence boundary.

## Findings

- **2026-12-28 · Pending rounds.** Reading an unrelated section can
  materialize a deferred loop seal. In [Runtime::refresh](../mesocosm/crates/mesocosm-runtime/src/runtime.rs)
  compare the local candidate in the same representation before deciding to
  retry. Comparing the empty digest to the saved one consumed a queued
  future input. Validate the incoming bytes independently and keep the
  native revision check: a real same-tick fork still invalidates the worker.

- **2026-12-28 · Native window checks.** The default table build needs
  both module endpoint features explicitly. An all-features build masked
  their absence. A played projection already has a subject; using an empty
  subject for table setup fails the ordinary access check. Resolve the same
  subject used on restore. The seeded [editor scenario](../testing/table/a-projected-world.scenario)
  exercises entry and returning from World tools. The [settled-place
  scenario](../testing/table/a-settled-place.scenario) now checks who walked,
  because the existing Ada Wren can satisfy a partial label match.
- **2026-12-28 · Visual acceptance still open.** The fixed-light capture
  shows a sharp change at the edge of the terrain window. Stair bands
  remain visible and the hillside hides too much of the followed body
  to read its head and gait. The allocation result does not close those
  gates. See the [run notes](archive_docs/receipts/2026-12-28_final_shape_plan_receipts.md).

- **2026-12-28 · Seat and terrain boundaries.** [Seat modes](../crates/isocosm-genet/src/seat_modes.rs)
  use passive windows: reading a panel must not itself append attention or
  advance time. The [chart](../crates/isocosm-native/src/map/chart.rs) samples
  the baseline of disclosed regions. It carries neither neighbouring stores
  nor the precise surfaces used by picking. GPU page limits do not bound
  CPU-only queries.


- **2026-12-28 · W5, time votes.** The old mutable admission path in
  [family/journal.rs](../crates/isonetry/src/family/journal.rs) advanced the
  world twice. Checkpoint restore was separate. In [schedule](../shared/cosmograph/src/schedule/mod.rs),
  consecutive idle processes were refreshing attention and due timers even
  though the minute and state were unchanged. Refresh on arrival or after
  running a process. Reuse the refreshed roots for settlement; a protected
  singleton does not need a body copy to keep its identity.


- **2026-12-28, integration review:** six files under the retired launcher
  changed on main. They own home selection, watch-only entry, a deployment
  independent of camera focus and regression tests. Preserve them along
  with projection comparison and authored body maps. The old identity audit
  assumed separate workspace roots and seeded reachability with every package.
  The package script still consumes two binaries.

- **2026-12-28 · Plan-vs-code consolidation audit.**
  1. *Rendering:* `PageTracer` and `FarFacePass` were layered over two `8 MiB` dense `modulus::BrickMap`s; `page_tracer/upload.rs` re-allocated and re-classified the entire `modulus::pages::Directory` on the UI thread on single-slot changes, `query_terrain.rs` deep-cloned `8–9 MB` `BrickMap`s on edits/pans, `SectionProducer::stage_candidate` (`staging.rs:68`), `SceneProducer::render_scene_staged` (`producer/staging.rs:40`), and `table_map::Pass::draw` (`table_map/scene.rs:390`) allocated new fullscreen `wgpu::Texture`s on every draw (`42` textures in `42` draws), Mesocosm Play set `volume.chart = None` (disabling `HorizonResidency`), and `shadow_lit`'s `0.01` normal offset self-intersected carved `4x4x4` sub-voxels alongside `Grade::retro(3)`'s tread/riser quantizer flip.
  2. *Bodies & readability:* Six body pipelines coexisted while `WorldTraits::forms` was empty in all founded worlds, `repertoire/lower.rs::boxed()` stripped all 8 named `FORM_GRAMMAR_V2` anatomical shapes, `bodied/catalogue.rs` emitted horizontal flush `[4,1,1]` T-bars at `1:1` sim-cell voxelization (`4x4x4` voxels), `function_marks` overwrote 72% of Mesocosm creature surfaces with diagnostic stripes, `skinned.wgsl` dropped `pattern_seed`/countershading/AO, `HostBodies` dropped `Pose.feet`, and VTT `W10` wildlife drew as 2D HTML `<div>` scanlines.
  3. *Locomotion:* Nine movement systems coexisted; `Simulation::check_handback` (`spatial/handback.rs:43-105`) already validates speed bounds and balanced `Pose { at, yaw, feet }` stands without requiring a 1-foot serial `Stride` witness, while `mesocosm-genet/src/app/foreground.rs:38` discarded sub-cell `.fraction` and `eponym-motion/src/solver.rs` rebuilt 441 terrain cubes every `1/60 s` with empty `Handback` feet.
  4. *Simulation & storage:* Shipyard (`case 1463`) and `isometer-fields` had zero `cosmograph` callers; 1 followed site triggered 6 whole-world `state.population.groups` linear scans on all 1,440 ticks/day (`30x–70x` slowdown); `Continuation::seal` JSON-serialized and SHA-256 hashed the full command log and `spatial::Game` 7–8 times/step (`383 ms/call`); `FamilyJournal::before_publish` double-simulated every VTT commit and hashed `State` 5 times; `site_geometry::Key::of` JSON-hashed all sites/edits/hunks globally; and `Session::load` replayed 100% of history from `Genesis` (`5,798 s` on 1 month of `W10` downtime).
  5. *Workspaces & UI:* 14 Cargo workspaces, 21 binaries, and 5 founding paths remained; `mesocosm-genet` bundled a cream light-mode bench and dark-green play host that launched each other via `Command::new(current_exe()).spawn()` over JSON folders plus `1,262` lines of Vello `chrome.rs`; and `isocosm-views` bypassed `shared/isomere` while layering `.vtt-*` floating raw card drawers, raw JSON inputs, and a duplicate `encounter.rs` 3D board over `table_map`.

## Progress

- **2026-12-28:** Recorded `D1`–`D8` (cases `1489`–`1496`), consolidated `doctrine.md` (`Schema 9`, `Processes 6`, `Processes 7`, `Bodies 2`, `Bodies 4`, `Bodies 16`, `Record 5`, `World 8`, `Presentation 1`, `Stack 8`, `Stack 9`, `Stack 10`, `Stack 12`, `Host 1`, `Host 2`, `Host 5`, `Eponym 2`, `VTT 1`, bringing all statements within the 18-line budget), and opened execution across `W1`–`W6` (`22e2e6eb`).
- **2026-12-28 (W1 checkpoint):** def4e92c joined 36 workspace members. The standalone entity-store benchmark is excluded. Direct requirements converged; transitive glam, pollster and sha2 versions still coexist. The initial deletion also removed the founding editor and dropped a packaged utility. W1 reopened for these regressions and the scoped source audit.

- **2026-12-28 · W5, VTT time.** Routed table time through recorded host
  operations and reused work across idle processes at the same minute.
  Accepted votes publish once. Full replicas can check a signed result and
  replay independently (D17–D20); seat-only disclosure is unchanged. The
  month agrees with the pre-change world. The awake-site index, geometry
  revisions and Mesocosm handoff targets remain open. See the
  [timing breakdown](archive_docs/receipts/2026-12-28_final_shape_plan_receipts.md).

- **2026-12-28 · Integration branch, W1–W3.** Repaired the workspace source
  audit, paired packaging and four-page editor. Seated projections retain
  their saved tick. Added shared sparse terrain queries, reusable draw targets,
  chart previews, grown body forms and exterior-only 3D wildlife.
- **2026-12-28 · Integration branch, W4–W5.** Added minute routes at Places
  grain and site-local geometry revisions. Private loop candidates defer
  seals to observed boundaries. The full motor and performance gates remain open.
- **2026-12-28 · Integration branch, W6.** Moved campaign pages, sheet forms
  and fight targeting onto the map. Local Lineage and Character panels
  read the seated world. See [handoff](#handoff-2026-12-28) for outstanding work.
