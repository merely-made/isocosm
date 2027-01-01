# New worlds that live on their own

**Status:** 2027-01-01, in progress. Cases 1561, 1562, 1564, 1566 and 1567
extend the targets below, not the scope of past results. W1 passed the census. W8 joined
the two entrances, bounded the cache and passed entry and replay on both
clocks. D14–D19 replace the old first-member meal check with
lineage management, selected residents and one camera. Quick Play
deployed on 24 of 24 starters; two detected food at entry.
W2 admitted all placed starters tested. Its fixture passed
the direct wound comparison, not a comparison of survival. W3 passed
the paired stock checks. D7 removed random wounds from new worlds. W4
missed two proposed comparisons. D10 keeps reporting losses without
tuning to the comparisons or withholding the campaign switch.

W5 defaults are on. A ten-day crossing saved, reopened and replayed.
W6 has native map captures, disclosure, address and wake checks.
On arrival five of seven known residents were placed (D22). W9 publishes progress as time passes (D23–D24)
and stops on need or input. All three
diagnostic days exceeded the one-second reading before rendering. W10's
opt-in founding, exact host witness, seat windows and biological pause
passed the native table tests. The month agrees across host, guest
and reopen but takes minutes. Native creation, pause, resume and
reopen reached the map. W7 is on for new played starters and Mordial (D13).
See [W10](#w10-a-living-world-as-a-choice-for-an-isocosm-campaign)
and [W7](#w7-a-lineages-movement-rule) for the checks.
[Order](#order) · [Findings](#findings) · [Run evidence](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md).

**Scope.** One starter for all Mesocosm entrances, daily populations and
real lifespans, automatic passage, an account of renewal and loss, map
addresses and tiers, optional living campaigns and the movement rule
Mordial shares with populations. The [creature world brief](2026-12-28_creature_world_brief.md#how-this-fits-the-living-world-plan)
maps these checks to the [vision](vision.md) and the larger game. A followed
life is a unit of attention here. It does not define the player's whole
lineage or the extent of an expedition. Party direction, succession and
ability bindings belong to the [Mesocosm game plan](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md).

The [whole-world checks](2026-12-31_cosmograph_architecture_plan.md#whole-world-acceptance)
connect these measurements to histories across the generated catalogue.
W1–W10 keep their own acceptance conditions.

**Outside this plan:** the store for realized individuals (case 1463,
sim-execution D86), saved state in place of replay, the tabletop's
generated pieces, Mordial's epoch conversion (its section D) and Eponym,
whose first job when it resumes is to start from this same new world.

Paths are relative to the repository. `cg/` is `shared/cosmograph/src/`.
Code samples are illustrative, not compile-ready.

## Decisions

- **D1, one new world first (2026-12-26), new.** Asked "Reorder the Codex brief so every game starts from one living world?", Mark chose "Reorder, and include Isocosm", over the new order for Mesocosm alone and the brief as first written. The option read: "I rewrite the brief: one new world first, the living world on third, and a living-world choice for new Isocosm campaigns. Ordinary VTT play never needs it." W5 therefore no longer waits for W4's three-year check. W8 to W10 are new; W1 to W7 keep their names.

  Links: area World generation · draws on 1249, 1433, daily-settlement D1, daily-settlement D3 · plans daily-settlement, mesocosm-game, tabletop-application · summary Every way into Mesocosm founds the same living world, switched on before it is tuned; an Isocosm campaign may choose one and never needs it.

- **D2, one hazard draw across clocks (2026-12-27), applies processes.7.** Asked which key should govern hits and wound locations, Mark: "Go with both recommendations." The first recommendation was "Use a shared seed, site, tick and slot key in both engines for new daily worlds. The same place gets the same hazard roll across a handoff." Keep mass weighting and preserve the action key in existing saves.

  Links: area Processes and rules · draws on processes.7, daily-settlement D3 · governs cosmograph::harm::hazard · summary New daily worlds use a site draw for hazard hits and wound locations on both clocks.

- **D3, charge caches for retained geometry (2026-12-27), applies schema.12.** Mark: "Go with both recommendations." The second recommendation was "Bound the Cosmograph cache by the amount of geometry it holds. This stays in W8 but may cost extra work on revisits." Keep poses, hashes and derived place identity unchanged.

  Links: area The sim's schema and saves · draws on schema.12, processes.18 · governs cosmograph::spatial::site_geometry · summary Retained geometry, not just window count, bounds the cache.

- **D4, the ground clock for hazards (2026-12-27), applies processes.7.** After the 28 paired controls, asked how the hazard clock should change for new real-time worlds, Mark chose "Use the site's ground clock, stretching hazards by the same factor as decomposition and microbial turns. Keep the drawn chance and wound size."

  Links: area Processes and rules · draws on processes.7, living-world D2 · governs cosmograph::ecology::real_time · summary Real-time body hazards use the same stretch as decomposition, keeping the drawn hit chance and wound size.

- **D5, vertical labels (2026-12-27), applies schema.11 and schema.12.** After measuring a window with 34,755,110 water cells, Mark chose "Also compress vertical label runs in Isometer, testing exact lookup, edits and saved data. Keep the approved cache bound."

  Links: area The sim's schema and saves · draws on schema.11, schema.12, living-world D3 · governs isometer_space::places · summary Store contiguous place labels by run while preserving cell queries, rederivation and saved places.

- **D6, exposure follows occupancy (2026-12-27), refines D4.** After seeds 0, 1, 2 and 5 still emptied on the ground clock, Mark chose "Keep the ground clock and wound size. Let a hit miss in proportion to vacant space below the world's founding density, on both clocks. At one of six, one hit in six lands." Use the founding census across sites, not the site's maximum. Above the mean, every hit still lands.

  Links: area Processes and rules · draws on living-world D2, living-world D4 · governs cosmograph::harm::hazard · summary Below the founding mean, the fraction of a site's hits that land is its occupancy relative to that mean.

- **D7, wounds come from events (2026-12-27), refines bodies.12; promoted to case 1465.** Mark: "yeah, take the random hazard out of generated worlds. leave it in the tests. wounds should come from things that actually happen in the world. rerun the 28 seeds and keep going down the table." Keep the earlier draws, clocks and exposure in the wound fixtures and in worlds which already declare them. A new world can rest without a wound generator.

  Links: area Bodies and anatomy · draws on 1465, living-world D2, living-world D4, living-world D6 · governs cosmograph::generate::starter · summary Remove random wounding from new worlds, retaining healing and the wound probe.

- **D8, a detected attacker (2026-12-27), applies processes.7.** Asked which threat slows time, Mark chose "Only slow down when a detected creature is actively targeting the played one. A nearby potential predator is not enough." Read the actual approach and the observer's detection. A compatible diet or a shared site does not establish pursuit.

  Links: area Processes and rules · draws on processes.7, 1249 · governs mesocosm_runtime::runtime::passing · summary Threat slows passage only when the player detects a creature targeting the played life.

- **D9, pace and input (2026-12-27), applies processes.7.** Mark chose "After 2 seconds without input, allow up to a day per background pass, stopping at the first need or new input." Both limits are settings. A player can hold time at play speed.

  Links: area Processes and rules · draws on processes.7, 1249 · governs mesocosm_runtime::runtime::background · summary Allow a day per pass after two quiet seconds, interrupted by input or the first need.

- **D10, report losses without gating campaigns (2026-12-27), refines W4 and W10.** After the D7 runs gave 27 occupied worlds and 16 holding half their members with return, Mark chose "Treat these as measurements, leave the ecology alone and build the opt-in campaign switch. Keep reporting losses." An ordinary campaign still founds empty ground.

  Links: area World generation · draws on living-world D1, living-world D7, 1433 · governs isocosm_native::founding::blank · summary Keep reporting survival counts without making an opt-in living campaign wait for a target count.

- **D11, joint campaign witness (2026-12-28), refines method.9; promoted to case 1479.** Mark: "Require a joint check that this exact campaign founds, settles, advances and replays. Report biological outcomes, but keep the four-event rule for other offers. (Recommended)" The same admitted candidate must pass every check. This narrows what the witness must show for a living campaign, not which other generated offers need a witness.

  Links: area Method and documents · draws on 1479, living-world D10 · plans tabletop-application · governs cosmograph_host::founding · summary Witness the exact living campaign founding, settling, advancing and replaying. Report biological outcomes. Other ecology offers keep the four-event test.

- **D12, the GM's wildlife pause (2026-12-28), refines vtt.1 and applies vtt.2; promoted to case 1480.** Mark: "Keep 2 biological days to maturity. Freeze age and biological deadlines, and keep the actual calendar dates in history. (Recommended)"

  Links: area The VTT · draws on 1480 · plans tabletop-application · summary A stopped ecology neither ages nor consumes biological deadlines. Preserve real event dates.

- **D13, which worlds learn movement (2026-12-28), refines directing.8; promoted to case 1488.** Mark: "Enable it for new played starter worlds and Mordial, including autonomous lineages there. Keep unplayed campaign ecology and the W4 comparison unchanged. (Recommended)"

  Links: area Directing and play · draws on 1488 · plans mordial · governs cosmograph::directing::found, cosmograph::directing::rhythm::found · summary Found movement rules for all deciding lines in new played starters and Mordial. Old worlds, campaigns without a played line and the W4 comparison retain their previous draw.

- **D14, admission follows the living lineage (2026-12-28), refines mesocosm.1; promoted to case 1497.** Mark: "Admit the living lineage. Require a valid stand for deployment, not food. Report what members can sense. If nobody can deploy, keep management and watching available. (Recommended)"

  Links: area Mesocosm · draws on 1497 · summary A living line can be managed. Only a deployed member needs a stand. Food is an observation, not a gate.

- **D15, choose a home and its residents (2026-12-28), refines mesocosm.1; promoted to case 1498.** Mark: "Show occupied sites and let me choose residents there. For quick Play without a chosen site, keep the old first eligible member where possible, otherwise choose a placed resident deterministically. (Recommended)"

  Links: area Mesocosm · draws on 1498 · summary Respect the selected residents and site. Quick Play prefers the previous first member if placed.

- **D16, what the manager can see (2026-12-28), refines mesocosm.1; promoted to case 1499.** Mark: "Show the lineage’s own locations and counts. Use local perception or communicated reports for food, threats and other species. (Recommended)"

  Links: area Mesocosm · draws on 1499 · summary The manager sees locations and counts of the line. Other knowledge needs sensing or a report.

- **D17, an occupied home without a stand (2026-12-28), refines mesocosm.1; promoted to case 1500.** Mark: "Open that site in management and watch mode. Explain why deployment is unavailable and let me choose another home. (Recommended)"

  Links: area Mesocosm · draws on 1500 · summary Stay at the requested home and watch when nobody can deploy. A new selection is explicit.

- **D18, one focus for a deployment (2026-12-28), refines mesocosm.1; promoted to case 1501.** Mark: "Let me select one or more, with a single camera focus. Quick Play takes one. Keep the deployment roster separate from camera focus. (Recommended)"

  Links: area Mesocosm · draws on 1501 · summary Keep the selected roster independently of camera focus. Quick Play deploys one member.

- **D19, an explicit request to travel from home (2026-12-28), refines mesocosm.1; promoted to case 1502.** Mark: "Keep this as an explicit travel request from a placed resident. Identify the actual starting site. Only occupied homes go in the picker. (Recommended)"

  Links: area Mesocosm · draws on 1502 · summary A fringe request starts at a real source. It never claims arrival.

- **D20, a travel request reaches a decision (2026-12-28), refines mesocosm.2; promoted to case 1503.** Mark: "Keep it through at least the next decision, then let it expire normally. The creature can decline. Show whether it had a chance to consider it. (Recommended)"

  Links: area Mesocosm · draws on 1503 · summary Record consideration separately from compliance. Never turn a travel request into forced movement.

- **D21, following a newborn recruits it (2026-12-28), refines mesocosm.1; promoted to case 1504.** Mark: "Offer to recruit the newborn. Following it recruits it, keeping the parent in the expedition. Otherwise it stays in the local population. (Recommended)"

  Links: area Mesocosm · draws on 1504 · summary Recruit on acceptance, retaining the parent. An unselected newborn remains a resident.

- **D22, a resident without a stand still counts (2026-12-28), refines presentation.7; promoted to case 1516.** Mark: "Keep seven residents. Show five placed and two unplaced when known. Retry placement when circumstances change. (Recommended)"

  Links: area Presentation · draws on 1516 · summary Distinguish known residents from those placed. Retry on changed conditions without inventing poses.

- **D23, publishing a long passage (2026-12-28), refines mesocosm.5; promoted to case 1527.** Mark: "Publish shorter stretches as they finish, then continue automatically. Input acts at the latest visible tick. A configurable wall-time budget per stretch can limit lost work. (Recommended)"

  Links: area Mesocosm · draws on 1527 · summary Publish completed stretches and continue to the original tick limit. Intervene at the latest presented tick.

- **D24, the budget for one stretch (2026-12-28), refines mesocosm.5; promoted to case 1528.** Mark: "One second, about 30 or 13 minutes of simulation at those rates. Keep the duration adjustable. (Recommended)"

  Links: area Mesocosm · draws on 1528 · summary Default to one second of work per stretch. Finish a minute already in progress and make the duration adjustable.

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

Work down the table. W1, W2, W3 and W4 may be built alongside W8.

| Step | Phase | What | Needs |
| --- | --- | --- | --- |
| 1 | W1 | Every starter world has life in it | |
| 1 | W8 | One new world for every way into Mesocosm | |
| 2 | W2 | The day step can read a world that is played | |
| 3 | W5 | Daily populations and real lifespans on for new worlds | W1, W2, W8 |
| 4 | W9 | Time passes quickly when nothing needs you | W5 |
| 5 | W3 | Microbes die back into the soil | |
| 5 | W4 | Births keep pace with real lifespans | its final check needs W3 |
| 6 | W6 | Addresses and the middle tier on the map | Mesocosm's half needs W5; Isocosm's half nothing |
| 7 | W10 | A living world as a choice for an Isocosm campaign | W4 measurements (D10), W5, W6 |
| 8 | W7 | A lineage's movement rule | |

The biological continuity plan's rows 2 to 4 pause until its rules have a
daily form: any world with `continuity` set makes the day step refuse
(`compile.rs`, `plan`). What is on main stays.

### Checks after W7 (2026-12-28)

[Results and controls](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--lineage-entry-and-outstanding-checks)
for the [lineage model](2026-12-28_creature_world_brief.md#who-is-playing-who-is-traveling-who-is-remembered):

- W8, W5 and W6: “Admit the living lineage. Require a valid stand for
  deployment, not food.” Keep the 24-seed matrix and the ten-day crossing
  as regressions. Check the same roster on reopen, distinguish known
  residents from physical figures and keep undisclosed residents hidden.
- W9: “Input acts at the latest visible tick.” Preserve the first-need
  stop and D9's cap across publications. D24 sets a worker budget, not
  the cost of a day. The one-second day reading failed before drawing.
  The open measurement is a complete day including publication and
  drawing, then a played year on 1, 42 and 1403. Keep the control with
  the same inputs at the same ticks, comparing reopen and replay.
- W10: the two-seat vote agrees but duplicates the month on the host.
  Case 1491 governs changing that work. Retain the exact joint witness,
  consent, pause, state, guest replay and disclosure checks.
- W7: keep the road-only control apart from competing meals (1508).
  Personal history and matter held; the contested choices differed.
  The second-machine refit passed. Human identification needs recorded
  play. Charging for a growth offer depends on Mordial D.

## Phases

These sections retain the original problems, changes and checks. Read the
dated status and findings for what now works. Earlier stops in Findings
and Progress describe the runs at the time; D7 and D10 govern new worlds.

### W1. Every starter world has life in it

**Boundary (1561).** The starter census and the two-fifths producer
floor on one [draw path](../shared/cosmograph/src/generate/kingdom_draw.rs)
do not demonstrate renewal. [S9](../mesocosm/design_docs/2026-10-28_sim_plan.md#local-support-at-founding)
owns the analytical screen and trial on a disposable copy. D10 still
reports losses. Do not tune the opening to avoid later collapse.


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

Before W8, New World used `Founding::starter` and entered as a
watcher. Only `--play` gave control, starting a different six-site,
60-member world with fewer food rules and a 60-tick epoch. A seed did
not suffice to move between the two.

**Build.**

- *One recipe.* `Founding::starter` (`cg/generate/starter.rs`) sets
  rest on its bodies. Random wounds are for tests only (D7).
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
  epoch was 60 ticks for `--play` until W9; both now default to a year.
- *Play from the page or command line (D14–D19).* Both use
  `runtime::LineageStart` on the same founding. Admit a living lineage.
  Show only its occupied homes and resident counts. A valid stand is
  necessary for deployment; a meal is not. Quick Play keeps the previous
  first member if placed, then tries homes and members in ID order.
  The picker takes one or more actual residents and a single camera
  subject. Reject a stale member instead of shrinking a request.
  Open an unplaced home watching there, with a reason and a way to
  choose another. An explicit fringe destination requests travel from
  a placed neighbour. Report the source separately from the destination.
  Keep the editor's full map out of Play. Report food and threats through
  the senses of the member concerned. The separate A1 search still asks
  for a viable meal.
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
starter seeds 1 to 24 every living lineage can be managed, with a reason
when a chosen site cannot deploy anyone. A lack of food never rerolls it;
each selected member belongs to the home, with one focus after reopen;
and with `daily` set, a placed world with nobody watching settles every
site and one with a played life keeps one by the minute.

### W2. The day step can read a world that is played

Before W2, placing bodies for play exposed processes the day step
could not read: `body:hazard`, `body:rest` and, in most worlds,
`body:walk:`. A refusal kept the whole world on the minute clock.
D7 leaves the hazard form for fixtures and old declarations.

**Build**, in `cg/population/dynamics/`:

- *Hazard, test and old-save compatibility only (D7)* (`compile.rs` `plan` and `shape`, a new `day/harm.rs`). Read the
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
execution modes; in the explicit hazard fixture, deaths by wounds over sixteen days by the day stand within
sampling error of the minute scheduler's across seeds 1, 3, 5, 7 and 1403.

### W5. Daily populations and real lifespans on for new worlds

**Ruled (1562), not delivered by the switches.** Express biological and
environmental rates in common world time. Derive intervals from the
physical and biological properties involved. Authored departures can
change those relationships. [Role timing](../shared/cosmograph/src/ecology/world_time.rs)
and the separate [mutualism refusal](../shared/cosmograph/src/ecology/mutualism.rs)
for `Rates::WorldTime` remain. Check growth, consumption, maturation
and reproduction across seasons, including explicit departures. Changing
host pace alone must leave the dated results identical.


Settled by D1. It does not wait for W3 or W4. These worlds thin over a year,
and without the switch some of them are empty within a day (Findings).

**Build.**

- `Founding::starter` sets `daily: Some(Daily::default())` and `real_time:
  true`. W8 has already put both ways into Mesocosm on it.
- *Settings.* The founding page and the host's configuration each get
  switches for daily populations, real lifespans and, once W3 lands,
  microbes dying back, and a list of rings with reach and step. Defaults as
  above.
- On a death, seek a successor in the expedition, not the whole line.
  Following a newborn recruits it without dropping the parent (D21).
  The place left behind settles at the next step of its ring.
- Keep travel advice live through the first real decision even if the
  ordinary window is shorter. Show a pending decision, consideration
  or action separately. Previewing an action never counts (D20).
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
about 15 hours, and hours can go by with no meal due. Measure the
player's whole loop, including publication and drawing, separately from
the simulator. Passing now works; the time it saves remains to measure.

**Build.**

- *What needs you.* One reading in `mesocosm-runtime`,
  `Runtime::needs_you() -> Option<Need>`, true while any of these holds: a
  review, checkpoint or question is open; the played creature detects another
  targeting it (D8) or is in a fight; it is eating, being born, giving birth or carrying out
  something the player asked for; it is wounded, or low enough to look for
  food; the player gave input within a settable time (two seconds, D9). Each is a case of
  `Need` with a plain sentence for the screen. A watcher has only the open
  questions and the input.
- *Expedition scope (1477).* The single-life tests below stay in force.
  For [party play](2026-12-28_creature_world_brief.md#sharing-the-world),
  evaluate the played deployment and explicitly pinned members, by ID
  once each. Apply D8 to each observer and its own attacker. An unpinned
  scout elsewhere can keep the expedition alive without slowing passage.
  Compare the same detected attack before and after pinning the scout.
- *Passing.* With no need, advance up to one day by default (D9) on
  the background worker and stop at the first tick where a need appears.
  The span ends early and never overshoots: test the need after each tick at
  the followed site. Keep a span inside the world's operation budget, which a
  single day of 1,440 ticks exceeded on four worlds (Findings). The log records the ticks passed and not the clock on
  the wall, so replay does not depend on the machine.
- *Publication (D23–D24).* Give a worker one second by default
  (`--pass-stretch-ms`, zero means one minute at a time). Finish the
  simulated minute in progress. Publish and continue automatically with
  the ticks left in the original pass. A need, question, expedition loss
  or new input ends the pass. An intervention discards only unpublished
  work. A save during a stretch reads the last publication. This is a
  limit on worker time between checks, not a day-speed or redraw promise.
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

The original thinning occurred even without microbes. Real-time upkeep
and reproduction changed the ratio of opportunities to breed per upkeep
payment. The brood change below addresses that ratio. The crossed runs
traced the universal loss to the old random wound generator; after D7
some worlds still starved. Neither a particular cause for every loss nor
a target population follows from the brood calculation.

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
Run it both with and without the microbe rule and record both.

**Measurements (D10).** Matter must hold. Keep reporting the original
three comparisons with the microbe rule on: across all 28 worlds,
none is empty, at least 21 hold half or more of their founding members at
the end of year three, and at least 21 still hold half or more of the lines
they had at the end of year one. These thresholds are this plan's proposal
in place of case 1165's comparison, which one seed cannot meet. Record
which roles fail and by which account. D10 leaves the ecology alone;
these comparisons do not decide W10 admission.

### W3. Microbes die back into the soil

**Boundary (1564).** [Hosted stock](../shared/cosmograph/src/population/dynamics/hosting.rs)
can represent concentration, capacity and host effects. W3's return to
soil is not the complete population model. Test descent, variation,
competition and dispersal between hosts, internal habitats and ground.
When individuals matter, deduct the realized share once. On death,
follow returned matter separately from any surviving microbial line.


Settled by D6 and D8 of the
[daily settlement plan](2026-12-24_daily_settlement_plan.md). The rule is its
S6, as proposed there.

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
  is never saved. Count residents independently of stands (D22). Under
  the new played template, wake on arrival and retry after a stand
  opens or a band starts another leg. Preserve old template behaviour.

**Done when** a region can be found by its address in a new and in a
reopened campaign, by the host and by a guest, and a guest typing the address
of a hidden region learns nothing; in Mesocosm a player walking to the next
site can account for the known residents as placed near their band
or explicitly unplaced, without inventing or losing any; reading and drawing bands leaves the world's hash unchanged; and
screenshots of both maps are in the receipts. Until W5 lands, test the
Mesocosm half on a starter founding with `daily` set.

### W10. A living world as a choice for an Isocosm campaign

By default a new campaign founds empty ground, `ecology: false` and a
population of one. Ordinary play never needs more (1433). “Living world”
opts into the [starter on table ground](../crates/isocosm-native/src/founding/blank.rs).
Neither mode gives the wildlife a player or a movement teacher (D13).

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
- *Admission (D11).* The [host](../cosmograph-host/src/founding.rs)
  must check one actual run of the exact campaign being offered. Bind
  the witness to that genesis, execution and rules. Found with the real
  table setup, demonstrate settlement without refusal, advance and
  replay to the same state. Report biological outcomes, including loss.
  Exercise a copy: opening the campaign must not silently age it. A
  bench run, a different seed, or separate successes do not suffice.
  Keep the four-event joint check on other generated ecology offers.
- *Who is by the minute.* A region is followed while a seat's character
  stands in it or the GM is looking at it. Each seat holds one attention
  window. [VttEndpoint](../crates/isocosm-native/src/endpoint.rs) already
  attaches or restores the seat's [window](../cosmograph-host/src/window.rs).
  Reuse it. Record changes to the region under the seat's grant, never a
  camera pan. The seats must agree which regions settle. This rests on
  W8's placing rule: otherwise every wild creature holds its region awake.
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
- *Long votes ([Final shape D17–D20](2026-12-28_final_shape_plan.md),
  cases 1541–1544).* While wildlife runs, seated regions stay awake through
  downtime. A full replica may restore the host's signed result of a day or
  more against its own predecessor. A shorter or bare record replays. Seat
  projections stay local to their audience. Compare the result separately
  with independent replay.
- *Turning it off (D12).* A GM's accepted command stops the wild
  world without deleting it. The table can advance by consent while
  biological time stands still. On resume, preserve biological age,
  remaining durations and the time to each biological deadline. Do
  not backfill activity or rewrite the dates of earlier events. Keep
  the pause across save, transfer, reopen and replay. Check repeated
  pauses. A month stopped with two days to maturity leaves two days
  to maturity, even when the calendar crossed a breeding date.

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
per round recorded. Reject an absent, mismatched, non-settling or
divergent campaign witness; admit an exact passing candidate even if a
biological event did not occur. Check that the same missing event still
blocks a non-campaign ecology offer. Compare active biological time
across a pause and an otherwise identical uninterrupted run, keeping
different calendar dates. Check host, guest and replay after resuming.

### W7. A lineage's movement rule

**Boundary (1566, 1567).** A ranked destination supplies neither the
physical means nor a completed trip. Test [displacement and transit](2026-12-14_cosmograph_simplification_plan.md#space-movement-and-terrain)
independently of preference, including carried life, continued itineraries,
interrupted legs and an advancing range without adult locomotion.


Settled by D6 and D7 of Mordial's plan. Build
[section F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule) as written
there. It is the specification and its done-conditions are this phase's. This section places
it in the code and fills in what F leaves open.

**Founding (D13, 1488).** A played starter and Mordial found a rule for
each deciding lineage, whether played or autonomous. Keep a supplied rule.
A neutral rule still considers staying. A saved recipe without the setting
keeps the old draw. An unplayed table and the W4 comparison opt out.

**Boundary with Mesocosm (1482).** W7 ranks movement alternatives. The
[response editor](../mesocosm/design_docs/2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play)
is separate: it lets a player examine and edit the explicit conditions
that bring a learned preference into a choice. A proposed condition is
not a paraphrase of W7's weights. It cannot reveal an unsensed target,
create an ability, count as a paid demonstration or bypass Mordial's
restriction on editing its movement rule during a run.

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

## Findings

- **2026-12-28 · W7, choosing an action and choosing a road.**
  [Choice](../shared/cosmograph/src/directing/choice.rs) scores available
  actions before it asks the movement rule about tied roads and staying.
  [Background crossings](../shared/cosmograph/src/population/dynamics/day/crossing.rs)
  instead use the fraction of unmet meals to estimate how many might
  leave. With feeding deferred the forced one-minute comparison matched
  for 68 members. With feeding due the background clocks sent 12 fewer.
  None had a pressing need. On the minute clock, 15 had a meal option
  worth −1 against roads worth 0. The migration threshold had been
  raised from 0 to 1,000 to make travel eligible even in that state.
  With the ordinary starter only one of the 68 was away after a day on
  each clock. [Controls](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--living-tables-and-movement).

- **2026-12-28 · W10, replay work before Final shape W5.** A table vote is one accepted
  change even when the host advances it in steps. Replaying that change
  as one operation exceeded the budget in the host journal. Use the
  same bounded replay as a load for an active living table through
  the longest offered vote, a year. The month passed with equal saves
  and a reopened map: 291.94 s host, 159.69 s guest and 178.26 s
  replay in release. Ten rounds took 102–122 ms each at the endpoint.
  Both maps stalled with older local renderer dependencies. Restoring
  the versions recorded with the map change fixed the shader test and
  desktop presentation. A native run opened a living map and stopped
  and resumed wildlife. [Runs and controls](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--living-tables-and-movement).

- **2026-12-28 · What a successful replay covers.** The local W10
  candidate replayed a month with one region awake. This is neither
  a [generated head](../cosmograph-host/src/founding.rs) admitted under
  D11 nor agreement with a guest. W9's [publication](../mesocosm/crates/mesocosm-runtime/src/runtime.rs)
  still calls `loop_game`; [the native seal](../mesocosm/crates/mesocosm-runtime/src/continuation.rs)
  fingerprints branch, genesis, entries and tick. Measure that work
  separately from geometry, settlement and draw time.
  [Scale and replay](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--scale-and-replay).

- **2026-12-27 · W10, host admission.** All three sizes settled and
  replayed as simulation candidates. A generated head requires a joint
  witness. The existing default offer checks capture, return, birth and
  counterplay in 60 ticks. That is one hour at the starter's clock.
  D10 concerned the three-year counts, not a change to Method 9.

- **2026-12-27 · W4, event wounds only (D7).** With return 27 of 28
  worlds stayed occupied, 16 held half their founding population and
  21 held half their year-one lines. Without return the figures were
  24, 10 and 21. The one empty starter with return, seed 7, lost
  344 of 367 members to tissue shortfalls. Its earlier controls for
  feeding by hosted microbes and single births remain relevant.
  Changing random hits again would not explain these losses. The
  [accounts](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-27--d7)
  give both censuses. The period-derived brood is a reading, not ruled.


- **2026-12-27 · W4, all 28 pairs with D6.** The ground clock and
  vacancy rule removed the universal loss but did not meet the three
  survival conditions. With microbial return, 23 worlds were occupied,
  13 retained half the founding population and 18 retained at least
  half the lines from a nonempty year one. The targets are 28, 21 and
  21. Seeds 2, 7, 10, 19 and 99 emptied by year one. Without return,
  the counts were 19, seven and 17. The two conditions also differ
  in whether decomposers can take soil. Neither is a clean test of
  feeding on living hosts. W10 stays blocked.
- **2026-12-27 · Retention in the daily step.** In
  `population/dynamics/commit.rs`, pruning validation entries to
  current groups and dropping unshared canopy readings preserved
  the three-year hashes and all four sampled tallies on seeds 0
  through 13. On seed 11 the largest sample of private bytes fell
  from 17.1 GB to 193 MB.

- **2026-12-27 · W4, checking the draw.** The rate and wound are
  drawn once by `Bodies::drawn_hazard`. On starter 0 the rate is 7
  in 64, the wound four cells. The original process expected 157.5
  hits per continuously occupied site per day. On the ground clock
  that is 2.1875 at full exposure, about 0.365 with one resident out
  of six. Day one actually produced 194 hits across 98 sites. Rest
  cost more than upkeep, even though none of the hits killed outright.
  The check uses the founding's actual start tick, which varies with
  the ages of the founders (`ecology/real_time.rs`).
- **2026-12-27 · Play at entry.** The native host reported nine
  physical poses on site 4 of starter 3, including the followed
  creature. The captured overview does not show it clearly, and
  other launches missed the first presentation deadline. This
  does not verify walking into another site or the duration of a day.

- **2026-12-27 · W4, seed 10.** With D4 alone this world held 359
  members in one line after a year, 186 after three. D6 produced
  482 hits rather than 3,580 by year one and no direct wound deaths
  rather than nine, yet this world emptied. It fixed 21,234 instead
  of 63,009. Reducing exposure is not a monotonic survival control.

- **2026-12-27 · W2 with D6.** Direct wound deaths were four by day
  and six by minute on seed 1, zero on the other four pairs. A gap of
  two is inside the counting error scale of 3.16. This is a weak check:
  there were 3,873 and 4,761 hits, and 917 and 1,065 survivors. On seed
  1 alone, 76 starved by the first day's end by day, when the other
  clock still held 384 of the starting 384, births included.
- **2026-12-27 · W4 with D6.** Seed 7 emptied with hosted stock death
  on. Its 388 deaths included 358 starvation losses and zero direct
  wound deaths. Matter held. This already fails W4's condition for W10.

- **2026-12-27 · W4, seed 7.** Even with hazards off, derived broods
  and feeding by hosted microbes together emptied this world on day
  31. Keeping single births instead left 22 alive after one year.
  Keeping the broods and disabling just feeding on living hosts
  left 150. Decomposition and the return to soil remained on. With
  D6 hazards and the same feeding control, 159 lived. This identifies
  an interaction, not a reason to exempt this world from feeding.

- **2026-12-27 · W8, after D3 and D5.** The non-daily page entered
  seed 3, saved it, reopened, went on and replayed. Of 1 to 24, four
  others lacked a stand and 19 lacked reachable food. The daily test
  replayed seed 3 too. The window and route caches charge columns, bricks,
  label runs, places and passages. The place index stores inclusive
  vertical runs, but its wire form remains the expanded sorted map.
- **2026-12-27 · W2, D2 and D4.** The two clocks now count a lethal
  wound at commit. Over the five seeds the day counted 22 and the minute
  42. The shared slots settle how to draw, not which bodies are present
  or how often they rest. See the [paired counts](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-27--d2-and-d4-before-vacancy-d6).

- **2026-12-27 · W4, what a hit measures.** Mark asked "i feel like
  maybe you're prefiguring outcomes and then having to fix them there, no?
  what is the hit calculation in the first place?" Cases 704 and 716
  gave the bodies probe an agentless hazard and a part chosen by living
  cells. The ranges originate in the probe's `HarmFounding` (`9b0ae46d`).
  Case 227 carried them into generated play for wounds, mood and rest
  (`59fdd248`). Its A1 battery ran three 60-tick epochs. The ranges do
  not measure the risk of an event at a particular place.
  The seed draws one rate (2 to 8 per 64) and one wound size (1 to 8
  cells) for the whole world. On each due site turn, slot 0 tests the
  rate. A target is drawn in proportion to its matter, and slot 1 picks
  a living cell to select the part. Emptying the root kills the body;
  emptying another part detaches it. Affordable rest uses reserve then
  tissue, leaves 2 mg and pays into soil. It costs a quarter of cell mass
  rounded up, an eighth for a healer, at least 1 mg. The minute choice
  heals one cell at a time; the daily form pays for all it can afford.
  The ground clock (D4) gives 20 trials per day, still the same pressure
  on one body as on a full site. D6 adds slot 2: the fraction landing is
  the lesser of one and eligible residents times founding sites divided
  by founding members. This is a density assumption, not a local weather,
  contact or terrain model. The survival floors measure the outcome;
  they do not occur in the calculation.
- **2026-12-27 · W4, D4 before D6.** At year three seeds 3 and 4 held
  570 and 194 living members. Seeds 0, 1, 2 and 5 emptied; with the
  hazard removed they held 287, 103, 62 and 428 at year one. On seed 0
  healing consumed 24,115 and upkeep 6,379 against 26,703 fixed, with
  1,100 starvation deaths but only 21 direct wound deaths. These are
  gross transfers, not a causal attribution of each death. W4's condition
  already fails independently of how the other seeds finish.

- **2026-12-27 · W4, crossed controls.** With microbial return on, each
  starter ran for a year with both switches crossed. Minute hazards
  emptied every world at either brood size. With hazards off, single
  births left all 28 inhabited; derived broods left 27, losing seed 7.
  In `harm/hazard.rs` a site had 1,440 chances per day at 2 to 8 in 64.
  `ecology/real_time.rs` stretched upkeep and reproduction but not this
  site process. D4 puts it on the same clock as decomposition.
- **2026-12-27 · W8, stand windows.** Seed 3 has 268 distinct windows.
  The largest holds 34,755,110 water cells. The old column builder in
  `isometer-space/src/places/columns/derive.rs` materialised a position,
  then a label, for each. Bounding retained windows cannot prevent this
  temporary allocation. D3 and D5 address the two costs separately.

- **2026-12-27 · W2, sixteen days.** All five unplaced starters had fewer
  direct wound deaths by the day than the estimate from minute targets:
  1,316 against 3,103 in total. Only seed 3 still held bodies at the end,
  one by the day and 128 by the minute. Matter held. The minute check
  observes the target after the tick; it does not assign the cause.
  The comparison does not establish agreement within sampling error.
  D2 resolves the draw, not the comparison.
- **2026-12-27 · W4, stop before W10.** All 28 starters emptied by
  year one, with or without microbial death. Matter held. With death
  on, the daily tally counts 43,165 losses to starvation and 8,032 to
  direct wounds in 51,208 deaths. All five roles lost lines on day one.
  A shortage in the lineage tissue account after feeding and upkeep
  counts as starvation; the tally cannot assign it to one underlying
  cause. At seed 7 with stock death on, 92 bodies survived three years
  with hazards off and brood one. Either hazards alone or the new brood
  alone left none, as did both together. This is a failed survival check
  under the daily draw, not a comparison to minute play.
- **2026-12-27 · W8, daily entry.** With daily populations and real
  lifespans selected on the page, seed 3 played, saved, reopened with
  the same actor and hash, advanced and replayed to the recorded hash.
  The host test retained the page and open game across replay and
  reached 16,181 MiB private. The test now drops them on close.

- **2026-12-27 · W8, non-daily Play is blocked.** The page and play
  recipes agree at 1, 32 and 65, apart from epoch. Seeds 1 and 2 explain
  that there is no food within reach. On 3 the host test used 16.2 GiB
  private before completing entry, run alone. Stopped that process on
  the 32 GiB host. The 64-window geometry cache and the cell-by-cell
  labels for water in Isometer are candidates, not a heap profile. D3 and D5 now cover both retention and the shared index. The non-daily save and pose contract still stands.
- **2026-12-27 · W8 preflight, W2 admission.** Seed 3 alone of 1 to 24
  passed the stand and food checks. Seeds 6, 7, 22 and 23 lacked a stand;
  the other 19 had no food within reach. On the separate daily admission
  check, every placed starter from 0 to 47 compiled. This is distinct from
  being able to play it and from qualifying wound rates across clocks.

- **2026-12-27 · W1.** The complete starter census finds a living member
  of every selected played line. Only the nine previously bodyless rosters
  change. The two inhabited worlds with an empty played line keep their
  roster and declare the inhabited replacement. The declared recipes
  regenerate the same genesis. Flooding still follows the drawn terrain.
- **2026-12-27 · W6 tabletop.** The host constructs each address only
  after `isocosm-native/src/map/view.rs::regions` filters for the seat.
  Lookup in `isocosm-views/src/table_map.rs` searches this projection;
  failed searches stay local, so an undisclosed address and unknown text
  give the same response.

- **2026-12-27 · physical state has two owners.** The stands in the templates
  are available even when a place is settled. Both Cosmograph's
  `spatial/foraging.rs` and Mesocosm's `spatial/generated_body.rs` used
  to install them at founding. For a daily world Mesocosm now projects
  Cosmograph's poses. A dormant stand in a template is not a follower.
- **2026-12-27 · W2 draw before D2.** The minute target is mass-weighted
  using the tick and the world actor (`targets.rs`). The hit and part use
  a global action number and a slot (`stage/staged/mod.rs`). A settled
  place does not generate those actions. Both alternatives use seed, site,
  tick and slot by the day. D2 requires it by the minute too in new daily worlds. Older worlds retain the action draw.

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

- **2026-12-28 · W8 and W5.** A lineage can be present even where the
  previous first member lacks a stand. A stand and a reachable meal are
  distinct facts. An hour of advice can expire before an animal has any
  decision due. Even a live request may lose to staying put.
- **2026-12-28 · W6.** Waking can find fewer supported stands than
  residents. The search is bounded, so failure does not prove there
  is nowhere in the site a member could stand. D22 replaces exact figure
  parity with accounting and retry.
- **2026-12-28 · W9 and W10.** The followed day already misses the timing
  reading before drawing. The host runs two scheduler passes for a month
  where a guest runs one. These are repeated computations, not extra
  biological time. Compare changes against the same witness and replay.
  On the first pass the camera's own change to attention invalidated
  a worker's result. Compare against the revision it started from, not
  an earlier published section. Keep the separate host work with case 1491.
- **2026-12-28 · W7.** A request reaching a decision does not establish
  what the road scorer chose. Separate eligibility for travel, competing
  acts and selection among roads including staying. Keep the paired
  comparison below the movement rule separate from ecological outcomes.
  Case 1508 accepts different choices by scale. Check matter, individual
  history, survival and responses to disturbance rather than forcing
  matching distributions when the options differ.

## Progress

- **2027-01-01.** Cases 1561, 1562, 1564, 1566 and 1567 distinguish current W1, W3, W5 and W7 results from the architecture targets. Design only.

- **2026-12-26.** Written from the two plans above, the code at `968e266` and
  the measurements in Findings. Nothing built.
- **2026-12-26.** Reordered under D1. W8, W9 and W10 added; W1's fixture
  sweep and W2's mutualism forms dropped; W5 no longer waits for W4;
  `body:walk:` added to W2 and the placing rule to W8 from the runs in
  Findings. Nothing built.
- **2026-12-26.** Mark answered W3 and W7, both yes (daily-settlement D8,
  mordial D7). Nothing built.
- **2026-12-27.** W1 and W8 implemented for verification. The living
  kingdom replacement, played-lineage fallback and deferred placement are
  readings, not rulings. The page and command line use `Founded`, with
  distinct Play and Watch entries for the projected session. W2 reads
  steps, hazards and rest and collects unsupported processes in one pass.
  W3 implements daily-settlement D8. W4 reads the brood from real-time
  periods and pays for additional young above the birth gate.
- **2026-12-27.** The placement check passed with daily explicitly on.
  Added switches for the population clock, ring reaches and steps, and
  lifespans. The starter default still awaits W2. W3 repeated S6's four
  runs with each member's own draw. All held matter; the counts differ
  from the trial (daily-settlement S6). A pre-change world loaded and
  advanced with the same two hashes.
- **2026-12-27.** Daily Play and settings checks passed. Non-daily
  entry stopped before completing seed 3; the 24-seed check is open.
  Tabletop addresses compile, awaiting a run and both map captures.
  All 56 W4 runs completed, 0 of 28 with microbial death met the
  population floor. W10 stays blocked. See Findings.
- **2026-12-27.** W6 host and guest projection, reopen and lookup
  tests passed. In the native host, searching the second of four visible
  addresses moved the current region and the map heading. The Mesocosm
  map, bands and waking remain open.
- **2026-12-27.** The full Cosmograph release suite and repository checks
  passed. W1 meets its census and suite conditions. The W2 five-seed
  comparison is complete, but the wound condition is unmet. W5 awaits
  W2 and W8. Paid rest and period-derived broods are readings, not
  rulings. See Findings for the W4 stop before W10.
- **2026-12-27.** W8 passed the 24-seed sweep after D3 and D5. D2 and
  D4 stopped the universal loss but missed the W2 comparison and W4
  survival conditions. D6 is in verification. W6 has a shared figure,
  a disclosure-filtered map, address entry and preferred stands at wake;
  the host checks are open. W5 defaults still await W2.
- **2026-12-27.** W2's five pairs repeated after D6. W5 defaults
  enabled under D1. W6's wake, read-only projection and geometry checks
  passed. A cut-invariance test used a founding whose first day gave
  no vacancy misses. Repeating on a founding with both hits and misses.
- **2026-12-27.** With both defaults on, the 48 placed starters,
  the played and watched tier checks and the short replay passed.
  W6 displays bands on the founding map, tested with an actual address
  and a hidden-site control. The opening of an advanced projection
  exposed the need to wake the site before checking a stand. W5's
  ten-day crossing and W9's time checks remain open.
- **2026-12-27.** W6 waking now also covers taking up a life after
  advancing a projection. Verified the stand in the runtime and the
  grid proportions in the native map. W4 failed for three of 0 to
  10 with D6. See the role and account breakdown in the run evidence.
- **2026-12-27.** The advanced projection now wakes a follower's
  site before the stand check. The separate food check can still
  refuse play. The release library and hook checks passed.
- **2026-12-27.** Repeated W4 on all 28 pairs after D6 and the
  retention change. Matter held, survival failed. Checked the first
  day's rolls against the generated processes and recorded native
  Play's mixed results. W5 and W6 still need a played crossing.
- **2026-12-27.** W4 ran all 28 pairs under D7. The earlier test
  hazard remains opt-in. The lineage count reached the proposal,
  occupancy and headcount did not. Reported before W10.

- **2026-12-27, W9.** The background loop reads the first need after
  each minute. New input cancels the unpublished pass. The ordinary and
  passing loops share attention and placement between minutes. A save
  reads the published cut. The date, reason, hold key and pace controls
  use the runtime's clock.
- **2026-12-27, W10.** The local start page keeps ordinary campaigns off by
  default. A living campaign retains daily settlement and real time on
  the selected grid. The table host already attaches a native window
  through `VttEndpoint::for_table`. Reuse that attachment and change its
  region without making a command for a pan. The map shares downtime
  offers with the table, and gives wildlife a figure rather than a sheet.
- **2026-12-27, W7.** Implemented F's recorder, fitted and written rules,
  movement ties on both clocks and standard boards for verification.
  Human identification and paying for a growth offer stay open as above.
- **2026-12-28.** Reconciled the [whole-game inventory](2026-12-28_creature_world_brief.md)
  with W1–W10. Clarified what W9 and the W10 month check establish.
  The order and earlier checks stand.
- **2026-12-28.** Recorded D11–D12 and the expedition scope of W9
  (1477). A campaign needs its own joint witness. Older findings and
  the local prototype predate these decisions. They do not close W10.
- **2026-12-28.** Distinguished W7's movement rule from the conditional
  responses in Mesocosm (1482). W7 retains Mordial F's acceptance checks.

- **2026-12-28, W10.** Connected the exact [host witness](../cosmograph-host/src/founding/campaign.rs),
  map grants, proposals and wildlife, and the [biological clock](../shared/cosmograph/src/population/dynamics/clock.rs).
  The earlier one-region candidate did not exercise the host journal.
- **2026-12-28, W7.** Applied D13 to played starters and native rhythm
  founding. Tested aggregate and individual movement across six seeds.
  Keep the unplayed table, W4 and older saves on their recorded choices.
- **2026-12-28, W10 desktop.** Verified the living and ordinary map,
  reopening, and the GM wildlife controls with the renderer dependencies
  recorded on the map change. The month vote still takes minutes.
- **2026-12-28.** D14–D22 implemented in the shared starter, selection,
  advice, passage and placement paths. Play from the command line and
  page, including a watch-only start that can switch homes, uses a
  managed lineage, selected deployment and one camera. Known residents
  without stands still count. The earlier W8 meal refusals and W9
  failures to enter describe the old admission rules. Separate expedition
  subdivisions, spawning against local stocks and priority sheets are
  still part of the creature-world and composition plans.
- **2026-12-28, D23–D24.** Publish shorter stretches, then continue to
  the original cap. Input acts on the last publication. A five-tick
  control preserved its first minute on interruption; uninterrupted
  passage matched ordinary play and replay. The revised single-publication
  controls took 47.459, 108.816 and 119.444 seconds per day before drawing.
  The timing reading failed. A one-second worker budget does not satisfy
  it. Full presentation and played-year costs remain open.
- **2026-12-28, W7 and W10.** Verified the movement refit and altered
  record control on a second physical machine. Kept the competing-meal
  difference and checked matter and personal history (1508). The voted
  month ran 87,660 scheduler calls on the host and 43,830 each for
  guest and replay. Preserve their agreement when addressing case 1491.
- **2026-12-28, W8, W5 and W6.** All 24 starters deployed a resident.
  Verified selection and changing focus on the desktop. On seed 1 a
  request at entry took member 199 from 62 to 2 at +162. Five of the
  seven earlier residents had stands on arrival. The short and ten-day
  checks both reopened and replayed. Need stops were disabled to isolate
  the crossing. The watch and deployment tests cover those stops separately.

- **2026-12-28 · W10 and Final shape W5.** A month of consented downtime
  now runs once with seated regions still awake (1542). A full replica
  checks the supplied result or replays the bare record. The independent
  audit reaches the same save. See the
  [vote comparison](archive_docs/receipts/2026-12-28_final_shape_plan_receipts.md).
