# One product: Isocosm and its game modules

**Status · 2026-12-21:** P5 and P7 distinguish a source catalogue from
its residents and their ranges (1423–1425). Mesocosm, Eponym and the rhythm game (working title
Mordial) are Isocosm modules. Cases 1395–1398 refine the P9 replacements.
The existing three Cargo workspaces describe today's tree, not a mandate
for a workspace per module. These are plans, not evidence of integration.

**Status:** 2026-12-02. Cases 1267, 1268 and 1285 settle campaign module selection,
the encounter clock, and creature and lineage seats. Cases 1269–1271 settle
changes to persistent rules, edition-led exploration and personal standing.
Cases 1276–1277 settle bestiary founding, drifted stats and split-party initiative.
Q-A through Q-C were answered on 2026-11-29. One workspace
and one player-facing host are the target. Integration is open.

**For:** carrying case 1253 through the records, the build and the hosts, and
then building the table's three kinds of play (case 1253: "interaction,
exploration, and combat") on the VTT, tactical turns as the base (1254).
Not here: the sim itself (`sim`), the board's drawing (`board-on-isometer`),
the session carrier (`session-network`), pack terms (`content-packs`). Each of
those keeps its own plan; this one names where it leans on them.

No name is coined (Naming 3). "Module", "exploration", "interaction" and
"combat" are Mark's words; "encounter" is the edition's.

## Constraints

- The edition resolves combat. Routine fights can run on their own and a
  table can hold for directed tactical turns. Published commit `640da215`
  refines the combat premise of 1254. Initiative spans the live session (1277).
- Out of a fight a player points to direct their character in real time
  (1254). A companion is asked, never commanded (Directing 1).
- The VTT's crates are MIT OR Apache-2.0; Mesocosm's, Eponym's and the shared
  crates are MPL-2.0. Code that moves between layers takes the destination's
  license, relicensed by its author (Licensing 3). So a module is folded in as
  a dependency, never by copying its files into an `isocosm-*` crate, unless
  Mark relicenses that code.
- `isocosm-core` stays pure: no `wgpu`, `iroh`, genet crates or file I/O.
- What ships written is what to generate, never a world's content (1256,
  World 11).
- No rollback netcode speculatively (session plan). The sim's authority is
  the tick; between ticks each peer walks its own body (the brief, §6).
- Every file stays under the 600-line ceiling as code moves.
- Done-conditions are draws, never fixtures (case 15).

The shared simulation and its record belong to Cosmograph. Seiche supplies
physical proposals and Firewheel is the intended audio backend (sim-host
D5 and D8). The module owns the meaning of an action. A sound that reveals
an accepted outcome follows the same disclosure as the corresponding view.

## Campaign, seat and clock

The campaign chooses its persistent module rules at founding (1285). The
save must distinguish those rules from a window's active view. Mesocosm
ecology can run while one player directs a character through Eponym and a GM
uses the board. A granted seat can instead nudge a creature or review its
lineage (1268). Existing knowledge, control and disclosure grants apply.

One clock orders accepted events (1267). An encounter determines elapsed
world time for everyone. Outside seats can keep acting during its rounds.
Lineage review can inspect or preview candidates at the current revision.
Committing an advance goes through the table's existing consent procedure,
including holds for disconnected players (VTT 2). Under 1293 a proposal may
set a maximum duration. Each seat may name stops it is entitled to notice.
The first qualifying tick stops all seats. Continuing takes a fresh proposal
and consent. Required choices still hold the clock.

A supported conversion can change persistent module rules at a checkpoint
in the same save (1269). `PackSet` pins edition content and `WorldSave`
carries unknown sections. The host still needs to identify each required
module revision, dispatch a converter for the selected change, and record
the old and new selections at the effective revision. It must account for
pending activity costs, agreements and other obligations owned by those
rules. Keep character and data transfers between worlds available as a
separate operation.

Done when a supported change survives reopening, replay to before the cut
reproduces the old hash, and replay across it reproduces the new one.
Attempt the change with an obligation the converter cannot carry and verify
that the saved world and its history stay at the original revision.

### Portable characters

Record the source and the point in its history from which the selected
character was exported. Case 1265 carries the sheet, learned responses
mapped by compatible need or action keys, and source-signed deed events
under the receiving campaign's admission policy. Cosmograph currently reads
a member's learned changes at a world tick (`directing/readings/learned.rs`);
the weights in that reading use local need indices.

Case 1286 requires the transfer to distinguish two versions with a common
past. A returning version carries its own subsequent learning. Importing it
must leave the other version's history and learned responses intact. This
also applies when the destination admits habits alone.

Done when the same character is exported and played on both sides of the
split, learning different responses to the same need. Import each version
in turn and verify the responses and source history of the selected life.
Try importing the visitor's new response directly into the continuing home
life as an update from its copy. Refuse that operation and verify on reopen
that both histories and their respective learning are preserved.

## Phases

### P0. The records say one product

Mostly doc work; the doctrine edits that change a statement's substance wait
on Mark's word, as always.

- Host 1 now distinguishes the one-host ruling from the three current hosts.
  P2 carries its implementation. Stack 10 and P1 carry the workspace ruling.
- The wing plans that live under `mesocosm/design_docs/` but are the wing's,
  not the ecology's, re-homed to the root `design_docs/` with their
  `DOC_README` rows: `sim_plan`, `sim_host_plan`, `sim_execution_plan`,
  `place_graph_engine_plan`, `orthographic_voxel_presentation_plan`,
  `bodies_plan`, `wing_organs_plan`, `wing_phenotype_contract_plan`,
  `functional_generation_plan`, `scene_composition_plan`. **(guess)** that
  each is wing-level; their titles and status lines say so, their bodies
  were not read.
