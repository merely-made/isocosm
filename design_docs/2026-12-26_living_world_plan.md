# New worlds that live on their own

**Status:** 2026-12-26, plan, reordered the same day (D1), nothing built. W1,
W2, W4, W8 and W6's Isocosm half can start now. W5, W9, W6's Mesocosm half
and W10 follow in the [order](#order). W3 and W7 wait for Mark
([Waiting](#waiting-for-mark)). Checked against main at `968e266`; the
parts new in the reorder at `2034ef9`.

**For:** whoever implements the next stretch, written for a Codex handoff.
The population day step, the tiers and the addresses are built and off by
default. This plan gives every way into Mesocosm the same new world, turns
the day step on in it, lets time pass quickly when nothing needs the player,
makes the world hold its life for years, shows it on the map, and offers it
to an Isocosm campaign as a choice. It ends with the movement rule that
Mordial and the populations share. **Not here:** the store for realized
individuals (case 1463, sim-execution D86), saved state in place of replay,
the tabletop's generated pieces, Mordial's epoch conversion (its section D),
and Eponym, whose first job when it resumes is to start from this same new
world.

It serves the [vision](vision.md): populations act in their own right, and
the world goes on without the player.

Paths are relative to the repository. `cg/` is `shared/cosmograph/src/`.
Code samples are illustrative, not compile-ready.

## Decisions

- **D1, one new world first (2026-12-26), new.** Asked "Reorder the Codex brief so every game starts from one living world?", Mark chose "Reorder, and include Isocosm", over the new order for Mesocosm alone and the brief as first written. The option read: "I rewrite the brief: one new world first, the living world on third, and a living-world choice for new Isocosm campaigns. Ordinary VTT play never needs it." W5 therefore no longer waits for W4's three-year check. W8 to W10 are new; W1 to W7 keep their names.

  Links: area World generation · draws on 1249, 1433, daily-settlement D1, daily-settlement D3 · plans daily-settlement, mesocosm-game, tabletop-application · summary Every way into Mesocosm founds the same living world, switched on before it is tuned; an Isocosm campaign may choose one and never needs it.

## Before starting

- Read `CLAUDE.md`, `vision.md`, then the owning plan of each phase: the
  [daily settlement plan](2026-12-24_daily_settlement_plan.md) for W2 to
  W6, the [tabletop application plan](2026-12-24_tabletop_application_plan.md)
  for W10, and
  [Mordial's section F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule)
  for W7. They hold the model. This plan says what to change.
- Commit to `main`, with no pull request and no attribution lines. Fetch
  first: other sessions push here. Leave the checkout's `git stash` alone.
  It holds an old draft that collides with landed files.
- Rust sources carry no comments. List every new one in
  `SOURCE-NOTICES.md`, in byte order, under the notice of its neighbours.
  Files stay under 600 lines.
- Record a baseline before the first change. The last full run,
  `cargo test --release` in `shared/cosmograph` on `c8de26ce`, passed 1,625
  tests with none failing. Later commits touched births, harm and journeys.
- New rules are optional fields that are left out of the save when unset.
  A world saved before a phase replays to the same hash after it.
- After each phase, append to Progress here, bring the owning plan's Status,
  Open and Findings up to date, and put run evidence in this plan's
  receipts file under `archive_docs/receipts/`.
- "Reading, not ruled" marks a choice made in this plan. Build it as
  written and name it when reporting. If a measurement contradicts it, stop
  that phase and report.

## Order

Work down the table. W1, W2 and W4 may be built alongside W8.

| Step | Phase | What | Needs |
| --- | --- | --- | --- |
| 1 | W1 | Every starter world has life in it | |
| 1 | W8 | One new world for every way into Mesocosm | |
| 2 | W2 | The day step can read a world that is played | |
| 3 | W5 | Daily populations and real lifespans on for new worlds | W1, W2, W8 |
| 4 | W9 | Time passes quickly when nothing needs you | W5 |
| 5 | W4 | Births keep pace with real lifespans | its final check needs W3 |
| 5 | W3 | Microbes die back into the soil | Mark |
| 6 | W6 | Addresses and the middle tier on the map | Mesocosm's half needs W5; Isocosm's half nothing |
| 7 | W10 | A living world as a choice for an Isocosm campaign | W4, W5, W6 |
| 8 | W7 | A lineage's movement rule | Mark |

The biological continuity plan's rows 2 to 4 pause until its rules have a
daily form: any world with `continuity` set makes the day step refuse
(`compile.rs`, `plan`). What is on main stays.

## Phases

### W1. Every starter world has life in it

**The sea is not the fault.** The report was that five of 24 trial worlds
were all sea. Those are a test fixture's worlds. `Grid { width: 3,
height: 2, ..Grid::drawn(seed) }` keeps the sea height suggested for the
larger map that `drawn` laid out, then cuts the map to six sites. Seeds 1, 6,
9, 10 and 15 drown. `Grid::drawn_region(seed, 3, 2)`, which Mesocosm
founds with, suggests the height after the size is set and drowns none of
48 (Findings). Do not change the suggested height, force dry land or redraw
a seed: cases 1403, 1413 and 1417 leave flooding to the seed and terrain,
and let a lineage without habitat be absent. About 45 test files carry the
fixture. Leave them; correct one when a change here already touches it.

What is wrong in the worlds players can found is that about one starter in
28 has no plant, animal or fungus at all. The kingdom draw takes two to five
of five kingdoms, and sometimes takes only microbes and world-class life.

**Build.**

- *Kingdom draw* (`cg/generate/kingdom_draw.rs`). Add `living: bool` to
  `KingdomDraw`, false by default and left out of the save when false. When
  it is set and the first `count` kingdoms of the shuffled pool hold none
  that is `bodied()`, the last of them gives way to the first bodied one in
  the same order. `draw` refuses it with a pool that has no bodied
  kingdom. `Founding::starter` sets it. *Reading, not ruled.*
- *Played lineage* (`cg/generate.rs`, `cg/generate/kingdom_draw.rs`
  `drawn_founding`, `cg/directing/found.rs`). When the played lineage was
  given no founders by `settle`, play the first lineage that has some,
  animals before others, and record that one in the declared founding. It
  is given no refuge of its own (1417). *Reading, not ruled.*
- *Founding page* (`mesocosm/crates/mesocosm-genet/src/app/bench/founding/`).
  A switch for `living` beside the kingdom range.

**Done when** starter seeds 0 to 255 all found at least one bodied lineage
with members, and each one's played lineage has members; seeds whose roster
already held a bodied kingdom keep their roster; and the suite passes.

### W8. One new world for every way into Mesocosm

Mesocosm founds two worlds. With no arguments it opens the New World page,
which founds `Founding::starter`: six to 180 sites, the full food rules, an
epoch of a year. `--play` founds `Founded::generated_with_affinity`: six sites
and 60 members, fewer food rules, an epoch of 60 ticks. Only `--play` lets a
person play. "Enter this world" on the page joins as a watcher
(`enter_founding_at`, `LoopPhase::Watching`). The page's world has no wounds
or lineage regard, and `--play`'s has no guard, spoilage, detritus, nutrients
or mutualism.

**Build.**

- *One recipe.* `Founding::starter` (`cg/generate/starter.rs`) also sets
  hazard and wound on its bodies, at `harm::hazard::RATE` and `CELLS`.
  `Founded::starter(seed)` and `Founded::of(founding)` in
  `mesocosm/crates/mesocosm-runtime/src/runtime.rs` turn a founding into a
  playable one in a single function: generate, apply
  `WorldRules::generated()`, declare the body templates, set the sun's hour
  and the soil. The page's `project` and `--play` both call it, so a rule
  cannot be on in one and off in the other.
- *`--play`* (`mesocosm/crates/mesocosm-genet/src/app/startup.rs`, `play`)
  founds the starter at the starter's own density. Its rule flags start from
  the starter's rules and change them, in place of adding to a smaller set; a
  flag that only added a rule the starter has becomes its `--no-` form. The
  epoch stays a setting at 60 ticks for `--play` until W9.
- *Play from the page.* "Play this world" sits beside "Watch this world",
  which is today's entry under a plain name. Play joins the recipe's played
  lineage through `Interim::found_session`, with the checks `--play` makes:
  a stand for the played creature and food in its reach
  (`preflight_site_starter`, `placed_food_near_starter`). The page runs them
  when it projects and says which one failed; `--play` with no seed chosen
  searches on as it does now.
- *Placing.* `embodiment::declare_site` gives every founder a stand, and
  `founding_poses` (`cg/spatial/foraging.rs`) turns all of them into poses as
  the world starts. A pose keeps its site by the minute (`followed`,
  `cg/population/dynamics/mod.rs`), so nothing settles until a window opens
  and `unplace_far` clears them, and a world with no window never settles.
  Founders take their stands as poses only at a site that is followed for
  another reason; elsewhere the stand waits in the templates, and
  `draw_into_frames` uses it when somebody looks. Worlds without `daily`
  keep today's behaviour and hash. *Reading, not ruled.*
- *The small recipe* leaves ordinary play. `Founded::generated` stays for the
  bench and the tests that use it, named as a fixture, and moves out of the
  product path. The files that call it need no rewrite.

**Done when** `--play` and the page, given one seed, found the same genesis
apart from the epoch and the player's own settings, held by a test; a
person can play a world made on the page, save it, close it and go on; on
starter seeds 1 to 24 each world either opens for play or says in a
sentence why not (6, 7, 22 and 23 give the played creature no stand today);
and with `daily` set, a placed world with nobody watching settles every
site and one with a played life keeps one by the minute.

### W2. The day step can read a world that is played

Setting `daily` on a world that is played settles nothing. `daily_refusal`
returns `body:hazard has no daily form`, then `body:rest`, and in most worlds
`body:walk:`, the choice to step toward food, which is declared when bodies
are placed. The bare starter has none of the three, so the earlier runs did
not meet them (Findings).

**Build**, in `cg/population/dynamics/`:

- *Hazard* (`compile.rs` `plan` and `shape`, a new `day/harm.rs`). Read the
  rate, the cells and the kingdoms from the process as `cg/harm/hazard.rs`
  lays it. For a window, count the hits by the existing keyed draw at the
  rule's rate over its ticks, and land each on a member by the weights the
  minute scheduler uses. A hit removes what the wound would remove and puts
  it where `Effect::Wound` puts it (`cg/stage/staged/mod.rs`). A member left
  with no living cells dies. Where a wound would free a living fragment, the
  fragment is born into the row of its line, as a birth in the window is.
- *Rest* (`cg/harm/rest.rs`). Healing within the window is paid from the
  tissue the minute scheduler would spend. A body leaves the window whole
  and lighter, so a wound does not make a new body shape for each member.
  That a settled member never carries an open wound into the next window is
  a difference to add to the plan's list of known ones. A body that arrives
  wounded keeps its wounds until its first window heals what it can afford.
  *Reading, not ruled.*
- *Walking to food* (`body:walk:`, declared in
  `cg/spatial/embodiment/founding.rs`). It moves a placed body within its site
  and changes no account, so the day step accepts it and does nothing for it:
  meals at a settled site are already shared by what stands there. Accept it
  by what it does, a lone `Step` effect, and not by its name.
- *Not needed:* `mutualism:sugar-`, `digest-`, `grow-` and `nutrient-`. They
  appear only in the small recipe with that rule added, which W8 retires.
- Collect every refusal in one pass, so `daily_refusal` lists all of them.

**Done when** `Founded::starter` from W8 returns no refusal on starter seeds 0
to 47 with its bodies placed; a test in `mesocosm-runtime` holds that, so a
new rule without a daily form fails it by name; matter is held at every
boundary; one seed gives one hash however the clock is cut and in both
execution modes; deaths by wounds over sixteen days by the day stand within
sampling error of the minute scheduler's across seeds 1, 3, 5, 7 and 1403.

### W5. Daily populations and real lifespans on for new worlds

Settled by D1. It does not wait for W3 or W4. These worlds thin over a year,
and without the switch some of them are empty within a day (Findings).

**Build.**

- `Founding::starter` sets `daily: Some(Daily::default())` and `real_time:
  true`. W8 has already put both ways into Mesocosm on it.
- *Settings.* The founding page and the host's configuration each get
  switches for daily populations, real lifespans and, once W3 lands,
  microbes dying back, and a list of rings with reach and step. Defaults as
  above.
- A followed life that dies hands the following to the next played one. The
  place it leaves settles at the next step of its ring.
- Isocosm's blank campaigns and Eponym's worlds found no ecology and do not
  change here.

**Done when** a new Mesocosm world shows all three tiers in `site_tier`, in
play and while watching; the settings page turns each rule off and the world
founds without it; a world saved before this phase keeps its rules and its
hash; ordinary play saves, reopens and replays to one hash after ten world
days with a followed life that crosses between sites; and the receipts give
the time of a world day with one life followed, beside the 0.2 to 0.4 s
measured on seed 1.

### W9. Time passes quickly when nothing needs you

Case 1249: time runs at play speed only while something needs the player,
and passes quickly otherwise, aiming at a round of an hour or two. With real
lifespans it stops being optional. At ten ticks a second a world year is
about 15 hours, and hours can go by with no meal due. With the day step on,
the simulator does a year with one life followed in a few minutes. Mesocosm's
own loop does not: it hashes and copies the world on every step.

**Build.**

- *What needs you.* One reading in `mesocosm-runtime`,
  `Runtime::needs_you() -> Option<Need>`, true while any of these holds: a
  review, checkpoint or question is open; the played creature senses a threat
  or is in a fight; it is eating, being born, giving birth or carrying out
  something the player asked for; it is wounded, or low enough to look for
  food; the player gave input within a short settable time. Each is a case of
  `Need` with a plain sentence for the screen. A watcher has only the open
  questions and the input.
- *Passing.* With no need, a round advances many ticks as one transaction on
  the background worker and stops at the first tick where a need appears.
  The span ends early and never overshoots: test the need after each tick at
  the followed site. Keep a span inside the world's operation budget, which a
  single day of 1,440 ticks exceeded on four worlds (Findings). The log records the ticks passed and not the clock on
  the wall, so replay does not depend on the machine.
- *The hashing.* `sync_loop` and `loop_game` seal the continuation each time
  they run, and a seal serializes and digests the whole physical game and
  the whole log (`continuation.rs`, `seal`, `physical_digest`). Seal when a
  save, a cut or a question is asked for. Between those, compare the native
  revision and a counter on the physical game. Loading still checks both
  digests in full.
- *On the screen.* The date runs, a line says that time is passing, and when
  it stops, what stopped it. One key holds time at play speed. Settings: on
  or off, the fastest pace, how long input holds it, and a switch for each
  need.
- *The round.* `--play`'s epoch becomes the starter's year. Epoch length stays
  a setting.

**Done when** a quiet world day with one life followed takes at most a second
of the whole runtime on seeds 1, 42 and 1403, drawing included, from the
active profile; a fight, a meal and a birth each stop a passing span on the
tick they begin; the same inputs at the same ticks give one hash whether or
not time passed quickly; a save made during a passing span reopens to the
same world; and the receipts give the real time of one played round of a
year on three seeds, beside 1249's hour or two. *The one-second bar is a
reading, not ruled.*

### W4. Births keep pace with real lifespans

The microbes are one of two causes of the thinning. Seed 99 has none and
still falls from 57 members to one. `real_time` stretches upkeep to a day and
breeding to ninety, about 64 times fewer chances to breed for each upkeep
paid, and one chance bears one young.

**Build.**

- `Effect::Birth` gains `brood: u32`, one by default and left out of the
  save at one. A firing bears up to that many young. The first needs the
  parent to hold the birth gate. Each further one is paid for from what the
  parent holds above the gate. The breeding ceiling (`MembersBelow`) and
  the world's room for bodies bound the total, as they do now.
- `cg/ecology/real_time.rs` sets each role's brood to the number that
  restores the founded rules' chances to breed for each upkeep, computed
  from the two periods and not typed in. Seasons and maturities stay as
  `role_time` has them. *Reading, not ruled.*
- Both engines: the staged birth (`cg/stage/staged/`) and `day/fates.rs`.
  `compile.rs` `shape` accepts the field, and the validation and the birth
  placement take more than one young a firing.

**Check**, with `examples/daily_days.rs`: starter seeds 0 to 23, 42, 99, 1403
and 2026, three world years by the day with nobody followed, W1 and W3 in.
Until W3 is ruled run it both with and without the microbe rule and record
both.

**Done when**, with the microbe rule on, matter is held in all 28 worlds,
none is empty, at least 21 hold half or more of their founding members at
the end of year three, and at least 21 still hold half or more of the lines
they had at the end of year one. These thresholds are this plan's proposal
in place of case 1165's comparison, which one seed cannot meet. The tried
microbe rule alone does not reach them: 281 of 811, 38 of 240, 269 of 726
and 109 of 584. If this phase does not reach them either, record which roles
fail and by which account, and report before W10.

### W3. Microbes die back into the soil

**Waiting for Mark.** D6 of the daily settlement plan says microbes give
matter back. He asked to see the rule first. It is S6 there, with its
numbers. Recommended: add it as proposed.

**Build.**

- `cg/rules/hosting.rs`: `die: Option<[u32; 2]>`, none by default and left
  out of the save. New foundings with hosted stocks set `[1, 20]`. The
  editor shows it.
- One rule for both engines: `Turn` in `cg/spread/hosting.rs` and its copy
  in `cg/population/dynamics/hosting.rs`. At each of its turns a twentieth
  of a stock dies, in the ground and inside each living body. What is left
  over a whole unit is settled by a draw from the tick, the place and the
  stock, and for a stock in a body from the member too, so that dividing a
  group changes nothing. What dies goes to `world:soil` at the site. While
  `die` is set, `rot` takes detritus and leaves soil alone. Record the flow
  under `hosting:die`.
- The day step's half was tried and its patch is on Mark's machine:
  `Code/testing/isocosm/daily-settlement-2026-12-24/instruments/stock_death_trial.patch`,
  `ZZ_STOCK` 23. Take its order within a turn and use the same order in
  both. The minute scheduler's half has not been written.

**Done when** S6's own condition holds: the same stock in the same bodies in
both engines over a stock's turns (`tests/hosted.rs`), matter held, and the
worlds whose hashes move listed; a world saved without `die` replays to its
old hash; and the four three-year runs of S6 are repeated on the landed code
and recorded beside the trial's.

### W6. Addresses and the middle tier on the map

The flat board this was first meant for is gone. Isocosm now has one map, and
its campaigns hold no ecology until W10, so for now they have addresses to
show and no populations. The tiers show in Mesocosm first. W10 draws bands on
the tabletop with the same figure, so keep the band's drawing in the shared
layer.

**Build, Isocosm.**

- `MapRegion` (`crates/isocosm-core/src/table_map.rs`) gains `address:
  Option<String>`, filled by `regions` in
  `crates/isocosm-native/src/map/view.rs` from `Genesis::address`. That
  function already drops regions the seat may not see, so no address leaks.
- `crates/isocosm-views/src/table_map/page.rs` `regions`: an unnamed region
  is called by its address in place of "Region 3"; a named one keeps its
  name with the address under it. The region being looked at shows its
  address, which can be copied. A field takes an address and goes there,
  matched against the regions the seat was given. An unknown one and an
  undisclosed one get the same answer.

**Build, Mesocosm.**

- The minimap (`mesocosm/crates/mesocosm-views/src/minimap.rs`) and the held
  map (`held_map.rs`) mark each site's tier. The founding page's "Enter a
  site" (`app/bench/founding/extent.rs`, `go_to_site`) takes an address or a
  number, and the page shows the address.
- *Bands.* The host reads `Simulation::bands(site)` for the ring sites in
  view and draws each band as a small group at its position: up to eight of
  the lineage's own figure, posed by what it is doing. In play, show bands
  only at sites the held map already discloses to that life. The founding
  page shows all of them.
- *Waking.* When a settled site gains a follower, place each member near
  where its band stood. `place_in_site`
  (`cg/spatial/embodiment/habitat.rs`) takes an optional position and
  prefers the nearest stand that fits. A band's position stays derived and
  is never saved.

**Done when** a region can be found by its address in a new and in a
reopened campaign, by the host and by a guest, and a guest typing the address
of a hidden region learns nothing; in Mesocosm a player walking to the next
site sees the group that was drawn there standing where it was drawn, in
its numbers; reading and drawing bands leaves the world's hash unchanged; and
screenshots of both maps are in the receipts. Until W5 lands, test the
Mesocosm half on a starter founding with `daily` set.

### W10. A living world as a choice for an Isocosm campaign

A new campaign founds empty ground, `ecology: false` and a population of one
(`crates/isocosm-native/src/founding/blank.rs`). Ordinary play never needs
more (1433). A host who wants a living world has no way to ask for one.

**Build.**

- *The choice.* `Blank` gains `living: bool`, false by default. The start
  screen (`crates/isocosm-views/src/start.rs`, `StartRequest::Create`) shows
  it as a switch, "Living world", with one line on what it adds. It goes with
  the Flat, Rolling and Hills lands. Mill Ford keeps its own founding.
- *The founding.* With `living` set, `genesis_sized` starts from
  `Founding::starter` with the campaign's grid, cell size and building
  materials and no played lineage. It keeps `daily`, `real_time` and the
  `process:cycle-` processes that a blank campaign strips. Members come from
  the starter's density over the regions chosen. Everything the table adds
  (`table_genesis`, seats, materials) is the same either way.
- *Who is by the minute.* A region is followed while a seat's character
  stands in it or the GM is looking at it. Each seat holds one attention
  window (`Session::attach_window`), replaced when its region changes and
  not when it pans. No Isocosm code opens one today. Windows are accepted
  records, so every seat settles the same places. This rests on W8's placing
  rule: without it every wild creature holds its region by the minute.
- *Seeing them.* The map's projection
  (`crates/isocosm-native/src/map/view.rs`) lists only the campaign's
  characters. Add the wild lives of the region in view, from their poses, and
  the bands of the neighbouring regions, drawn by W6's band figure. A player
  is sent what their character can see by the test `people` uses; a GM is
  sent all of it. A wild life has a name or its lineage's name, and no sheet.
- *Time.* World time moves by six seconds a combat round and by agreed
  downtime (`native/time.rs`; the proposals for a day, week, month and year
  are in `crates/isocosm-native/src/table.rs`). Put "Let time pass" on the
  map page over those proposals. Nothing else moves the clock, and the world
  does not run while people talk.
- *Turning it off.* A GM can stop the wild world for a campaign: the regions
  settle and stay settled, unstepped, and nothing is deleted. Starting it
  again resumes from there. This is one accepted command.

**Not here.** Edition statistics for wild creatures (case 1276 covers them),
hunting and harvesting by the rules of an edition, and item custody. The day
step refuses `item_custody`. Only a campaign built from an authored `Setup`
sets it, and no screen makes one, so the start screen's campaigns never meet
that refusal. It needs its daily form when that road is connected.

**Done when** a campaign founded without the switch has the same genesis and
hash as before this phase; one founded with it, in each size, returns no
`daily_refusal`, keeps one region by the minute for each region a seat is in,
and settles the rest; a GM and a guest in different regions see the wild
lives of their own, and the guest is sent none they cannot see; a month of
downtime agreed at the table reaches the same hash on host and guest, with
its time on each in the receipts; the campaign saves, reopens and is exported
and imported with its living world; and a fight in the presence of wild
lives runs its rounds without a pause a player would notice, with the time
per round recorded.

### W7. A lineage's movement rule

**Waiting for Mark.** D6 of Mordial's plan is his. Everything under it in
[section F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule) is a
proposal. Recommended: build it as written there. Section F is the
specification and its done-conditions are this phase's. This section places
it in the code and fills in what F leaves open.

**Build.**

- `cg/directing/movement/`: the rule and its versioned input list; the
  readings of one step; scoring and choosing; fitting; the hand-written form
  and its table of situations; the standard boards and the habit read from
  them.
- `Lineage` (`cg/schema.rs`) gains `movement: Option<MovementRule>` beside
  `policy`, left out of the save when none. Expression and inheritance follow
  `cg/directing/policy.rs`. A fitted or written rule enters through a new
  `history::Command` carrying the weights and the record's digest
  (`cg/history/command.rs`, `dispatch.rs`). Replay never fits.
- *Two places read it, through one function.* By the minute, the seeded tie
  in `cg/directing/choice.rs`, where `MovementTies::Seeded` is tested. By the
  ring and by the day, the draw after `favoured` in
  `cg/population/dynamics/day/crossing.rs`. A lineage with no rule takes the
  present code path untouched.
- *Readings next door.* `cg/directing/offers.rs` and `cg/senses.rs` give
  need and what a sense reaches. Kin, rivals and heading are new. The day
  step reads them from the rows as they stood when the window opened, so the
  order of places does not matter.
- *Demonstrations* come from admitted pulses (`cg/directing/rhythm/pulse.rs`)
  and from any driven creature's moves. What a life learned reaches the
  lineage only through its culture setting (1262, 1340).
- *Values F leaves open*, as fields of the world's directing rules and not
  constants: an inherited rule weighs as 32 demonstrations; a birth varies it
  by the policy's own variation setting; a group is read through at most 64
  of its members. A player can read their rule at any time. Editing it marks
  it edited and is closed during a Mordial run. The thresholds that turn a
  habit into an offer ship with the standard boards. *Reading, not ruled.*

**Done when** every condition listed under F holds, with two exceptions to
report as open. Matching a rule to its human player needs recorded play from
Mark, so build the recorder and the comparison and leave the run to him.
Paying for an offer needs Mordial's section D, so the habit and its offer
are produced here and the price is not.

## Waiting for Mark

1. **W3.** Should microbes die back into the soil by the rule in S6?
   Recommended: yes. Nothing before step 5 needs it.
2. **W7.** Should the movement rule be built as section F proposes?
   Recommended: yes, last.

W5 was the third and is answered by D1. An answer goes in the owning plan's
Decisions in his words, then in this plan's Status.

## Findings

- **2026-12-26 · where the drowned worlds come from.** By site elevation
  against water at `968e266`, seeds 0 to 47: the resized `Grid::drawn`
  fixture leaves no dry site on 12 (1, 6, 9, 10, 15, 25, 28, 29, 32, 37, 38,
  43), five of them below 24; `Grid::drawn_region(seed, 3, 2)` on none;
  `Founding::starter` on none. Over starter seeds 0 to 255 one has no dry
  site, 185, where world-class life moved the ground or the water. It founds
  300 members, its played lineage among them.
- **2026-12-26 · starters with no life.** Nine of those 256 found no bodied
  member and no played lineage: 32, 67, 82, 133, 134, 138, 202, 218 and 227.
  Each drew only microbes and world-class life. In 65 and 182 the played
  lineage has no founders in a world of 204 and 264.
- **2026-12-26 · what the day step refuses in play.** Ordinary play's
  founding was rebuilt in a scratch example on seeds 1, 3, 5, 7 and 1403:
  six sites, 60 members, A1 rates, bodies with hazard and wounds, a played
  region, the generated rules, and also spoilage, categories, guard,
  mutualism, detritus and nutrients. Removing each refused process in turn
  gave `body:hazard`, `body:rest`, then the `mutualism:` digest, grow,
  nutrient and sugar processes. With those gone all six sites settle and two
  days run. `WorldRules::apply`, which adds learning, regard and drift, was
  not part of it. No product sets `daily`: it is set in Cosmograph's tests
  and examples alone.
- **2026-12-26 · rules that would switch it off again.** The day step also
  refuses worlds with climate, counted births or biological continuity
  (`compile.rs`, `plan`). None is on in ordinary play today. The
  [continuity plan](2026-12-13_biological_continuity_plan.md) is under way,
  so W2's test should be kept when it lands.
- **2026-12-26 · two new worlds in one game.** On seeds 1, 3 and 1403 the page
  founds 64, 28 and 135 sites with 384, 396 and 810 members; `--play` founds
  six sites with 60. Alone, at today's fast rates, 6 of 8 `--play` seeds lost
  one of their two bodied lines within 24 world hours, and the page's seed 7
  was empty in 8. With real lifespans and no day step, 5 of 6 `--play` seeds
  were empty in ten days. With both on, the page's seeds 1, 2, 3, 7, 42 and
  1403 held 5 of 384, 67 of 288, 91 of 396, 8 of 240, 307 of 726 and 383 of
  810 after a year, in 0.3 to 2.8 s.
- **2026-12-26 · placed bodies and the day step.** The starter with hazard
  and wounds, `declare_site`, real lifespans, `daily`, and a window on the
  played creature, on seeds 1 to 24 with `body:hazard` and `body:rest`
  removed: 14 still refuse on `body:walk:`, 4 give the played creature no
  stand (6, 7, 22, 23) and 6 run (1, 14, 17, 19, 20, 24), one site by the
  minute and the rest by the hour and the day. Seed 1 enters play
  with 252 poses; the first window clears them to one, and world days then
  take 0.2 to 0.4 s. On 11, 13, 15 and 16, all refused and so wholly by the
  minute, one call for 1,440 ticks ran out of operations. With no window the poses stay and nothing settles: on
  the campaign map below, 384 poses took about 17 s a tick on seed 1.
- **2026-12-26 · a campaign's map with a starter's life.** Four by four
  regions of 2,048 one-foot cells: 384 and 240 members on seeds 1 and 7, no
  refusal without placed bodies, every region by the day, 30 days in 0.1 s,
  3 and 69 left. Bodies are 41 to 208 cells, so at a one-foot cell the
  smallest is about four feet on a side. Smaller animals wait on the
  [body geometry brief](2026-11-15_body_geometry_brief.md).

## Progress

- **2026-12-26.** Written from the two plans above, the code at `968e266` and
  the measurements in Findings. Nothing built.
- **2026-12-26.** Reordered under D1. W8, W9 and W10 added; W1's fixture
  sweep and W2's mutualism forms dropped; W5 no longer waits for W4;
  `body:walk:` added to W2 and the placing rule to W8 from the runs in
  Findings. Nothing built.
