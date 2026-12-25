# What the sim keeps, and where its entities are stored

**Status:** 2026-12-25. Cases 1458 and 1459. Sim-execution D42 is reopened
(its D85) and E9 waits. No storage is chosen here; §7's benchmark chooses.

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

**Where it lives:** the sim's bench (Stack 4). The store that is chosen sits
behind 484's boundary crate.

### 7.1 Candidates

Read on 2026-12-25 from each project's published documentation, source and
release archive. None was built here. "Not found" means the pages read did
not show it. Confirming each requirement in code is the benchmark's first
step.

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

## 8. Records that change

- **Sim execution plan:** D85 reopens D42; E9 carries a note that it waits.
- **Sim plan S4:** unchanged in what it asks. K2 is its test; this brief
  makes it the condition for not saving the ambient.
- **Doctrine:** no statement changes. If the benchmark's choice is adopted,
  Stack gains what holds realized individuals, and Record 4 may gain what a
  reunion compares. Neither is drafted here.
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
