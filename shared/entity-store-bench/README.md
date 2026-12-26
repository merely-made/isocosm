# entity-store-bench

Plays one workload of realized individuals on several entity stores and
measures each. It is the benchmark of
[the keeping brief](../../design_docs/2026-12-25_keeping_and_entity_storage_brief.md),
§7: it chooses what holds the ambient (realized individuals and the objects
and effects around them), not the record of note.

It is its own Cargo workspace and no other crate depends on it.

## What is played

Two packs:

- [`workload/ambient.toml`](workload/ambient.toml) draws each individual's
  kinds separately. 100,000 individuals then hold about 70,000 distinct sets
  of kinds, and about 61,000 of them hold a set nobody else has.
- [`workload/ambient_few_sets.toml`](workload/ambient_few_sets.toml) draws
  the kinds once for each group. Each group also has up to four kinds of its
  own, and each of its individuals holds each of those or not, half and
  half. There are then at most about a thousand sets.

The second pack differs from the first in more than the number of sets.

- A kind change flips one of the group's own kinds. In the first pack it
  gains one of the 46 kinds not everyone has with weight equal to that
  kind's share, or loses one with weight one minus its share.
- The shares differ. 64 groups are a small sample and each group's own
  kinds are half held, so at seed 9 the kinds declared on 35% are held by
  about 24% of individuals and those declared on 5% by about 8%.
- A join of several less common kinds can be held by no group. Four of the
  twenty whole-population processes, one of them scripted, visit no rows.
  The report gives the rows each process visits a tick.

Which pack is closer to the game is not ruled, so every result is given for
both.

Each pack declares:

- 50 kinds of component, each one to four 64-bit words. Four are on every
  individual (`mass`, `pose`, `vigor`, `form`); ten are declared on 35%;
  thirty-six on 5%. In the first pack those are shares of individuals. In
  the second they are shares of groups, apart from a group's own kinds. An
  individual has 6 to 12 kinds, at the start and after every change. A pack
  may declare at most 64 kinds.
- 30 processes. Twenty join a kind they write with one to three kinds they
  read, over every individual that has all of them; ten of those are Lua
  text run through Didgeridoo in batches of 4,096 rows. Three run the same
  join inside a tenth of the followed sites each tick, on average. Four
  write a kind on each carried thing that has it, from a kind on its
  carrier, where the carrier has that. Three sum the first word of one kind
  over each group's members, which is fewer kinds than the brief's two to
  four. In the first pack a query matches every individual, about a third,
  a few in a hundred, or about one in two hundred.
- Sites of 500 individuals at the start. As many sites are followed as hold
  the individuals asked for, and as many again are not followed. A site
  draws from up to 8 of the 64 groups.
- Rates per tick:
  - 5% of individuals gain or lose a kind. The shares stay where they
    started at 100,000 individuals and above; the report gives the average
    share held for each declared share at the start and the end. At 10,000
    the second pack's shares move by a point or two as sites turn, because
    the groups in the followed sites change.
  - 0.5% are picked to move to a neighbouring followed site. A carried one
    stays; the others take what they carry.
  - A fifth of individuals are things that can be carried. 0.5% of
    individuals are picked each tick, and those that are things (about 0.1%
    of all) are put down, or picked up by an individual in the site that is
    not a thing. Half of the things that arrive during play arrive carried.
    At the start 40% are, which is where the share settles at these rates.
  - 0.5% fold back into their group one by one, and as many are drawn into
    followed sites.
  - 0.5% of followed sites leave attention whole: everyone there folds. For
    each, a site that was not followed is realized with as many individuals:
    its noted individuals who folded there first, then fresh draws.
  - 0.1% are noted.

The brief's §7 says 1% fold and 1% are drawn each tick. Here half of that is
single individuals and half is whole sites. At 10,000 individuals there are
20 followed sites, so a site turns in about one tick in ten and the median
tick has none; the mean has them.

