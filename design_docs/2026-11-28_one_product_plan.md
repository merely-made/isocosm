# One product: folding Mesocosm and Eponym into Isocosm

**Status:** 2026-11-29: plan, filed. Drafted 2026-11-28 from the
[one product brief](2026-11-28_one_product_brief.md) and cases 1253 to 1256;
its own Q-A, Q-B and Q-C are answered (the licensing split stands; one
workspace; the crates.io reservations held). Nothing built for it. The
brief's Q1, Q3, Q4 and Q5 are open; phases that wait on them say so. Lines
marked **(guess)** were not checked in code or records.

**For:** carrying case 1253 through the records, the build and the hosts, and
then building the table's three kinds of play (case 1253: "interaction,
exploration, and combat") on the VTT, tactical turns as the base (1254).
Not here: the sim itself (`sim`), the board's drawing (`board-on-isometer`),
the session carrier (`session-network`), pack terms (`content-packs`). Each of
those keeps its own plan; this one names where it leans on them.

No name is coined (Naming 3). "Module", "exploration", "interaction" and
"combat" are Mark's words; "encounter" is the edition's.

## Constraints

- Tactical turn-based combat is the foundation; every fight opens the
  edition's encounter, and real-time fighting is a later mod (1254, VTT 8).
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

## Phases

### P0. The records say one product

Mostly doc work; the doctrine edits that change a statement's substance wait
on Mark's word, as always.

- Host 1 rewritten from "three product hosts" to one, its *Owed* line
  closed by P2 (the statement can be drafted now, ruled when P2 lands).
- Stack 10 rewritten: it still says "the products keep separate workspaces"
  and names an "all-modes host" in a workspace of its own. Its new text
  follows Q-B below.
- The wing plans that live under `mesocosm/design_docs/` but are the wing's,
  not the ecology's, re-homed to the root `design_docs/` with their
  `DOC_README` rows: `sim_plan`, `sim_host_plan`, `sim_execution_plan`,
  `place_graph_engine_plan`, `orthographic_voxel_presentation_plan`,
  `bodies_plan`, `wing_organs_plan`, `wing_phenotype_contract_plan`,
  `functional_generation_plan`, `scene_composition_plan`. **(guess)** that
  each is wing-level; their titles and status lines say so, their bodies
  were not read.
- Shelved as product goals, archived or re-scoped per DOC_POLICY §8 (open
  items extracted first): the lineage rounds plan's solo-round phases (1251,
  1249), the game spine brief, the Eponym overlay plan's action-RPG parts.
  What each holds that the modules still need (lineage minds, the boundary
  review, motion, poses) is extracted into this plan or its owning plan.
- Mesocosm's and Eponym's `PROJECT_DESCRIPTION.md` and the VTT's are Mark's
  to rewrite (DOC_POLICY §7). This plan drafts nothing into them.

Done when: `responsa lookup 1253` lists every statement it changed; no
doctrine statement says "three products", "peers" or "each game"; every
wing-level plan is indexed in the root `DOC_README.md`; the shelved plans are
archived with their open items carried; `prek run --all-files` passes.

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
- Stack 10 is rewritten to say one workspace (P0).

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

Sort each product host's code into one of three piles. The sort itself is
**(guess)**: it is read from crate and module names, not from the code.

| Code | Pile | Why |
| --- | --- | --- |
| `eponym-client` cameras (over-the-shoulder, first person) and the live body renderer (`gpu`, `producer`, `residency`) | Lift to `shared/isometer` or isomere, as the brief's "cameras" | The table needs them; the denizen plan's P1 already owns a shared perspective camera seam |
| `eponym-client` room probe, sortie, frame health | Retire with the action RPG | Product receipts for a shelved goal |
| `mesocosm-genet` boundary review and lineage views | Keep as a DM tool in the VTT host, if Q3 lands on B or A | The review is what the ecology offers the DM (VTT 4) |
| `mesocosm-genet` founding bench | Becomes the worldset maker of P7 | 1255: making a worldset is its own act |
| `mesocosm-genet` solo-round app loop | Retire | 1251's v1 is shelved |

Host 4 already rules that a window switches mode in place keeping world,
subject and body; this phase makes exploration and encounter the modes of one
window rather than the three products.

Done when: one binary, `isocosm-genet`, founds a world, opens a campaign on
it, and can show the boundary review and an Eponym camera on that world;
`mesocosm-genet` and `eponym-client` are either removed or reduced to
examples over shared code; Host 1's new text is ruled.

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

Waits on Q1 (what the rest of the table does during an encounter) for the
switch between the two paces, and on Q5 for what resolves an act out of a
fight. Moving and looking need neither.

