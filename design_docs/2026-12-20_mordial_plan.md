# Mordial: rhythm, territory and descendants

**Status · 2026-12-28:** in progress. Mordial is a working title, not an approved
shipping name. Cosmograph now records paid play on the native board.
Host controls, audible output, succession, epochs and the founder handoff
remain open. D6 adds a [movement rule](#f-a-lineages-movement-rule) derived
from play, shared with the population solver. It is in verification under D7, last in
the [living world plan](2026-12-26_living_world_plan.md) (W7). The refit
matches on two machines. Human identification and pricing remain open. This plan
activates the decisions in the
[November brief](2026-11-15_mordial_brief.md), including answer 12.
The source answers and examples remain there. This is an Isocosm module alongside Mesocosm and Eponym (D2).
Its rhythm and progression distinguish it, not a separate product or engine.

## Decisions

- **D1, the unit of tempo (2026-12-20), refines record.7; promoted to case 1390.** Mark:
  "Count independently living members, including dormant ones. A 101-member colony counts 101 even when acting together."
  A change in viable lives, not a change in representation, can change tempo.

  Links: area Record and history · draws on 1390 · summary Count independent living members for tempo, including dormant ones and members sharing a self.

- **D2, product home (2026-12-20), refines naming.1; promoted to case 1396.** Mark: "it ought to be as distinct as mesocosm or eponym are." This supersedes the standalone placement in the November brief, answer 1. The working label and naming round stand.

  Links: area Naming · draws on 1396 · summary The rhythm game is an Isocosm module alongside Mesocosm and Eponym.

- **D3, one tap plays the pulse (2026-12-20), refines directing.8; promoted to case 1405.** Mark chose "One well-timed tap plays every enabled trait due on that pulse. The challenge is arranging the rhythm and choosing when to silence a trait."

  Links: area Directing and play · draws on 1405 · summary The played life uses one timing input for all enabled traits coinciding on a pulse.

- **D4, reach after movement (2026-12-20), refines directing.8; promoted to case 1406.** Mark chose "After everyone moves. I can lunge into range and an opponent can dodge out on the same beat."

  Links: area Directing and play · draws on 1406 · summary Check reach at the positions actually reached by all participants on the pulse.

- **D5, equal contenders (2026-12-21), refines D4; promoted to case 1415.** If physical and trait claims for the last space tie, block both swimmers. Their other enabled traits still sound.

  Links: area Directing and play · draws on 1415 · summary A tied swim leaves both contenders in place before checking other traits.

- **D6, a lineage's movement rule comes from play (2026-12-24), refines directing.8.** Mark: "when a player acts using their behavior as an input into a neural net to figure out how to behave and to derive rules from how the player behaves, to describe and define cellular automata that can run without the player." "[W]hat you become as you go up around is defined by how you did before, the territory you conquered." Shown a recommendation to share one rule with the population solver, let bodies act and leave a descendant ignorant of what its player never met: "the lineage movement rule should go into Mordil's plan." The same day, on populations nobody follows: "we don't have to generate the equivalent of a player providing input to teach essentially the neural net of the lineage [...] That's the thing that makes your species special."

  Links: area Directing and play · draws on 1056, 1262, 1340, 1341, 1391, cosmograph-simplification D8 · summary A played life's steps teach its lineage where to go next. The rule runs without the player. Unplayed lineages keep founded rules and evolve them.

- **D7, build the movement rule as F has it (2026-12-26), applies D6.** Asked "Movement rule (W7): should Codex build it as Mordial's plan proposes, or do you want to go over that section first? I'd build it", Mark: "yes and yes, i suppose", the first yes being daily-settlement D8. Read as: build it, without going over F first. F's details stay Claude's proposals that he has let stand, so a good reason found while building can change them.

  Links: area Directing and play · draws on directing.8, mordial D6 · plans living-world · summary Build a lineage's movement rule as section F specifies it. Its details may change for a good reason found in the building.

Cases 1391–1394 promote the founding answers: one played body with succession, a common
one-part start, total population with a cap, three adjustable epochs by
default, meter attached to traits, real costs and audible cues, conditional
copying, an earned grammar and a transferable founder. Cases and exact
wording are linked in the [wing record](2026-09-18_wing_design_plan.md).
Technical details below are proposed implementations unless attributed.

## Feature targets

### Module boundary

Use the same Isocosm host, campaign permissions, Cosmograph authority,
board, time and save boundaries as the other modules. The module owns the
opening, beat timing, trait performance, succession and epoch choices.
Choose a rhythm run explicitly. Its performance rules are not a tax on
ordinary ecology or the table. Input and playback neither acquire a second
world clock nor take time from unrelated campaign seats.

**Reading, not ruled.** Keep the portable founder as the explicit exchange
already specified in E. An in-product handoff can use the same validated
record without exporting a file. Common packaging does not silently replace
an existing campaign's terrain or make its prehistory a compulsory game.

**Done when** enter, resume, finish and inspect a run through the ordinary
host. A seat without the grant cannot spend its resources. Resume preserves
the pulse and pending epoch choices. Receiving a founder twice cannot duplicate
a grant within the same request. Play of Mesocosm without this module remains
unchanged.

### A. A board where life overlaps

Retire exclusive ownership of a square as the model of life. Keep Go's
pressure on access, escape and enclosure. Use
[Cosmograph's living extents](2026-12-14_cosmograph_simplification_plan.md#living-terrain-and-separate-lives)
for biomass and supply, and the shared Isometer scene and permitted picks
for play. Read control from reachable, supportable, defendable habitat.
A mat, roots, moving carrier and parasite can use the same address at
different costs. No territory painter maintains a second stock. A lineage
can lose control without every inhabitant dying.

Every enabled trait must name its shared function and required living
structure, eligible medium or host, upkeep, active debit, target or release,
range, observations, audible signature and failure condition. Supply the
entire set of play styles in the brief: light and mineral capture,
absorption, engulfing, swimming, stinging, riding a host and all other
catalogued combinations. A kingdom cannot be a move list. Use rules for
active effects, not a matrix of hardcoded species matchups.

Require distinct coordinated and uncoordinated forms: contiguous mat,
filament, swarm gathering on a cue and dormant spore. A retained living
partner is different from food. Pay maintenance, bind only the functions
still available and interrupt the benefit if the partner dies or leaves.

**Done when** a carrier can disperse a seed, a parasite can lose its
host, a front can be cut underground, an occupied layer can be traversed
above another, and a colony can keep a common strategy while its members
face different dangers. Require both the affected account and a changed
opportunity for another life. A mere change in tint or title fails.
Change page and view boundaries without changing outcomes.

### B. Time players can hear

One world pulse grid drives scheduled opportunities. Each trait supplies
a cycle in measures, subdivisions, phase and current toggle. Compile due
phases from the shared definition; reject an inexpressible subdivision
before play. Index only pending changes and relevant due opportunities.
Group repeated conditions by equivalent context, retaining distinct
decisions and payments. Never scan every cell per audio sample or replay
a recording of successful outcomes.

Separate four clocks: input timestamp, admitted pulse and tolerance,
simulation tick, and output sample position. Convert input relative to the
published tempo segment, with explicit latency compensation and the world's
timing rules. Apply the result once. Keep pending changes on a musical
boundary; do not retrospectively move an active hit window. Rendering a
late frame must not turn a timely input into a miss. The audio backend
may schedule sounds, but it may not admit actions. A world can change
tempo without changing the number of sounds that are permitted to reach
one listener.

**One tap, several voices (D3).** Resolve the player's timing once for
that life and pulse. Read the enabled traits due then, under the accepted
toggles, and give all of them that timing result. A player silences a
voice by toggling it off. Each due trait still checks its own reach,
target, anatomy and costs. A sting can fail while a step succeeds. A
common tap cannot spend a shared reserve twice or make a descendant act.
Keep simultaneous counter and resource conflicts in the trait rules,
independent of input order. One played beat is one timing observation
even when several traits sound.

Start everyone from the same cell. A tutorial and separate movement board
precede ready-up. Classify the opening four bars as the ruled one-or-fewer,
two, four or eight-plus pace families. Silence still receives the slow
family. Keep the pace the player actually demonstrated, not frame count
or network delivery bursts. Preserve long reach versus frequent short
acts. The exact treatment of uneven intermediate rates and assignment of
traits belongs to the authored rules; expose it with the opening options.

D1 counts live members across groups, named lives and travellers without
double counting. Birth, viable division and death update one population
balance. Waking, sleeping, rendering, delegation, crossing a page or joining
a party cannot. At the configured cap, admit the shift once at the agreed
boundary; apply each participant's committed acts due before it, checkpoint,
reset tempo and expand scale. Protect against a repeated shift triggered by
an old count. Report tempo and phase changes accessibly alongside sound.

**Done when** the same opening inputs across frame rates, sample rates,
clock corrections, late packets and reconnects produce the same accepted
pulses under the selected timing policy. Test simultaneous unlike meters,
a phrase crossing a tempo change, no opening gestures, dormant growth,
births and losses together, and crossing the cap mid-bar. Split one
101-member colony across many pages and compare with 101 individually
expressed lives. The tempo agrees. Remove one life and check the underlying
count even if the displayed tempo rounds to the same number.

For two voices due every three and four pulses, hit pulse 12 once and
check both attempts. On pulse 9 only the first is due. Repeat 12 with one
voice silenced, an unreachable target, a missed tap and duplicate input.
Check each voice's upkeep, costs and audible consequences separately.
Reload across the coincidence and reverse trait storage order.

### C. Imitation, fighting and fog

Use the [B4 phrase](2026-12-13_biological_continuity_plan.md#b4-a-demonstrated-phrase).
Record what was toggled and under what perceived condition. On the due
phase inspect the descendant's own senses, functioning anatomy,
reserves and competing demands. Record the actual choice or
interruption. Counterplay is the fixed trait relation at admitted beats,
not another combat mode. Pay ongoing upkeep even on a miss; charge each
attempt once under the trait's cost rule. Keep missed opportunity and
audible exposure distinct. Losing the played life hands control to a viable
descendant under the succession rule, without granting new senses.

For each pulse, collect the admitted actions before resolving movement.
Resolve movement for all participants, including descendants, then check
each due trait's reach against the same resulting positions (D4). A
blocked step uses the place the mover actually reached. Keep an enabled
sting due even if the target starts out of range. Check both bodies
before applying the trait matchup. This rule decides reach, not who wins
a contested move or whether a counter beats an in-range attack.

With reach one, check a sting and a step on a single tap:

| Starting separation | Movement on this pulse | Final separation | Within reach? |
| --- | --- | --- | --- |
| 2 | Attacker closes one square | 1 | Yes |
| 1 | Target retreats one square | 2 | No |
| 2 | Attacker closes one and target retreats one | 2 | No |
| 2 | Attacker's step is blocked | 2 | No |
| 2 | Target passes within one square but finishes two away | 2 | No |

Reverse participant and packet order for the same admitted actions.
Replay from just before the pulse. Compare final occupancy, reach, costs
and audible consequences. Reject a result that depends on processing the
attacker before the target or on an interpolated animation frame.

Compute emission at the source and reception per listener. Trait-specific
carry grows with playing rate. Basic hearing can cross sight fog. Sense
extends the reading with direction and distance. Mix only authorized cues:
a quieter real cue may disclose a nearby act but never a hidden identity,
exact address or inaudible inventory. An equivalent visible aid must carry
the same uncertainty. Distinguish a missed beat from choosing silence.

**Done when** a successful parent phrase fails correctly in a descendant
missing the sensory organ; two siblings facing different cues act differently;
a weak but well-timed counter changes a contest; disabling a tell changes
what an opponent can infer. Compare recordings, logs, accessible cues and
spectators separately. An absent reading cannot pass a comparison with zero.

### D. Territory becomes a body

Remove outline tracing as the conversion algorithm. At an epoch boundary
take a simultaneous snapshot of lineage occupation and actual exchanges,
maintained contact and supply, bottlenecks, failed and successful techniques,
reproduction, material and descent. Preserve deeds and their conditions.
Map the demonstrated ways of living to eligible **growth operators** and
traits. Repeated fronts, reliable exchanges, sustained support and defensive
contacts can constrain repetition, transport, attachment and costly
specialization. Read the lineage's habit of movement separately, from its
[rule run alone](#what-the-rule-becomes-at-the-next-scale). The deed earns
the offer, not the material that pays for it.
Allow a preview explaining the earned options and their price. Validate the
resulting grammar with the same growth, transfer and placement rules as the
receiving world. Record explicit transfers between scales, not free duplicate
substrates. Form one successor per continuing lineage; a small line plays
on small. Retain the difference between descent and the body's current owner.

**Done when** identical outlines sustained by different strategies produce
different justified offers. The same causal record, re-tiled and replayed,
produces the same offers and balances. Reject an unaffordable, cyclic,
unsupported or impossible development without spending its inputs. Check
multiple surviving lineages, a single small survivor, simultaneous losses,
a missing player and a restart during selection. Play through the configured
epoch count, including the default cell, colony and body transitions.

### E. A founder, not a screenshot

Store a versioned record of founding seed, growth grammar and permitted
bounds, lineage, movement rule (F), trait meters, actual descent, deeds,
choices and phrase conditions. Carry rules and catalogue versions with the run's provenance.
Keep earned and edited copies distinguishable. Validate an edited record
as designed, never merely as an earned record with a modified label.
Respect an earned-only world's admission policy. Export a companion
MagicaVoxel picture. The picture cannot supply missing biology or provenance.

The receiving Mesocosm founder derives a kingdom reading from the grammar
and functions when absent, subject to Bodies 6 and case 1232. A meter becomes
a trait pace in the receiving clock, not a permanent rhythm minigame. Do
not invent a spent resource, descendant or lived history to fill a missing
field. Preserve choice of a normal Mesocosm founding without this import.

**Open idea from case 1422.** A world could identify places where local
conditions favour a Mordial start. A played run there, or the aggregate
resolution of such play, might supply founders at that place. Selection of
those sites and automatic play are not settled. This is separate from the
portable founder above. [Basic Mesocosm founding](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md#what-starts-a-world)
can seed a web directly.

**Done when** a run, designed copy and picture can be distinguished after
transfer and reopening. Compare anatomy, feasible acts, pacing, inherited
strategy and the shown provenance. Unknown versions or a missing catalogue
entry get an actionable diagnosis. A forged earned label, empty picture,
different host clock and missing sense are required controls.

### F. A lineage's movement rule

**Founding (1488, [living-world D13](2026-12-26_living_world_plan.md#decisions)).**
[Rhythm founding](../shared/cosmograph/src/directing/rhythm.rs) keeps a
supplied movement rule and supplies a neutral one for each deciding
lineage without one. This applies to autonomous members too. A neutral
rule can stay put. A save that used the old road draw keeps it. The
same distinction applies to new played starters versus the unplayed
table and the W4 comparison.

A phrase (B4) says when a trait sounds. The movement rule says where a life
goes when its movement sounds. It belongs to the lineage and scores each
step open to one of its members, including staying, from what that member
senses here and next door. "Movement rule" is a description, not a name.

Cosmograph owns the rule, beside `directing`. Mordial supplies the
demonstrations, the pulse and the boards. The
[day step](2026-12-24_daily_settlement_plan.md) is to read the same rule for
places nobody follows. Neither keeps a second copy.

Everything below D6's words is a proposed implementation, approved to build
(D7).

#### One rule at every tier

| | A followed life on Mordial's board | A member at a site by the minute | A group settled by a ring or by the day |
| --- | --- | --- | --- |
| A step | A square or height next to its own | A road from the site | A road from the place |
| When | Its movement trait is due and the beat is played | Its own turn, when a `move:` choice is due | Its members' due turns in the window: an hour in the default ring, else a day |
| Who chooses | The player, or the rule for a descendant | The rule | The rule, over a sample of the group's members |
| Commit | Everyone's claims resolve together (D4, D5) | The scheduler's existing order | Arrivals stand as the step ends; a member crosses once a window |

The last column is one tier to the rule. A ring's step is the day step over
a shorter window, and a world may set more rings
([Tiers](2026-12-24_daily_settlement_plan.md#the-model)). A shorter window
changes how often a member can cross, never where the rule prefers to go.

**Bodies act; ground does not.** Held ground feeds, costs upkeep and gives
birth to bodies. A held square has no turn of its own. Running every square
erased the differences between styles in the trial (Findings).

#### What it reads

Each input is a small signed whole number for one possible step, or
*unsensed*. An unsensed input is left out of the score and its own flag is
set. It is never read as zero (1341).

| Input | Meaning for a step | Needs |
| --- | --- | --- |
| Kin | More or less of its own line around the destination | Contact, or a sense that reaches it |
| Food | Something its living functions can eat there, and whether the smell rises that way | A bite; smell for the slope |
| Light, soil | Destination against here | `function:fix` or a sense |
| Rivals | Another line at the destination, and whether their density rises that way | Contact; Sense beyond it |
| Heading | Ahead, back, left, right, up or down against its last step | None |
| Need | A pressing need this step's end would meet | As `directing/offers.rs` reads it |
| Condition | The member's own reserves and crowding, the same for every step | None |
| Stay | This is the choice to hold | None |

Left, right, up and down exist on a board and not between places joined by
roads, where they are unsensed. Ahead and back come from the member's last
road. The rule reads nothing from the player's screen, sight past the fog or
a rival's private state. Record only what the played body could sense.

The inputs are a versioned list. A world may add one through its rules. An
old rule reads a new input at weight zero.

#### Its form

Whole-number weights, a direct weight per input and one small hidden layer
to express conditions such as "hold still unless a rival is near". This is
the arithmetic `LineagePolicy` already uses. Illustrative, not compile-ready:

```rust
pub struct MovementRule {
    pub inputs: u16,               // version of the input list
    pub direct: Vec<i8>,
    pub hidden: Vec<Vec<i8>>,
    pub out: Vec<i8>,
    pub source: Source,            // Founded, Demonstrated { digest }, Edited
}

pub struct Step<To> {
    pub to: Option<To>,            // None is to stay
    pub inputs: Vec<Option<i16>>,  // None is unsensed
}
```

The lineage's policy still decides whether to move at all, against feeding,
resting or fighting. The movement rule orders the moves once moving is on
the table. Learned weights narrow the due moves first, as they do in every
tier today. The rule then replaces the draw among those still tied
(`MovementTies::Seeded` in `directing/choice.rs`, `favoured` and the draw
after it in `day/crossing.rs`) and leaves the policy's own scores alone. Standing advice, a remembered bite and a remembered meal
keep their votes. A lineage with no movement rule keeps the tie draw, so an
existing world hashes and steps as before.

**Choosing.** Add to each score one whole-number draw keyed by world seed,
member, tick and step, then take the highest. Large weights make a steady
life and small ones a wandering life, so a player's consistency carries
over with their taste. A group samples its members' own expressed rules
(cosmograph-simplification D8), counts their choices and scales to the
group with the remainder settled by the existing draw. A group and the same
members stepped singly therefore choose in the same proportions
when given the same options, readings and opportunity to take a step.
This says nothing about how many forgo a meal to travel.

**Written by hand.** An author writes the same rule as a short list, "if
food is smelled, go to it; otherwise hold the heading", and it compiles to
the same weights. Founded rivals, bestiary creatures and played lineages
share one format. The readable form of any rule is a table of what it does
in named situations, produced by asking it, never a paraphrase of weights.

#### Learning it from play

A demonstration is one played beat on which movement was due: every step
then open, its inputs, and the step taken. A blocked step still counts,
since the player chose it. Holding still with movement enabled counts as
staying. A missed beat, an unpaid beat and a relinquished seat show nothing.

Fit the rule to the life's demonstrations so that the step taken outscores
the others, starting from the rule that life inherited and pulled back
toward it. Few demonstrations move it little, and many can replace it.
Generations compound. An input that never varied in the life's play keeps
the inherited weight, which is zero from the first cell. That is the
**inherited blind spot**: descendants of a player who never met a rival
have no leaning about rivals until one of their players does.

Refit at a birth, at succession and at an epoch shift. A descendant holds
the rule as it stood when it was born. The fit uses whole-number arithmetic
throughout and reads its record in order, so another machine can repeat it
exactly. It enters the world as a command carrying the weights and the
digest of its record. Replay reads the command and never fits again. An
earned founder (E) can be checked by refitting; a rule whose weights do not
follow from its record is *edited*.

Keep a descendant's starting basis, the compatible personal share
passed at birth (1058) and the cultural share of fresh practice distinct.
Apply [L4](2026-12-28_composition_and_behavior_plan.md#l4-what-can-cross-lives)
to the fit. Replaying a fitted command is not fresh practice. Cultural
credit goes to the member's own subclade or unbranched lineage, once
(1262, 1340, 1354, 1365). A fitted hidden row is not automatically a
new inherited processing unit. Any driven creature can teach this way (1056), so Mesocosm and
Eponym use the same path. Lineages nobody plays hold a founded rule. They
vary it at birth and keep what survives. They do not get a simulated player.

#### What the rule becomes at the next scale

At a shift, run the lineage's rule without its player on a fixed set of
standard boards: open ground, scattered food, a light slope, a rival front,
a narrow passage. The boards ship with the rules version, and the result
does not depend on the map the player happened to get. Read the habit off
what it does and offer the growth rule it matches in
`shared/cosmograph/src/rules/grammar.rs`:

| Habit when run alone | Growth rule offered |
| --- | --- |
| Long unbroken runs | `Repeat` |
| Regular forks | `Branch`, its interval and depth from the forks |
| Close, layered ground | `Accrete` |
| Spreading evenly on all sides | `Radiate`; on two sides, `Symmetry` |
| Acting differently at the front and behind | `Differentiate` |
| Changing course on a condition | `Switch`, where a growth condition matches |
| Keeping beside a living partner | `Partner`; between its own bodies, `Fuse` |

The habit makes the offer. The territory held and what was done there (D)
decide what can be paid for. A habit that matches nothing offers nothing,
and says so. The rule itself goes on as the creature's instinct for where to
go, read through whatever senses the new body has.

**Done when**

- the same rule, readings and draws give the same step on every platform,
  after save and load, and with steps and members listed in any order;
- a world with no movement rules matches its previous hashes;
- ten thousand like members stepped singly and as one group leave by each
  road in proportions that agree within sampling error, on several seeds;
- a record refitted on another machine gives the same weights, and one
  altered demonstration breaks the digest;
- a hand-written rule survives compiling, saving and reading back as a table
  of situations;
- rules fitted to recorded human play, run without the player on boards that
  player never saw, are matched to their player more often than chance and
  than the lineage's founded rule. Report it by length of play and against a
  repeat session by the same player;
- a descendant lacking a sense leaves that input unsensed; one whose player
  never met a rival has no leaning about rivals; and a player who only turns
  left has descendants who turn left;
- bodies moving under a rule with no births, and births with no movement,
  each change held ground as their own accounts say, and no held square acts
  by itself;
- two rules with different habits and the same final territory earn
  different offers, and one habit on two different maps earns the same offer
  at different prices;
- hold the travel decision and alternatives fixed: destinations agree
  across seeds between minute, ring and day within sampling error. Restore
  competing meals and compare the resulting populations under [S4](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare).
  Keep the mixed-choice discrepancy visible without requiring identical
  rates of departure.

## Open design work

Module placement is settled by D2. Answer 31 reserves the shipping name.

Keep the authored trait table explicit: opening rate and reach,
carry distance versus frequency, contested movement, precedence among
simultaneous counters after D4, viability and operator costs per trait. Check
ties, uncovered combinations and totals across the whole catalogue.
The brief supplies the families, not invented balance values. Keep the
shipping name for the naming round. The game depends on the shared growth
operators and [lineage work](../mesocosm/design_docs/2026-11-09_lineage_rounds_plan.md);
it does not acquire a second simulator or renderer.

For the movement rule (F): how strongly few demonstrations pull against an
inherited rule; how far a birth varies it; how many members of a group to
sample; the standard boards and the thresholds that turn a habit into an
offer; and whether a player may read or edit their own rule during a run.

## Findings

- **2026-12-28 · F.** The same ordered record produces the same fitted
  rule on a second physical machine. Case 1508 permits different
  competing choices by scale. Distinguish a member that ate before
  travel was considered from a movement rule choosing to stay.

- **2026-12-24 · a rule derived from play, tried outside the simulator.** Six
  scripted players each took one step a beat on a flat board. A small rule
  was fitted to their steps and then run alone on new boards. After 256
  steps its ground was matched to the right player 75 percent of the time,
  against 86 for the player's true script and 17 for chance; after 64 steps
  57, after 16 steps 46. Letting every held square act dropped the 256-step
  figure to 38 and turned every style to a blob. A hidden layer copied the
  conditional players better than direct weights alone. An exact table of
  situations had met 43 percent of those it later faced, so the rule has to
  generalize. A player who always turned left could not be copied, because
  no input showed turning; F adds one. These are scripts, not people. The
  fit used floating point, and rhythm, upkeep and births were left out.
  Numbers are in the [receipts](archive_docs/receipts/2026-12-20_mordial_plan_receipts.md).
- **2026-12-24 · what exists to build on.** `LineagePolicy`
  (`directing/policy.rs`) is a whole-number net per lineage, varied by draw
  and moved by practice. Nothing fits it to demonstrated play, and
  its inputs are needs, mood, priority and the act's kind. A creature that
  senses already credits a move with the pressing needs its destination
  would meet (`directing/offers.rs`); kin, rivals and heading are not read.
  `Phrase` stores a toggle's conditions as its caller supplies them.
  Descendants are not yet scheduled on the pulse. The day step, in a ring
  or by the day, keeps the due roads its body's learned weights favour and
  breaks the ties left by draw (`population/dynamics/day/crossing.rs`).

- **2026-12-21 · paid pulses and admission.** Connect performed inputs
  directly to the native session history. Bind played seats once, validate
  them again before spending, charge real processes and resolve all
  passage claims before contact. Compare pulse replay with reversed
  participant order and a denied seat. For actual foreground admission,
  do not expand a site's entire population before taking its bounded
  stands, selecting local meals or drawing a frame.

- **2026-12-21.** The original [phrase](../shared/cosmograph/src/directing/rhythm.rs)
  reported only changes to a toggle. A voice left on has no second change
  when it comes due again. Resolve the available due voices from that
  same meter after applying the changes. Keep the pulse cursor, accepted
  meter and toggles together across resume. Test the common pulse against
  a relinquished seat, a repeat, silence and a late input. Check reach on
  the resulting simulation poses rather than a predicted destination.

- **2026-12-20.** `shared/cosmograph/src/directing/rhythm.rs` validates a
  pulse grid, live functions and observed conditions. `requests` evaluates
  cues for an actor. It neither schedules a world of lives nor establishes
  audible disclosure, a played opening or an epoch conversion.
- **2026-12-20.** `shared/cosmograph/src/bodied/catalogue/growth.rs`
  supplies operators and `meaning/mod.rs` allows absent classification.
  This leaves the deed-to-grammar mapping and founder interpretation to build.

## Progress

- **2026-12-24 · D6.** Added the movement rule (F) as the piece shared with
  the population solver. Design only.
- **2026-12-21 · native play, D3–5.** Use
  [Session::perform](../shared/cosmograph/src/directing/rhythm/pulse.rs)
  with `Action::Open(Score)` once after acquiring the played seats. Give
  each seat its actor and phrase. Price each function with existing
  upkeep and effort processes and a move, personal action or contact.
  An input supplies a timestamp, latency, unit direction, live toggles
  and targets. A toggle on a due pulse overrides a recorded cue. Send
  one `Action::Pulse` for everyone, including when nobody taps. Use
  `Action::Tempo` for the next measure. Reload the regular session save
  and inspect `Session::performance()` for the last result.

  [Resolution](../shared/cosmograph/src/directing/rhythm/pulse/play.rs)
  separates upkeep from attempts, then resolves paid
  [motion](../shared/cosmograph/src/directing/rhythm/pulse/motion.rs)
  a cell at a time against current terrain, bodies and simultaneous
  claimants. A blocked step or dodged contact still paid for the attempt.
  Only contacts in reach after the last step can counter other contacts.
  Rigid motion cannot drag articulated feet. Occupied boxes and the eye
  must fit; swimming grants neither gas exchange nor immersion tolerance.
  The eight [integration tests](../shared/cosmograph/tests/rhythm_paid.rs)
  use real seat grants, process effects and save/load. With 20 in each
  reserve, upkeep of 1 per voice and two attempts costing 2 each,
  equal claimants retained 14 each, stayed put and missed from there.
  Swapping the seated actors did not change the poses or accounts.
  A paid lunge from the same opening reached a stationary opponent.
  Saving before pulse 12 and replaying the one tap reproduced the
  report and simulation witness. A repeat, a lost grant and a forged
  charge all failed without changing the accepted result.

  Two unsettled choices affect admission. When individually affordable
  voices contend for the same insufficient reserve, refuse the pulse
  transactionally and name the phase. This avoids an accidental winner
  based on a function name. At rest underwater, [placement](../shared/cosmograph/src/spatial/embodiment/immersion.rs)
  accepts solid contact or explicit buoyancy. A successful swimming
  stroke supports the moving body for that pulse. Suspended rest without
  known support is unresolved. This does not yet schedule descendants
  or select a successor.

- **2026-12-21 · D1 and D3–5.** [Performance](../shared/cosmograph/src/directing/rhythm/performance.rs)
  retains seat, phrase, enabled voices, tempo, pending measure and pulse.
  A saved pulse 12 sounded both the three- and four-pulse voices after
  a single latency-corrected input at sample 105,600. The same input
  could not sound it again. A missed beat did not clear a held toggle.
  The [passage decision](../shared/cosmograph/src/directing/rhythm/passage.rs)
  admits whole tied groups only when they fit, using supplied physical
  strengths and available room. The losing swimmers retain other voices.
  Reach reads the resulting native positions on the same simulation
  tick. Grouping, seats and dormancy left 101 lives at 101; one death
  made 100. The count still walks the groups.

- **2026-12-20.** Promoted the brief to feature targets with failure controls.
  D1 settles the tempo unit. Runtime and game qualification remain open.
- 2026-12-20: D2 places the rhythm game in Isocosm and preserves its own play and founder record.
- 2026-12-20: D3 settles player input for coinciding traits. The phrase
  tests exercise simultaneous requests, not live timing or payment.
- 2026-12-20: D4 fixes when to measure reach.

- **2026-12-27, F (living-world W7).** Added a versioned rule and settings,
  integer fitting, a paid-beat recorder, driven handback readings, an
  accepted lesson with a record digest, per-member inheritance and the
  culture gate. Road choices and daily groups read the same weights.
  Five fixed boards report a habit against the growth grammar. The prior
  (32), sampling limit (64) and board thresholds are readings, not rulings.
  Human attribution and repeat play need recordings. D owns prices.

- **2026-12-28, F.** Connected new played starter and rhythm founding
  (1488). A neutral rule needs destinations and the seeded draw only.
  Demonstrations still read the senses. Windows and WebAssembly agree on
  the refit vector on one machine. The forced road test matched across
  tiers, but the background meal estimate changed how many considered
  travel when feeding was due. See [cross-clock evidence](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--living-tables-and-movement).
- **2026-12-28, F.** Repeated the ordered demonstration and changed-record
  control on a second computer. See [W7 evidence](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#checks-on-the-revised-path).