The tracked kind is `pose`, which a process rewrites on every individual
every tick, so in the main runs the tracked changes are every realized key.
The runs that track `rare_18` (rewritten on its holders every tick) and
`rare_00` (written by no process, so it changes only by kind changes,
arrivals and folds) measure smaller change sets. Both are declared on 5%.
On the first pack about 5% of individuals hold each. On the second, where
some groups have them among their own kinds, about 8% hold `rare_18` and
about 10% hold `rare_00`, so the two packs' tracked runs are not the same
size.

No store names a kind. The generator in `src/pack.rs` names them, and the
harness knows only that the first kind is mass. A store learns the kinds
when the pack is read. The `pack` command writes a pack again from a seed
(through the build wrapper, `run --release -- pack 9 workload/ambient.toml`,
and with `grouped` after the file for the second pack). A test fails if a
file and the generator differ.

## What the harness keeps, and what a store keeps

The harness (`src/table.rs`, `src/play.rs`) keeps what the brief calls the
populations and the record of note: for each group a count and a pool of mass
not realized, a note for each noted individual, and for each site the noted
individuals who folded there. It decides every draw, fold, change and noting
from the seed, the tick and the key, so the same run asks every store for
the same things. Folds, kind changes, moves, carrying and noting are applied
in key order. Draws spawn in the order they are drawn, each in a group
picked by a hash, so their keys rise only within a group.

A store (`Store` in `src/lib.rs`) keeps realized individuals only: their
kinds, their site, their group, what carries them, and which keys changed in
one tracked kind. An individual is found by its draw key (group and serial).
The store's own handle never leaves the store. A store is told which kinds
every individual has, and may use that to choose how each kind is stored.
After the tracked changes are read each tick the harness calls `tidy`, which
a store may use for upkeep; only `flecs` and `flecs-sparse` do.

A spawn's parts are in rising kind order with each kind once, and the
harness asserts it. What carries is never itself carried.

## Stores

| Name | What it is |
| --- | --- |
| `maps` | One ordered map from key to a whole individual, each individual behind its own `Arc`. The sim's population record is also an ordered map, of cohorts with counts and not of individuals. |
| `paged` | A column of 4,096-slot pages behind `Arc` for each kind, one of the store shapes sim-execution D42 names. Unlike D42 it lists members in slot order, not identity order, and has no interval or sparse store. Freed slots are used again, lowest first. |
| `hecs` | hecs. A kind is one of a bank of 64 by 4 compile-time slot types, because hecs has no component without a Rust type. hecs has no relations: the site and carrier indexes are the adapter's own ordered maps. The whole-population and carried walks and the member sums are the adapter's own loops over hecs's archetype columns; the site walks fetch each resident with a hecs query. |
| `shipyard` | shipyard, with one of shipyard's own sparse sets for each kind, registered under a storage id made at run time, over a type of the kind's width. The tracked kind is instead a typed component padded to four words with the key, in shipyard's own storage with its tracking on. shipyard has no relations: the site and carrier indexes are the adapter's own. The process walks are shipyard views. |
| `bevy`, `bevy-sparse` | bevy_ecs with every kind in table storage, and with the kinds not everyone has in sparse sets. Kinds are registered at run time through its untyped interface. Site and carrier are bevy relationships, with one entity for each site. The process walks and the reading of changes are the adapter's own loops over bevy's tables and sparse sets; a bevy query only lists the matching tables, or the matching archetypes where a sparse kind is involved, except in the site walks, which fetch the residents through it. |
| `edict` | edict. A kind is one of a bank of 64 by 4 compile-time slot types, reached through an interface edict marks as not public. Site and carrier are edict relations. The process walks are edict views. |
| `flecs`, `flecs-sparse` | flecs through `flecs_ecs` with every kind in tables, and with the kinds not everyone has marked `DontFragment`. The tracked kind stays in tables in both, because the change detection used is by table column. Each tick `tidy` calls `ecs_delete_empty_tables`, which deletes a table the third time it finds it empty. |
| `flecs-no-sweep` | `flecs` without that call, so empty tables are kept. |