- Retain the lineage rounds, boundary review and game spine as module play
  under a granted seat (1268). The Eponym overlay owns embodied play,
  peer agreements and succession. Its real-time strikes are an optional
  combat mod (1254). Each module plan keeps its open mechanics and tests.
- Mesocosm's and Eponym's `PROJECT_DESCRIPTION.md` and the VTT's are Mark's
  to rewrite (DOC_POLICY §7). This plan drafts nothing into them.

Done when the case lookups lead to the governing statements and plan owners,
the root index points to each shared plan, and the module plans identify
their obligations at a shared table. Keep historical case wording intact.

### P1. One workspace

Ruled 2026-11-29 (Mark: "all three merge"): the Isocosm, Mesocosm and
Eponym workspaces merge into the root workspace, with one lock and one patch
set.

What exists: the root workspace excludes `mesocosm/` and `eponym/` and takes
other excluded workspaces by path (`cosmograph-host`, `shared/*`).
`shared/wing-integration` is an MPL test workspace that already depends on
`mesocosm-runtime`, `eponym-play` and `isocosm-native` together, so the three
have been resolved into one graph before. Whether it builds today was not
run.

Work:
- The module crates become root members; `mesocosm/Cargo.toml` and
  `eponym/Cargo.toml` lose their `[workspace]` tables, and their
  `Cargo.lock` files go. Crates keep their directories and their licenses
  (Licensing 3, per crate, so a mixed-license workspace is fine).
- Patches merge into the root's. The one conflict found: Eponym patches
  `netrender-vello` to `mark-ik/vello` `all-vellos` (Mesocosm's lock takes the
  same fork) while the root takes it from crates.io. One of the two wins for
  the whole tree. The patch's own comment (added `1e422afa`, 2026-11-09) says it
  works around vello 0.10 needing wgpu 29 and "retires when a wgpu-30 vello
  ships". The root already resolves `netrender-vello` 0.11.1 from crates.io
  with a single wgpu (30.0.2), so the condition looks met: drop the patch.
  **(guess)** that `all-vellos` holds nothing beyond the wgpu bump; not
  fetched.
- Editions stay per crate (root 2021, modules 2024).
- The root's `[profile.dev.package]` gains `mesocosm-runtime` and
  `isometer-space` at opt-level 1, which Mesocosm's workspace set.
- `scripts/wing.ps1`'s per-product selection becomes `-p` package
  selection or goes; `.cargo/tabletop-local.toml` is re-checked against the
  merged tree.
- `shared/wing-integration` either joins the workspace or retires, its
  tests being ordinary root tests once one workspace holds all three.
- Stack 10 records the ruling. Update its implementation status when the merge lands.

Done when: `cargo check --workspace --all-features --all-targets` at the root
passes with every module crate a member; the modules' tests pass from the
root; one `Cargo.lock` remains for them; `prek run --all-files` passes; no
file of module code has changed license.

### P2. One host

Today: three windows on isomere's `Assembly`, three `isomere::host::Product`
impls (`crates/isocosm-genet/src/product.rs`,
`mesocosm/crates/mesocosm-genet/src/app/assembly/mod.rs`, Eponym's
`eponym-client/src/bin/session/model.rs`), all over `cosmograph-host`. The
host is `isocosm-genet`.

