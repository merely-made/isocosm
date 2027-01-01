# design_docs Index

Rust policy (2026-10-13, toolchain moved to 1.99.1 on 2026-10-17): working toolchain 1.99.1 and shared MSRV 1.97.1, qualified separately. Canonical policy: `mere/design_docs/2026-08-12_family_composition_thesis_brief.md`, section "Shared Rust toolchain and minimum version".

The repository's entry index, and the VTT's documents. Per DOC_POLICY §6 this
file is the canonical index for this directory, updated in the same session
as any doc change. Each row is a link, what the doc is for and a dated status
(wing design record, ruling 612); the docs hold the rest.

Isocosm is the VTT over Cosmograph. Mesocosm and Eponym can coexist across
campaign seats (1253, 1267, 1268 and 1285). The rhythm game, working title
Mordial, is a peer module in the design (1396).

## Games wing entry points

- [vision.md](vision.md): what the whole project is, a playable natural history of an imaginary world. Read before choosing or designing work; it outranks the case record there. Adopted 2026-12-24.
- [Cosmograph as a story generator](2026-12-31_cosmograph_architecture_plan.md): how processes change what can happen next and leave evidence for histories across games. Architecture proposal, 2026-12-31. [Current boundaries](2026-12-31_cosmograph_architecture_plan.md#findings) and [whole-world acceptance](2026-12-31_cosmograph_architecture_plan.md#whole-world-acceptance).
- [doctrine.md](doctrine.md): the wing's doctrine, what it holds and why, by area, over the cases as evidence (DOC_POLICY, "Decisions and doctrine"). Every area reviewed 2026-10-22; cases 1439 to 1451 cover reshaping, rooms, settlement origins, landmark scale, quests, agreements and [settlement and shell growth](doctrine.md#world-12-settlements-and-shells-grow-together) (2026-12-24). 2026-12-25: [traditions across crafts](doctrine.md#schema-13-traditions-across-crafts) (1452 to 1457, 1460 to 1462).
- [Mesocosm index](../mesocosm/design_docs/DOC_README.md): Mesocosm's index. The wing's shared documents are here, in this directory (since 2026-10-21).
- [Eponym index](../eponym/design_docs/DOC_README.md): Eponym's index.
- [2026-07-30_games_wing_founding.md](2026-07-30_games_wing_founding.md): the wing founding record: vessels, pipeline laws, shared vocabulary.
- [2026-09-18_wing_design_plan.md](2026-09-18_wing_design_plan.md): the wing design record: every case (§0) and the current architecture; its sections 1 to 11 are archived, the W0 to W5 phases now the founding record's §9.
- [2026-10-28_sim_plan.md](../mesocosm/design_docs/2026-10-28_sim_plan.md): Cosmograph. S9 distinguishes regional inputs, established ranges and [local support at founding](../mesocosm/design_docs/2026-10-28_sim_plan.md#local-support-at-founding) from subsequent renewal (2026-12-22). 2026-12-24: [Room uses](../mesocosm/design_docs/2026-10-28_sim_plan.md#rooms-and-facilities) and founding facts (1440, 1441); [proposed settlement layouts and manufactured form](../mesocosm/design_docs/2026-10-28_sim_plan.md#settlement-and-manufactured-form).
- [2026-10-28_functional_generation_plan.md](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md): 2026-12-24: [F6 shell growth](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#building-shell-growth) and [S5 recursive settlement growth](../mesocosm/design_docs/2026-10-28_sim_plan.md#recursive-settlement-growth) under cases 1446 to 1451. Proposed [architectural traits](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#architectural-traits) and [regional traditions](../mesocosm/design_docs/2026-10-28_sim_plan.md#regional-building-traditions). 2026-12-25: [patterns and craft bindings](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#translating-a-tradition-across-crafts) and [history as a source](../mesocosm/design_docs/2026-10-28_sim_plan.md#history-repeated-with-a-twist) (1452 to 1457, 1460 to 1462).

## Working principles for AI assistants

- Read `../CLAUDE.md` first for repo role, terminology, and don'ts.
- Verify claims against the codebase, not doc-to-doc consistency.
- `responsa` reads the Git index: stage the intended record changes before
  regenerating, checking or looking up a new decision.
- Plans carry done-conditions, not time estimates.
- `PROJECT_DESCRIPTION.md` is maintainer-owned; surface contradictions,
  do not edit unasked.
- The substrate/system split is load-bearing: geometry and turns in the
  substrate, rules in system plugins. Keep it that way in every doc.
- Trace desktop work through the active `FamilyTable` / `VttEndpoint` route.
  The retained legacy `GameSnapshot` handlers are not the shipping campaign
  authority. Edition facts travel in the world's opaque product sections.

## Active docs

| Doc | For | Status |
| --- | --- | --- |
| [Common authoring](2026-12-29_pack_authoring_protocol_plan.md) | Shared request and outcome at the pack author boundary. | 2026-12-29: landed for edits, undo and structured changes. Draft validation, history and save stay with the pack owner. |
| [2026-12-28_composition_and_behavior_plan.md](2026-12-28_composition_and_behavior_plan.md) | Shared definitions for world generation, motor circuits grown with anatomy, acquired and inherited policies, and behavior across scales. | 2026-12-28: design and acceptance criteria, including [how members specialize](2026-12-28_composition_and_behavior_plan.md#l5-learning-a-role) as needs and company change, and [how a group keeps a practice](2026-12-28_composition_and_behavior_plan.md#l6-how-a-group-keeps-a-practice) through turnover (1523 to 1526). Findings distinguish existing code from proposed work. |
| [2026-12-28_final_shape_plan.md](2026-12-28_final_shape_plan.md) | Unifying the root Cargo workspace, `isocosm-genet` seat modes, resumable `.cosm` snapshots, awake-site Shipyard cast, 60 Hz motor-circuit locomotion, readable micro-voxel creatures and direct classed-page horizon rendering (cases 1489–1496). | 2026-12-28: D1 to D20 ruled. W5 adds v8 restore, shared history links, single-pass votes and signed results for long advances (1533–1544). W1 to W6 remain in progress, including W4 controllers and W5 performance targets. |
| [2026-12-24_tabletop_application_plan.md](2026-12-24_tabletop_application_plan.md) | Isocosm as a complete voxel tabletop friends share (1433): starting a campaign, building, characters and rules, play on the map, story, friends and files. | 2026-12-28: A1 to A7 are joined in the desktop application. A1 adds an opt-in living world with separate wildlife time. [A2: preserve hand edits when reshaping generated work (1439)](2026-12-24_tabletop_application_plan.md#generated-pieces-and-places). [Proposed street and shell graph](2026-12-24_tabletop_application_plan.md#arranging-shells). Layout uses the common composition language. |
| [2026-12-24_tabletop_cleanup_plan.md](2026-12-24_tabletop_cleanup_plan.md) | One consistent tabletop: exchange files other programs can read, earlier migrations' code removed, one vocabulary, one map (1437) and one save extension (1438). | 2026-12-25: landed, K1 to K7; what it leaves is under its Findings. |
| [2026-12-25_own_devices_plan.md](2026-12-25_own_devices_plan.md) | A campaign followed between a person's own devices through the shared `worlds` domain. | 2026-12-25: built; not yet tried on two computers. |
| [2026-12-28_creature_world_brief.md](2026-12-28_creature_world_brief.md) | The lineage, the expedition and what survives them. Whole-game inventory, system boundaries, costs and links to W1–W10. | 2026-12-28: design brief. Includes delegated priorities, roles and how a memory can be lost. |
| [2026-12-28_falling_debris_plan.md](2026-12-28_falling_debris_plan.md) | Creatures stand in the physics world loose pieces fall through: pieces with real weight, hits reported by Conatus and admitted by the sim, wounds, who gives way, and damage by edition at the table. | 2026-12-28: plan, approved to build. Follows `bodies` BO13 and BO14. Nothing built. |
| [2026-12-26_living_world_plan.md](2026-12-26_living_world_plan.md) | Shared founding, daily populations, real lifespans, passage of time, map detail, the optional living campaign and learned movement. | 2026-12-28: W4 with return, 27/28 occupied, 16 retained half their members and 21 half their year-one lines. D10 makes these measurements. W10 checks the exact campaign and freezes wildlife on a GM pause. W7 enabled for played starters and Mordial (D13). D14–D22 separate lineage entry, deployment, travel advice and known residents without stands. D23–D24 publish progress in adjustable stretches. All 24 starters deployed. W9 missed the day timing reading. |
| [2026-12-24_daily_settlement_plan.md](2026-12-24_daily_settlement_plan.md) | Places nobody follows settle on the world's own cohorts and stocks, by the hour round a followed site and by the day elsewhere; the followed site keeps the minute scheduler. The day step, the tiers, three-word addresses, the group cap and real-time rates for composed worlds. | 2026-12-31: on for new starters. Hosted stock return passed paired checks under living-world W3. S5 distinguishes identical execution from qualification across models (1494, 1508). [Plant layout through the day](2026-12-24_daily_settlement_plan.md#open) remains open. |
| [Our games and the sim, next to games like them](<Our games and the sim, next to games like them.md>) | How comparable games store lives nobody is watching, what our sim costs, and what to change. | 2026-12-23: review; its proposed ruling changes wait for Mark. |
| [2026-12-20_isometer_landscape_plan.md](2026-12-20_isometer_landscape_plan.md) | Playable voxel worlds, sparse generation, active matter, persistence and the shared landscape renderer. Compares Bonsai and Svet by what to replace. | 2026-12-27: D16 to D18 (cases 1466 to 1468) rule seeded sub-cell visual micro-voxels over physical base cells, cost-gated far faces bounding a hierarchical classed-brick near raymarch, optical water, physical sky, unified ground/body voxel AO, voxel-silhouette shadows, and articulated `FORM_GRAMMAR_V2` bodies with seeded pattern streams across Isocosm and Mesocosm. Earlier: D1–D15 (scale, joint reservation, landforms, water, worn paths, suggested looks). |
| [2026-12-14_cosmograph_simplification_plan.md](2026-12-14_cosmograph_simplification_plan.md) | Population behavior, identity, forgetting and removal of unnecessary simulation detail. | 2026-12-22: [One world at several resolutions](2026-12-14_cosmograph_simplification_plan.md#one-world-at-several-resolutions) specifies shared facts and process-specific access. [D19](2026-12-14_cosmograph_simplification_plan.md#crowding-and-breeding) covers reproduction. [D20–D21](2026-12-14_cosmograph_simplification_plan.md#founding-and-the-world-clock) settle founding and clock pacing. 2026-12-28: Distinguish choice comparisons from ecological qualification. |
| [2026-12-13_everyday_life_plan.md](2026-12-13_everyday_life_plan.md) | From acts to ambitions, observer readings and language roots, shared with Soothsayer. | 2026-12-24: [From a purpose to a request](2026-12-13_everyday_life_plan.md#from-a-purpose-to-a-request) and [what counts as performance](2026-12-13_everyday_life_plan.md#what-counts-as-performance); cases 1343–1352, 1443–1445. 2026-12-28: valuing a custom and training successors (1524, 1525); [collective founding, office, law and disputed succession](2026-12-13_everyday_life_plan.md#how-a-group-acquires-authority) (D13–16). |
| [2026-12-13_biological_continuity_plan.md](2026-12-13_biological_continuity_plan.md) | Descent, local nutrition, cultural credit, rhythm, branch specialization and funding growth and repair. | 2026-12-20: B1 and B4 distinguish mixed descent and shared timing (1404–1405). 1338–1342 implemented; [B5–B6 dispatch](2026-12-13_biological_continuity_plan.md#implementation-plan-and-agent-briefs) under way for 1353–1365 and 1372–1387; I0 and row 1 (descent evidence, scoped practice and shared transport) are in. 2026-12-28: B3 and P1 extend scoped credit to learned movement. B3 distinguishes social learning from absorption. |
| [2026-07-30_games_wing_founding.md](2026-07-30_games_wing_founding.md) | The wing's founding record: the vessels and their care granularities, the pipeline laws, the shared vocabulary, the game tastes. | Founding record, 2026-07-30; wing-level, cited by every product. |
| [2026-09-18_wing_design_plan.md](2026-09-18_wing_design_plan.md) | The wing as a simulator: its cases (§0), read through the doctrine. | 2026-12-27: cases 1466 to 1468 cover seeded sub-cell micro-voxels over base cells, cost-gated far faces bounding hierarchical classed-brick ray-marching, optical water, physical sky, unified voxel AO, and articulated `FORM_GRAMMAR_V2` bodies across Isocosm and Mesocosm. Earlier: 1439 to 1465 (editable designs, shells, collective aesthetics, shipyard, appearance suggestions, event-driven wounds). |
| [case_register.md](case_register.md) | Every live case in one line, by area, with up to three design docs that cite it. Generated by the decisions tool (eidetic's `responsa`, installed by tag) from the record's fields lines; never edited by hand. | 2026-11-06: regenerated with case 1162 (uniform bricks owed to nisus). |
| [DOC_POLICY.md](DOC_POLICY.md) | Documentation governance for all three products. | The one copy since 2026-10-06 (ruling 615); 2026-10-28: plans hold no receipts (§8). |
| [PROJECT_DESCRIPTION.md](PROJECT_DESCRIPTION.md) | What Isocosm is. | Maintainer-owned; Mark's text of 2026-12-25. |
| [2026-11-02_vtt_overlay_plan.md](2026-11-02_vtt_overlay_plan.md) | The VTT over the sim (W5): V2 the campaign over a drawn world, V3 the table over the sim, V4 the played loop; rulesets, their edition procedures (F10 to F12) and the battlemap's reading of fields. | 2026-12-20: RS2: edition coverage. V2.5–V2.6: selecting and sharing routes, scheduling and cancelling initiative events. |
| [2026-10-28_campaign_retirement_plan.md](2026-10-28_campaign_retirement_plan.md) | Retiring `isocosm-campaign` into its owning homes, then publishing. | 2026-10-28: cut; R0 and R1 done; R2a, R2b, R3 (at `vtt-overlay` V2) and R4 open; where the pack manifest lands is a question. |
| [2026-10-28_content_packs_plan.md](2026-10-28_content_packs_plan.md) | Packs as the unit content ships in: declared terms, authoring, distribution, tilesets, licenses of shippable rulesets. | 2026-12-02: CP6 covers the 55 selectable Ars publications, source references, optional rules and amendments, stable physical library copies and seat disclosure (cases 1281–1284). Catalog mechanics, body/site generation and physical-device rejoin remain open. `pack-author`, manifest `license` and `credit` landed; edition installation through the UI and pack distribution remain open. |
| [2026-10-28_board_on_isometer_plan.md](2026-10-28_board_on_isometer_plan.md) | The VTT's board on isometer: hybrid far-token tier, smallest display and headed acceptance after `table_map` became the one map (1437). | 2026-12-27: reconciled with `tabletop_cleanup` K6 (1437), which retired the DOM board and `ISOCOSM_SCENE_BOARD` in favour of `table_map`. BD6 (`hybrid` R0/R1, 1161), BD9 and BD10 remain open. |
| [2026-10-28_session_network_plan.md](2026-10-28_session_network_plan.md) | One session layer for every product: H7 (`isonetry` remade), K0 to K2 and collaborative authority. | 2026-12-20: H7e: debit preview and admission no longer copy history. Incremental recovery remains open. |
| [2026-11-12_sim_host_brief.md](2026-11-12_sim_host_brief.md) | One host for the three games (Mark's game-system idea): what exists, what cases 381 and 442 to 445 already rule, four levels of linking data across games, four options and nine questions. | 2026-11-12: brief for Mark to rule on; no code; questions open. |
| [2026-11-14_creature_baseline_brief.md](2026-11-14_creature_baseline_brief.md) | A baseline of authored creatures the three games seed from (Mark's 2026-11-13 idea, with the VTT as the commitment): what exists (334 SRD monsters in a pack, the parts catalog, five measured ecology rules), what World 5, World 10 and cases 1128 to 1131 already rule, a creature sheet over the catalog, how the sim stays the three games' while the VTT releases first (the overlay contract, case 154, and four proposed constraints), and five questions. | 2026-11-14: brief; Mark answered the same day (VTT first to release, foundation for all three; the sort by what a table sees withdrawn); case 1276 settles the founding bestiary and descendant stats. |
| [2026-11-02_denizen_plan.md](2026-11-02_denizen_plan.md) | Cases 1128-1131: denizen body plans and a creator, shared looks in Eponym, orders and direct control, a shared perspective camera. | 2026-11-03: P1 supplies the camera seam for L10's accepted hybrid (1161), without waiting for that integration. P1-P8 open, Q1-Q10 answered; P6 carries case 1134's pieces still to rule. 2026-12-03: P6 admits designed lineages during play and preserves chargen kin elsewhere (1294). |
| [2026-07-07_optional_intelligence_vision.md](2026-07-07_optional_intelligence_vision.md) | Optional intelligence: a vision record. | Parked. |
| [2026-11-15_body_geometry_brief.md](2026-11-15_body_geometry_brief.md) | What a body is geometrically, for bodies and terrain: what reads the box lattice today, seven alternatives including nested micro-voxels, what the stack offers, and nine forks for Mark (lineage rounds D41). | 2026-11-16: the recorded answers retain native boxes and per-part hashes. The nested display path remains open. |
| [2026-12-20_mordial_plan.md](2026-12-20_mordial_plan.md) | Rhythm, layered territory, conditional imitation, epoch conversion, the founder record and a lineage's movement rule. | 2026-12-28: D6–D7 and §F share a movement rule with the population solver. Enabled at rhythm founding (1488); identification and offer prices open. D1–D5 cover population, module placement and pulse resolution. §E distinguishes the optional founder from possible site-based origins. The name remains open. F separates route ranking from deciding to leave. |
| [2026-11-15_mordial_brief.md](2026-11-15_mordial_brief.md) | A rhythm game of territory at microbial scale, as a source of founders for Mesocosm: Mark's pitch, his answers so far, proposals and open questions. | 2026-12-20: Historical source for the rhythm module. Case 1396 supersedes separate product placement. |
| [2026-11-28_one_product_brief.md](2026-11-28_one_product_brief.md) | Mesocosm and Eponym as modules of the VTT (Mark's 2026-11-28 direction): what a session would be (real-time exploration, turn-based combat, people and creatures who form a view of you), what each product brings and what is shelved, what the doctrine already rules, what is built, and five questions. | 2026-12-02: the five November questions are answered by 1254, 1267, 1268, 1270 and 1271. |
| [2026-12-06_destructible_volumes_brief.md](2026-12-06_destructible_volumes_brief.md) | Hunks, Teardown-style loose voxel volumes over the world grid (Mark's 2026-12-06 question): what the code holds, hunks with integer placements, footprints and the occupancy view, the site store, splitting, bodies, physics, the march in isometer's shared body pass, the destructible board (fixed lattice, effects that edit, sections, conjured matter, fire and fluids, consequences for residents) and the table side (hands, grants, GM tools). | 2026-12-06: cases 1305 to 1309 rule the renderer, orientation, living parts, the lattice and the names; reviewed against the stack the same day, cases 1310 to 1313 (rest on the grid, stored conditions, deviation bricks in nisus, kiss3d retired). 2026-12-07: cases 1314 to 1317 (the names, the `Stored` class, lifted water as a held level, peers simulate between admissions); no design fork is open, §16 holds provisional defaults, §17 what Seiche owes. |
| [2026-12-25_keeping_and_entity_storage_brief.md](2026-12-25_keeping_and_entity_storage_brief.md) | What the sim keeps and where its entities are stored (Mark's 2026-12-25 objections): four kinds of state, the transitions between them, what is built, what D42 governs, and the benchmark that chooses the store for realized individuals. | 2026-12-26: the benchmark was played (§7.2). hecs and edict fail the run-time kinds requirement and flecs the web build; shipyard and a store written here are the fastest at 10,000 on both packs and at 100,000 on the pack with many sets of kinds; Mark chose shipyard (case 1463). Timings at 1,000,000 were taken on a busy machine and not replayed. |
| [2026-12-07_hunks_plan.md](2026-12-07_hunks_plan.md) | Implementation plan for the destructible volumes brief: Seiche's five seams, then phases H1 to H19 (types, edits by content, the site store, the occupancy view, splitting and islands, books and deeds, physics and admission, severed parts, the march, lights and occlusion, the skinned pass, kiss3d's removal, the lattice, world effects, fire and fluids, the table side, peers, settings, table advances), each with done-conditions. | 2026-12-20: H21–H22: face-connected batches and motion regions independent of the spectator. |
| [2026-11-28_one_product_plan.md](2026-11-28_one_product_plan.md) | Carrying case 1253 through the records, build and hosts (one workspace, one host), then the table's play: real-time exploration, initiative reading the voxel ground as the grid, the ecology on the map, people who form a view of you, worldsets made and drawn, and live board poses. | 2026-12-21: P5 and P7 separate source books, ordinary life and established ranges (1423–1425). P9: single decision paths for 1409–1412, links to runtime work and outstanding gates. |

## Archive

Each archived file carries its own note saying why it moved. Retired plans go
to `archive_docs/<YYYY-MM-DD>/`.

- [`receipts/`](archive_docs/receipts/): one receipt file per plan (DOC_POLICY §8, 2026-10-30): the VTT plan's, with F10 to F12's from `functional_generation`, and private pack authoring's, which replaces the old `design_docs/receipts/` folder.
- [`2026-11-06/`](archive_docs/2026-11-06/): two plans landed on 2026-11-05 and 2026-11-06 and archived whole: uniform bricks (brick-wise growth, one-material bricks kept and encoded as one byte; its Deferred items carried to the board plan's BD7, its nisus obligation to the place-graph plan's SP6) and isometer's failing tests (one shared GPU test device ends the parallel stall; three stale tests fixed).
- [`2026-11-02/`](archive_docs/2026-11-02/): the VTT overlay plan of 2026-10-28, archived whole when it was cut into `2026-11-02_vtt_overlay_plan.md` (its Findings and Progress had outgrown its open work); it carries an end note naming its successor, which cites it by line.
- [`2026-11-02/2026-11-01_living_worlds_research.md`](archive_docs/2026-11-02/2026-11-01_living_worlds_research.md): the survey of openly licensed living-world and non-neural sensing sources (case 1071's brief); its six questions are ruled by case 1079, and its follow-through is `LW1`, `LW2` in the sim plan and `BO19` to `BO21` in the bodies plan (Mesocosm).
- [`2026-10-28/`](archive_docs/2026-10-28/): every active VTT plan, the environmental surfaces note and the extracted receipts ledger, archived whole when the plans were cut into a new, interconsistent set from their open, deferred and follow-on items (2026-10-28). Each carries an end note naming its successor; the successors cite them by line.
- [`2026-10-18/`](archive_docs/2026-10-18/): what left five docs in the 2026-10-18 cleanup, held verbatim when the old numbered rulings became cases: the stacked status banners and old progress entries of the VTT overlay, board on isometer, campaign retirement and Stickleback migration plans, and of the root index (`DOC_README_retired.md`).
- [`2026-10-22/2026-10-20_decision_links_plan.md`](archive_docs/2026-10-22/2026-10-20_decision_links_plan.md): a doctrine that refines itself, L1 to L6 landed and every repository on core v2, 2026-10-23; the rule is core §11, and its open points are in the sim execution plan, core §11 rule 5 and eidetic's responsa plan.
- [`2026-10-22/2026-09-18_wing_design_plan_sections.md`](archive_docs/2026-10-22/2026-09-18_wing_design_plan_sections.md): the design record's §1 to §11, once the doctrine had taken their rules and their accepted dockets became cases 985 to 1012 (L4).
- [`2026-10-10/2026-08-08_protocol_hardening_plan.md`](archive_docs/2026-10-10/2026-08-08_protocol_hardening_plan.md): versioned intents and travel as `Resolved`, H0 and H1 landed; folded into the VTT overlay plan's V2 (801).
- [`2026-10-10/2026-08-02_overmap_presentation_plan.md`](archive_docs/2026-10-10/2026-08-02_overmap_presentation_plan.md): the overmap as a far view; folded into the VTT overlay plan's V2, its drawing into L10 (801).
- [`2026-10-10/2026-10-09_mere_bdc89a05_repin_plan.md`](archive_docs/2026-10-10/2026-10-09_mere_bdc89a05_repin_plan.md): the repin onto mere `006d1c9b` (written `bdc89a05` in the file name, a hash not on mere's main), landed 2026-10-09; done (ruling 793).
- [`2026-10-10/2026-10-08_mere_329d60d0_repin_plan.md`](archive_docs/2026-10-10/2026-10-08_mere_329d60d0_repin_plan.md): the repin onto mere `9169fbf6` (written `329d60d0` in the file name, a hash not on mere's main), landed 2026-10-08; done (ruling 793).
- [`2026-10-10/2026-10-07_shared_build_dir_plan.md`](archive_docs/2026-10-10/2026-10-07_shared_build_dir_plan.md): one build directory for the workspaces, landed 2026-10-08; done (ruling 793).
- [`2026-10-10/2026-10-06_stable_repin_plan.md`](archive_docs/2026-10-10/2026-10-06_stable_repin_plan.md): the repin onto stable Burn, landed 2026-10-07; done (ruling 793).
- [`2026-10-10/2026-10-06_docs_dedup_plan.md`](archive_docs/2026-10-10/2026-10-06_docs_dedup_plan.md): the repo-wide docs dedup, done 2026-10-06 (ruling 793).
- [`2026-10-10/2026-09-09_games_wing_consolidation_plan.md`](archive_docs/2026-10-10/2026-09-09_games_wing_consolidation_plan.md): how the three products came into one repository, published 2026-09-09; done (ruling 793).
- [`2026-10-10/2026-09-05_watchtower_plan.md`](archive_docs/2026-10-10/2026-09-05_watchtower_plan.md): the first connected campaign, W1 to W13 verified; done (ruling 793), its follow-ons in the VTT overlay plan's §7.
- [`2026-10-10/2026-09-03_side_panel_diet_plan.md`](archive_docs/2026-10-10/2026-09-03_side_panel_diet_plan.md): the side panel's diet, all 187 rows passing; done (ruling 793), its smallest-display target in the VTT overlay plan's §7.
- [`2026-10-10/2026-09-02_genet_host_migration_plan.md`](archive_docs/2026-10-10/2026-09-02_genet_host_migration_plan.md): the desktop host onto the shared genet host, landed 2026-09-03; done (ruling 793), its Z5 design-height note in the VTT overlay plan's §7.
- [`2026-10-06/2026-08-09_cleromancy_generator_selection.md`](archive_docs/2026-10-06/2026-08-09_cleromancy_generator_selection.md): superseded when Cleromancy left the VTT (ruling 600).
- [`2026-09-18/2026-08-23_runtime_profile_plan.md`](archive_docs/2026-09-18/2026-08-23_runtime_profile_plan.md): retired by W1 (ruling 31); `isometry-runtime` itself retired by ruling 299.
- [`2026-09-04/2026-07-20_perf_and_cambification_plan.md`](archive_docs/2026-09-04/2026-07-20_perf_and_cambification_plan.md): retired with every done-condition met.
- [`2026-08-08/2026-07-05_isometry_bootstrap_plan.md`](archive_docs/2026-08-08/2026-07-05_isometry_bootstrap_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-07_board_to_text_narration_plan.md`](archive_docs/2026-08-08/2026-07-07_board_to_text_narration_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-07_next_horizons_landscape.md`](archive_docs/2026-08-08/2026-07-07_next_horizons_landscape.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-07_viewport_windowing_and_chrome_plan.md`](archive_docs/2026-08-08/2026-07-07_viewport_windowing_and_chrome_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-08_campaign_packs_plan.md`](archive_docs/2026-08-08/2026-07-08_campaign_packs_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-09_worldbuilding_generation_plan.md`](archive_docs/2026-08-08/2026-07-09_worldbuilding_generation_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-14_adjudication_and_representation_plan.md`](archive_docs/2026-08-08/2026-07-14_adjudication_and_representation_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-14_gameplay_roadmap_plan.md`](archive_docs/2026-08-08/2026-07-14_gameplay_roadmap_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-17_tile_geometry_seam_plan.md`](archive_docs/2026-08-08/2026-07-17_tile_geometry_seam_plan.md): the audit pass; residues in the extracted-receipts ledger.
- [`2026-08-08/2026-07-18_exploration_mode_plan.md`](archive_docs/2026-08-08/2026-07-18_exploration_mode_plan.md): the audit pass; residues in the extracted-receipts ledger.

Foundation source adoption (2026-10-19): canonical promoted-family revisions and consumer source validation are recorded in `mere/design_docs/mere_docs/implementation_strategy/2026-10-28_family_promotion_plan.md`. Existing application and domain authority remain with their owning components.

Pool supplier intake (2026-10-21): the root workspace adopted Armillary
`864f107d44bf759111ad2ea3c9036b2cfbf03f4c` (first written here as `92d5b15c…`, a hash not on Armillary's main) and pins `7eebeeb4447c5dfa70b813e64dc5b492a6212d3d` since (`Cargo.toml`); the existing Mere cohort and nested
workspaces retain their independent pins. Source identities, session-bridge
qualification and remaining acceptance gates are recorded once in
`mere/support/family-promotion/pool-cohort-rollout-20261022.json`.

Registry receiving (2026-11-03): the nine Mere/Genet dependency
workspaces advance to Mere `47dce59ee`, the published storage and custody
cohort, and the Genet events release. Each workspace keeps its own source and
feature policy; direct Cargo checks omit the ignored tabletop-local overrides.
All nine locked all-feature/all-target checks pass. Five formerly ignored
workspace locks are tracked so the qualified sources survive a fresh checkout.
Isometer selects Conatus's `burn` feature with Burn 0.22.1; its headless
resident-ground gate passes on the RTX 4060 / Vulkan, with the current
allocation totals recorded in Mesocosm's engine ecology review.
Coordination and compact receipts:
`mere/design_docs/mere_docs/implementation_strategy/2026-10-28_workspace_hygiene_plan.md`.

Distillery receiving (2026-11-03): Mere's source cut `f673d313`, the renamed
compute supplier `6610858`, Eidetic `1014cf4` and Knot `a84ae72` are received
without the ignored tabletop Cargo redirects. All nine independently rooted
workspaces pass `--locked --all-features --all-targets`, with selected-source
identity audits and Genet retained at `ad362723`. These are native software
compile receipts; existing headed/game/device acceptance stays in its owner plans.
Canonical coordination and receipts:
`mere/design_docs/mere_docs/implementation_strategy/2026-10-31_distillery_extraction_plan.md`.

Engine split receiving (2026-11-07): the crates Mere's engine split moved out
of `mere.git` are taken from their new homes. The spatial runtime (`conatus`,
`modulus`, `nisus`, `tenant`, `numen`, `seiche`, `seiche-model`) comes from
Seiche `a6b8641` (Mere's engine-split D5, D6), `state-witness` and
`mere-framing` from Eidetic `71188bb` (D12), and `tinct` from Graphshell
`d80316db` (D19). Twelve manifest rows in seven manifests repoint, in the
`branch = "main"` form. Nine locks are relocked: each moves the moved crates,
its whole Eidetic and Graphshell source to those revisions, and `mere.git` to
Mere main `fb4de6d0`, since the old Mere pins still named the moved crates
through `mere.git`; every moved entry keeps its version, and the only
additions are `sceno-backdrops` (Graphshell) and, in `cosmograph-host`,
`seiche-model`. The ignored tabletop-local overlay still redirects `numen` and
`seiche` to Mere's deleted paths and was left alone. Canonical coordination:
`mere/design_docs/mere_docs/implementation_strategy/2026-11-07_engine_split_plan.md`.
