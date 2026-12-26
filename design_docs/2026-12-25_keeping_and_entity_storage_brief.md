# What the sim keeps, and where its entities are stored

**Status:** 2026-12-26. Cases 1458, 1459 and 1463. Sim-execution D42 is
reopened (its D85). §7's benchmark was played (§7.2) and Mark chose shipyard
for realized individuals (1463, sim-execution D86). E9 still waits on
whether the record of note wants hand-written stores.

**For:** Mark's 2026-12-25 objections to an answer that argued for one
id-keyed record of every entity from sim-execution D42 and a profile of fewer
than a hundred members. It sets his words against the doctrine, says what each
kind of state is and what storing it needs, names the transitions between
them and their invariants, says what is built, restates what D42 does and does
not govern, specifies the benchmark that chooses storage for realized
individuals, and lists the records that change and what only he can decide.
No name is coined (Naming 3): "the ambient", "the soup", "of note", "legend",
"individual", "population", "foreground" and "the tier line" are the
doctrine's.

Sources read: `vision.md`; `doctrine.md` (Schema 2, 3 and 12; Processes 1, 5,
6, 7 and 18; Record 2, 3, 4 and 7; Directing 5; Stack 3, 4, 7 and 12; Host 5;
Naming 2); the sim plan's S4; the sim execution plan's D42, E4, E5, E9 and
its findings of 2026-10-28 and 2026-10-31; rulings 29 and 481 to 484; the
code named in §5; the published pages of ten Rust ECS libraries (§7.1).

## 1. In Mark's words

On the profile:

> "the where a tick goes analysis is not long-term dispositive of the type of
> game that we want to make, because that test is not testing that state"

> "probably what we're going to do is we're going to build on what we have
> right now, and then we're going to realize that, oh, once we have reached
> some level of sophistication, that we have a lot of problems."

On identity:

> "The things that need to be the same are smaller than the subset of all
> entities in a sim world"

> "most of the entities in a sim world are absolutely meant to be garbage
> collected"

> "for that to be the basis of forking and reconciling forks would long-term
> mean that the game could not be performant"

On what persists:

> "maybe remarkable things persist in history and you store and keep those,
> much like you wouldn't want to manage an entire population's worth of
> individuals' decisions, right? You would instead want to manage a subset of
> subjects and their decisions in a performance-oriented manner, and then let
> a population be you know, calculating things in a gestalt manner"

On the description (`PROJECT_DESCRIPTION.md`):

> "You can alter the rules by which entities, effects, processes, and
> site/region/world environments are generated with a lightweight ECS"

## 2. What the doctrine already holds

Each of his points is a standing statement. The answer he objected to
contradicted them.

| Statement | Holds | For storage |
| --- | --- | --- |
| Schema 12 | A world is a seed, its rules and the asserted facts; everything else is derived on demand and may be discarded; an entity is its seed plus the history that touched it | Storage follows what was asserted. Nothing is stored for merely existing |
| Processes 18 | Hundreds of thousands of things are held by aggregating what is not foregrounded, scheduling due events, storing deviations and keeping conditions on places. Processing is the constraint, not memory | The count that costs processing is what is realized and due, not what exists |
| Processes 6 | Populations act without bodies or ids for every member. Everyone in a followed life's site is an individual; the sites around it are a tier between; elsewhere is population. Draw by seed, record attention, replay deterministically | Most members never have an id. A realized individual is a draw |
| Record 2 | The ambient is regenerated from basic facts; a thing of note carries a note; legend never fades. A thing of note is kept while a root reaches it, collected when nothing reachable could tell it from its regenerated self, and sheds in steps: the full individual, a stub an event names it by, then the event alone | Durable identity belongs to what is of note |
| Record 3 | Memory is local and fades | A note's life is its holder's |
| Record 4 | A fork founds a world; a branch returns as a proposal against the trunk; the parent keeps ambient history outside the grant; reunion surfaces contradictions affecting played outcomes | Reunion compares played outcomes and what is kept, not the ambient |
| Directing 5 | A near view can draw detail without asserting a history for everyone it shows | Being drawn does not make a thing of note |
| Schema 2, Naming 2 | A creature becomes a denizen when the record keeps it, names it or relates it | Noting is the act that gives durable identity |
| Stack 7, case 1317 | Peers replay recorded outcomes; between them each peer shows its own simulation and eases to the next | What lies between recorded outcomes need not be equal on every seat |
| Processes 1, Stack 12 | The foreground resolves in finer detail and hands back in the sim's terms; the sim records what it accepts | Realized individuals in play are the foreground's, and what they do reaches the record only as accepted outcomes |

