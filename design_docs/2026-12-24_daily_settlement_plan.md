# Places settle by the day

**Status:** 2027-01-02. Settled rows are [bodies that count for many](#bodies-that-count-for-many)
(1619), with a default target of sixty-four per place. The [architecture rulings](2026-12-31_cosmograph_architecture_plan.md#decisions)
on time, hosted life, movement, competition and reductions distinguish
the targets below from current day behavior. [Search](#search-before-a-meal)
and [population structure](#structure-through-the-day) apply 1597 to
1599, 1601 and 1602. [Physiology between decisions](#physiology-between-decisions)
applies [the common instructions and continuity rules](2026-12-28_composition_and_behavior_plan.md#genetic-instructions-and-recursive-agency) (1585 to 1596)
and [implementation decisions](2026-12-28_composition_and_behavior_plan.md#implementation-rulings-for-the-five-instructions-and-recursive-agency)
on copying, contact, vigilance, learning and identity. As of 2026-12-28,
S1, S2, S4 and S5 built and checked; S3 run on five seeds.
Cosmograph steps every place nobody is following on the world's own
cohorts, site stocks and hosted stocks: once an hour in the sites round a
followed life, once a day elsewhere. The followed life's own site keeps
the minute scheduler. New starter worlds use the day step and real-time
rates; other drafts and old saves keep their settings. Compared with the minute scheduler on five starter worlds for
sixteen days ([Findings](#findings)). Mark answered the four questions of
2026-12-24 the same day (D3, D5, D6, D7). S6, what a hosted stock gives
back, passed the stock comparison under D8 (living-world W3). The new
W2 forms admitted all 48 placed starters. The direct wound comparison passed after D6.
Case 1465 (living-world D7) retires random wounds from new worlds.
D2, D4 and D6 still apply to the wound probe and saved rules.
With microbial return, 27 of 28 starters remain occupied after three
years and 16 retain half the founding population.
Cases 1494 and 1508 govern acceptance across scales. Living-world D22
distinguishes known residents and physical stands. Cases 1557 and 1558
govern selective detail and [background anatomy](#structure-through-the-day).
The existing site tiers and canopy curve do not meet those targets by themselves.

**2026-12-31 clarification.** [The model](#the-model) distinguishes the
share available to travel from the movement rule's choice of destination
or staying. The earlier measurements describe the code they tested.

The work that turns daily settlement on is in the
[living world plan](2026-12-26_living_world_plan.md); its D1 (2026-12-26)
puts the switch before the tuning of births and microbes.
Paths are relative to the Isocosm repository.

**For:** the population work of [E4 to E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit)
as built: the day step, the switch between the two engines, the group cap
and real-time rates for composed worlds. **Not here:** speed bars (the
execution plan states them), saved state in place of replay (Schema 9),
the world-time rule set under `Rates::WorldTime`, and Mordial's board.

It serves the [vision](vision.md): the day step is the behaviour of
populations, one rule per place whose numbers come partly from the world
and partly from the bodies standing there.

## Decisions

- **D1, finish the solver by the day (2026-12-24), applies processes.6 and processes.18.** Asked "finish the draft population solver [...] It should run by the day with real lifespans and a cap on groups, and today's engine should stay for the lives someone is following", Mark: "go ahead". The draft's dense runner, second census and checkpoint are replaced; its trait compiler and integer allocation are kept.

  Links: area Processes and rules · draws on 1165, 1430, 1432, cosmograph-simplification D1, cosmograph-simplification D4 · governs cosmograph::population::dynamics · summary Unfollowed places step once a day on the world's own cohorts; followed lives keep the minute scheduler.

- **D2, a population is a cellular automaton of places (2026-12-24), applies processes.6.** Mark: "we were making some design considerations like on the regional level treating populations like cellular automata (reusing part of that from mordial!); contrasting environmental processes, those aggregate processes, and the processes of subjects". Each place is a cell stepped from its own state and its neighbours' arrivals. Asked which part of Mordial, Mark the same day: "I don't think that we've necessarily built the part of Mordial that it would count. I think that what we should do [...] as far as the bit that we would use in both of them, is figure out how to [...] design cellular automata from rules, and also [...] derive rules from how the player behaves, to describe and define cellular automata that can run without the player." That design is now [a lineage's movement rule](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule), approved for the plan with its details still proposals, and the day step calls nothing of Mordial's. Open: a followed life's whole place leaves the cell rule today.

  Links: area Processes and rules · draws on cosmograph-simplification D6, cosmograph-simplification D11 · summary A place is a cell; its rule comes from the world and from the bodies there.

- **D3, the site is individuals, the sites around it a middle tier (2026-12-24), refines processes.6 and applies sim-execution D23.** Asked what the others in a followed creature's place are, Mark: "the stuff on screen or the stuff in the site really is the stuff that should be individuals, because that's the stuff that you can interact with, and then it matters what its schedule is because it's playing out, right? And you can interfere with it. Otherwise, the population mechanics are the ones that would be handling that species interaction." And: "that site and the sites around it are the only things that would be on that individual tier, right? Everything else would be population, and even the things that aren't in your current site don't have to be like rendered entirely. They could be partially like done." And: "I think that there should probably be things between individual and population tier or aggregate tier, you know? Like, probably there should be like, you know, more and more stuff depending on how we can process it." Read as: the followed life's whole site lives by the minute, the sites around it are a tier between, the rest are populations, and the number of tiers is a setting. Small bands with a rough position and activity for the middle tier were suggested to him and are not his words.

  Links: area Processes and rules · draws on sim-execution D23, sim-execution D25, daily-settlement D1 · governs cosmograph::population::dynamics · summary Everyone in the followed life's site is an individual; the sites around it are a tier between; everywhere else is population; more tiers can follow.

- **D4, every patch has a three-word address (2026-12-24), refines world.3.** Mark: "I think the value of having the world map divided up into like a grid in the manner that that people do with that, like, what is that, like that 3-term map system where like every like a patch has an address that is like 3 random words. I think like we could do that, and the value of that would be that when you're inside that thing, like that site and the sites around it are the only things that would be on that individual tier". The patch is the site, which is a cell of the map's grid already, so the address names the tier's boundary. Words made from the world's own seed were suggested to him and are not his words. No outside word list or service is used.

  Links: area World generation · draws on world.3, daily-settlement D3 · governs cosmograph::map · summary A site is a patch of the grid with an address of three words; tiers are bounded by patches.

- **D5, an unfollowed population acts on what its line knows and learns by evolving (2026-12-24), refines cosmograph-simplification D8.** Asked whether the population nobody follows learns, Mark: "it doesn't learn from me, and it doesn't learn from you. Who's it going to learn from? I guess it'll just generally, there will be things that it knows. And yeah, I can learn like from the things that it knows, the strategies that have worked for it. But in the manner that things evolve or should evolve. But I don't think that we don't have to generate the equivalent of a player providing input to teach essentially the neural net of the lineage that they're dealing with." And: "That's the thing that makes your species special, I would say. And later on, if we need to, we can think of manners to address that. A disparity between player creatures and unfollowed generated populations."

  Links: area Processes and rules · draws on cosmograph-simplification D8, daily-settlement D1 · amends cosmograph-simplification D8 · governs cosmograph::population::dynamics · summary A settled group acts on the weights its bodies carry and changes only by inheritance and selection; nothing stands in for a player's teaching.

- **D6, microbes give matter back to the ground (2026-12-24), refines ecology.6.** Mark: "Should microbes give matter back to the ground? Of course they should. Absolutely. Microbes are dying all the time, right? They're living and they're dying and they're birthing and they're dying. And so in that process, they should be depositing stuff into the ground. That's why they're decomposing stuff, right?" The rule itself, with its numbers, goes to him before it lands.

  Links: area Ecology · draws on ecology.6 · governs cosmograph::spread::hosting · summary A hosted stock dies as it lives and what dies returns to the soil; the exact rule is shown before it lands.

- **D7, past the cap the body is drawn by head count (2026-12-24), applies processes.6.** Asked whose body survives when a crowded place joins similar groups, Mark: "Drop a head count." And: "my feeling is that the answer to 1 should address most of 4 [...] maybe the real solution is that you should be using population mechanics, and that is the merge, and not that we have to do an extra thing if that's what's happening. On the other hand, if you are talking about population mechanics and that is the merge, then yeah, I think that makes sense." It is: a settled place is already groups with a head count, and joining two is one more step of the same. The question described the build wrongly: `merge.rs`, `cap`, already draws the body by head count, so nothing changes.

  Links: area Processes and rules · draws on daily-settlement D1 · governs cosmograph::population::dynamics · summary When groups join past the cap, whose body stands for all is drawn by head count.

- **D8, the microbe rule as proposed (2026-12-26), applies D6.** Asked "Microbes (W3): should they die back into the soil? I'd say yes", with the living world plan linked, Mark: "yes and yes, i suppose", the second yes being mordial D7. It is read as approving the rule in S6: at each of a stock's turns a twentieth of it dies and goes to its site's soil, and a decomposer leaves soil alone. The question did not repeat the numbers, so the rate stays a setting of the world.

  Links: area Ecology · draws on ecology.6, daily-settlement D6 · plans living-world · governs cosmograph::spread::hosting · summary A twentieth of a hosted stock dies at each of its turns and returns to the soil. The rate is a setting of the world.

## The model

A cohort is the unit of state in both engines: a contiguous identity range
sharing one body, with a signed pool holding what its members hold beyond
or short of that body. The day step adds no second census. It reads the
cohorts standing at a settled place as rows, steps them, and writes them
back, so a save, a rollback and the witness hash see one population.

| Piece | Where | What it holds or does |
| --- | --- | --- |
| Setting | `rules.daily: Option<Daily>` | `day` (ticks between steps), `groups` (cap per place), `refuge`, `search`, `rings` (below). Absent, nothing settles. |
| Settled set | `State.settled: BTreeSet<Id>` | Places the minute scheduler skips. Witnessed and journaled; left out of the save and the hash while empty. |
| Last step | `State.through: BTreeMap<Id, Tick>` | How far a settled place has been stepped, for places ahead of the day's last boundary. Emptied at each day boundary; witnessed, journaled and left out while empty, as the settled set is. |
| Tiers | `rings.rs` | `Ring { hops, step }`; which ring a site is in; the step at a ring's boundary; `site_tier`. |
| Bands | `bands.rs` | `bands(site)`, a reading of a settled site: at most eight members each, with a rough position and what they are doing. Derived, never saved. |
| Addresses | `map/patch.rs` | `Genesis::address(site)` and `site_at(address)`. |
| Plan | `Cache.plan` | Site rules (sunlight, weather clocks, dung rot, sorting, rot rate) and one `Biology` per body shape, compiled from the processes that body qualifies for. Derived, never saved. |
| Row | `rows::Row` | One cohort across one window: members, tissue, body clock, the tick it has stood unstepped since, what its body says of it (bite, canopy curve, mood), and the window's parts (stayed, crossed by place, woke, died, young, scattered by place). |
| Body | `dynamics/bodies.rs`, `day/bodies.rs` | Each row's levels, memories and genome, stepped after meals and losses ([below](#bodies-that-count-for-many)). Saved on the cohort as `Cohort::vitals`. |
| Window | `day::Place::settle` | Turns, meals, growth, fates, rot, crossing, ground, over the ticks after `from` up to now. |
| Commit | `commit.rs` | Splits each changed cohort by identity offset into its parts, bears newborn cohorts, writes the ground, then holds the place to its cap. |
| Hosted stocks | `hosting.rs` | A surface lineage's turn at a settled place: rot, entry into bodies, feeding, release from the dead, worked on cohorts. A cohort divides where a stock enters only its first members. |
| Handoff | `leave_day`, `unsettle`, `realise` | Settles the part of the day a leaving place has stood, then turns each pool into bodies holding q and q+1 so the minute scheduler reads true holdings. |

**Which engine runs a place today.** At the world's first tick and at every
day boundary, a place is settled unless someone follows it or it holds a
particular life. Followed: a root, an attention root or buffered
identity, a released identity inside its collection buffer, a spatial
pose, or a place an open window examines or pins. Particular: a living
authored, directing or participant body. The scheduler checks the
followed set every tick; particular bodies are found at boundaries. With
the setting on the scheduler advances a tick at a time whenever any place
is on it, in both execution modes, so a handoff does not depend on how a
caller cuts the clock. A world with every place settled and nobody
travelling runs straight to the boundary, and a span with nothing on the
minute scheduler builds none of its indexes
(`schedule/mod.rs`, `advance_span`).

**Ruled (1550, 1553).** [Following a history](2026-12-31_cosmograph_architecture_plan.md#let-the-games-change-and-read-that-history)
keeps evidence without pinning a life, waking a site or changing its
rings. When active attention actually switches the solver, preserve the
switch and the attention responsible as protected context. A request
can precede the switch or leave the current tier unchanged. In testing,
separate the arrival of a second pin, release of the first and expiry
of the last buffer. Only the effective transitions change the model.

**Tiers.** A site is in one of three tiers (`site_tier`): by the minute,
in ring *n*, or by the day. `Daily.rings` lists the rings from the inside
out, each with its reach in `hops` and its `step` in ticks. A site
belongs to the innermost ring whose reach covers the fewest routes from it
to a followed site; a site awake only because an authored body stands
there has no ring. The default is one ring, two hops, stepped every 60
ticks: on a square grid the eight sites touching the followed one and the
four beyond its sides. More rings are more entries: each reaches further
than the last, steps no faster, and divides the day. An empty list is the
two tiers of S1. A ring's step is the day step over a shorter window, from
`through` or from the boundary, so no rule is written twice. Members who
cross into the followed site arrive by the hour. A site left behind
settles again at the next step of any ring and not only at the day's end.

**Bands.** `Simulation::bands(site)` cuts each group into blocks of up to
eight by identity, so a member stays in its block when a group divides.
Each band has a position across the site in 65,536ths of its side: a home
drawn from the seed, the site and the block, and for a moving animal a
straight walk between stops drawn every six hours within an eighth of the
site of that home. It says one of growing, feeding, searching (in a mood
low enough to leave), resting, dormant or dead, read off the row as the
day step reads it. Reading bands changes nothing in the world. The board
does not draw them yet, and a site that wakes places its bodies as before
and not where its bands stood.

**Addresses.** A patch is a site, one cell of the map's grid, and its
address is three words. Each world draws sixteen consonants of 24 and four
vowels of ten from its seed; a word is consonant, vowel, consonant, vowel,
consonant, 1,024 of them, with its last two sounds fixed by its first
three, so that no two words differ by a single sound. A keyed shuffle of
the 2^30 addresses, which can be run backwards, gives every site one and
puts neighbours far apart in the list. Nothing is stored. An address typed
with spaces, dots or hyphens in any case reads back; one that names no
site of the world gives none. The words are made here and no outside list
or service is used.

**Learned roads.** Among the moves due on a member's turn the day step
keeps those with the highest learned act weight where a member policy
and learning apply (`directing/learn.rs`, `acts_known`). This filter is
distinct from the movement rule. [Rows](../shared/cosmograph/src/population/dynamics/rows.rs)
read both. With seeded ties and a movement rule,
[crossing](../shared/cosmograph/src/population/dynamics/day/crossing.rs)
samples the remaining roads and staying. The [movement rule lookup](../shared/cosmograph/src/directing/movement/roads.rs)
checks personal, subclade and lineage rules in that order (1548).
This uses prior learning, not a new lesson in a settled place (D5).

**Leaving the day.** A settled place that gains a follower is settled for
the ticks since its last step, then released, so no hour is skipped or
lived twice. A row that arrived after the boundary is stepped from its
arrival. A particular life is never a row: it lives by the minute.

**Stirred places.** A window is stepped whole unless a hosted stock has
a turn to take in the place (`hosting.rs`, `stirred`): one in the ground
that rots or enters, one in a living body it feeds on, or one the dead
hold. Such a place is stepped from one of the stocks' turns to the next
(`commit.rs`, `step_places`), each turn worked as the scheduler works it
(`spread/hosting.rs`, `turn`): stocks by key, the ground before bodies,
bodies in identity order, each taking the rule's share of what is left.
A turn so meets the bodies as they then stand, and a carrier that crosses
arrives before the next. A stock beside a body with a reserve, which it
would feed on or leak into, has no daily form: its place goes back to the
minute scheduler.

**What the day cannot read.** A world whose periodic processes include
one with no daily form does not settle at all, and `daily_refusal` says
which. Neither does a world with counted births, biological continuity,
capacity-bound spreads, item custody, local reserves, root stores or
climate (`compile.rs`, `plan`). A body the plan cannot read keeps its own place on the minute
scheduler: the place is not admitted, or is released at the boundary that
meets the body, and `daily_unread` gives the reason. An advance never
fails for it. A place released this way keeps the day it had not yet
settled unstepped.

**Ruled (1557).** Keep D3's followed site on minutes. Adjust resolution
by process category and refine the work its dependencies require.

**Ruled (1569, 1570, 1581).** Each process declares its inputs, effects,
boundaries and supported methods. Use derived or specialized reductions
where applicable and selective finer execution elsewhere. Join complete
competing bids at the interaction. Only explicitly divisible work scales
down. Schedule fully specified independent transfers; use the finest clock
temporarily only for inseparable coupling.

**Ruled (1598, 1599).** Hand off complete bids, protected rights and
prepared alternatives to [E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together)
before any local award. Do not use [proportional arithmetic](../shared/cosmograph/src/population/dynamics/allocate.rs)
alone to decide incompatible complete bids. Keep it where the declared
sharing rule applies. Repartition a row without adding chances or letting
a fallback defeat a primary claim. Test already secured access separately.

**Reading, not ruled.** Distinguish the world refusals above from a
local unreadable body. Have `compile::read_process` report the supported
methods and limits of the process it reads. Cover native turns as well.
Where a finer process takes part of a row or draws on its balance,
`step_places` must stop the affected work at the shared boundary,
[settle once](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together)
and carry forward the remaining time and quantities. Counting a whole
place as awake is not a substitute for joining the two claims.
[Mixed-period checks](2026-12-31_cosmograph_architecture_plan.md#compile-what-can-change-and-who-can-reach-it)
must cover the current refusals, not just eligible starter worlds.

**What each refusal protects (proposed checks, not support today).**
Compare the same accepted operations with the existing owners below.
A missing joint method leaves the corresponding refusal in force.

| World option | Work that cannot be skipped or done twice |
| --- | --- |
| [Counted births](../shared/cosmograph/src/schedule/births.rs) | Partition protected parents from the counted share. Reconcile paid reproduction, newborn counts and identities at birth, not from the net change in residents. |
| [Biological continuity](../shared/cosmograph/src/stage/continuity.rs) | Return work already paid and dated parentage, including birth order where descent reads it. A summarized birth must not invent an ancestor. |
| [Spread capacity](../shared/cosmograph/src/spread/capacity.rs) | Evaluate the bound on the actual substrate. Join [overflow](../shared/cosmograph/src/spread/transport.rs) with departures, losses and later arrivals. |
| [Item custody](../shared/cosmograph/src/custody/follow.rs) | Preserve the actual carrier chain through travel and changes of holder. Merge neither an assigned item nor its duty into an anonymous balance. |
| [Local reserves](../shared/cosmograph/src/systems/carry.rs) | Keep the link between a part's nourishment and its available capacity when allocating work and exchange. |
| [Root stores](../shared/cosmograph/src/anatomy/root_store.rs) | Distinguish exposed parts from storage. Resolve withdrawal, growth and loss against the same tissue. |
| [Climate](../shared/cosmograph/src/climate.rs) | Read conditions over the affected dates, including a threshold crossed and reversed within a day. The [regional water feedback](2026-12-31_cosmograph_architecture_plan.md#how-living-cover-changes-the-future) is separate proposed work. |

**Ruled (1555).** A day is a window for [periodic work and selective
wakes](2026-12-31_cosmograph_architecture_plan.md#compile-what-can-change-and-who-can-reach-it).
Keep frequent processes on their own clocks. Respect arrival, expiry
and threshold boundaries inside the window. Capture contributions at
settlement, including those from ordinary periodic work.

**One window at one place today.** Rows sort by line, shape, state of life,
birth and first identity; no result depends on storage order or on when
a shape was first compiled.

1. *Clocks.* A process on a body's clock fires at `(t - born) % period
   == 0`; the window counts exactly those ticks, per row. A line that
   deliberates gives each member a turn where `(t + identity) % decides
   == 0`: feeding at that pace is counted as member-ticks over the pace,
   the remainder settled by a draw, and a crossing is taken on the turn
   itself.
2. *Turns.* A member bites on its turns until it holds its fill: the
   rule's fullness, or all its body has room for, and the window's upkeep
   on top. A member at its fill does not eat.
3. *Meals.* A bite lands on one part of one body, drawn by what the parts
   hold, so it takes `sum of squares / sum` of the body's tissue on
   average (`anatomy::bite_spread`), a whole unit at least and the
   eater's meal at most; a fauna eater leaves the detritus rule's share
   as dung. Bites spread over prey and carrion by the diet's weights;
   each food is shared among its bidders with the remainder carried,
   never created. [Daily defaults](../shared/cosmograph/src/population/dynamics/mod.rs)
   set `refuge` and `search` to zero. A world may hide the last `refuge`
   members at a place. Before competition, the turn calculation uses
   `found / (found + search * ask / 1000)`, with [integer limits below](#search-before-a-meal).
4. *Growth.* A producer is followed through the window by its own clock
   (`day::Place::grows`): growth turns, the scarce draw and upkeep in
   the order they fall, growth first on a shared tick, what it eats and
   what is grazed off it spread evenly across the window, the walk
   ending where it holds nothing. A growth turn is due by the
   scheduler's own turn number against the canopy the body would show at
   the tissue it then holds (`compile/canopy.rs`: one lay from the body
   as first met for each holding, laid when that holding is first read
   and kept per body layout). Kinds are
   then rationed together by the place's light and soil. Nutrient
   uptake, dung feeding and partner exchange follow.
5. *Fates.* Losses and meals land on rows; upkeep goes to soil; a row
   with less tissue than members loses the difference; age, hazard and
   the ageing curve take their share by draw; parents holding the gate
   bear on their clock while the kind stands below its breeding ceiling
   (`MembersBelow`, read as each firing begins); a birth that scatters
   (`Effect::Birth.scatter`) lands young next door at the chance in a
   hundred its place's medium gives, the routes tied; dormant members
   pay rest upkeep and wake by chance while the place stands below the
   crowding gate.
6. *Rot, crossing, ground.* The dead rot at the rule's rate per firing.
   Check the moves due at a member's age on its own turn, while its
   estimated mood is below the moves' motive. Where feeding competes,
   the fraction of unfed turns estimates how many may go. It does not
   identify who ate. Apply the movement rule above where enabled.
   Without one, seeded ties draw by member and tick
   (`directing:movement-tie`); above 64 leavers they share the roads
   evenly with a keyed remainder. Estimate holdings at that turn by
   applying upkeep on its own clock and spreading the rest of the
   window's change evenly. A member crosses at most once in a window
   and stands in the neighbouring place at
   once with what it holds. Dung rots, nutrients sort, light is capped.

Neighbouring places touch only through those two rules of the world's
own: a crossing and a scattered birth. The day step adds no rate of its
own between places.

For population draws the current keys include world seed, tick, place,
line and first identity. Do not generalize the rounding rule to search
or to how a pooled stock is assigned at extraction.

**The cap today.** Groups of one line and branch in one state of life may join.
Like bodies born the same tick always join. Past `groups`, the closest in
age join: like bodies first, then unlike bodies, where one body drawn by
head count stands for all and the pool carries the difference. Bodies are
compared whole apart from their holdings and birth. Lines, branches,
states of life and anyone pinned (a pointed-at identity, an authored
body) never join; when nothing more may join the place stays over its
cap and the tally says so. Bodies are like only when they carry the same
hosted stocks; past the cap a carrier may join clean members of its line
and branch, and its stock then lies over the group.

**Ruled (1554).** A [merge](2026-12-31_cosmograph_architecture_plan.md#settle-rival-demands-once)
keeps the source shares and their contributions by reference. Historical
evidence alone must not force a group to stay separate. Live obligations,
protected identities and [necessary functional distinctions](#structure-through-the-day)
still take precedence over the cap. Today `fuse` replaces the old intervals and pools their
balances without preserving those links.

### Search before a meal

**Today.** [Meals](../shared/cosmograph/src/population/dynamics/day/meals.rs)
skip absent supply or zero turns. Otherwise `got` is clamped to at least
one turn, even if the search term would yield zero. That is a floor on
turns offered to the bid calculation, not a guaranteed unit of food.
A fractional bite can round to zero and rivals can take the stock.

**Ruled (1601).** Follow [SC1](../mesocosm/design_docs/2026-10-28_sim_plan.md#sc1-the-consumers-functional-response-soil-m1).
Allow zero encounters with positive reachable supply. Retain the distinction
between explicit worldset protections and protection derived from actual
conditions. Keep historical rules for saves that used them.

**Proposed.** Reduce actual searches over exposed, co-active shares, with
effort, reach, preferences and senses. Pass only contacts to the contest.
Keep spent search time on a miss. Test a single rare target, concealed
versus exposed, and a successful contact denied food by a prior claim.
Compare the distribution of misses across seeds and report each reason
separately. Splitting the calculation must not turn earned effort into a
guaranteed contact or purchase another chance for the same search.

### Structure through the day

**Ruled (1558 refining 1551, [architecture D10](2026-12-31_cosmograph_architecture_plan.md#decisions)).**
Use statistical estimates of background capabilities by default. Keep
functional differences as needed, including anatomy where a summary
cannot do the job. D7's head-count draw applies only to eligible merges.
Keep established distinctions, material accounts and personal histories.
[Case 1508](2026-12-28_composition_and_behavior_plan.md#s-behavior-across-scales)
still requires qualification across models.

**Ruled (1597).** [Lifting](2026-12-31_cosmograph_architecture_plan.md#carry-lives-and-work-through-changing-places)
must expose the same correlated traits and substances at an unchanged
cut in any order. Compare sequential and simultaneous extractions,
including across save and regrouping. Reconcile by member and residual
share, not just total matter. Actual interactions can change either.

**Today.** Tissue gain fills parts with room and loss draws from parts
with the most. The order matters. At identical holdings on day six of
seed 42, line 5 had 115,456 lit canopy units as grown against 68,800
when laid in one operation (Findings, leaf layout). The [curve](../shared/cosmograph/src/population/dynamics/compile/canopy.rs)
uses the latter method. Even correct timing against that curve cannot
recover the missing structure. [Capping](../shared/cosmograph/src/population/dynamics/merge.rs)
uses `Stand::alike` but can fall back to `Stand::joins`, which checks
protection, life state, lineage and branch, not the capability in question.

**Ruled (1582, 1602).** Refine before uncertainty can change a threshold,
allocation, opportunity or other consequential distinction, even inside
a family limit. Keep configurable limits by estimator family and periodic
detailed samples. A world can
start with a versioned profile from representative worlds, then calibrate
deterministically for comparable structures and circumstances. Keep
corrections and effective dates when consequential. The discrepancy above
is not a chosen tolerance.

**Reading, not ruled.** The [row](../shared/cosmograph/src/population/dynamics/rows.rs)
needs an answer about exposed tissue at its next growth turn. Estimate
it for the form, age and holdings of that share. Compare against ordered
gain, loss and repair. If the estimate misses a consequential distinction,
carry the distribution of exposure with the share, correlated with its
condition. Where that still fails, retain the relevant parts and their
changes. Do not require a complete ordered body for every group. At
writeback preserve what the next reader needs. Keep an exception over
the cap if a protected distinction would otherwise be lost.

**Done when** [day](../shared/cosmograph/src/population/dynamics/tests/day.rs)
and [world](../shared/cosmograph/src/population/dynamics/tests/world.rs)
checks include equal holdings reached by different histories. Separate:

* **Same model:** save, split, hand off and rejoin under the default cap
  and a cap of one. Require exact balances, established differences,
  obligations and replay of the same accepted history. Detect a forced
  merge that erases a retained distinction.
* **Different models:** compare estimates to direct anatomy across forms,
  ages and growth histories. Report bias and spread in light capture,
  missed growth thresholds and subsequent recruitment, persistence and
  response to disturbance under [S4](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare).
  Compare cost per settled day, retained bytes and excess groups. The
  historical discrepancy sets neither a tolerance nor a passing result.
  An estimate with no declared adequacy bound remains unqualified.
  Exercise small errors on opposite sides of a threshold and large
  errors away from it. Detect the former before allocation, the latter
  through calibration. Check future correction without changing prior
  accepted grants or replay. Retain all four measures of web health.
  Hold inputs fixed and change only passive interest. Require identical
  samples, effective revisions and next world draws. Save before and after
  a correction. Carry the new basis only forward, including through merges.
  Change a relevant capability within one lineage and test comparability
  separately from a matching structure in another lineage.

### Bodies that count for many

**Ruled (1619).** A settled population is bodies, each counting for a
whole number of members. Not an average, and not one body for the line.

**In code, 2027-01-02.** `Daily::groups` defaults to 64; protected
bodies can keep a place over that target. A [row](../shared/cosmograph/src/population/dynamics/rows.rs)
carries the genome and vitals of [a counted body](2026-12-28_composition_and_behavior_plan.md#the-genome-as-built).
[Place::bodies](../shared/cosmograph/src/population/dynamics/day/bodies.rs)
runs the [shared step](../shared/cosmograph/src/genome/day.rs) at the world's
interval after meal awards and losses. It samples mouthfuls from awarded
bids and prey rows by member count. Search uses the first available genome
for a form's smell. For wounds the largest successful live attacker bid
supplies a form, then its first available genome supplies the bite.
Those are estimates, not a record of which individual touched which.

With `learns_by_the_day` (default) tasted meals can teach the eater.
Turning it off suppresses new taste traces, not earlier associations.
Hiding and learned refusal affect subsequent search. They do not
implement early deliberation. [Litter generation](../shared/cosmograph/src/population/dynamics/bodies.rs)
can represent up to three changed sorts from a row in one window.
[At the target](../shared/cosmograph/src/population/dynamics/merge.rs)
only eligible neighbours in the sorted list compete to join. Age and
[vitals distance](../shared/cosmograph/src/genome/vitals.rs) include a
finite penalty for different overrides and a comparison of **summed**
memory values. Opposite preferences can have equal totals. The survivor
is drawn by head count (D7), with pooled differences and a combined
birth date. Protect consequential distinctions before sampling.

**At division (1411).** A [daily hazard](../shared/cosmograph/src/population/dynamics/day/harm.rs)
can create a living fragment without passing on the shared mind's
experience. The locally tested repair uses the physical cut date,
carries that experience and protects both successors in the current
pass and through their relations. This is distinct from `paid` estimating
lost mass for `Shed`. Where the loss would create an independent life,
resolve that contact and any earlier work before approximating the rest
of the span. Do not turn a body-count split into a mind division.

### Physiology between decisions

**Ruled (1587 to 1596).** The instructions apply to background life too.
Keep consequential differences in inherited connections, derived products,
reserves and interpretations. Neither a merge of rows nor a split of a
population constitutes, fuses or divides a mind. Maintain actual decision
ownership, supported memories and sources where members change.

**Vigilance (1613).** [Meal turns](../shared/cosmograph/src/population/dynamics/day/meals.rs)
estimate feeding opportunities. They are not an account of who heard a
warning or spent a decision. Keep the real opportunity to respond within
the day as well as the cost of readiness. Under [E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together)
an early deliberation consumes the next ordinary one. Do not grant a
second choice at the original date or suppress unrelated periodic work. The current
award precedes the chemistry pass. A warning that can change a bid must
interrupt the affected estimate **before** that award. Keep the spent
opening and recovery with the alerted share, not the form template.

**Proposed check.** End a brief hazard before the ordinary decision.
Compare equipped attentive and unready shares with and without a timely
warning. Check exposure, usable response time, effort and injury, not
just total decisions. Vigilance can change the outcome even in an
unwatched place. It still costs when nothing happens. Preserve spent
decisions through promotion, regrouping and reload. Compare the benefit
and cost across clocks under [S4](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare);
refine contacts whose timing the reduction cannot preserve.

**Reading, not ruled.** Compile compatible [pathways](2026-12-28_composition_and_behavior_plan.md#shared-physiology)
by effective form, including structural changes.
Use the [common execution and recovery contract](2026-12-28_composition_and_behavior_plan.md#one-implementation-at-several-resolutions).
Extend the compiled form key for behaviorally significant instruction
differences. Keep concentrations, support changes, learned interpretations
and outstanding work out of the shared template. Bind the operations to
the share's actual composition, contacts and active receptors. Preserve the joint distribution where it changes an answer.
Compare two populations. In each, half are hungry and half exposed. In
one, the same members are both. In the other the sets are disjoint.
A response requiring both conditions reaches half the first population
and none of the second. The averages are identical.

Advance predictable changes to the earliest relevant arrival, depletion,
threshold, loss of contact or change of rate. Recompute that boundary
when an input changes. A mind can sleep through a reaction; its inputs
and products cannot wait for the next decision if another process needs
them sooner. Use the [shared contest](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#joining-minute-and-daily-work)
for scarce inputs. Refine where uncertainty can change the outcome.
Carry mixture fractions, particle holdings, outstanding observations
and the distinction between a trigger and ongoing support (1611, 1612).
Charge instruction copies per birth, not per shared form (1609). Keep
the expectation and what was actually observed (1614) through extraction,
merge and return. A history follow never forces individual evaluation.

Exact restriction can group equivalent neighbors. Daily fusion can
replace several groups with a new interval; pass on their source shares
and joint state, not just the chosen body's traits and a pool adjustment.
Neither is a fusion of minds. If an obligation or necessary distinction cannot be
represented, retain the exception or refine the affected interaction.

**Done when** the two distributions above give the correct eligible
counts with the same totals. Insert an exposure and its reversal entirely
between decisions. Require the proper dated transfers even when final
concentrations match the opening. Hold the tissue fixed and exhaust
only its coating. Merge and extract shares with the same perceived cue
but different interpretations or learned relief. Check their histories
and the real deficit separately. Replace members of a composite without
changing its method, then cut an essential support. Preserve the first
decision and recognition dates separately. Test overlapping subjects
and actual fusion against merging rows (1615 to 1617). Split and reload.
Compare the same model exactly, and [qualify different methods](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare)
on generated worlds. Report bytes by shared definition, population and
realized life, active reactions, forced refinements, wakes and total cost
per simulated day including movement, growth and accounting. A timing per
decision is not a timing per simulated minute.

### Real-time rates

**Ruled (1562).** [Common world time](2026-12-26_living_world_plan.md#w5-daily-populations-and-real-lifespans-on-for-new-worlds)
unifies rate units, not the intervals of different processes. The current
switch is not that model.

**Today.** `Founding.real_time` stretches the A1 rules by each
role's upkeep interval (`world_time::role_time`): upkeep and feeding
cadence, maturity and breeding by the role's days, an ageing curve in
place of the lifespan cut-off, founding ages spread behind a whole-year
start. It leaves `Rates::WorldTime` and its nine refusals untouched.

## Phases

### S1. The day step, the switch and the handoff

**Done when** a starter world with the setting on settles every unwatched
place, holds its matter at every boundary, and gives the same hash for the
same seed however the clock is cut and in both execution modes; a failed
advance rolls a day back whole; a followed life's place leaves the day at
the next tick with every body holding its own share, and returns at a
boundary; a save replays to the same hash.

### S2. Small numbers and new lines

**Done when** a lone seed wakes, a lone adult dies and a lone seedling is
scattered at the rule's rate over many draws; a founder with what it
needs is never lost to rounding; a lone member in a low mood crosses on
its own turn; a split line or branch keeps its own group under a cap of
one.

### S3. Years

**Done when** starter worlds on several seeds run several world years
with matter held, and the receipts record lines alive, living members,
groups and cost per world day. A line count that collapses is a finding
for the acceptance question, not a failure of this phase.

### S4. Records

**Done when** the execution plan's E6c status, the simplification plan
and the indexes say what is built, and the draft's dense runner is gone
from the tree.

### S5. Tiers, addresses and learned roads

**Qualification (2026-12-28).** Equal hashes here compare execution
of the same schedule, not a minute site against a daily one. For the
latter use [behavior across scales](2026-12-28_composition_and_behavior_plan.md#s-behavior-across-scales).
Separate road preference given departure from the choice to depart.
Keep committed journeys, claims and personal changes through a tier
change even when a different model estimates the other departures.

**Done when** the sites round a followed one step by the ring and the
rest by the day, with matter held, one hash however the clock is cut and
in both execution modes, a rollback and a replay that agree, and no tick
skipped or lived twice when a site changes tier; `rings` empty gives the
hashes of S1; every site of a grid has one address that finds it again; a
settled group takes the road its bodies have learned to favour; and the
minute scheduler's work each tick follows the groups awake, with every
hash unchanged.

### S6. What a hosted stock gives back

**Ruled (1564).** A stock is one possible resolution of a microbial
population. [W3](2026-12-26_living_world_plan.md#w3-microbes-die-back-into-the-soil)
covers matter return. It does not yet preserve descent, variation and
competition through every host change.

**Approved** (D8). It is built as W3 of the
[living world plan](2026-12-26_living_world_plan.md#w3-microbes-die-back-into-the-soil).

**Done when** the rule is in both engines and gives the same stock in the same
bodies over a stock's turns, matter is held, and the worlds whose hashes
it moves are listed.

**The rule proposed.** At each of a stock's turns, every six ticks as
founded, a twentieth of it dies, in the ground and inside each living
body. The part of a unit left over is settled by a draw from the tick, the
place and the stock, so a stock of ten loses one unit on half its turns. What dies goes to the soil
of the site it is in. A decomposer rots dung and leaves soil alone, or it
would eat what it had just given back. Inside a host the draw also uses its identity. The rate is an optional field
of the world's hosting rules: a saved world without it runs as before, and
every world founded with hosted stocks changes.

Three world years by the day, nobody followed, one run each: animals and
plants living and their lines, then matter held by microbes in ground and
bodies.

| Rule | Seed 7 | Seed 2026 | Seed 1403 | Seed 42 |
| --- | --- | --- | --- | --- |
| today | 5/3, 6,874 | 4/3, 17,356 | 63/7, 18,588 | 266/3, 3,733 |
| proposed | 38/4, 0 | 109/4, 678 | 281/8, 464 | 269/3, 540 |
| W3, member draw, 2026-12-27 | 92/5, 0 | 141/6, 1,823 | 1,251/9, 40 | 304/3, 0 |
| proposed, a fortieth dies | 0/0, 0 | 74/4, 607 | 994/12, 0 | 281/3, 0 |
| proposed, soil still eaten | 0/0, 57 | 6/3, 16,625 | 424/9, 1,205 | 267/3, 259 |
| whole units only, none for a stock under 20 | 0/0, 651 | 11/3, 1,764 | 71/9, 1,565 | 133/3, 1,272 |
| at least one unit dies each turn | 163/7, 0 | 152/7, 0 | 1,233/11, 0 | 317/4, 0 |

The W3 run follows the trial's order, not its random stream. The trial
rounded a whole piece at once, keyed by its first member and strain index.
W3 draws for each member, by tick, site and strain key, to make a change
of grouping immaterial. The numbers differ on all four seeds. Hazards
were off and broods were one for this comparison. These are not W4 runs.

Seed 99 has no hosted stock and is the same under all of them. The last
row keeps the most life and ends the microbes in all four worlds, because
a small stock loses more than its twentieth. The proposed rule keeps
microbes in three of the four. One run a seed shows the direction and not
the size: numbers this small move a good deal with any change of draw.
The trial is the day step alone; the minute scheduler's half is not
written.

## Open

To rule:

- **Hazard draws (answered, living-world D2, D4 and D7).** New
  starters can rest and heal but do not roll for wounds. The test
  still uses seed, site, tick and slot on both clocks. Existing saves
  keep their draws and periods.
- **A followed life inside a settled place** (answered, D3): its whole
  site stays on the minute scheduler. Off-screen parts of that site are
  individuals too; Mark mentioned culling there and nothing is built.
- **Acceptance (answered, 1494 and [S4](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare)).**
  Require conservation, persistence across seeds, response to disturbance
  and preservation of totals and histories across handoff. Keep the
  unattended fine comparisons as diagnostics. The former 0.2 threshold
  and matching individual decision distributions are not gates.
- **Real lifespans.** `real_time` stretches the A1 rules. It is on for
  starters and off in a default draft. The other route is to lift `Rates::WorldTime`'s refusals.
  Under these rates a starter world loses lines in both engines, and by
  the day, with hosted stocks stepped, three of five fall to five
  members or fewer in three years and a fourth to 63 (Findings, years, births against upkeep);
  `Founding::starter` and Mesocosm now turn `daily` and `real_time`
  on under living-world D1. Removing random wounds (D7) ended the
  universal loss but did not eliminate starvation. [W4 and D10](2026-12-26_living_world_plan.md#w4-births-keep-pace-with-real-lifespans)
  keep the three comparisons as measurements. These are not by themselves
  evidence for all of S5's controls.
- **What a hosted stock gives back.** In a world without reserves a
  stock only takes, and in three of five starter worlds the stocks hold
  48 to 64 percent of the world's matter after three years (Findings,
  where the matter goes, a trial return). The rule is the scheduler's own; the day step
  copies it. It is to give matter back (D6). The rule and its numbers are
  in S6, approved (D8). W3 compared the same carriers turn by turn
  and repeated the four runs. Two of the four ended without microbes.
- **A plant's body through its day** (answered, 1551 refined by 1558): see
  [structure through the day](#structure-through-the-day) for the statistical
  default, protected distinctions and open model comparison.
- **Learning in a settled place** (answered, D5): see learned roads
  above and [Mordial F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule).
- **Plants crossing between places (answered, 1566).** The current day
  step copies the low-mood movement offer. Require actual propulsion,
  release from attachment, carriage or other funded means. Growth,
  propagules and cooperation can shift a range without a walking adult.
  Test a rooted adult, a carried propagule and a mobile form separately.
- **Mordial** (answered, D2): the shared movement rule above does not
  unify pulse and population settlement. `directing/rhythm` works over
  single lives: each trait's meter on one world pulse (`pulse.rs`),
  reach read once all have moved
  (`performance.rs`, `Beat::after_movement`), and a contest for limited
  room that admits by strength (`passage.rs`, `Passage::contest`). The
  day step already steps as the second does (`commit.rs`, `step_span`),
  and gives the world's last room for bodies out in place order
  (`day/fates.rs`), where the third would share it.

Differences recorded against the minute scheduler. For what differences
mean under case 1508, see [whole-world acceptance](2026-12-31_cosmograph_architecture_plan.md#whole-world-acceptance).

- **Remembered places and policy.** In the earlier comparison the day
  step did not read place memory or advice. By the minute, in two days
  of seeds 7 and 42, a remembered bite sent 7 and 1 members the motive
  would have kept (Findings, roads). A group reads the learned weights
  of its shared body; the cap can merge unlike groups.
- **What a neighbour offers.** None of 337 departures by the minute
  turned on the needs met at the destination (Findings, roads).
  With [W7](2026-12-26_living_world_plan.md#w7-a-lineages-movement-rule),
  the day step can now read those offers through `movement_roads`:
  a sighted member's rule can use `Input::Need`. That does not make
  its departure decision the minute chooser's.
- **One crossing a window (current limitation, answered by 1567).**
  A member crosses once between two steps of
  its place and stands in the next place as the step ends: once a day,
  or once between two turns of a hosted stock in a stirred place. A kind
  that decides several times a day crosses about twice a day by the
  minute, and a carrier's second crossing can land a step late
  (Findings, the carrier). A shorter `day` can change the symptom today.
  The target is [independently timed arrivals](2026-12-14_cosmograph_simplification_plan.md#space-movement-and-terrain).
  Cross multiple legs in a single window, then block the second. Check
  the actual stop, costs, carried stock and arrival dates across a save.
- **Bites land evenly.** What is eaten off a kind is shared across its
  rows by what they hold. By the minute each bite lands on one body, so
  the unlucky plant falls low and leaves where the day step's does not.
- **Condition within a group** is its mean; full, partial and failed
  access inside one group are not kept apart (D9, D11). A hosted stock
  lies evenly over the members of a group that carries it, and a bite's
  share of a body is read off the body as first met.
- **Travel time.** A leaver stands in the neighbouring place at once;
  cosmograph-simplification D6 asks for time on the road.
- **Strain** is not stepped. `strain::at` works it out when read, from
  the mood the body shows then, over all the ticks since the minute
  scheduler last carried it; a settled body that fell low or recovered
  mid-stay reads as if it had been so throughout.
- **Husks.** A dead body with nothing left is removed as its place is
  stepped; the minute scheduler keeps it.
- **Past the cap today** unlike bodies of one line and branch join under one
  body, so variation within a line can be lost there. Lines and branches
  never join.
- **Not scaled by real-time rates:** the dormancy season, the weather
  clock, light costs and body-development ages.

## Findings

- **2027-01-02.** An isolated regression test reproduced the loss under
  an admitted daily hazard and checked the repair at the window end after
  the injury. [The day kernel](../shared/cosmograph/src/population/dynamics/day/bodies.rs)
  caps payment by remaining mass. It does not demonstrate recovery of
  unpaid copying costs or the chronological order of all contacts.

- **2027-01-01.** [FormKey](../shared/cosmograph/src/population/dynamics/compile.rs)
  includes lineage, traits, a plate and part data including material keys.
  [Daily fusion](../shared/cosmograph/src/population/dynamics/merge.rs)
  uses a representative, balance differences, pools and offspring counts
  under a new interval. It is distinct from [restriction](../shared/cosmograph/src/population.rs)
  at a save. Neither provides joint histories of chemical exposure.

- **2027-01-01.** [Row](../shared/cosmograph/src/population/dynamics/rows.rs)
  has holdings, mood, learned roads and aggregate gains and losses.
  [Daily exchange](../shared/cosmograph/src/population/dynamics/day/growth.rs)
  distributes gains after a fee. These do not provide the joint exposure
  and response history required [between decisions](#physiology-between-decisions).

- **2026-12-28.** A whole band can remain resident while only part of it
  can be placed. Keep the site total, mark the unplaced share where
  known, and retry placement when the space changes or the band moves
  (case 1516). A bounded search cannot establish absence of habitat.

- **2026-12-27 · W4 after case 1465.** With S6 on, one world emptied
  and twelve fell below half their starting counts, including the
  empty one. With S6 off, four and eighteen. Matter held through
  61,320 daily checks. Both conditions gave 21 worlds keeping at least
  half the lines of a nonempty first year. There were no random hits,
  wound deaths or payments for healing. S6 changes both stock death
  and decomposer access to soil. It does not toggle host feeding.


- **2026-12-27 · Three years after living-world D6.** With the
  approved S6 rule 23 of 28 worlds were occupied, against 19 with
  S6 off. Five had already emptied in year one with S6. The test
  changes death and access to soil together. See the [paired
  results](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-27--w4-complete-pairs-after-d6).

- **2026-12-27 · W2 after living-world D6.** Four direct deaths
  against six in five pairs. All came from seed 1, which ended the
  sixteen days with 73 and 272 survivors respectively. Direct death
  counts miss starvation through the cost of healing. See the
  [paired results](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-27--occupancy).
  W4 still fails: seed 7 emptied with no lethal wound.

- **2026-12-27 · W2, the new daily forms.** The 16-day check with
  hazards on counted fewer wound deaths by the day in each of five
  worlds than the minute estimate. Only seed 3 still had bodies on
  day 16. Matter held across both runs of each seed. The
  [comparison](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#w2-sixteen-days-on-both-clocks)
  distinguishes the daily tally from the minute observation. In
  `population/dynamics/day/harm.rs` a body pays for healing out of
  reserves and tissue; damage it cannot afford to heal persists.

- **2026-12-27 · W4, daily losses.** With the starter's hazards, daily
  populations, real lifespans and the derived broods, 28 of 28 worlds
  emptied by day 365 with stock death, and 28 of 28 without. Daily
  matter held for three years. This run includes W2's new day forms;
  the earlier five-world comparison does not qualify those forms.
  The [paired counts and controls](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md)
  separate direct wounds and failure to hold tissue through upkeep.

- **2026-12-27.** `spread/hosting.rs` and
  `population/dynamics/hosting.rs` now share `Hosting::dying`. The stock
  list is fixed before entry. Ground loses its share after rot, before
  entry. Hosts already carrying that stock lose their share before feeding.
  Newly infected bodies first pay on the next turn. With `die` unset rot
  still takes soil and the return is absent.
- **2026-12-27.** In `population/dynamics/day/harm.rs` the window pays
  for rest together rather than scheduling a choice for each cell. A
  seated body's walk redistributes nothing between accounts. Its lone
  `Step` is accepted; appending an unmodelled effect still refuses it.

**2026-12-24.** Seed 1403 is `Founding::starter(1403)` with `real_time`:
135 places, 22 lines, 810 living members, tick 2,103,840 at the start.
"By the minute" is the same founding with `daily` absent.

- **The draft.** Its ten tests pass on `56966f69`. Run on a starter
  world its hunting and grazing stop within 512 steps. It advanced a
  second census outside the session, so nothing a player did reached it.
- **What the scheduler does, as the day step copies it.** A process on a
  body's clock is due at `(tick - born) % period == 0`
  (`schedule/mod.rs`, `due_for`). A line with `decides = N` gives member
  `i` of a cohort a choice where `(tick + first + i) % N == 0` (`due`, in
  the same file). A grid crossing is due when the route's travel time is 1
  or divides the member's age (`directing/choice.rs:397`), is founded for
  every side with the requirement `MigrationMotive { amount: 0 }`
  (`directing/found.rs`, `migrate`), and that requirement reads as mood
  below the amount (`meaning/mod.rs:295`). A birth scatters when its
  effect names a medium (`stage/staged/births.rs:119`); starter worlds
  found births with `scatter: None` (`ecology.rs:272`), so none of their
  young are scattered and the tally's `sown` stays nought.
- **Living members by day, seed 1403.** By the minute: 812, 804, 747,
  727, 604, 586, 566, 558, 547, 549, 541, 543, 538, 534, 529, 529. By the
  day: 811, 801, 750, 718, 570, 557, 539, 532, 527, 524, 517, 518, 516,
  510, 509, 513. Both keep the same 14 of 22 lines. The day step runs 3
  to 6 percent low from day five.
- **Crossings.** By the minute, nearly every member in a low mood with a
  route due at its turn crosses: 67 of 67 and 44 of 44 for two scavenger
  lines on day two, 29 of 29 and 19 of 19 for two plant lines on day
  three. Members standing elsewhere at day's end, days one to four: 25,
  35, 130, 21 by the minute; 6, 45, 163, 59 by the day. Day one is low
  because bites land evenly; day four is high because a scavenger that
  hops out and back by the minute counts as one move by the day (line 17
  crossed 35 times among 16 members on day three).
- **Upkeep on the member's clock.** Line 9 holds ten units, loses two a
  day at the minute its age names and falls below its need on day three.
  By the minute 25 of its 40 had paid before their turn and 19 crossed.
  Smoothing the loss over the day put all 40 low at their turn and
  crossed 33; `day/crossing.rs`, `holds_at` counts upkeep on the member's
  clock and crosses 19.
- **Growth.** Line 7 has one lit leaf cell, so a unit of tissue decides
  whether a member grows at all. On day one it is eaten 148 by the day
  against 107 by the minute and grows 102 against 147, and it stays about
  30 percent lighter. This is the tipping point a single-seed comparison
  cannot settle.
- **Cost.** An idle span cost 3.2 ms (1.6 preparing indexes, 0.8
  regrouping, 0.4 arrivals), 24 times a day for a host that advances by
  the hour, and a new body layout cost 7 ms for 256 lays of its canopy.
  With idle spans skipping the indexes (`schedule/mod.rs`,
  `advance_span`) and the curve laid as read (`compile/canopy.rs`),
  thirty days take 1.3 s by the hour and 1.0 s by the day, down from
  6.8 s. By the minute the same world takes about 48 s a world day.
  With one life followed, 134 places settle and one runs by the minute:
  7 to 8 s a world day, because the scheduler's own bookkeeping walks
  every group on each of the day's 1,440 ticks. The world goes the same
  way: 811, 801, 750, 717, 571, 557, 539, 531, 523, 519.
- **Years.** Three world years by the day, matter checked each year:

  | Seed | Places | Lines at start, years 1, 2, 3 | Living at start, years 1, 2, 3 | Seconds | ms a world day |
  | --- | --- | --- | --- | --- | --- |
  | 1403 | 135 | 22, 13, 11, 10 | 810, 509, 796, 1229 | 18.6 | 17 |
  | 7 | 12 | 20, 10, 8, 8 | 240, 104, 185, 174 | 3.9 | 3.5 |
  | 42 | 121 | 10, 3, 3, 3 | 726, 321, 308, 292 | 23.2 | 21 |
  | 2026 | 98 | 23, 13, 12, 8 | 588, 216, 215, 196 | 14.7 | 13 |
  | 99 | 16 | 3, 1, 1, 1 | 57, 1, 1, 1 | 1.0 | 0.9 |

  Lines are lost in the first days by the minute as well (22 to 14 by
  day sixteen in both engines), so the thinning belongs to the rules at
  these rates and not to the day step. Whether the later losses do is
  not known: a year by the minute is about five hours.

**2026-12-24, with hosted stocks stepped and the tie drawn.** The counts
above were taken before either; these are on the code as landed. Each
world is `Founding::starter(seed)` with `real_time`, sixteen days.

- **Five worlds, living members at day sixteen.**

  | Seed | Places | By the minute: living, lines | By the day: living, lines | By the day, ms for sixteen days |
  | --- | --- | --- | --- | --- |
  | 1403 | 135 | 529, 14 | 489, 14 | 688 |
  | 42 | 121 | 508, 7 | 462, 7 | 521 |
  | 2026 | 98 | 362, 22 | 324, 20 | 720 |
  | 99 | 16 | 35, 3 | 41, 3 | 43 |
  | 7 | 12 | 12, 7 | 27, 11 | 265 |

  Seed 1403 by day, by the minute: 812, 804, 747, 727, 604, 586, 566,
  558, 547, 549, 541, 543, 538, 534, 529, 529. By the day: 811, 800, 749,
  713, 562, 557, 535, 526, 518, 509, 508, 502, 499, 489, 488, 489. Four
  fauna lines that both engines lose by day eight stand at 41 members on
  day five by the minute and 6 by the day: a group starves when its mean
  runs out, a member when its own does.

  A shorter step does not close the gap. Living members at day sixteen
  by day steps of 60, 240, 480, 720, 1,440 and 2,880 ticks: seed 1403,
  467, 489, 477, 466, 489, 495; seed 42, 467, 470, 471, 467, 462, 467;
  seed 2026, 370, 337, 333, 326, 324, 341.
- **Hosted stocks.** With stocks asleep in settled places seed 7 stood
  at 166 living on day sixteen against 12 by the minute; stepped, 27.
  By day: 240, 229, 203, 186, 163, 157, 145, 123, 114, 96, 72, 58, 51,
  38, 31, 27 against 240, 227, 205, 190, 158, 152, 136, 117, 106, 89, 64,
  47, 34, 27, 21, 12. For two of the stocks' turns the two engines hold
  the same stock in the same bodies of every place
  (`tests/hosted.rs`). No starter world founds a reserve, so a leak
  moves nothing in either engine there.
- **The carrier.** Member 202 of line 17 in seed 7, a scavenger, is
  entered by line 29 at hour 4 in place 2, crosses at hours 15, 21 and
  27 (to places 5, 4 and 1), dies at hour 33, and at hour 47 its stock
  enters five residents of place 1, which no stock of that line had
  reached. Every departure of two days by the minute, 53 of them, falls
  on the member's own turn; the scheduler's tie draw over the moves due
  then (`directing/choice.rs:475`) names the road taken in 47. The other
  six are learning. Each of those members had taken a move that did not
  better it and holds a weight against that move (`Entity.learned.acts`,
  -4 or -8), and the scheduler adds what a member has learned of an act
  to the act's score (`directing/learn.rs`, `act_bonuses`;
  `directing/choice.rs`, `consider`). None of the six bears a sense cell
  (`senses.rs`, `sense_reach`), so what a neighbour offers
  (`directing/offers.rs`, `elsewhere`) plays no part in them. A settled
  row learns nothing, so the day step sends 202 to place 8 where the
  minute scheduler sent it to 4.
- **Roads.** Every departure of two days by the minute, read against
  the member's row as the day step reads it the tick before (`zz_roads`,
  receipts): 53 in seed 7 and 284 in seed 42, each on the member's own
  turn with a move due. The tie alone names the road of 47 and of 229.
  The tie drawn among the due moves the member holds the highest
  learned weight for names all 53 and all 284; learning sets a due move
  aside in 12 and in 97. Seven of the 53 and one of the 284 leave in a
  mood that is not low. Each was bitten at that place within the hour
  before (`RememberedPlaces.hurt`; `directing/experience.rs`,
  `place_preferences`), and a remembered hurt opens the moves whatever
  the mood (`directing/guidance.rs`, `directed_migration`); the one in
  seed 42 is a plant of line 5. In neither world is there a departure
  that what a sensing body reads of its neighbours would have changed.
- **Leaf layout.** Line 5 of seed 42 fixes on four leaf cells
  (`Uptake.fixing`), a lit cell backed by tissue is a quarter of its
  rate, and a growth turn gives three units. Lit canopy summed over the
  line at day six, at the holdings the minute scheduler then had: 115,456
  as its bodies stood; 68,800 with each founding body laid to the same
  holding in one go; 119,552 laid three units at a time. At each growth
  turn of days one to three the three-unit lay reads the member's own
  canopy on 1,457 of 1,903 turns. Stepped, the day step grows line 5 to
  9,275 units by day six against 8,398 by the minute, where the one-go
  lay it keeps grows it to 7,380: a turn fires or not on the canopy at
  that tick, and each firing widens the next. Living members of seed 42
  by day, by the minute: 728, 692, 642, 589, 540, 534, 519, 507, 501,
  511, 509, 513, 523, 522, 528, 508; by the day: 726, 689, 638, 584, 533,
  526, 512, 503, 493, 491, 487, 483, 481, 474, 471, 462.

- **Years.** Three world years by the day, matter checked each year,
  run while the test suite held the machine:

  | Seed | Places | Lines at start, years 1, 2, 3 | Living at start, years 1, 2, 3 | Seconds | ms a world day |
  | --- | --- | --- | --- | --- | --- |
  | 1403 | 135 | 22, 13, 10, 7 | 810, 383, 178, 63 | 20.1 | 18 |
  | 7 | 12 | 20, 5, 3, 3 | 240, 8, 5, 5 | 2.0 | 1.8 |
  | 42 | 121 | 10, 3, 3, 3 | 726, 307, 280, 266 | 16.4 | 15 |
  | 2026 | 98 | 23, 8, 6, 3 | 588, 42, 10, 4 | 12.5 | 11 |
  | 99 | 16 | 3, 1, 1, 1 | 57, 2, 1, 1 | 0.6 | 0.5 |

  With stocks asleep seed 1403 grew to 1,229 members by year three;
  with them stepped it falls to 63, having had 7,854 entries of a stock
  into a body and 12,849 units of tissue fed on, so by the day the dying
  back is the hosted stocks. By the minute the same stocks take seed 7
  from 240 members to 12 in sixteen days. A year of seed 99, which has
  no stock, took 20 minutes by the minute: living members each thirty
  days 30, 31, 22, 20, 18, 10, 13, 8, 6, 6, 7, 4, against 37, 27, 21, 15,
  12, 11, 10, 6, 2, 2, 2, 2 by the day. The three larger worlds have not
  been run past sixteen days by the minute.
- **The stocks' pace.** `real_time` puts the hosted stocks on the
  decomposers' clock, a turn every 432 ticks, where their hosts' clocks
  stretch two to four times further (`ecology/real_time.rs`). Three
  years by the day with the stocks' turn as founded, at half that pace
  and at a quarter (`zz_host`, receipts), living members at years one,
  two and three:

  | Seed | As founded | Half the pace | A quarter |
  | --- | --- | --- | --- |
  | 1403 | 383, 178, 63 | 402, 366, 199 | 508, 142, 35 |
  | 7 | 8, 5, 5 | 0, 0, 0 | 0, 0, 0 |
  | 42 | 307, 280, 266 | 295, 233, 140 | 237, 86, 42 |
  | 2026 | 42, 10, 4 | 38, 10, 2 | 37, 11, 5 |
  | 99 | 2, 1, 1 | 2, 1, 1 | 2, 1, 1 |

  No pace holds a world, so how often the stocks turn does not set the
  dying back.
- **Where the matter goes.** A hosted stock takes from the ground's
  dung and soil and from a body's tissue, and gives only to a host's
  reserve; a starter world founds no reserve, so nothing a stock holds
  returns to the soil (`spread/hosting.rs`, and the day step's copy in
  `population/dynamics/hosting.rs`). `zz_ledger` (receipts) sums every
  account by holder. Units at founding and after three years by the
  day:

  | Seed | World | Held by stocks | First soil class | Living tissue |
  | --- | --- | --- | --- | --- |
  | 1403 | 38,992 | 53 to 18,588 | 13,900 to 4,966 | 8,100 to 1,742 |
  | 7 | 10,752 | 142 to 6,874 | 3,932 to 163 | 2,400 to 389 |
  | 42 | 33,831 | 117 to 3,733 | 12,525 to 256 | 7,260 to 18,558 |
  | 2026 | 28,516 | 177 to 17,356 | 10,106 to 908 | 5,880 to 252 |
  | 99 | 3,820 | none | 1,662 to 2,292 | 570 to 168 |

  By the minute seed 7 goes the same way: stocks hold 7,612 units and
  the first soil class 19 when its last member dies on day 22. The
  second soil class holds a third of each world's matter and, by the
  day, ends within two percent of where it began, the sort refilling it
  from the first (`ecology/nutrients.rs`). Seed 99 has no stock and
  thins with soil to spare (births against upkeep, below).
- **A trial return.** Two rules tried in a scratch copy of the day step
  and not landed (receipts): a stock lying in the ground gives a
  twentieth of itself back to the soil at each turn, and a rotting
  stock takes dung and leaves the soil. Living members and lines after
  one, two and three years by the day:

  | Seed, founded | As the rules stand | Gives back | Leaves the soil | Both |
  | --- | --- | --- | --- | --- |
  | 1403, 811/22 | 383/13, 178/10, 63/7 | 558/13, 942/11, 1,304/11 | 412/13, 522/12, 124/9 | 490/13, 730/12, 1,085/10 |
  | 7, 240/20 | 8/5, 5/3, 5/3 | none from year one | 3/3, 3/2, 3/2 | 16/4, 40/3, 51/3 |
  | 42, 726/10 | 307/3, 280/3, 266/3 | 328/3, 308/3, 308/3 | 329/4, 301/3, 283/3 | 336/4, 288/3, 277/3 |
  | 2026, 584/23 | 42/8, 10/6, 4/3 | 120/9, 67/5, 15/5 | 24/7, 7/4, 2/2 | 238/13, 238/11, 246/8 |

  Seed 99 holds no stock and is unchanged. With both, members hold or
  grow from the first year in three worlds and fall slowly in seed 42;
  lines still fall in all four.
- **Births against upkeep.** At the rates as founded, by the minute
  (`daily_days 99 5 360 30 48 0 0 5`), seed 99 loses line 0 and all but
  one member of line 1 in 150 ticks and line 2 by tick 600; line 1 then
  regrows to 80 by tick 1,800. A producer there pays upkeep every 5
  ticks and may breed every 7. `real_time` keeps the founded rules'
  starving, stretched to an upkeep a day, and takes breeding from
  `world_time.rs` `role_time`, every ninety days: about 64 times fewer
  chances to breed for each upkeep (43 for line 0). The same lines fall
  first and nothing regrows within the year.
- **The last place.** Seed 7 by the minute is empty on day 22. By the
  day it has 15 members at day 19, 8 after a year and 5 after three; at
  day 22 all fifteen stand in the one place whose ground holds no stock
  that enters a body. Sixty days at thirteen lengths of day step
  (receipts) end empty at 60, 120, 240, 720, 1,300 and 1,600 ticks and
  with 5 to 17 members at the other seven: whether a carrier reaches
  the last clean place is a draw the length of the step does not decide.
- **Cost.** Seed 1403, sixteen days by the day: 688 ms, 43 ms a world
  day, where thirty days took 1.0 s before stocks were stepped; stirred
  places are stepped at every turn of the stocks. Thirty days of
  day-long steps give one hash (`c066f4cc2561965b`) whether the world
  is advanced an hour at a call or a day at a call. With one life
  followed, day ten has 508 living against 509 unfollowed, never more
  than one apart on the way, at about 8.6 s a world day.

- **A followed site, cheaper.** Seed 1403 with one life followed, days
  one to three in seconds: about 6.2 a world day before, 1.5, 1.2 and
  1.3 after, on the same machine and with the same hash at two days
  (`ef826f5b0d190340`). Each tick had listed prey, clocks, journeys and
  filings for every group of the world, rebuilt the population's map to
  look for groups to join, and opened about 260 process passes of which
  most had no body to visit. The scheduler now lists only groups awake
  (`targets.rs`, `awake`; `schedule/mod.rs`, `awake_births`), joins in
  place (`population.rs`, `restrict_logged`), and passes over a process
  no group is ready for (`idle`). Thirty days with nobody followed keep
  `c066f4cc2561965b`, and sixteen days of seeds 7 and 42 end at 27 and
  462 living, as before.
- **What a ring costs.** The same three days with the default ring, eight
  sites round that one stepped each hour: 1.5, 1.2 and 1.3 s, no difference that shows.
  Living 811, 800 and 749 with the ring and without it.

## Progress

- **2027-01-02.** Tested the pending fix for shared-mind division at a
  daily injury. Distinguished the running body estimates from timing, spending
  and refinement still required across clocks.

- **2027-01-02.** Applied the instruction and agency rulings to daily
  physiology, decision budgets and cross-clock checks. Design only.

- **2027-01-02.** Rows became bodies that count for many (1619), with
  levels, memories and genomes stepped in the window. Cap raised from 48
  to 64.

- **2027-01-01.** Separated search turns, encounters and awards. Applied
  stable extraction, ranked competition and dated calibration (1597 to
  1599, 1601, 1602). Design only.

- **2027-01-01.** Mapped inherited instructions to form keys, mutable
  shares and the two grouping paths. No change to solver eligibility.

- **2027-01-01.** Distinguished row merges from mind transitions and
  added inherited, material and learning contrasts (1587 to 1596). Design only.

- **2027-01-01.** Added proposed joint exposure, timing and handoff checks
  under 1585 and 1586. Design only.

- **2027-01-01.** Applied 1562, 1564, 1566, 1567, 1569, 1570, 1581 and 1582 to the limits of the current solver. Design only.

- **2027-01-01.** Reconciled D3 and D7 with cases 1557 and 1558. The method for estimating capture remains open.

- **2026-12-31.** Cases 1553 to 1555 distinguish clock changes from
  passive retention, keep references across merges and separate
  periodic work from selective wakes. Solver changes remain owed.
- **2026-12-31.** Distinguished passive history follows from playing a
  site (1550). Closed the layout question and qualified D7 (1551).
  These are design changes, not new solver results.
- **2026-12-24.** S1, S2 and S4 built: the day step
  (`shared/cosmograph/src/population/dynamics/`), the switch and the
  handoff (`mod.rs`, `settle_day`, `leave_day`; `commit.rs`, `unsettle`,
  `realise`), the cap (`merge.rs`), real-time rates
  (`ecology/real_time.rs`), the founding settings `daily` and
  `real_time`, the settled set in state, journal and witness. S3 run on
  five seeds. The neighbour rates the first build invented were removed
  for the rules' own crossing and scattering. Checks:
  [receipts](archive_docs/receipts/2026-12-24_daily_settlement_plan_receipts.md).
- **2026-12-24.** Hosted stocks stepped in settled places (`hosting.rs`;
  `commit.rs`, `step_places`, `turn_places`), with a place sent back to
  the minute scheduler where a stock meets a reserve. The growth walk
  takes the scarce draw and meals in their order. A tie between moves is
  drawn as the scheduler draws it (`day/crossing.rs`; `compile.rs`,
  `Move`). S3 rerun on five seeds.
- **2026-12-24.** Every road of two days by the minute checked against
  the day step's reading on two seeds (Findings, roads): learning and a
  remembered bite account for every road the tie does not name. A
  partner's exchange out of the day's own gain no longer underflows in
  a debug build (`day/fates.rs`, `day/growth.rs`; found on seed 2026,
  now run in `tests/world.rs` with seeds 7, 42 and 99). A rule for
  bodies that sense was written and left out, no departure by the
  minute giving a case to check it against; its source is with the
  instruments.
- **2026-12-24.** The thinning under real-time rates traced
  (Findings, the stocks' pace, where the matter goes, the last place):
  a year of seed 99 and a month of seed 7 by the minute beside the day
  step, three years with the stocks' turn slowed, the world's matter
  summed by holder, and sixty days of seed 7 at thirteen lengths of day
  step. Then two return rules for stocks tried in a scratch copy
  (Findings, a trial return), seed 99 run at the rates as founded
  (births against upkeep), four questions put to Mark (status), and the
  whole suite run on the landed code (receipts). Only comments left the
  sources after that; merged with main at `b6e6c833` (receipts).
- **2026-12-24.** Mark's answers recorded (D3 to D7). S5 built: rings,
  bands, addresses, learned roads, and the scheduler's work held to the
  groups awake. S6 tried and not landed. The whole suite passes on it
  merged with main (receipts).
- **2026-12-27.** S6 and the W2 daily forms under test. Checks and open
  comparisons are in the [living world plan](2026-12-26_living_world_plan.md).
- **2026-12-27.** S6 paired stock checks passed. The 16-day comparison
  with W2's hazards completed, without establishing wound agreement.
- **2026-12-27.** Repeated W2 after living-world D6. Direct
  wound deaths met the comparison; hits and survival still differ.
  Recorded the three-year pairs with and without S6.
- **2026-12-28.** For new played templates, release a followed
  destination at arrival and retry missing stands after changes.
  See the [W5 and W6 crossing](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#checks-on-the-revised-path).
