# New worlds that live on their own

**Status:** 2026-12-26, plan, nothing built. W1, W2, W4 and W6 can start
now. W3, W5 and W7 wait for Mark ([Waiting](#waiting-for-mark)). Checked
against main at `968e266`.

**For:** whoever implements the next stretch, written for a Codex handoff.
The population day step, the tiers and the addresses are built and off by
default. This plan makes them hold a world, turns them on for new worlds
and shows them on the map, then builds the movement rule that Mordial and
the populations share. **Not here:** the store for realized individuals
(case 1463, sim-execution D86), saved state in place of replay, the
tabletop's generated pieces, and Mordial's epoch conversion (its section D).

It serves the [vision](vision.md): populations act in their own right, and
the world goes on without the player.

Paths are relative to the repository. `cg/` is `shared/cosmograph/src/`.
Code samples are illustrative, not compile-ready.

## Before starting

- Read `CLAUDE.md`, `vision.md`, then the owning plan of each phase: the
  [daily settlement plan](2026-12-24_daily_settlement_plan.md) for W2 to
  W6 and [Mordial's section F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule)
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

| Phase | What | Needs | Can start |
| --- | --- | --- | --- |
| W1 | Every starter world has life in it | | now |
| W2 | The day step can read the world Mesocosm plays | | now |
| W3 | Microbes die back into the soil | Mark | waiting |
| W4 | Births keep pace with real lifespans | | now; its final check needs W3 |
| W5 | Daily populations and real lifespans on for new worlds | W1 to W4, Mark | waiting |
| W6 | Addresses and the middle tier on the map | | now; live check after W5 |
| W7 | A lineage's movement rule | Mark | waiting; last |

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
and let a lineage without habitat be absent.

What is wrong in the worlds players can found is that about one starter in
28 has no plant, animal or fungus at all. The kingdom draw takes two to five
of five kingdoms, and sometimes takes only microbes and world-class life.

**Build.**

- *Fixtures.* Replace every `..Grid::drawn(seed)` that also sets `width` or
  `height` and does not set `sea` with `Grid::drawn_region(seed, w, h)`,
  in `shared/cosmograph`, `mesocosm` and `cosmograph-host`. About 45
  files hold the pattern; leave the few that set `sea` themselves. The outline is the same and only the sea differs. Where a test's
  expected values move, check that it still tests what its name says before
  updating them.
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
already held a bodied kingdom keep their roster; `drawn_region(seed, 3, 2)`
leaves dry ground on seeds 0 to 47; no fixture resizes a drawn grid and
keeps its sea; and the suite passes.

### W2. The day step can read the world Mesocosm plays

Setting `daily` on the world Mesocosm founds for ordinary play settles
nothing. `daily_refusal` returns `body:hazard has no daily form`, and with
that process removed, `body:rest`. The starter world has neither, so the
earlier runs did not meet them (Findings).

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
- *The mutualism processes* `mutualism:sugar-`, `digest-`, `grow-` and
  `nutrient-`, which appear when that rule is on for this founding. Give
  each its daily form beside the exchange already in `day/growth.rs`.
- Collect every refusal in one pass, so `daily_refusal` lists all of them.

**Done when** the default ordinary-play founding, built through
`Founded::generated_with_affinity` and `WorldRules::generated()` as
`mesocosm-genet` builds it, returns no refusal, and neither does the same
world with `mutualism` on; a test in `mesocosm-runtime` holds that, so a new
rule without a daily form fails it by name; matter is held at every
boundary; one seed gives one hash however the clock is cut and in both
execution modes; deaths by wounds over sixteen days by the day stand within
sampling error of the minute scheduler's across seeds 1, 3, 5, 7 and 1403.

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
fail and by which account, and stop before W5.

### W5. Daily populations and real lifespans on for new worlds

**Waiting for Mark**, and for W4's check. Recommended: on, once that check
passes.

**Build.**

- `Founding::starter` sets `daily: Some(Daily::default())` and `real_time:
  true`.
- *Mesocosm's ordinary play.* `Founded::generated_with_affinity`
  (`mesocosm/crates/mesocosm-runtime/src/runtime.rs`) founds six sites, all
  within two roads of the followed one, so no site there would ever settle
  by the day. Found on `Founding::starter_grid(seed)` at the starter's
  density, and keep what play adds: hazard and wounds, place memory, the
  played region and the config's soil and hour. Start the player where the
  existing checks find a stand and food in reach (`startup.rs`,
  `placed_food_near_starter`).
- *Settings.* The founding page and the host's configuration each get
  switches for daily populations, real lifespans and microbes dying back,
  and a list of rings with reach and step. Defaults as above.
- Isocosm's campaigns and Eponym's worlds found no ecology and do not change.

**Done when** a new Mesocosm world shows all three tiers in `site_tier`; the
setting page turns each rule off and the world founds without it; a world
saved before this phase keeps its rules and its hash; ordinary play saves,
reopens and replays to one hash after ten world days with a followed life
that crosses between sites; and the receipts give the time of a world day
with one life followed, beside the 1.3 s measured on seed 1403.

### W6. Addresses and the middle tier on the map

The flat board this was first meant for is gone. Isocosm now has one map, and
its campaigns hold no ecology (1433), so they have addresses to show and no
populations. The tiers show in Mesocosm.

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
   Recommended: yes.
2. **W5.** Once W4's check passes, should new worlds start with daily
   populations and real lifespans, with Mesocosm's ordinary play founded on
   the larger starter map? Recommended: yes.
3. **W7.** Should the movement rule be built as section F proposes?
   Recommended: yes, last.

An answer goes in the owning plan's Decisions in his words, then in this
plan's Status.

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

## Progress

- **2026-12-26.** Written from the two plans above, the code at `968e266` and
  the measurements in Findings. Nothing built.