## 3. Four kinds of state

| Kind | Holds | Identity | In a save | Replicated | At a reunion | Storage needs |
| --- | --- | --- | --- | --- | --- | --- |
| The record of note | Things of note and their notes, denizens, relics, tales, locations, legend; asserted and authored facts; accepted outcomes | Durable, never reused | Yes | Yes, as accepted records | Compared | Small beside the rest. Ordered by identity, hashed, read by key |
| Populations | Per group: habitat, lineage, subclade, form, stage, stocks and joint variation (Processes 6), with a count and masses | The group's | Yes | Yes | Compared as counts and masses | A row per group. Size follows the number of groups, not of members |
| The ambient | Realized individuals in followed sites and the tier between, the objects and effects around them, and the relations among them that nobody has noted | A draw (seed, group, attention), not an allocated id | No. It is regenerated | No. A seat shows its own between recorded outcomes | Not compared | The bulk of live entities. High churn, queries across several components, relations, components a pack declares, processes a pack scripts |
| The environment | The volume and the fields a place carries: terrain, material, conditions | Position | Deviations only (Schema 12) | Asserted edits, as records | Compared as asserted edits | By position, not by entity (Stack 5; Processes 4 and 5) |

Three consequences:

- A coating (ice, lava, electrified water, acid) is a condition on a place.
  It is field state that things read, and no entity stands for it. A trap
  someone built is an asserted fact; a hazard the world generated is ambient
  until something notes it.
- The count an entity store must carry is the number of realized
  individuals and objects under attention, summed over seats. It is bounded
  by attention, not by the world's size or the length of play.
- What a save, a hash, a handoff between games and a reunion cover is the
  record of note, the populations and the environment's deviations. Their
  cost follows what is of note and what was asserted.

## 4. Transitions and invariants

**Realizing.** An individual is drawn from its population by seed when
something needs one, subject to what is already asserted, and its share is
reserved once (E5). Attention is recorded so the draw replays.

**Noting.** A realized individual becomes of note when the record keeps it,
names it or relates it. Noting is a world event (Record 2). It assigns the
durable identity and writes the note.

**Collecting.** A thing of note is collected when no root reaches it and
nothing reachable could tell it from its regenerated self, counts and masses
conserved. It sheds in steps. A realized individual that was never noted
folds back into its population when attention leaves, after the tier band
(Directing 5).

Invariants the storage has to make checkable:

- **K1.** Nothing in the record of note or a population refers to a realized
  individual except by noting it. A handle from the ambient's store never
  appears in a save, a record or a message to another seat.