Done when: two seats in two windows on one campaign each point-move a body
across a site in real time, each seeing the other move; the sim's tick
advances by wall clock while they do; the run replays to the same hash
(V2's replay rule); stopping one window withdraws only its attention
(Host 4).

### P4. Initiative reads the ground as the grid

What exists: `TurnList` with rounds (`crates/isocosm-core/src/turn.rs`); a
Pathfinder 2e encounter played across peers (2026-11-23); the sim-on
battlemap lifted from a site is the VTT overlay plan's V2.3, open, needing
`board-on-isometer`.

Work: rolling initiative during exploration stops the wall clock for the
encounter's participants (exactly whom is Q1), reads the ground they stand on
off the voxel volume as the edition's grid (1254), places each body on it,
and hands the fight to the edition's procedures (VTT 5). The fight's results
return in the sim's terms (Processes 1), and exploration resumes.

Done when: from P3's run, a seat rolls initiative, the site under the party
becomes a Pathfinder 2e grid, one round of Stride and Strike resolves by the
pack's rules, the encounter ends, exploration resumes at the wall clock, and
the whole run replays to the same hash. This is V2.3's done-condition plus
the two transitions.

### P5. The ecology on the map

What exists: the VTT reads the sim for its party, overmap, journeys and
hooks, and no sim creature is drawn on a map; board creatures are statted
tokens from the bestiary.

Work: the sim's living members in the party's site are drawn on the map and
move by their own minds as the clock runs; meeting one can open an encounter
(P4), which needs a sim creature read as the edition's statblock **(guess:
no record rules how a generated creature gets an edition's stats; the
creature baseline brief's creature sheet is the nearest)**.

Done when: in P3's run, creatures the sim placed in the site are drawn,
feed and move by the sim's tick, and are the same members the boundary review
lists; one can be fought through P4.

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

Waits on Q4 (does the opinion attach to the character, the persona, or
both).

Done when: in a drawn world, a person asked the same thing twice by two
characters with different histories with them answers differently, and the
inspection endpoint shows which deeds and outcomes made the difference.

### P7. Worldsets made and drawn

What exists: the sim's `Founding` holds a worldset's settings and the seed in
one value; one worldset is written, in code (1252, 1255).

Work: a worldset kept apart from a seed, made in its own act (the founding
bench from P2), and a campaign's founding as three picks: configuration,
rules, a generated instance that works for both (1255).

Done when: two campaigns founded from one worldset with two seeds differ in
their drawn content and share every setting; a worldset is saved and loaded
without a seed; no worldset is defined in Rust source.

### P8. Bodies posed live (research first)

The brief calls this the largest unbuilt piece, and nobody has it. No
skeleton, limb pose or gait exists in any product's voxel path; Eponym draws
each part as a box; the board bakes four-facing sprites, with a static live
mesh path behind `ISOCOSM_SCENE_BOARD`. World 11 rules animation generated,
filled out per ability, action and edition. The body geometry brief
(2026-11-15) holds nine unruled forks.

Work: a brief before a plan: what poses a body (Eponym 2's native poses are
the nearest ruling), how a pose is generated from rules and data per
ability and edition, and how it meets Presentation 2's ladder (live parts
near, sprites the next rung).

Done when: the brief is written and Mark has ruled its forks; the
implementation is cut as its own plan.

## Order

P0 and P1 first: they are cheap and unblock everything. P3 is the spine of
1254 and the first thing a player would feel. P4 and P5 follow P3 in either
order. P6 can run beside P3 to P5 in the sim, since it changes the chooser,
not the table. P7 is independent. P8's brief can start any time and should,
since it is the longest.

## Questions

The brief's Q1, Q3, Q4 and Q5 stand. This plan added three:

- **Q-A. Licensing.** Answered 2026-11-29 ("agreed", to the
  recommendation): the split stands. VTT crates stay MIT OR Apache-2.0 over
  MPL-2.0 module crates in one workspace; code is relicensed only on the day
  it actually moves into an `isocosm-*` crate (Licensing 3).
- **Q-B. Workspaces.** Answered 2026-11-29: "all three merge" (P1).
- **Q-C. The published names.** Answered 2026-11-29: "we can hold onto the
  crates.io reservations and update them as the modules become useful and
  worth publishing". The 0.0.2 descriptions stay until then.

## Findings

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

## Progress

- 2026-11-28: plan drafted from the brief, cases 1253 to 1256 and the tree at
  `860994e9`.
- 2026-11-29: Q-B and Q-C answered; P1 recut as one workspace.
- 2026-11-29: Q-A answered: the licensing split stands. Filed in `design_docs/`.