The denizen plan's P1 already places shared perspective-camera policy in
Isometer. Keep Eponym's controls, motion and agreements in its adapter.
Mesocosm supplies the creature controls, lineage review and worldset authoring
views. The [rhythm module](2026-12-20_mordial_plan.md#module-boundary)
owns its pulse controls, territorial play, shift and founder. Give it the
same host and an explicit entry and return, not a separate application.
The campaign host binds each window to its seat and grants. Its
module adapters share a `World`. Existing module clients and benches exercise
these paths until the corresponding campaign paths are verified.

Done when a GM, an Eponym player and a Mesocosm lineage player use the same
founded campaign. Closing or switching a window withdraws its attention,
preserves the other seats and keeps the selected ecology running. Reopen the
campaign and check the selected rules, grants and subjects. A seat lacking
a lineage grant must be refused that operation (1285, 1268). Open and
resume a rhythm run through the same host. Its tempo cannot silently
advance another seat's play; its founder is a choice, not a prerequisite.

### P3. Exploration in real time at the table

What exists: `cosmograph-host`'s `Driver` paces by wall clock
(`Pacing::Clock`, `cosmograph-host/src/drive.rs:35`), and only Mesocosm uses
it (`mesocosm-runtime/src/runtime.rs:302`, 10 ticks a second). The VTT has no
clock loop; travel and downtime are asks the host resolves. A token outside
the `TurnList` already "moves freely". `cosmograph-host`'s `Product` trait
already has `point` for picks.

Work: the table's own `Product` takes a wall-clock pace outside an
encounter; each seat points to move its body (1254), its moves reaching the
sim as one batch a tick (VTT 1); the foreground walks bodies between ticks
over `eponym-motion` (Processes 7: anything finer than the tick is the
foreground's). Peers show each other's positions as they arrive, sequenced by
the one host (Host 5).

Case 1267 sets the encounter pace. In edition-led exploration, the printed
activity defines decisions, costs and elapsed time unless the campaign
chooses a named adaptation (1270). Looking and pointing use current grants.
Verify that another seat can act partway through a printed activity, that
the activity resolves at its due time under the edition's conditions, and
that reloading partway through preserves its costs and outstanding choices.

Done when: two seats in two windows on one campaign each point-move a body
across a site in real time, each seeing the other move; the sim's tick
advances by wall clock while they do; the run replays to the same hash
(V2's replay rule); stopping one window withdraws only its attention
(Host 4).

### P4. Initiative reads the ground as the grid

What exists: `TurnList` with rounds (`crates/isocosm-core/src/turn.rs`); a
Pathfinder 2e encounter played across peers (2026-11-23). The GM reviews
the living local sheets before rolling initiative (1272). A completed round
adds six seconds to the shared clock. The host saves any fraction of a native
tick, runs the sim for the whole ticks and uses the same clock for outside
activities. The sim-on
battlemap lifted from a site is the VTT overlay plan's V2.3, open, needing
`board-on-isometer`.

Work: initiative reads the occupied ground as the edition's grid and
hands the participants to its encounter procedures. Outside seats continue
acting. All seats, timed effects and the living world receive the same elapsed
interval. When another site enters initiative, confirm its local roster
and admit those bodies into the existing session order under the edition's
initiative rules (1277). Preserve the current turn, actions already spent
and elapsed round time. Give a timed combat event its own position
in initiative ([1412, V2.6](2026-11-02_vtt_overlay_plan.md#v26-table-time-and-downtime-consent)).
The round is the time unit. A turn's position is not an elapsed fraction.
Return to exploration pace when initiative ends.

Done when an outside seat takes a timed action during a Pathfinder round
while another seat uses Stride and Strike on the lifted site. Compare the
world clock, action order and effects on replay after returning to exploration.
Spending wall time deliberating during a held turn must add zero world time
(1267). Admit a second site's fight mid-round, reject a duplicate admission,
and verify one turn per entitlement and one world-time increment on replay.
The current Pathfinder action refuses a second start while an encounter is active.

An animal-only hunt can enter this same order on the ordinary initiative
call (1280). The creature seat continues to nudge. The edition adapter
offers legal actions to the animal's chooser. Preserve the hunter and
prey, their injuries, the current nudge and its weight at the handoff.
Verify that the animal can pass over a suggested attack on its turn.
Resume ecological time with the accepted outcome applied once. The current
Pathfinder roster looks up living characters with edition sheets.

### P5. The ecology on the map

What exists: the native board draws supplied body documents and poses over
voxel ground (`crates/isocosm-views/src/scene/board/native/source.rs`).
The ordinary campaign still needs to supply its site's disclosed population
from live state and keep those subjects through encounter and review.

Work: the sim's living members in the party's site are drawn on the map and
move by their own minds as the clock runs; meeting one can open an encounter
(P4). The 5e adapter already builds sheets from keyed bestiary records.
Make every entry of the chosen edition or modpack available at the requested
world date (1276). At zero elapsed creature history, require each bestiary founder to
reproduce its published block. For a diverged member use the expressed
body, traits and abilities as inputs to the edition's creature-building
rules. Keep the source entry and edition revision for inspection.

**Selection (1424).** Draw a fitting subset from the selected sources.
The founder can require kinds. Report a kind the world cannot support
separately from a suitable kind that was not drawn. A published form
such as an age of a dragon need not have a separate founding population.

**Ordinary life (1423).** The world supplies ordinary species appropriate
to local conditions, including those missing from the book. The selected
bestiary supplies the distinctive creatures. Both draw from the same
habitats and stocks. Grass can feed a resident and be grazed away without
a monster entry. An ordinary animal can enter the same encounter as a
bestiary resident under the campaign's rules.

**Reading, not ruled.** Keep the source of each founding form. Where the
book already specifies an ordinary animal, preserve its definition when
filling that same population. Avoid counting it again as an independently
generated source of food. A missing ecological fact can be supplied under
world rules without replacing an authored ability or stat. A missing
resource is a real constraint, not a reason to spawn food on demand.

Done when: in P3's run, creatures the sim placed in the site are drawn,
feed and move by the sim's tick, and are the same members the boundary review
lists; one can be fought through P4. Compare the whole undrifted catalog
against the pinned entries. For a lineage whose expressed capabilities have
changed, verify the edition-derived actions and stats at that revision,
including after save and reopen. With a book that omits ordinary pasture,
check that grazers use locally generated plants. Remove the pasture and
verify the lost supply. Include an ordinary species both sources describe
and check its count and published stats. The supplemental draw must not
introduce its own roster of distinctive monsters. Select a book, leave a
suitable kind undrawn and verify its block without creating a resident.
Require it and verify its population after reopening. Require a kind whose
needs cannot be met and verify the reported unmet condition.

### P6. People who form a view of you

What exists: the policy, the bond and learning run only for
`Method::Deliberative` members (`directing/choice.rs:261`,
`experience.rs:19`); a sapient member is `Normative` and chooses by none of
it. `Standing {trust, affinity}` is folded from deeds, not learned
(`social/answer.rs:13`). The VTT has no disposition model. Imitation and
teaching are unbuilt.

Work, per the brief §6.4: open the chooser to sapient members, with standing
as a term the policy weighs as it weighs the bond, and trust per kind of ask
learned from how following turned out. Standing stays a reading of deeds, so
an opinion can always be explained by what was done.

Personal standing is specific to the observer and the character (1271).
What an observer learns through dealings, reports or known relationships can
affect later answers. Each answer can be traced to the evidence available
to that observer at the time. Characters played by the same persona retain
their own standing. The creature bond draws on lineage regard for the
player's persona (1227).

#### Generating relations, circumstances and events (1287–1289)

**Character inputs.** For an existing resident, start with the native subject
and the relations, standing and history visible to its seat. Keep references
to subjects who are elsewhere. Players can retain or alter those connections.
A change to established history follows the campaign's history-edit rules
(World 5, Record 4). A relationship changing through play produces a new event.

For a new character, the pinned edition or modpack maps character-creation
choices to generation criteria. Carry the source choice, facts the player
fixes, preferences for the draw, requirements on the world, and open roles.
The edition owns the mechanical grants. A narrative cue can give way to
specific circumstances as the character's story develops.

**Lineage admission (1294).** Chargen can introduce a campaign-compatible
heritable line into the running world. Track who arrives here separately
from what chargen establishes about the wider population. An explicit last
survivor and a character with living kin elsewhere are both supported. Bind
or reserve required relationships at admission. Resolve unspecified details
as play requires them under 1287–1288. Track descent from accepted traits
without inventing a prior local population.

**Generation.** Use role constraints to bind existing subjects or propose
compatible people, communities and places. The proposal describes relations
between subjects, past circumstances, and conditions that might bring a
future event into play. Record accepted facts with their source and world
revision. A relation can persist while any number of hooks referring to it
are taken up, reshaped or dropped. Player choices can displace incidental
generated detail. Surface a conflict with history a player has relied on.

**Open causes.** Give each unresolved question an identity its dependants
can reference. While an event can proceed without its answer, leave the
question open. When an action or consequence depends on it, the host reads
the accepted facts and draws only what they leave undecided. Commit the
answer and the dependent event together, with separate disclosure. Other
dependants and replay reuse the accepted answer. Offstage activity can
settle a cause before any player learns it.

**Scene preparation.** A queued entry belongs to a scene and refers to the
questions, candidate answers and world facts its material depends on. The GM
can draw or regenerate candidates privately. Preparation leaves the world
clock, accepted history and autonomous draws untouched. For an event outside
the prepared scene, the sim resolves its dependencies independently of the
queue, even when a queued candidate would fit. When the GM uses a scene,
compare its premises with current facts. Show the GM which material still
fits and which fact overtook a suggestion. The GM can keep compatible
material or revise, regenerate or discard affected entries. Applying a
scene uses the campaign's existing authoring and disclosure rules.

**Stack.** Cosmograph's `Simulation::denizen` reads kin, other relations,
standing, site and daily round for named residents. Preserve native subject
identity for unnamed residents too. Pathfinder's draft and `Background`
records supply choices and mechanical grants. `StoryletProposal` represents
requirements, roles and effects. `CastRoleRequest` carries constraints and
locks. The native host can preview against a world revision and admit facts
and history. Its ordinary storylet reader currently supplies an empty set of
private fact IDs. The work is to map edition choices into proposals, bind
roles by native relations as well as tags, admit generated subjects with
stable identities, and connect private eligibility, on-demand resolution and
scene-scoped preparation to the host and seat views.

### P7. Worldsets made and drawn

What exists: the sim's `Founding` holds a worldset's settings and the seed in
one value; one worldset is written, in code (1252, 1255).

Work: keep the worldset apart from the seed. Author fixed settings or
bounds, intersect them with edition requirements, and draw an instance within
the result (1255, 1257–1260). Shape is an explicit worldset setting.

Done when two seeds under one worldset and edition preserve the fixed
settings and stay inside the remaining bounds while drawing different content.
Reopen the worldset without a seed and refuse incompatible edition bounds
before founding a campaign. Verify that the chosen start date and bestiary
can give the table its published creatures without running them through
prior ecological history (1276). Keep the selected sources and required
kinds distinct from the populations of a particular draw (1424). Reopen
a zero-history campaign with established native ranges (1425). Verify
distinct local kinds and a shared widespread kind, original published
forms and an unchanged record of elapsed events.

### P8. Live poses on the board

The body geometry brief records the November 15–16 rulings. Parts and their
boxes supply native truth. Isometer's `implicit/chains.rs` poses linked
upper, lower and foot segments and can use physical contacts. The native VTT
scene consumes body documents and root poses. Table integration must carry
the current subject, part revision, action, contacts and edition context
into that existing presentation path. Generated gestures for other actions
and anatomies remain open.

Done when the same campaign resident changes pose with its supported motion
and actions, survives a close-camera to board switch and returns through
initiative with its identity, injuries and native clearance intact. The
scene's detail setting must leave the accepted world history unchanged.

### P9. Keep the consequence, drop the incidental work

The old acceptance test was too weak. Passing byte-identical body data between
products establishes that we can draw the same thing. It does not establish
that the part a player struck is the one missing next season. Require continuity
of the fact across the last reader that can act on it. The table and all three modules share that obligation. A rhythm run can
offer its founder through the product or as a portable record. Soothsayer
is a separate game; its reading stays in its practice.

**Replacement map.** Each row names the plan responsible for removing a
failure mode. The rows describe dependencies and acceptance, not a build order.
Existing historical findings remain descriptions of the code they measured.

| Retire as the production model | Replacement and owning plan | What must become possible |
|---|---|---|
| Whole-site physical modes and world rebuilds per motion | [Hunks H21–H22](2026-12-07_hunks_plan.md#h21-connected-work-and-local-change) and Seiche local spatial work | A remote pour, a spectator and an upload stall leave local arrival time unchanged. |
| Representative characters as the unit of ecological work | [Population and living terrain](2026-12-14_cosmograph_simplification_plan.md), [execution E4–E6](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e4-the-population-model) | Work follows active fronts, competing groups and consequential people. A forest need not think. |
| An attractive projection as evidence of a functioning ecology | [Mesocosm](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md) and [biological continuity](2026-12-13_biological_continuity_plan.md) | Explain an inherited change through actual reproductive contributions, pressure and transmission. |
| Hit totals that erase the chosen target | [Eponym contact and injury](../eponym/design_docs/2026-10-28_eponym_overlay_plan.md#b4-keep-the-struck-part) | A chosen limb, its equipment and whatever it can do next agree after handback and reload. |
| Effects implied by narration, an omniscient relationship score | [Edition outcomes](2026-11-02_vtt_overlay_plan.md#rs2-account-for-the-outcome), [everyday life](2026-12-13_everyday_life_plan.md) | An item has one disposition; knowing, claiming, owing and doing diverge. |
| Repeated whole logs and whole-world work per local change | [Session history](2026-10-28_session_network_plan.md#h7e-save-the-change-once) | Restore a branch with bounded replay and the right disclosures. |
| Fixed bands as the scale model, camera-specific art and decorative substitutes for organisms | [Isometer A–G](2026-12-20_isometer_landscape_plan.md) | Interact throughout a playable 2³⁰-cell span. Protect examined ground and a coarse horizon. Retain one principal look across cameras. |
| Territory as a bitmap and recorded gestures as intelligence | [Mordial](2026-12-20_mordial_plan.md) | A strategy can survive a different body and map without replaying its parent's successes. |

**Reading, not ruled: connect facts, not runtimes.** Reuse the admitted action,
its source and ordered changes. Do not create a second event authority, common
gameplay language or central graph in the numerical loop.

- The acting module supplies intent, authority, subject and expected versions.
  The campaign resolves each request once on its branch at an admitted time.
  Preserve action identity through retries, splits and changes of encoding.
  Resolve concurrent claims on one thing against the version each saw.
- Cosmograph owns accepted changes to living history and matter. A typed result
  names the cause, affected identities, quantities and outstanding consequences.
  Keep contacts, terms of a loan and a biological transfer in their own types.
  Compact a physical batch as changed runs plus boundary transfers, not an
  event per cell. One debit funds one credit, even across sleeping regions.
- The host exposes only an observer's admitted reading at that revision.
  Subscriptions name dependencies and an audience. Isometer and Isomere
  consume those readings. A label, mesh, reflection, queued pick or sound is
  never a source of authority. A menu change must not rebuild a scene.
  Revalidate a delayed command against current rights and geometry.
- Keep Mere and Sceno for querying permitted relationships and explaining
  causality, Cambium and the Genet/Graphshell host for interaction and
  composition, Isonetry and its carriers for delivery. The same device does
  not guarantee zero copies. The same graph does not guarantee the same
  knowledge. The product owns when and to whom a result becomes visible.
- Other homes: `seiche/design_docs/seiche_docs/implementation_strategy/2026-12-20_local_spatial_work_plan.md`,
  `soothsayer/design_docs/2026-12-20_whole_reading_plan.md`,
  `cleromancy/design_docs/2026-11-11_fortune_teller_plan.md` and
  `cleromancy/design_docs/2026-11-01_divination_mere_plan.md`.
  Share applicable knowledge, phrasing and source references without
  importing private sessions or forcing a common scoring system.

**Shared contracts (implementation reading, not ruled).** These are the
facts the existing owners exchange, not a new runtime or a requirement to
serialize the same data in every module.

| Boundary | What survives it | Check at the receiving end |
| --- | --- | --- |
| Location | World and branch, native chart and address, a subject or passage where relevant, observation time, precision and the source revisions. | A change of page or camera cannot move a target. A coarse region is not a selected cell. Verify fit against current material and occupancy. |
| Time | Accepted time and any native offset, due interval, outstanding costs and holds. Use finer offsets for movement and pulses where needed. Combat uses the round and order, never seconds per turn. | Reopening halfway charges only the remainder. Compare the result across frame schedules, including an interruption inside a tick. |
| Life | Living member or count, ancestry, physical extent, decision maker, and the memories and obligations that still have a bearer. | A collective decision spends a member's stock once. A distinguished member cannot also be paid as part of a residual count. |
| Change | Author's request key, expected facts, accepted identity, ordered domain changes, transfers and effects still due. | A retry cannot pay twice. Rebuild from the checkpoint and suffix and compare against independent replay. Reject admission if a prerequisite fails. |
| Knowledge | Audience, source, subject, effective time, observation time, precision and disclosure rights. | Compare two worlds that differ only in a fact this seat cannot know. The seat's image, pick, sound and available explanations must not distinguish them until evidence arrives. |

Apply these checks together. For an interrupted crossing compare where the
party can be rescued, when it could get there, which members and supplies
are present, which old arrival was cancelled and who has learned of the
interruption. Reload on either side of the break and retry the original
departure. Return the recorded result without another debit or party.
In a separate run, change only a parallel route while the click to depart
is waiting. The chosen crossing must remain valid if its terms are
unchanged (1409–1410). The map cannot update without evidence.

**Done when** every row passes its owning plan in ordinary play and the
following checks traverse real campaign, module and reload boundaries:

1. Change only the choice the player made. Follow its identity through
   admission, the next available action, authorized view, save, branch and
   rejoin. Inspect each boundary with labelled comparisons as in the
   [Balaur study](../mesocosm/design_docs/2026-10-06_balaur_wing_brief.md).
   Drop the part, item, condition or witness deliberately. The first bad
   boundary must fail, even if the two final pictures look alike.
2. Hold the acts fixed. Change only an unrelated population, storage partition,
   chart origin, device budget, bystander view or job completion order. Compare
   the affected balances, travel times and rights. A genuine observation can
   change knowledge; it cannot retroactively alter a physical result.
3. Measure admission through publication and display, not just a kernel.
   Vary **total** extent and **simultaneously active** work separately. Report
   resident and peak bytes, work queued and retired, foreground latency,
   elapsed simulation time per real second, save growth and rejoin cost.
   Growing a dormant world with a fixed active neighbourhood must not introduce
   a scan of that world. When real interactions grow, report the sustainable
   load and backlog, never substitute a different rule to keep a frame rate.

## Shared effects, travel and lineage drift

- **Effects (1290).** The VTT, Eponym and Mesocosm refer to the same ongoing
  effect by instance identity. A seat or creature discovers it through its
  own senses or abilities. The module that originated it resolves requested
  changes. The edition lifecycle exists. The shared binding belongs to
  [functional generation F4](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#f4-persistent-effect-lifecycle).
  When an effect changes appearance, the VTT and survival views present what
  each observer senses. Each autonomous creature can doubt or report its own
  impression. Explicit belief effects retain
  their own semantics (1295).
- **Travel (1291).** Regional travel, a driven body and the board can reuse
  the same terrain-derived passage fit for equivalent movers. The
  [place graph plan](../mesocosm/design_docs/2026-10-28_place_graph_engine_plan.md#pg4-passage-survival-at-coarse-levels)
  owns the fit inputs and their invalidation.
- **Lineages (1292).** Where behavioral drift runs, unplayed lineages carry
  observed drift into the next epoch before assessing further revisions.
  The [lineages brief](../mesocosm/design_docs/2026-12-02_creature_lineages_foundation_brief.md#61-the-members-net)
  follows Cosmograph's existing order.

## Questions

### Replacement decisions (2026-12-20)

**Settled.** Uncertain contacts require detailed motion (1388). A viable
independent fragment gets a life, not necessarily a mind (1389). All
living members count for the rhythm game's tempo (1390). The
[landscape decisions](2026-12-20_isometer_landscape_plan.md#decisions)
remain binding. In particular a shared 3D look does not require imitating
Bonsai. The founder chooses sea height and reads the flooded area (1403).

**Answers to the replacement questions.** These supersede the menus of
alternatives. Keep implementation readings separate from rulings.

| Decision | What changes | Owner |
|---|---|---|
| Soothsayer D63–D64 | Judge at delivery. Skill multiplies customer interest. Mark stress, phrasing and pauses on the page. Later changes cannot rescore the reading. | `soothsayer/design_docs/2026-12-20_whole_reading_plan.md` |
| Soothsayer D71–D74 | Language determines the reading count. Every public try costs trust; an unsupported reversal or renewed probe after refusal costs extra. Tarot and astrology follow different questions into one life. Generate ordinary visitors. | `cleromancy/design_docs/2026-11-11_fortune_teller_plan.md` |
| Sea height (1403, 1413) | Suggest a seed-chosen site's smoothed elevation, keep an explicit height and measure flooded area. | [Landscape D5, D7](2026-12-20_isometer_landscape_plan.md#decisions) |
| Edition coverage (1395) | Bind the edition to the world, not the character-sheet window. Every eligible resident has a profile even before it is materialized. | [RS2](2026-11-02_vtt_overlay_plan.md#rs2-account-for-the-outcome) |
| Wound complexity (Eponym D2) | Retire the scale menu. The proposed simplification passes the struck part to the existing wound command. No new formula was selected. | [B4](../eponym/design_docs/2026-10-28_eponym_overlay_plan.md#b4-keep-the-struck-part) |
| Mordial (1396) | Same module standing as Mesocosm and Eponym. The rhythm run and optional founder remain distinct. | [Module boundary](2026-12-20_mordial_plan.md#module-boundary) |
| Played and unplayed lineages (1397) | Preserve played contributions when sampling the rest. Unplayed life keeps rare consequential combinations and individuals who distinguish themselves. | [Population D13](2026-12-14_cosmograph_simplification_plan.md#what-to-preserve-and-who-acts) |
| Managed individuals (1398) | Assign to a particular member and support configurable priorities. Remove the jobs roster from aggregate ecology. | [Population D14](2026-12-14_cosmograph_simplification_plan.md#what-to-preserve-and-who-acts) |
| Live picks (1409) | Carry the exact target and terms to admission. Unrelated changes cannot expire the choice. | [Host D9](../mesocosm/design_docs/2026-10-28_sim_host_plan.md#h4-admit-the-action-the-player-chose) |
| Routes (1410) | A journey, map, report or observation can establish one route without disclosing another between the same places. Keep the source and age of each account. | [Overmap D2](2026-11-02_vtt_overlay_plan.md#v25-the-overmaps-readings) |
| Shared minds (1411) | Two successors of one mind remember its full experience at division. Later learning is independent. | [Population D16](2026-12-14_cosmograph_simplification_plan.md#living-terrain-and-separate-lives) |
| Timed combat events (1412) | Give a closing gate a place in initiative. Completing the round advances world time once. | [Table time D3](2026-11-02_vtt_overlay_plan.md#v26-table-time-and-downtime-consent) |

**Inheritance and authority (1399–1402).** Reproduction determines
inheritance. What the player did earns choices at lineage review. A player
can maintain several templates by branching a lineage, and set optional
priorities for an individual or subclade. Creatures try to follow them.
Automatic play generalizes the demonstrated choices into behaviour rather
than executing a script. The [game rules](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md#what-a-lineage-keeps)
distinguish the template from the individual and the [chooser](../mesocosm/design_docs/2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play)
distinguishes explicit guidance from acquired instinct. A nonbreeding
helper can save real offspring or earn a review option without becoming
a genetic parent.

**Engineering finding, not a player decision.** Distance alone picked the
wrong hit path on both adapters in an isolated comparison. Changing Stack 8
still needs the integrated equal-quality comparison in
[Isometer D](2026-12-20_isometer_landscape_plan.md). The shared look,
horizon reserve and gameplay contract stand either way. Present measured
frame cost, edit latency and transient residency together before adopting
the competing implementation. Do not ask a player to pick a GPU algorithm
on the strength of a screenshot.

### Existing product questions

The November brief's five questions are answered (1254, 1267, 1268, 1270,
1271). The December round chose fresh edition-derived blocks for drifted
descendants and one initiative order per live session (1276–1277).

Case 1278 selects a scoped satellite session returning to its parent
campaign. Separate parties may pursue unrelated stories in the same world.
The parent owns the common background, the satellite proposes what was
played in its assigned sites, subsites and entities, and contradictions
affecting either party's played outcomes require review. The session-network
plan covers the return, including edition and module state. The split agreement
reserves the satellite's dependencies by default (1279). A conflicting action
waits for handoff. Both tables can agree up front to play provisionally in
specified parts of the scope and reconcile those outcomes on return.

Case 1280 answers the animal initiative question left open in `640da215`.
A creature-only hunt follows ecological time until the ordinary initiative
call. Directing remains a nudge in either pace (P4).

The portability question is answered by case 1286. After an exported copy
and the home character have both been played, either version can travel
with its own learning. The receiving campaign applies its policy to the
selected version (1265).

The earlier operational decisions follow.

- **Q-A. Licensing.** Answered 2026-11-29 ("agreed", to the
  recommendation): the split stands. VTT crates stay MIT OR Apache-2.0 over
  MPL-2.0 module crates in one workspace; code is relicensed only on the day
  it actually moves into an `isocosm-*` crate (Licensing 3).
- **Q-B. Workspaces.** Answered 2026-11-29: "all three merge" (P1).
- **Q-C. The published names.** Answered 2026-11-29: "we can hold onto the
  crates.io reservations and update them as the modules become useful and
  worth publishing". The 0.0.2 descriptions stay until then.

## Findings

- **2026-12-21 · P5.** The [5e monster table](../packs/5e-srd/monsters.toml)
  contains 334 distinct entries, six of kind plant. The
  [monster record](../crates/isocosm-system/src/bestiary.rs) has no
  habitat, diet or reproduction fields. A faithful block alone cannot
  establish the local web.

**2026-12-20 · Contract checks.** Isolated calls to the
[click check](../cosmograph-host/src/drive/input.rs) rejected the same
selection at the next world revision. The [geography query](../crates/isocosm-native/src/native/reading/disclosure.rs)
returned changed route costs and a deletion with the same evidence about
the endpoints. The [fragment path](../shared/cosmograph/src/harm/fragments.rs)
uses [newborn](../shared/cosmograph/src/meaning/births.rs), which clears
visits and skills. [Pathfinder](../crates/isocosm-native/src/ruleset/pathfinder/play.rs)
advances [elapsed time](../crates/isocosm-native/src/ruleset/elapsed.rs)
at round wrap. These checks used extracted functions with stand-in inputs
and source inspection, not live table sessions.

- **2026-12-20.** `shared/wing-integration/tests/interchange.rs::current_body_producer_reaches_tabletop_reader_and_every_facing` checks a real profile and attribution. `eponym/crates/eponym-play/src/contract/mode/actions/combat.rs` independently reduces the volley before admission. The first check cannot catch the second loss.

- 2026-12-02: Pathfinder initiative and native travel use the same host transaction.
  In `crates/isocosm-native/tests/ruleset_pf2e_stride/outside.rs`, an outside
  player approves a one-native-tick journey while a local character Strikes
  and Strides. The traveller arrives on the tenth six-second round of a
  minute-tick world. Family replay reproduces the save. A second test
  completes an outside rest at its fractional deadline during initiative. The
  desktop GM confirmed the site roster, moved Arden by Stride, and reopened
  the campaign at the same square with the same two actions remaining.
- 2026-11-28: the root workspace's members are only `crates/*`; `mesocosm`,
  `eponym`, `cosmograph-host` and `shared/*` are excluded and taken by path
  (`Cargo.toml`, `[workspace] exclude`).
- 2026-11-28: no root crate depends on a Mesocosm or Eponym crate; only
  `shared/wing-integration/Cargo.toml:22-23` does, beside `isocosm-native`.
- 2026-11-28: Mesocosm and Eponym crates are MPL-2.0, edition 2024; the
  root's are MIT OR Apache-2.0, edition 2021, except `isocosm-native` (2024).
- 2026-11-28: Eponym's `Cargo.toml` patches `netrender-vello` to
  `mark-ik/vello` `all-vellos`; the root's lock takes it from crates.io;
  Mesocosm's lock takes the fork.
- 2026-11-28: three `isomere::host::Product` impls exist, one per product
  (P2's table). `Pacing::Clock` is used only in
  `mesocosm-runtime/src/runtime.rs:302`.
- 2026-11-28: sizes, Rust lines under `src/`: `mesocosm-genet` 21.8k,
  `mesocosm-runtime` 12.3k, `mesocosm-phenotype` 2.0k, `mesocosm-views` 2.8k,
  `eponym-play` 16.2k, `eponym-client` 15.2k, `eponym-sortie` 1.5k,
  `eponym-motion` 1.2k.
- 2026-12-13: `shared/isomere/Cargo.toml` is an independent workspace.
  When built directly with `host`, it cannot inherit the product's Genet
  patch for the document session types shared by Webcue and Inker.

## Progress

- 2026-12-21: P5 and P7 distinguish catalogue fidelity, required kinds
  and established ranges (1424–1425). The campaign checks remain open.

- 2026-12-21: P5 records 1423 and the shared population checks for the
  selected book and ordinary local life. Integration remains open.

- **2026-12-21 · continuation of the replacement handoff.** P9 is
  open across the portfolio below. Case 259, “Count only what runs”,
  and 454, “the remainder stays where it was”, govern the
  [ecology measurements](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#progress).
  Check the governed decisions before changing these boundaries.
  - Fixed site exchanges now use member counts, including shortages.
    Named decisions and encounters still run individually. Retaining a
    site installs its own ground and stock; examining a crowd reads
    intervals instead of allocating a roster. The 2³⁰-wide world
    refuses its first feeding interval within the native budget.
    At 37,227 lives the median saving from grouping was only 3%
    despite matching individual histories through all four ticks.
    Require advancing the actual web at habitat density with spatial
    distribution, exceptional lives, bounded error, matter accounting,
    save and replay. The open decisions are how soil supply scales
    and how case 1166's two-year requirement applies to D1.
  - Case 1419, “Derive habitat from particular inherited traits”,
    applies to [body placement](2026-12-13_biological_continuity_plan.md#progress)
    and [paid pulses](2026-12-20_mordial_plan.md#progress).
    Decisions still needed: suspension without established support
    at rest, and which simultaneous trait to fund if the shared reserve
    is short. The native checks cannot substitute for the game module,
    real input, audio, succession, or independent host playback.
  - Carry forward the landscape, physics, branches, individual and
    collective agency, seated play, Eponym and consultation checks
    below. A replay on one engine revision does not qualify the other
    hosts or retire their remaining competing paths.

- **2026-12-21 · replacement handoff.** P9 remains open. The rulings
  below amend the December 20 handoff. Retire superseded decisions in
  the owning path. Check the actual product call, save and failure control
  rather than installing a second interpreter.
  - [Landscape D1, D2, D8–9](2026-12-20_isometer_landscape_plan.md#progress):
    “Require actual 2³⁰-cell playable worlds too.” “Protect examined
    ground and reserve a coarse horizon.” Cases 1414, 1416–1419:
    “Measure density per usable area, independent of site boundaries.”
    “Derive habitat from particular inherited traits.” Address, chart,
    journal, replay, compact crossings, atlas publication and the
    density editor are exercised independently. Test a continuous
    full-span campaign across unload, rescue and reload. Require
    bounded changed-site storage and ongoing work, detailed physics
    where contact is possible, cross-border effects, supported underwater
    births, the shared look and the local cut with disclosure limits.
  - [Population](2026-12-14_cosmograph_simplification_plan.md#progress):
    case 259 “Count only what runs.” Grouped transformations can now
    cross the old member-count ceiling. Qualify interaction cost, spatial
    distribution, all living extents, selection of named exceptions,
    player review, branches and learned priorities against the explicit
    ecological history. A count and one representative place are
    insufficient for that gate.
  - [Mordial](2026-12-20_mordial_plan.md#progress), case 1415: “Both
    are blocked. Each can still use other traits from where it ended up.”
    Test the same-tap arbitration in the actual module with paid motion,
    contact, playback, epoch crossing, succession and transferable founders.
  - [Soothsayer](https://github.com/merely-made/soothsayer/commit/5c7816f3cdcd1c7a217822a060f2cc71654c6e6f),
    [D75–76](https://github.com/merely-made/cleromancy/commit/342150b2a5780f407859dffcb52ebd794bfd9d65):
    “A useful thought or prized turn of phrase earns a return from an
    interested visitor.” The shared community supplies actual loans and
    returns. “Look in your crystal ball on the table and see how it goes
    for 'em” is a disclosed post-departure review, not a second decision.
    The booth used Cosmograph 3bee8821. Broader deeds, language variety,
    recovery of trust and guest exchange across games still need evidence.
  - The mixed-seat, paid action, route interruption, edition-wide resident
    rules and two-host injury checks below remain required. None is
    implied by the map, GPU, phrase or booth results.

- **2026-12-20 · replacement handoff.** P9 is not closed. The native
  route, split, event and physical tests below cover the named decisions,
  not the campaign test. The actual live offer in Mesocosm is attention,
  not paid harvesting. Test a paid request through reconnect and replay
  before extending that result to H7e. V2.4 needs an interruptible leg,
  an occupied location and rescue. RS2 still needs complete edition
  coverage. Compare both Eponym hosts on the same injury.
  The [landscape](2026-12-20_isometer_landscape_plan.md) still has a
  materialized site graph. Require the full D1 span with local edits
  and reopening, D2 pressure and D6 disclosure across the shared cameras.
  The spatial range index does not solve active work across borders,
  persistent contact or life and population costs. The reviewed lineage,
  independent lives, overgrowth and [Mordial](2026-12-20_mordial_plan.md)
  gates stand. Generated booth visitors are not yet histories of a
  shared community or guest transfers.

- **2026-12-20.** P9: a decision has one owner. Decode a former representation at
  the input boundary when its facts suffice. Do not run the obsolete rule in
  parallel with its replacement, rebuild missing evidence from today's
  world or keep a runtime selector for matching an old fixture. An
  unverifiable history needs a concrete import diagnosis, not a new history
  bearing the old witness. Check removal at callers as well as the resolver.
  Runtime work is recorded under H4 (pointed requests), V2.5–6 (roads and
  event order), D16 (division), H21–22 (motion) and B4 (injury).
  The full P9 campaign, scale and performance gates remain open.

- 2026-12-20: Incorporated questions 4–10 in P2 and P9, the linked module
  plans and the decision records. The renderer comparison remains due.

- 2026-11-28: plan drafted from the brief, cases 1253 to 1256 and the tree at
  `860994e9`.
- 2026-11-29: Q-B and Q-C answered; P1 recut as one workspace.
- 2026-11-29: Q-A answered: the licensing split stands. Filed in `design_docs/`.
- 2026-12-02: cases 1267, 1268 and 1285 carried through P0 and P2–P5. P7 and P8 now use the worldset and body-geometry rulings already on record. Mixed-seat campaign acceptance is open.
- 2026-12-02: P4's Pathfinder site roster, common round clock and outside-seat
  actions run through the native table. The existing admitted board supplies
  the Stride landings. Continuous exploration movement (P3), the general
  lifted-site battlemap (V2.3) and simultaneous encounters remain open.
- 2026-12-13: Standalone Isomere now selects the same Genet source for
  `document-session-api` as the product workspace.

- **2026-12-20.** P9 assigns replacement and cross-game checks. Measured end-to-end capacity remains open.