- **K2.** Regenerating a site's ambient from the seed, the rules, the
  asserted facts, the populations and the recorded attention yields a state
  that nothing reachable from a root can tell from the one collected (the
  sim plan's S4).
- **K3.** Realizing and folding conserve matter and counts (E5's
  done-condition).
- **K4.** A process over the ambient gives the same outcomes on replay.
  Draws are keyed by actor, tick and process (E2), and interacting writes
  merge in key order (482), so the outcome does not depend on the order a
  store happens to iterate in. This follows from Processes 6 and E2 and is
  not itself ruled.
- **K5.** A pack's script changes the record only through an accepted act: an
  outcome handed back (Processes 1) or a noting.

Cases the design has to answer:

- An unnamed creature carries a relic. The relic is a root; the carrier is
  kept as far as the relic's note needs it and no further.
- A due event names a realized individual. The event is a root until it
  fires or lapses.
- Kin and dependent young of a noted individual (Processes 6).
- Attention leaves during an interaction: the interaction's outcome is
  handed back or dropped whole, never half.
- The host changes mid-session: the new host regenerates the ambient under
  K2, or the old host passes it along outside the record. Open.
- Two seats attend the same site: one ambient on the host, or one per seat
  eased at recorded outcomes (Stack 7). Open for the tabletop.

## 5. What is built

Read in the code on 2026-12-25.

- **Populations.** `Population` is a map from a first id to a `Cohort` with a
  count; ids come from a counter that only rises
  (`shared/cosmograph/src/population.rs`). Every `Cohort` shares one
  `Entity`.
- **Collection.** `Simulation::collect` restricts the population to what the
  roots reach and folds only exactly equivalent state
  (`shared/cosmograph/src/simulation.rs`). Graded collection is not built
  (S4).
- **Bands and frames.** Far members fold into bands where a world declares
  banding, and a camera frame roots its posed members (E4a, E5, each built in
  part). `TierLine` is exported from `directing` and nothing outside its
  module uses it.
- **Stores.** `shared/cosmograph/src/store.rs` has `ReadStore` and
  `SparseStore`. Their one user outside tests is Mesocosm's scene projection
  (`mesocosm/crates/mesocosm-genet/src/played/components.rs`). No field has
  left `Entity`.
- **An ECS.** None. Rulings 481 and 484 chose hecs behind a boundary crate in
  Mere for the near tier; no manifest in isocosm, mere or graphshell depends
  on hecs.
- **The tabletop.** Every accepted act is a record in the campaign's ledger.
  The `.cosm` file holds a checkpoint of the whole world and the records
  since; the `.cosm.history` file keeps every earlier record
  (`crates/isonetry/src/family/ledger.rs`). Nothing in a campaign is ambient
  today: a villager nobody has touched is a body in the saved world.
- **Scripting.** Edition rules run in Lua through Didgeridoo in
  `isocosm-system`. No pack declares a component or a process over entities.

## 6. What D42 governs

D42 (2026-10-31) put the sim's record in a store per component keyed by the
sim's identities, and ruled that no ECS crate holds the record, for three
reasons: an ECS allocates and reuses its own ids, iterates in storage order,
and has no row standing for many members.

Those reasons hold for the record of note and the populations. They say
nothing about the ambient, which has no durable ids (K1), does not need a
fixed iteration order (K4) and is made of individuals. D42 was written when
the record was the only store in view, and E9 followed it by planning to move
every field of `Entity` into hand-written stores.

Reopened (case 1459, sim-execution D85):

- **Scope.** D42 governs the record of note and the populations. It does not
  decide where realized individuals live.
- **Whether its stores are wanted.** With the ambient elsewhere, what is left
  in the record is small and read by key. Whether four hand-written stores
  serve that better than the maps the record has today is undecided, and E9
  waits on it.
- **Pack-declared components.** D42 interned data-defined accounts as
  columns in the record. Components a pack declares for realized individuals
  belong with the ambient's store.

Rulings 481 (hecs), 482 (the sim and the mode host schedule; an ECS is
storage) and 484 (a boundary crate in Mere holds the ECS, with a side table
from the sim's keys to its entities) stand. 483 takes a projection's diff
from the record's receipts so that an ECS is never a second source of truth;
the ambient writes no receipts, so a projection of it needs the store's own
tracking, and 483 is touched to that extent. 481's bench compared hecs and
shipyard at 10,000 entities on iteration, spawn, add and remove; it did not
test runtime-declared components, relations, scripts or the scales below, so
§7 measures again and may confirm or replace it.

## 7. The benchmark that chooses

This section is what was asked for. §7.2 says what was built and played on
2026-12-25 and 26, where that differs, and what it showed.

**What is chosen:** the store for realized individuals and the objects and
effects around them.

**Requirements a candidate must meet before it is timed:**

- **R1.** Components declared at run time from a pack file, with no Rust type
  per component.
- **R2.** Relations between entities (member of, located in, carried by), or
  an index that answers the same queries.
- **R3.** Queries over two to four components, and a way for a projection
  to learn what was added, changed and removed.
- **R4.** Storage only: it runs under the sim's and the mode host's
  scheduling (482).
- **R5.** A handle is never needed outside the store (K1): entities are
  created from a draw key and found by it.
- **R6.** A Lua process can read and write matched entities in batches
  through Didgeridoo.
- **R7.** Builds for the web (case 29) and adds no toolchain the wing does
  not already have, or the cost is stated.
- **R8.** License compatible with the layer it sits in (Licensing 3).

**Candidates.** See §7.1.

**Workload.** One description, independent of storage, played by each
candidate:

- N realized individuals over S followed sites, with N at 10,000, 100,000
  and 1,000,000. The numbers are proposed, not ruled: Processes 18 says
  the sim holds hundreds of thousands of things, and no record states how
  many are realized at once.
- 50 component kinds declared from a pack; an individual carries 6 to 12.
- 30 processes, each a query over two to four kinds, a third of them
  following a relation.
- Per tick: 5% of individuals gain or lose a component, 1% fold and 1% are
  drawn, 0.1% are noted.
- A third of the processes written in Lua.

**Measured:** time per tick by process; memory per individual; draws and
folds per second; time to regenerate one site's ambient; whether the
regenerated ambient passes K2; whether a replay of the same recorded
attention gives the same handed-back outcomes (K4); build for the web.

**Compared against:** the hand-written stores of D42 and E9 played on the
same workload, so the choice between writing a store and adopting one is
measured rather than argued.

**Decides:** a candidate that fails a requirement is out. Among the rest the
measurements go to Mark with the speed bar they are held to (sim-execution
D73 and D74, stated by tier).

**Where it lives:** `shared/entity-store-bench`, a workspace of its own,
because it plays stores without the sim. The store that is chosen sits
behind 484's boundary crate.

### 7.1 Candidates

Read on 2026-12-25 from each project's published documentation, source and
release archive, before anything was built. "Not found" means the pages read
did not show it. §7.2 has what each needed in code, which corrects this
table in places: shipyard's run-time kinds use its own sparse set and no
storage written here, and edict's use an interface it does not publish.

| Candidate | Release | R1 components at run time | R2 relations | R3 tracking | R5 create at a chosen key | R7 web and toolchain |
| --- | --- | --- | --- | --- | --- | --- |
| hecs | 0.11.4, 2026-12-14 | Not found. A column batch takes a `TypeInfo`, which still needs a Rust `TypeId` | None | `ChangeTracker`, which compares against a stored copy | `spawn_at`, `reserve_entities` | Pure Rust. Web build not confirmed |
| shipyard | 0.11.5, 2026-07-10 | Only through a storage the caller writes (`add_custom_storage`) | None built in | Insertion, modification, deletion and removal | `World::spawn(EntityId)` | Pure Rust. Its CI builds for the web |
| flecs through `flecs_ecs` | Crate 0.2.2, 2025-11-17, bundling C 4.1.2. C library 4.2.0, 2026-11-04 | Yes: `component_untyped_named` with members | Pairs of a relation and a target, with or without data; `ChildOf` | Per table and column, not per entity | `make_alive`; id ranges | A C99 library compiled by `cc`. Web build described as in progress. The crate calls itself alpha with known soundness issues |
| bevy_ecs alone | 0.20.1, 2026-10-28 | Yes: `register_component_with_descriptor`, `insert_by_id`, through unsafe calls | One target per relationship type; `ChildOf` | Change detection, removed components, lifecycle events | `spawn_at`, with a documented warning for ids its allocator has not issued | Pure Rust. The repository's CI has a web job |
| edict | 1.0.0-rc10, 2026-07-24, a pre-release | Not found. Registration needs a Rust type | Relations between entities; child-of | Per-component epochs | `spawn_at`; id ranges; ids are never reused | Pure Rust. Web build not confirmed |
| Hand-written stores | D42, E9 | By construction | By construction | The record's receipts | By construction | Pure Rust |

All five are MIT or MIT OR Apache-2.0 (R8). hecs is storage only; the others
ship a scheduler that R4 leaves unused.

Not played: evenio, sparsey, the Rust `apecs`, legion and specs. None showed
both run-time components and relations, and evenio, `apecs`, legion and specs
have had no release since 2024 or earlier.

What the reading says before anything is timed:

- hecs, which 481 chose, shows neither R1 nor R2. 481's bench did not ask
  for either.
- flecs is the only one that shows R1 and R2 as shipped. Its Rust binding is
  the least settled of the five, and it brings a C compiler into the build.
- bevy_ecs shows R1 and a narrower R2. Its world serialization and its Lua
  scripting crate depend on the rest of Bevy and are not used.
- shipyard and edict each need a store or a registration path written here
  to meet R1.
- None ships a Lua binding. R6 is written here through Didgeridoo for
  whichever is chosen.
- Only evenio states that its iteration order is deterministic. K4 is met by
  draw keys and merge order, not by a store's order.

### 7.2 What was played and what it showed

Played by `shared/entity-store-bench` on a 10-core Mac with 16 GB. Its README
says what each clock covers, what each check shows and how to run it. The
reports are in `Code/output/isocosm-vtt/entity-store-bench-20261225/`, and
`runs.py summary` prints every table from them. There are 462 runs: ten
stores, two packs, three sizes.

**Where it differs from §7:**

- **Two packs.** `many-sets` draws each individual's kinds separately, as
  §7's workload reads: 8,834 distinct sets of kinds among 10,000
  individuals, 70,284 among 100,000 and 485,021 among 1,000,000. `few-sets`
  draws the kinds once for each of 64 groups and has under 1,000 sets at
  every size. It differs in two more ways: a kind declared for 35% of
  individuals is held by about 24% and one declared for 5% by about 8%, and
  four of the twenty whole-population processes, one of them Lua, find no
  rows. Which pack is nearer the game is not ruled (§9).
- **Folding and drawing.** Half is single individuals and half is whole
  sites of 500 leaving and entering attention.
- **Scripts.** Ten of the thirty processes are Lua, run through Didgeridoo
  in batches of 4,096 rows.
- **K2 is not tested.** It needs the sim's roots (S4).
- **K4 is not shown.** No process here has two rows writing one target, so
  equal outcomes say nothing about order.
- **The web build is a type check** for `wasm32-unknown-unknown`. Nothing was
  linked or run in a browser.
- **Regenerating a site** is timed as its spawns and carrier links, without
  drawing the parts.
- **The processes are arithmetic on words, not sim rules.** A tick here is
  not a sim tick.

**Each candidate as built:**

| Store names | Library | R1 kinds at run time | R2 relations | R3 tracking | R7 web type check | Unsafe blocks in the adapter |
| --- | --- | --- | --- | --- | --- | --- |
| `hecs` | hecs 0.11.4 | No. A bank of 64 by 4 compile-time types stands in | None; the adapter's ordered maps | Its `ChangeTracker`, exact, and a list of removals kept by the adapter | Passes | 5 |
| `shipyard` | shipyard 0.11.5 | Yes: its own sparse set under a storage id made at run time. The tracked kind is a typed component | None; the adapter's ordered maps | Its insertion, modification and deletion tracking, exact, played on the typed component only | Passes | 0 |
| `bevy`, `bevy-sparse` | bevy_ecs 0.20.1 | Yes, through its untyped interface | Relationship components for site and carrier | Change ticks the adapter stamps as it writes, and an `on_remove` hook that lists removals; exact | Passes | 49 and 6 unsafe functions |
| `edict` | edict 1.0.0-rc10 | No. The same bank of types, reached through an interface edict marks as not public | Its relations | Epochs through a `Modified` query, and a list of removals kept by the adapter; exact | Passes | 2 and one unsafe impl |
| `flecs`, `flecs-sparse`, `flecs-no-sweep` | flecs_ecs 0.2.2 | Yes | Pairs for site and carrier | By table column: it names more keys than changed when the tracked kind is quiet | Fails: the C source needs headers the target lacks | 37 and 4 unsafe functions |
| `paged`, `maps` | Written here | Yes | Fields with ordered indexes | A list of keys written at each change, exact | Passes | 0 |

Every adapter keeps its own index from a draw key to the library's handle
(R5), uses the library as storage only (R4) and serves Lua through the same
batch calls (R6). `paged` is a column of 4,096-slot pages for each kind, one
of the shapes D42 names. `maps` is one ordered map of whole individuals.
`bevy-sparse` and `flecs-sparse` keep the kinds not everyone has outside
the tables. `flecs-no-sweep` is `flecs` without its sweep of empty tables.
"Exact" under R3 means no changed key is missed and at most one key a tick
is named beyond those whose value differs.

**The stores did the same work**, as far as the checks reach. In each of
the 30 groups of runs (a series, a pack and a size) every finished run of
every store gave the same outcome digest, the checked runs ended with the
same state digest, and no run failed a conservation or tracking check. The
outcome digest covers about one written row in 1,024 and the group sums.
End state was compared only in the checked runs, which play 20, 10 and 3
ticks.

**Store time a tick**, native rules, mean of 400 measured ticks, in
milliseconds. A cell is the median of the runs used, one to three; every
cell at 1,000,000 is one run. An arrow gives the median of the first and of
the last quarter of the run where the last is a tenth or more above the
first; the table for 1,000,000 gives none. A number in brackets is the machine's load where it was above 3;
those runs have not been replayed on a quiet machine.

| Store | 10,000 many-sets | 10,000 few-sets | 100,000 many-sets | 100,000 few-sets |
| --- | --- | --- | --- | --- |
| `paged` | 0.41 | 0.38 | 6.4 | 5.8 [3.1] |
| `shipyard` | 0.51 | 0.47 | 11.3, 10.2 → 11.5 | 11.0 [3.3], 9.65 → 11.4 |
| `bevy-sparse` | 5.9, 2.9 → 8.7 | 0.51 | 118 [6.6], 54 → 173 | 8.8 [15] |
| `bevy` | 13, 7.3 → 16 | 0.84 | out of time after 327 ticks [13], 178 → 1,368 | 11.5 [20] |
| `hecs` | 32 [3.6], 17 → 47 | 1.66 | out of memory after 92 ticks [6.6], 610 → 2,419 | 25 [16] |
| `edict` | out of time after 185 ticks [3.2], 375 → 1,130 | 4.5 | out of time after 11 ticks [6.8], 12,093 → 22,108 | 18 [13] |
| `flecs-sparse` | 3.7 | 3.4, 3.1 → 3.4 | 71 [4.4] | 139 [8.2] |
| `flecs` | 17.5, 15.4 → 17.5 | 4.0, 3.0 → 4.0 | 319 [4.5] | 157 [8.2], 123 → 137 |
| `flecs-no-sweep` | 72, 26 → 115 | 8.4, 4.4 → 10.9 | out of memory after 80 ticks [7.2], 270 → 2,040 | 567 [20], 296 → 851 |
| `maps` | 5.0 | 3.6 | 132 | 128 [7.3] |

A run stops at 8 GiB of heap or at its time budget (150 s at 10,000, 300 s
at 100,000, 600 s at 1,000,000).

At 1,000,000 every timed run had the load between 4 and 51. The times do
not rank the stores. A stop on the heap limit does not depend on load; a
stop on the time budget does.

| Store | 1,000,000 many-sets | 1,000,000 few-sets |
| --- | --- | --- |
| `paged` | 400 ticks, 123 ms [4.1] | 400 ticks, 245 ms [23] |
| `shipyard` | 400 ticks, 342 ms [7.2] | 400 ticks, 342 ms [32] |
| `hecs` | out of memory in warm-up [6.7] | 400 ticks, 186 ms [14] |
| `bevy` | out of time after 25 ticks [5.0] | 400 ticks, 296 ms [28] |
| `bevy-sparse` | out of memory after 97 ticks [17] | 400 ticks, 402 ms [31] |
| `edict` | not populated in 600 s [15] | 400 ticks, 433 ms [38] |
| `maps` | out of time after 247 ticks, 2.2 s a tick [7.6] | out of time after 312 ticks, 1.8 s a tick [4.6] |
| `flecs-sparse` | out of time after 65 ticks [27] | out of time after 62 ticks [37] |
| `flecs` | out of time in warm-up [19] | out of time after 19 ticks [29] |
| `flecs-no-sweep` | out of memory in warm-up [30] | out of memory after 8 ticks [49] |

**Folding, drawing and sites**, native rules on many-sets; few-sets is
within a tenth of these for the three stores named:

| Store | Individuals | Spawns a second | Folds a second | Collect a site of 500, ms | Realize it, ms |
| --- | --- | --- | --- | --- | --- |
| `paged` | 10,000 | 5.5 million | 3.5 million | 0.13 | 0.09 |
| `shipyard` | 10,000 | 3.5 million | 1.5 million | 0.30 | 0.14 |
| `maps` | 10,000 | 4.5 million | 2.6 million | 0.15 | 0.10 |
| `paged` | 100,000 | 3.0 million | 2.0 million | 0.22 | 0.16 |
| `shipyard` | 100,000 | 1.8 million | 0.58 million | 0.76 | 0.26 |
| `maps` | 100,000 | 3.0 million | 1.4 million | 0.28 | 0.13 |

On many-sets at 10,000 `hecs`, `bevy`, `bevy-sparse`, `flecs` and
`flecs-no-sweep` spawn 200,000 to 600,000 a second and realize a site in 0.9
to 2.8 ms; `flecs-sparse` spawns 1.6 million and takes 0.46 ms; `edict`
spawns 1,164 and takes 481 ms. On few-sets at 10,000 every store spawns 1.2
to 5.5 million a second and realizes a site in under 0.7 ms.

Of `shipyard`'s 11.3 ms a tick at 100,000 on many-sets, 6.2 ms is the
whole-population walks, against 2.0 ms of `paged`'s 6.4. Its carried walks
take 0.69 ms against `paged`'s 1.00.

**Memory an individual**, heap, over runs of at most 400 ticks:

- `maps` 0.66 to 0.75 KB, `shipyard` 0.83 to 1.05 KB and `paged` 1.09 to
  1.34 KB after the first 25 ticks, on both packs at every size.
- On many-sets at 10,000 the table stores grow at every mark. After 400
  ticks: `hecs` 330 KB, `flecs-no-sweep` 346 KB, `bevy` 104 KB,
  `bevy-sparse` 50 KB; `edict` 96 KB when it stopped. `flecs` levels near
  8.5 KB (8.3 at 100,000). `flecs-sparse` is 3.9 KB after 400 ticks and
  still rising.
- On few-sets `hecs`, `edict` and `bevy` cost a fixed amount for each set,
  so they are large at 10,000 (6.5, 4.0 and 3.4 KB) and the three smallest
  at 1,000,000 (`bevy` 0.51 KB, `edict` 0.60, `hecs` 0.66; `maps` is 0.74
  and `bevy-sparse` 0.82). Their heap still rises slowly at every mark.

**Scripts.** With ten processes in Lua the time inside the Lua machine is
the same for every store: 5.7 to 6.3 ms a tick at 10,000, 58 to 64 ms at
100,000 in the runs on a quiet machine, and 0.57 to 1.2 s at 1,000,000 on a
busy one. At 10,000 and 100,000 that is seven to ten times `paged`'s whole
store time in the same runs. On many-sets, filling and taking back the
batches costs `paged` 0.21 ms a tick and `shipyard` 0.25 ms at 10,000, and
2.4 and 4.0 ms at 100,000; few-sets gives 0.19 and 0.23, then 2.2 and 3.9.
In the scripted runs `shipyard`'s store time is the lower of the two at
10,000 (0.58 against 0.64 ms on many-sets) and `paged`'s at 100,000 (8.4
against 10.8 ms).

**Tracking.** Every store names exactly the keys whose value changed when
the tracked kind is rewritten each tick. On a kind no process writes, the
other stores stay within one key a tick of what changed and the flecs stores
name more: at 100,000 on many-sets 431 keys a tick (`flecs`)
and 2,700 (`flecs-sparse`) where 173 changed, and on few-sets 4,256 and
8,573 where 392 changed. When every individual's tracked value changes,
reading the changes is `paged`'s second largest cost: 1.4 ms a tick at
100,000 on many-sets against `shipyard`'s 0.28 ms, and 1.2 against 0.29 on
few-sets. In the 100,000 runs that track a kind few hold, `paged` does not
pay that and its tick is 4.4 to 5.2 ms against `shipyard`'s 9.9 to 10.6 (and
22 in one run at load 4.9).