Each library store is behind a cargo feature named for the library;
`every-store` builds all. Beside its name each store states in three
constants how it meets the brief's requirements for kinds declared at run
time, relations and change tracking; the report prints them.

hecs, bevy_ecs and edict have no call that frees an archetype nobody is in.
No report counts archetypes or tables, so where a result is put down to
their number, that is read from the library's source and the growth in
memory while the number of distinct kind sets held stays level.

What adds archetypes or tables beyond the kind sets:

- **Carrying.** hecs (a `Carrier` component of the adapter's), bevy_ecs and
  edict (their relation components) put a carried thing, and in bevy_ecs and
  edict its carrier, in another archetype. `paged`, `maps` and `shipyard`
  keep the carrier as a field.
- **flecs pairs.** Site and carrier are pairs that fragment tables. In
  `flecs` and `flecs-no-sweep` a table is a kind set in one site with one
  carrier, so on the second pack they have many more tables than the pack
  has kind sets. In `flecs-sparse` the kinds not everyone has do not divide
  tables: a table is one site with one carrier, divided further only by the
  tracked kind when not everyone has it. This is read from the adapter; no
  report counts tables.
- **hecs's `ChangeTracker`** adds a component of its own to each entity it
  has seen with the tracked kind. A spawned individual that has that kind
  leaves its first archetype empty beside the one it moves to.

## What is measured

```sh
entity-store-bench run <store> <individuals> <ticks> <pack file> \
  [native] [checked] [warm=<ticks>] [track=<kind>] [budget=<seconds>] [heap=<gibibytes>]
```

prints a report in TOML. `native` runs the scripted processes by the native
rule. `checked` adds the checks that walk the whole store and the state
digest; its timings are not for use.
`warm` plays ticks that are not measured first. `track` names the tracked
kind in place of the pack's. `budget` and `heap` stop a run that takes too
long or holds too much, between sites while populating and between ticks
after, and the report says where it stopped. `heap` does nothing off macOS.

- **Store time a tick.** Processes, noting, kind changes, relation changes,
  folds, spawns, reading the tracked changes and `tidy`. The clocks stop
  around the store's calls. A process's clock runs for the whole walk, so it
  includes the rule's arithmetic on each row, which is the same for every
  store. A fold's clock covers reading what the individual carries, putting
  those down, reading its parts and site if it is noted, reading its mass,
  and the despawn. A relocation's covers the read that says whether the
  picked individual is carried (it stays if so), the reads that find its
  site and what it carries, and the harness's search for the next site.
  These clocks include the harness's small sorts on those paths. Left out:
  the Lua machine, the harness choosing whom each change falls on (which
  reads `keys`, `kinds_of`, `keys_in_site`, `carrier_of` and `site_of`),
  drawing parts and values, and the harness's own accounts.
  The report gives the mean and the median tick, the median of the first and
  of the last quarter of the run, the slowest tick, the median of the ticks
  since the mark before at each mark (25, 50, 100, 200, 400 and so on,
  counted after warm-up), and the mean by part and by process.
- **Scripted processes** in three parts: the store filling the rows, the
  Lua machine, and the store taking the rows back. Only the first and third
  are store time, in the total and in the process's own line.
- **Rates** for kind changes, relation changes, folds and spawns. The spawn
  clock covers only the store's `spawn`. A relation change is one move
  (the mover and all it carries count as one), one thing picked up or put
  down, or one arriving thing given its carrier; the carriers set when a
  whole site is realized are counted with that site instead.
- **Memory an individual**: after populating, at each mark, and at the end.
  On macOS it is the growth in bytes in use in the process's malloc zones,
  which counts what Rust and what a C library allocate, less the harness's
  notes. Only a `native` run that is not `checked` gives it at the marks. At
  the end it is read before the run's last check and with the scripts
  dropped; a scripted run still reads 130 to 200 kilobytes higher in all
  than the same native run, from a cause not found, so memory is taken from
  native runs. Off macOS it is not measured. A store that never frees an
  archetype can keep growing for as long as a run is played, so a figure is
  given with its tick. The growth of the process's physical footprint is
  printed beside the start and end figures; it is not adjusted for the
  harness's notes, on other Unix it is the growth in peak resident size, and
  on Windows it is not measured.
- **Collecting and realizing a site**, as the mean over the sites that left
  and entered attention. Collecting is listing the site's keys and folding
  each. Realizing is the spawns and setting what carries the arriving
  things; drawing their parts is not in it.
- **Tracked keys a tick**, counted once each, and with `checked` how many
  values really differed.
- **The shape of the run**: distinct kind sets, mean kinds an individual,
  how many are carried and the average share held for each declared share,
  at the start and the end; least and most kinds an individual at the end.

## The checks, and what they do not show

In every run:

- A digest of every outcome handed back. Equal digests show that two stores,
  or two runs, handed back the same outcomes for the same ticks. About one
  written row in 1,024 is handed back, with every group sum, so this
  compares a sample of the values written.
- `mass_conserved` and `members_conserved`. No process writes mass, so the
  first shows that the mass word survives spawn, read and despawn and that
  the harness's accounts balance. The second compares the store's count plus
  those waiting with the start.
- `notes_matched` equals `notes_returned`: a noted individual realized again
  reads back with the parts it was noted or folded with, at the site it
  folded in. A note does not hold what carried it.
- `site_comes_back`: one site folded whole and realized with the same keys
  lists the same keys. Their kinds and values are not compared; the noted
  come back as noted and the others are drawn afresh.

With `checked`:

- A digest of the state the ticks left: every individual's site, group,
  carrier, kinds and values, and the harness's accounts and notes.
- `members_agree`, at the end of the run: for every kind, the keys
  `each_member` visits are the keys whose `kinds_of` names it, and every key
  has mass.
- `tracking_complete`: every key whose tracked value differs from one tick to
  the next was reported. A store may report more; `tracked_a_tick` beside
  `differing_a_tick` shows how many more.

The digests do not show the brief's K4. Apart from the group sums, which are
integer additions, no process here has two rows writing one target, so
visiting rows in another order cannot change an answer.

The 18 tests in `tests/` are run in release. Where a test plays a short run
it is 3,000 individuals for 8 checked ticks with site turnover and noting
raised so that both happen.

- `conform.rs`, 9 tests.
  - The pack files are the generator's.
  - Every built store, on both packs, hands back the same outcomes and ends
    in the same state as `maps` and passes the checks above.
  - Every built store repeats itself on a second run, first pack only.
  - The Lua processes agree with the native rules, on `maps` and the first
    pack only.
  - On both packs, at 10,000 individuals for 16 ticks, a kind few have is
    tracked completely by every built store while it is inserted, removed
    and written.
  - On `maps`, both packs: the short run has outcomes, notes, a site that
    turned, noted individuals who came back, carried things and tracked
    differences, and the second pack has under a quarter of the first's
    kind sets.
  - On `paged` at the packs' own rates: every process of the first pack
    visits rows (10,000 individuals, 32 ticks), and over 400 ticks at 30,000
    individuals on both packs the kinds an individual, the shares, the
    carried and the distinct sets stay within bounds set from runs of 100,
    400 and 1,600 ticks. That compares the start with the end, so a drift
    that rose and came back would pass.
- `mutant.rs`, 7 tests: a copy of `paged` that withholds the tracked keys
  touched only by a spawn, a despawn, an insert, a remove, or a write
  through `each`, `each_in_site` or `each_carried` is caught by
  `tracking_complete` in each case, on both packs. This shows the check can
  fail. It says nothing about how any other store tracks.
- `semantics.rs` with `upkeep/`, 1 test: each operation of the `Store` trait
  on about twenty individuals, for every built store, on the first pack
  only, tracking a kind everyone has and then a kind not everyone has, with
  answers compared to a model through repeated `tidy`, emptying and
  realizing again. It shows nothing about large tables, and whether `tidy`
  deleted anything is not observed.
- `stops.rs`, 1 test, `paged` on the first pack: a run stopped by its budget
  while populating or warming up still returns a report, with no result for
  a check it did not make; a run with nothing left to do is not stopped; a
  run of no ticks returns a report.

Not tested here:

- The brief's K2, that nothing reachable from a root can tell a regenerated
  individual from the one collected. That is the sim plan's S4 and needs the
  sim's own roots.
- K4 with writes that meet.
- Snapshots. `maps` and `paged` hold their rows and pages behind `Arc` and
  nothing here takes a copy. `maps` pays for an allocation an individual in
  its time and memory; nothing is credited for the copy that buys.
- Relations other than one carrier for a thing, a site and a group.
- Scripts that follow a relation, or that add, remove or note.
- Kinds declared after a store is made, more than 64 kinds, and components
  that are not whole words.
- Queries by position, threads, and two seats on one site.
- Running on the web. `check --lib --target wasm32-unknown-unknown` passes
  for the hand-written stores, the script machine, hecs, shipyard, bevy_ecs
  and edict, each alone. It fails for flecs, whose C source needs a C
  library's headers that the target does not have; `flecs_ecs` says web
  support is in progress. A pass is a type check: nothing was linked or run
  in a browser, and the harness's own clock does not work on that target.
- Other orders of work. Serials rise within a group, a site is filled in
  one go, and each tick's folds and changes are applied in key order. An
  ordered map and a paged column may do better under that than under
  scattered keys.
- Spawning or despawning many at once. The trait takes one individual a
  call.
- Other ways to use each library. Each adapter is one way, and these were
  not measured:
  - hecs or edict with the kinds few hold kept outside the archetypes.
    Neither has sparse storage, so here every kind is an archetype
    component.
  - hecs with changes listed by hand as `paged` does, in place of its
    `ChangeTracker`, which hecs's documentation calls a good fit for
    entities that are visited anyway and components that are fast to clone
    and compare.
  - A tighter hecs adapter. Its member sums walk every archetype, where its
    whole-population and carried walks keep a list of the matching ones,
    and its site walks fetch each resident by a query.
  - flecs with site and carrier as plain fields, with relations that do not
    fragment, with the walk over carried things not cached, with the
    empty-table sweep at another period than every tick, or with `OnSet`
    observers to name each changed entity. Read from its source and not
    measured: in the table stores flecs marks a cached traversal query to
    be matched again when a carrier gains or loses the kind the query
    reads, or an entity is deleted for which a table of things it carried
    still exists, empty or not.
  - shipyard tracking a kind declared at run time. Its tracking was played
    on one compiled type that stands for the tracked kind; the storages
    registered at run time are untracked.

Two things about the `Store` trait shift cost between stores. It has no join
that only reads, so a scripted process fills its rows through the writing
join and a store marks those rows written. And it hands one row at a time to
a closure, so a store that could lend whole columns does not get to.

The workload is a description of load, not a sim. Its processes are
arithmetic on words. Its kind shares and rates are in the pack, the share of
things and of carried things is in the harness, and none is ruled.

## Running

From this directory, through the build wrapper:

```sh
python3 /Users/markik/Code/tools/build_storage.py build --lane isocosm-vtt \
  --cwd /Users/markik/Code/repos/isocosm/shared/entity-store-bench -- \
  test --release --features every-store
```

`python3 runs.py play <binary> <folder>` copies the binary into the folder
and plays every store at 10,000, 100,000 and 1,000,000 individuals on both
packs, one run at a time, writing each report with a note of the machine's
load. Run one `play` on a folder at a time. A folder holds the reports of
one binary and one pair of packs: `play` refuses a folder whose
`made_of.json` names others. For each store, pack and size it asks for:

- a native-rule run of 400 measured ticks at every size, so that memory by
  tick can be compared; a budget or the heap limit can stop a run sooner;
- a shorter scripted run, which has its own table;
- a checked run, and at 10,000 and 100,000 a checked run tracking each of
  `rare_18` and `rare_00`;
- at 100,000, a native-rule run of 200 ticks tracking each of those two.

A store whose native run stops while populating is not asked for the other
runs of that pack at that size. A native or scripted run is played three
times if the report used for its run 1 took under a minute; the tracked and
checked runs are played once. Before every run the binary and the run's
pack are hashed, after any wait for a quiet machine, and the series stops
if either has changed. A run that has not returned after three times its
budget and fifteen minutes more is killed and recorded as a crash.

Before a timed run it waits for the one-minute load to fall below 3, for up
to the number of seconds given as a third argument, counted over the whole
series (an hour if none is given), and then plays regardless. The load is
read before and after a run, not during it.

Every `play` makes two passes. The first plays every run asked for that has
no usable report: missing, unreadable, or played with other settings. The
second replays each timed run for which the report the summary would use
began or ended with the load above 3, whatever its outcome, if the load is
now below 3, waiting within the same allowance. It also plays anything still missing, such as the
repeats a replayed run 1 now calls for. Checked runs are not replayed for
load. Whatever stands in a report's place is copied beside it with `.was1`,
`.was2` and so on in its name before the new report replaces it, so a play
stopped part-way loses no report.

`python3 runs.py summary <folder>` prints the tables; `tables.py` lays them
out.

- For each run it uses one report, chosen from the run and its earlier
  plays: a finished one before a stopped or crashed one; among finished
  ones a quiet one before a busy one, then the lower load; among unfinished
  ones the one with the most measured ticks. A repeat on disk is used
  whether or not run 1 still calls for it.
- Cells use a store's finished runs when it has any. Among those, in a
  timed series, only the quiet ones are used if there are any, for every
  value. A store whose runs used were all busy is marked `(busy)` in the
  tables drawn from that series.
- A cell is the median of the runs used, except that the slowest tick and
  the load are the highest of them, a mean also gives the least and most,
  and a site's cells use the runs in which a site turned.
- A store whose runs were played and none finished is marked `(stopped)` or
  `(crashed)`, by the unfinished run with the most measured ticks, and
  shows that run's figures, or empty cells if no run measured a tick.
- A store with a failing check in any report for a pack and size, the
  checked runs included, is marked `(failed check)` in every table of that
  pack and size.
- The Notes column names every report of the runs the series asks about
  that the row does not use (an earlier play, a busy run left out, a
  stopped or crashed repeat beside a finished one, a report for a run that
  is not asked for, an unreadable one, one made by another binary, pack or
  settings), a play stopped while its report was being written, and each
  run asked for that is missing. Other files in the folder are not read.
- Digests are compared within each series, pack and size, between every
  finished report of this binary, pack and settings, for every store. The
  checks are read from every such report and from stopped ones that got
  past populating.

## Unsafe code

[UNSAFE.md](UNSAFE.md) lists every unsafe operation, what the library
requires for it and what in the adapter meets that. shipyard needs none.
hecs has five blocks and edict two and an `unsafe impl`. bevy_ecs has 49
blocks, most of them in the walks over its raw tables, and flecs 37, since
its C interface is unsafe to call. The memory readings are three calls into
the C library.

The same file lists five things the `Store` trait's signatures allow that
the stores do not all bear: a spawn that names a kind twice, a spawn whose
parts are out of kind order, a carrier that is itself carried, a walk that
reads the kind it writes, and a closure that calls back into the store it
was given to. The harness does none of them.
