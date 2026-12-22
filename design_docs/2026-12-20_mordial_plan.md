# Mordial: rhythm, territory and descendants

**Status · 2026-12-21:** in progress. Mordial is a working title, not an approved
shipping name. Cosmograph now records paid play on the native board.
Host controls, audible output, succession, epochs and the founder handoff
remain open. This plan activates the decisions in the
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
specialization. The deed earns the offer, not the material that pays for it.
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
bounds, lineage, trait meters, actual descent, deeds, choices and phrase
conditions. Carry rules and catalogue versions with the run's provenance.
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

## Findings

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