**What this shows:**

1. **A table for each set of kinds does not carry many-sets.** `hecs`,
   `bevy`, `edict` and `flecs-no-sweep` get slower and larger for as long
   as a run plays, and at 100,000 each stops on a limit. The number of
   distinct sets held stays level while their heap climbs, and hecs,
   bevy_ecs and edict have no call that frees a table nobody is in. No
   report counts tables, so the cause is read from the libraries' source.
   `bevy-sparse` grows too, more slowly: bevy_ecs makes an archetype for
   each set of components whatever their storage.
2. **On few-sets at 10,000 `hecs`, `bevy` and `edict` hold a steady tick.**
   `bevy` is 2.2 times `paged`, `hecs` 4.4, `edict` 12 and `bevy-sparse`
   1.3. At 100,000 and 1,000,000 every native-rule few-sets run was on a
   busy machine;
   `bevy` and `edict` stayed level there and `hecs` did not (31 → 13 ms at
   100,000, 135 → 220 at 1,000,000). `flecs-no-sweep` grows on both packs;
   read from the adapter, its tables are also divided by site and carrier.
3. **`paged` and `shipyard` are the fastest at 10,000 on both packs and at
   100,000 on many-sets**, with `shipyard` 1.2 to 1.8 times `paged`. At
   100,000 on few-sets the order is `paged` 5.8, `bevy-sparse` 8.8,
   `shipyard` 11.0 and `bevy` 11.5, all on a busy machine and at unequal
   loads. At these two sizes, from the first quarter of a run to the last
   `paged`'s tick rises 3 to 10% and `shipyard`'s 2 to 18%.
4. **flecs costs about 9 times `paged` or more under native rules and 5.6
   times or more in the scripted runs**, holds 3.8 to 9.2 KB an individual
   after 400 ticks with the sweep, and fails the web type check. The tick of `flecs` rises 6
   to 33% over a run.
5. **`maps` is steady and small** and costs 9 to 22 times `paged` under
   native rules at 10,000 and 100,000.
6. **Beside `paged` or `shipyard` at 10,000 and 100,000 the Lua machine
   costs more than the store**, and the two stores differ by 1 to 3% of a
   scripted tick. Beside some of the slower stores the store costs more
   than Lua: `hecs` 397 ms against 64 at 100,000 on many-sets.

Against sim-execution D73's bar (0.5 s guard, 0.1 s aim), which D74 states
for the near tier and no ruling applies to the ambient: at 100,000 the
store time of `paged` or `shipyard` and the Lua machine together are about
70 ms a tick; at 1,000,000 the Lua machine alone read 0.57 s or more on a
busy machine.

**What it does not show:**

- **Times at 1,000,000 and most at 100,000 on a quiet machine.** Those
  runs were not replayed.
- **Other ways to use each library.** Each adapter is one way. Not measured:
  hecs or edict with the kinds few hold kept outside the archetypes; hecs
  with changes listed by hand in place of its `ChangeTracker`, which is
  about 40% of its many-sets tick at 10,000 and adds an archetype for each
  set an individual with the tracked kind is spawned in; flecs with site and
  carrier as plain fields, with another sweep period, or with observers to
  name each changed entity; shipyard tracking a kind declared at run time.
  The README lists these.
- **A harness that suits a library better.** The `Store` trait hands one
  row at a time to a closure and spawns one individual a call, so a store
  that could lend whole columns or spawn in batches does not get to.
- **A harness that suits `paged` less.** `paged` was written for this trait
  and this pack: at most 64 kinds, fixed widths, one tracked kind. Sites are
  filled in one go and changes arrive in key order, which may favour pages
  and ordered maps; no run plays another order.
- **Threads, snapshots, queries by position, two seats on one site, and
  scripts that follow a relation or add and remove kinds.**
- **K2 and K4**, as above.

**By §7's rule** a candidate that fails a requirement is out. hecs and
edict fail R1. flecs fails R7 as checked; the cost of meeting it is a C
toolchain with headers for the web target, which was not tried. shipyard,
bevy_ecs and a hand-written store remain. Of those, bevy_ecs holds only
where the sets of kinds are few. Between shipyard and `paged`, at 10,000
and 100,000, shipyard's store time is 1.2 to 1.9 times `paged`'s in the
native runs, 2.1 to 2.2 in the runs that track a kind few hold (5.1 in one
busy run) and 0.9 to 1.3 in the scripted runs. The runs at 1,000,000 are
single runs at unequal loads and do not rank the two. 481 chose hecs for the
near tier from a bench that asked for neither R1 nor R2; for the ambient
these results do not confirm it. Between the two that remain Mark chose
shipyard on 2026-12-26 (case 1463).

## 8. Records that change

- **Sim execution plan:** D85 reopens D42; E9 carries a note that it waits.
  D86 records shipyard for realized individuals.
- **Sim plan S4:** unchanged in what it asks. K2 is its test; this brief
  makes it the condition for not saving the ambient.
- **Doctrine:** no statement changes yet. With shipyard chosen (1463), Stack
  is to gain what holds realized individuals, and Record 4 may gain what a
  reunion compares. Neither is drafted.
- **Tabletop plans:** the session network plan and the tabletop application
  plan assume every change is an accepted record. A campaign with ambient
  state changes that for what is not of note. Not planned here.
- **`PROJECT_DESCRIPTION.md`:** its "lightweight ECS" is §7's subject.

## 9. Only Mark can decide

1. The scales in §7: how many realized individuals at once the game is to
   carry, per seat and per table.
2. Whether a coating is always field state (§3), or some are entities.
3. Whether two seats in one site share the host's ambient or each run their
   own between recorded outcomes (§4).
4. Whether the tabletop's ordinary play, with no simulation module on, has an
   ambient at all, or every body on a campaign map stays an asserted fact as
   today.
5. What a reunion of two branches may ask a player about: only contradictions
   in played outcomes (Record 4), or also things of note one side collected.
6. Decided 2026-12-26, case 1463: shipyard. The question was which store
   holds realized individuals: shipyard, or a store written here
   in `paged`'s shape (§7.2). shipyard brings its sparse sets, views and
   tracking, and the key index, the site and carrier indexes and the
   registration of kinds are written here either way. Its tracking was
   played only on a compiled type standing for the one tracked kind;
   tracking a kind declared at run time was not tried. A store written here
   adds no dependency, could share its design with D42's record stores if
   those are wanted (§6), and `paged` as benchmarked is not that store: it
   has the limits §7.2 names.
7. Which pack is nearer the game: whether an individual's components are
   drawn one by one, so that most sets of kinds are held by one individual,
   or come with its group. bevy_ecs is a candidate only under the second.
