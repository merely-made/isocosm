# Mesocosm overlay: directing, the played loop and the epoch boundary

**Status · 2026-12-28:** in progress. The [game plan](2026-12-16_mesocosm_game_plan.md#decisions)
now governs whole-lineage priorities, group requests, responses to cues
and expedition loss. The single-life path below describes the current
implementation, not a limit on the player.

**Status:** 2026-10-30: cut on 2026-10-28 from `2026-09-25_mesocosm_overlay_plan.md`,
`2026-10-08_directing_interim_m4_plan.md` and `2026-08-01_epoch_boundary_plan.md`,
which are archived in `archive_docs/2026-10-28/`. Built: `mesocosm-core` and its
sixteen-variant `Intent` are deleted; the four crates (`mesocosm-runtime`, `-views`,
`-phenotype`, `-genet`) run a native `Session` and lower `cosmograph_overlay::mesocosm`
envelopes; directing (D1 to D5) is built on native Cosmograph and the switch has landed;
the boundary, review, revision and speciation are native in `shared/cosmograph/src/lineage/`.
Open: certification of M3 and the interim M4 by draws, the headed three-epoch run, the full
M4 (chosen in-site acts and contact reaching the same accepted world), and the
between-epoch work below.
2026-11-09: the [lineage-rounds brief](2026-11-09_lineage_rounds_brief.md)'s cases 1198
to 1215 rule the between-epoch work's shape, none of it built: rounds end by an agreed
span, a verified condition (EB3, 1212) or nothing left to play (1213); conflicting edits
adopt or branch (EB6, 1205); the template moves to a success-weighted average before the
forward copy (EB7, 1208); the player drafts from what the line ate (1200); succession is
offspring, else kin (1204). Building them is the
[lineage-rounds plan](2026-11-09_lineage_rounds_plan.md)'s (LR1 to LR3, LR9), which extends EB3,
EB6 and EB7 and stands on M4i.1 and M4i.2.

**For:** Mesocosm as a game over the Cosmograph sim: directing (M3, called M3.1 to M3.3 here),
the interim M4 at site grain (M4i.1 to M4i.3, was directing D4 and D5), the full M4 played
loop (W5's done-condition for Mesocosm) with the headed findings carried into it, SP7 (the
place graph's absorption join, named as this plan's), and what happens between epochs
(prefix EB): judging a run, how a lineage splits, goals, and the youth-cost of plasticity.
The Mesocosm side of the overlay contract is built (`shared/cosmograph-overlay/src/mesocosm/`);
what remains of it is the dev and attention follow-on.

Not here: the sim's schema, processes and families certification (`sim`); route and tick
speed bars (`sim-execution`); the host's mode-host and GUI acceptance (`sim-host`); the
store and its lifts (`place-graph-engine`); body appearance, footing, senses and binding
(`bodies`); the body voxel scale and the default-view ruling (`orthographic-voxel-presentation`);
hagiograph significance and the glyph organ (`wing-organs`); the wing's portable body contract
(`wing-phenotype-contract`); parked rungs (`wing-organs` D1).

## Decisions

Mark's answers, keyed `mesocosm-overlay D1` to `D3` in the order he gave them, from one card
round on 2026-10-31 that began with his "Shall we proceed to prototype the neural net?"

- **D1, the first slice (2026-10-31), applies Directing 4:** "Evolution, then learning
  (Recommended)". The lineage policy (case 1051) is built in two slices, each seen working
  alone: first the policy, varied in each member's expression at birth and selected at the
  epoch boundary (M3.5); then members' own deltas, learned within a life (M3.6). Offered
  against learning in a life first and against both at once.

  Links: area Directing and play · draws on 1051, ecology.1 · summary The lineage policy is built in two slices: evolution at birth and the boundary first, members' learning within a life second.

- **D2, founding (2026-10-31), applies Directing 4:** "Today's score plus noise
  (Recommended)". A founding policy carries the hand-written score on a direct path from the
  chooser's terms, its hidden part starting at zero, plus heritable noise sized by a world
  rule; with no noise a run hashes as the hand-written chooser's does, the slice's negative
  control. Offered against seeding from traits and against random weights.

  Links: area Directing and play · draws on 1051, schema.10 · summary A founding policy reproduces the hand-written score plus noise sized by a world rule; with none, runs hash as today.

- **D3, the nudge's weight (2026-10-31), applies Mesocosm 2:** "1, but freely heritable to
  bounded heritability seem interesting. Perhaps alignment with the player can come through
  effort… could be interesting, domesticating a wild lineage over time". A nudge's sway is
  added outside the policy at a fixed weight, so only the bond and trust per kind of
  direction (1054) decide what a nudge counts for. Heritable heed, free or bounded, stays a
  candidate, its direction a wild lineage domesticated by effort over generations. Offered
  against heed heritable within a bound and freely.

  Links: area Directing and play · draws on 1054, mesocosm.2 · summary A nudge's sway stays outside the policy at a fixed weight; heritable heed is a candidate, toward domestication by effort.

## Constraints

- **Hunts (1280).** An animal-only hunt follows ecological time until someone asks
  for initiative under the table's usual rules. The creature seat keeps nudging
  the animal it plays. Test its response under the same bond and nudge on
  entering turns, including a suggested action it passes over. The VTT overlay
  carries the encounter handoff and return to ecological time.
- **Directing, never driving.** A click draws the critter's attention; it weighs each nudge by
  its bond (rulings 59, 60, 175 to 178, 214 to 216). Non-sapient critters are never driven (671);
  `Idle` has no role and the driving intents are the critter's own acts (679); 679 forbids
  restoring player-driving carve and deposit. From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md` §1, §3.
- **Directing only on Cosmograph, no throwaway adapter** (ruling 194). Absorption order ruled in
  195; the played slice plan retired into the overlay plan at M3 (196). From:
  `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md` §6.
- **The switch is the interim M4, before places** (681 amends 678); in-site play (carve,
  deposit, voxel sight) waits for the full M4. From:
  `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:20-30`.
- **Survival shows what the played critter can know; creative shows the truth and edits
  nothing** (180, 184). Presentation spots never supply sight geometry (741). From:
  `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md` §1, Findings.
- **Losing is not the end** (181). Initiative is descending metabolic complexity, read since
  806 as the union of distinct catalogue functions (797). From:
  `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:97-126`.
- **Tone**, written 2026-07-30 and kept: "RimWorld vanilla. Sincere, affectionate, mortal."
  Incorporation is played "with ritual seriousness (Qud's water ritual), never as a loot
  economy." From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:83-91`.
- **Done-conditions are draws from a declared space, never fixtures** (ruling 15); every moved
  file stays within the 600-line ceiling (193).
- **Epoch boundary stop rules** (record rulings 2, 3, 4, 202, 280):
  - Do not speciate on a similarity threshold; splitting is an act with a record of why.
  - Do not edit a lineage revision in place or merge concurrent developmental proposals cell
    by cell; agreement adopts one child, disagreement preserves descent.
  - Do not author a significance table.
  - Do not collapse retroactive abnormality and selected goals into one system.
  - Do not let the storyteller pick outcomes.
  - Do not offer a goal that has not been verified achievable and novel.
  - Do not make plasticity free; youth buys change with capability.
  - Do not store a temperament; it is a fold over substrate and history.
  - Do not grow the event log without a selector.
  - Do not make the world record answer traversal questions.
  - Do not note a zero.
  - Do not compute a range from where a lineage is; it is a high-water set.
  - Do not break the semilattice: `Mark::join` stays commutative, associative and idempotent.

  From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:611-638`.

## Phases

### Directing (M3, interim M4)

M3 as a whole is done when: "Done when a played critter acts on its own needs, senses and
mood under the player's nudges, its range, home, priorities and stances grow from that
attention, its bond moves with outcomes and passes across generations as the world setting
says, its suggestions surface, and a seeded run replays to the same hash." The three phases
below build it; each is built and awaits certification by draws.

### M3.1. Participants, the bond and the nudge (was D1)
Certify the placeless participant entity, the weighted bond relation (688), the logged native
`Nudge` command (686) naming a site or a thing to attend or to act (690), and 178's three
settings.
- Done when: "a seeded run with nudges replays to the same hash, a v3 save from before D1 still
  loads, and in the bond's controls outcomes that serve the critter raise the weight and
  outcomes that harm it lower it, over draws."
- Needs: -
- Rulings: 177, 178, 194, 216, 686, 688, 690
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:82-91`, status line 5.

### M3.2. The deliberative methodology (was D2)
Certify `Method::Deliberative`: a deliberative critter chooses one Choice process by needs,
mood, nudges and bond, the rest going to `Receipt.foregone`.
- Done when: "an un-nudged critter acts on its own needs; a nudge moves its choice in
  proportion to the bond, and with a zero bond it moves nothing (the negative control); every
  other methodology's runs are unchanged (their hashes before and after match); and choice is
  deterministic under the seed."
- Needs: M3.1
- Rulings: 683
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:92-101`.

### M3.3. Readings (was D3)
Certify suggestions (685), standing orders (690), regions (687, 689; each trophic level's slot
capacity a world rule, regions growing along site routes) and the survival filter (691), each
a pure function of state and log. Deciding M3.3 also decides the deliberative scorer's terms
(see Questions, scorer readings).
- Done when: "each reads the same from a replayed run as from the live one, a planted fault in
  each is caught by its test, and regions merge into one as a draw's biomass falls."
- Needs: M3.2
- Rulings: 685, 687, 689, 690, 691
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:102-108`.

### M3.4. Diagnostic residue
Remove the test-only scratch diagnostic `directing/interim/diag.rs` (a consumer's income,
upkeep and age, left by the reproduction lane), or move it to an example.
- Done when: not stated; owed
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:143-145`.

### M3.5. The lineage policy, evolving (D1)
[Adaptive policies L](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l-adaptive-policies)
distinguishes the inherited policy, its local expression and a member's
own changes. The founding scorer below is the present implementation,
not a fixed ceiling on personal structure. M3.6 needs body-funded units,
connections and their retirements as well as bounded weight changes.

A lineage carries an optional policy, absent meaning the hand-written score (Schema 10). The
deliberative chooser scores each offered Choice process with it: a direct path over the
chooser's terms (each pressing need the process feeds, by a per-need weight that is the
lineage's drive; priority) plus a small hidden layer over those terms and the process's shape
(moves, hunts, acts on the ground, has a target), integer throughout; a nudge's sway is added
outside it (D3). Founding follows D2. Each member expresses the policy varied by one drawn
number it carries (Ecology 1's reroll: drawn anew at a birth, kept by a bud; cohort-mates
share it as they share all else). The implementation below historically
offered high-matter variants and compared simulated futures. That does
not determine inheritance. Use [cases 1399–1402](2026-12-16_mesocosm_game_plan.md#what-a-lineage-keeps)
for the target: actual reproduction, options earned during play and
automatic choices informed by experience. Keep trial futures for explicit
comparisons, not as a second reproductive process.
- Built 2026-10-31 (`shared/cosmograph/src/directing/policy.rs`, its controls in
  `policy_tests.rs`). Met: a founding policy without noise makes every choice the
  hand-written score makes, and the world ends the same once the policy and draws are taken
  out (three seeds, 40 ticks; a policy's presence is itself state, so the hash is compared
  without it); a world without policies hashes as before; a varied run replays; in a world
  where every Choice process is due each tick, the boundary adopts the hand-written policy
  over one with its drives inverted and refuses the inverse; cost and the readout below
  (Findings). The existing trace can re-derive inputs at the same cut. For delayed
  credit preserve the actual perceived differences and attempt, not a
  later reconstruction from a changed world.
- Done when: "with no noise, seeded runs hash as the hand-written chooser's do over draws;
  with noise, a seeded run replays to the same hash; a policy variant reaches
  offspring by actual reproduction, and an unchosen hypothetical winner
  cannot replace it at a boundary; evaluation cost is
  measured per decision and per tick at a few hundred members; and a per-lineage readout
  shows, across epochs, how often its policy chose otherwise than the hand-written score
  would have and how its standing moved."
- Needs: M3.2 (built, awaiting certification)
- Rulings: 683, 1051, 1052, D1 to D3; Ecology 1
- From: the [creature minds brief](2026-10-31_creature_minds_brief.md) §3.1, §4, §10.

### M3.6. Members learn (D1)
Each member carries a small learned delta on its lineage's policy and a recurrent state,
learned within its life from how its acts served it (the served-ness `answered` already
measures), faster in youth (EB2) and fading as memory does (Record 3). Culture's mechanisms
(1053, 1058) follow it.
- Implementation reading, 2026-11-03: give the chooser sensed target features and a persistent intention before increasing network size. Keep inherited weights, individual memory/recurrent state, learned preferences and cultural transmission distinct. Shared weights do not make different remembered histories foldable. Body-derived food value and costs come from the sim's S10; significance is a separate judgment over the same observed outcomes. The completed sim S10.1 measurements additionally find actual producer-only feeding ports beside role-derived prey counts and part-sized meal constraints; chooser features must describe native admitted food. These refinements remain proposed until their concrete learning rule and observation contract are settled.
- Continuation, 2026-11-04: sim S10.3 now implements shared exposed-food admission for native targeting, breeding and meals, with explicit producer-eating, animal-eating and mixed founding ports and conserved undigested intake. Its unchanged-rule diagnostic is exactly neutral; the aligned three-month trajectory has its own identity. M3.6 must consume the resulting native affordances and observed outcomes. The subsequent personal act bonuses do not yet establish contextual transfer; a short ecology diagnostic does not qualify it.
- Done when: a stated delayed-reward task and a player-demonstration task distinguish lifetime learning from the fixed utility and inherited-policy controls; learned state survives save/replay, never bypasses feasibility, and changes autonomous behavior after the direction ends. Broader memory, culture and sapience gates remain their owners'.
- Needs: M3.5
- Rulings: 1051, 1053, D1
- From: the creature minds brief §3.2, §3.6.

### Learning a strategy from play

Cases 1400–1401 and 1472–1476 extend M3.5–M3.6. A nudge addresses
one local occasion, for a member or group. A priority can guide the
lineage, subclade or member across occasions. Neither is a command to
obey. Resolve the recipients, then weigh the request individually. An
unobserved target cannot enter a distant member's knowledge by priority.

Traits limit the bank of learned responses to cues. Members can improvise.
Keep the history and earned review options of a distinguished member
without granting the response to its relatives. Require an actual route
of transmission. A deed can remain after the last teacher is gone.

**Trigger inspection (1482).** Keep the player's stated condition
separate from a learner's proposed change. Require all specified tests.
A condition can name a known place, an identified target or a perceived
feature. Evaluate from the member's knowledge at the choice, not the
player's map or the host's identity table. A test of a known individual
requires recognition; reading a visible pattern does not establish that
identity. An unknown input is distinct from an observed absence.

**Two limits and one protection (1484–1486).** Read both limits from
[the body](2026-10-28_bodies_plan.md#response-capacity). Every ready
response is remembered. Every locked response is remembered. Neither
set must contain the other. Count each remembered response once, whether
ready or dormant. Locking protects against replacement, not against
going dormant. The creature can improvise when the bank is full.
A broken access path can isolate a locked memory. Loss of its actual
support can erase it. Retiring a unit voluntarily must respect locks on
dependent responses. Recovery of access and regrowth after destruction
are different tests in [Bodies](2026-10-28_bodies_plan.md#response-capacity).

Use a cue the member could sense to recall a dormant response. Sensing
the cue for recall does not by itself meet every condition for use.
Keep recall independent of a map label, the player's camera and the
number of times the UI inspects the member. Restoring a saved bank is
not a demonstration. Preserve the same limits and eligibility when
settling a population.

**Priority sheets.** [L3](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l3-priorities-delegation-and-choice)
governs recall. Members can learn bundles of priorities. Players can
save and combine them. Keep selected rows or bundles explicit and show
suggestions separately. Delegate others from blank or an existing
ranking. Merge by response identity, using the highest applicable
priority once. Inspect and edit the combined order without granting
an ability. Retain control of each part and each learner's changes
through absence and re-entry. Do not clear earlier learning to observe
a baseline. Keep the original advice about actions distinct. Display
one rule through the priority table and its node view, including when
the expression is too complex to show in a cell.

**Editing and transmission (1487).** Within the authorized scope, only
members who know the response receive its revised trigger. Preview the
affected learners separately from those who lack it. The history of
the lesson remains intact. An earned review option can establish a
heritable version. Only after acceptance can it affect later inheritance.
Neither a preview nor a shared lineage grants existing members a new
response. A member needs an actual transmission route to acquire it
from others.

**Reading, not ruled: proposed records.**

| Record | Minimum information | Why it survives |
| --- | --- | --- |
| Body reading | Body revision, memory limit, readiness limit, supporting functions and upkeep | Recompute on a change to the body, not on a change of view. |
| Response | Owner, stable key and revision, conditions, preferred use, strength and source | Restoring a life must not fit the rule again. |
| Member's bank | Remembered keys and revisions, ready subset, locked subset, evidence for recall | A locked dormant response uses memory but does not occupy a ready slot. |
| Transmission | Response revision, source, recipient, route and accepted event | Identify the actual lesson or inheritance independently of later edits. |
| Condition | Observer-relative reading, relation and comparison value or known referent | A later look at the same place may give a different answer. |
| Suggestion | Base revision, proposed difference, supporting cases and counterexamples visible to this seat | Preview on known evidence; a suggestion alone never changes behavior. |
| Edit | Grant, scope, expected revision and accepted difference | Reject stale changes. Replay the accepted edit, not the model that proposed it. |

Read cues from the same decision state. Match conditions, filter uses
for actual feasibility, rank with the creature's other motives and then
resolve competing claims. Project a reason only from admitted evidence.
A decline, missing sense and blocked motion are three different results.
Changing a trigger cannot create flight, overwrite the original lesson
or grant an unseen report. Keep identity predicates tied to a known
referent; renaming unrelated opaque IDs must not change their meaning.

At population resolution keep the distribution of responses **jointly**
with the conditions that matter for their use. If two of ten bats know
the maneuver and only one of those two can fly, the eligible count is
one. Averaging the preference across ten or independently sampling
knowledge and flight can give the wrong result. On return preserve the
actual learner where it was distinguished. A skipped site never invents
demonstrations.

**Reading, not ruled.** Give the same chooser usable evidence at both
levels of play:

- Filter to acts this body can perform with its available information.
  Read needs, remembered outcomes, relevant target properties, danger,
  scope of guidance and current commitments. Keep the authored process
  priority distinct from the player's preference. A recommendation that
  cannot be followed is not a demonstration of successful execution.
- Associate the player's choice with what could be perceived then, the
  feasible alternatives, what the member actually did and its later
  consequences. Distinguish following, refusing and being unable.
  Never train on a hidden target or the player's privileged world view.
- Compare eligible targets for the same action before discarding the
  alternatives. Retain each target identity for executing and explaining
  the choice. Give the learner the relevant perceived differences, such
  as the cost of reaching food and remembered danger there. A change of
  opaque IDs must not change the preference. A different perceived risk
  can. Compare this distinction with the player's guidance removed.
- Learn which conditions favor a choice. An action bonus that rises for
  every target cannot, by itself, learn to eat one food and avoid another.
  Keep explicit guidance as a separate influence so a policy can be
  evaluated with it removed. Do not train the same example again just
  because several observers, samples or replay passes read it.
- [Complementary work](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l5-learning-a-role)
  needs two different estimates: success with this body and how much
  that success would change given other likely work. A carrier can get
  better while becoming less necessary. Compare a shared shortage, a
  watched interval and a two-bearer load. Vary who is present separately
  from who the learner believes is present.
- Read concern for an affected other separately from self-benefit,
  including across species. Trace attempts to later observations, keeping
  a recipient's actual intake separate from what the helper learned.
  Compare unmet need, expected help and a confirmed handoff. Never reward
  private knowledge the learner could not have had.
- Use the resulting policy in autonomous choices. For population execution
  use [conditional estimates](../../design_docs/2026-12-28_composition_and_behavior_plan.md#s-behavior-across-scales)
  over eligible members. The outcomes and history matter; agreement with
  individual choice frequencies is diagnostic. Keep personal changes, the subclade's learned behaviour
  and its inherited baseline distinguishable. Transfer practice through
  the existing teaching and cultural mechanisms (1340, 1354, 1365).
  A player's priority does not directly write hereditary weights.

**Done when** the player can teach a conditional strategy, clear the
advice, and see the animal use it in an unfamiliar place. Hold action
names fixed, swap positions and targets, and change only whether food is
worth its danger. Require transfer to a new suitable target and restraint
at a dangerous one. Compare an unexposed sibling, a learner with learning
off, an unconditional act bonus and guidance that was never acted upon.
Compare individual and unattended play, then save and replay. A sibling
subclade cannot learn solely from a shared name or the player's camera.
Do not certify generalization by reusing the exact rewarded situation.
Test one rule requiring location, target and motion. Change only the
location and expect no match. Drop that condition and repeat. Hide
motion and expect an unknown, never a match. Block the preferred action
without changing the cues. A correctly identified but impossible action
cannot fire. Compare an unaccepted suggestion with an actual edit, and
check identical results on replay.

Test a six-memory, three-ready migrant leaving and returning. Hide the
recall cue while keeping the terrain unchanged. Compare a three-memory
specialist. Lock every response in the specialist and let it improvise:
the fourth maneuver is possible, retaining it is not. Make space and
repeat. Check mixed groups across save, settlement and return. Edit a
trigger for two learners and an unexposed sibling. Only the learners
change. Decline then, on a separate branch, accept an earned heritable
version. Compare later offspring while holding parental learning fixed.

### M3.7. Culture's mechanisms: imitation, teaching and notes that travel
The existing personal learning and birth share (M3.6, 1058) are distinct
from deliberate teaching, imitation, and branch-local cultural credit.
M3.7 carries successful kin's compatible changes, taught responses and
notes (`functional-generation` F13). [L4](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l4-what-can-cross-lives)
amends 1053: a reproducible construction pattern can cross lineages.
The receiver must supply compatible functions, connections and the
cost of growing the acquired structure. A lesson cannot directly install
the teacher's weights across lineages. Otherwise imitate the act.

[Local practice, L6](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l6-how-a-group-keeps-a-practice)
adds a route through participation. The same subclade can sustain
different customs. A learner can pick up just its part, come to value
it or start training others. Show the difference between a player's
retained row, an expectation learned from particular partners and a
member's own priority. A saved bundle is not an in-world lesson.

- Replace all founders by unrelated recruits with lineage absorption
  off. Compare overlapping arrivals with a break in transmission.
  End a player's request. Check what survives in later independent
  work and which learners then train a successor themselves.
- Also check two unrelated bodies with compatible functions, a close
  relative missing a necessary function and a pupil unable to fund
  growth. Distinguish being taught, realizing the circuit and using it.
  A pupil's offspring must not inherit a copy by virtue of that lesson.
- Done when: a member can learn compatible changes from successful kin
  without being their child. A chosen lesson transfers a compatible
  adjustment within a line, a construction pattern or a note at a cost
  to both. Losing the last practitioner ends living transmission if
  nobody else retains the method. A surviving record can still teach
  a capable reader what it contains. Compare an intact instruction,
  an unreadable one and reconstruction from traces. A deed alone
  cannot restore a response. Each path replays and respects feasibility.
- Needs: M3.6
- Rulings: 1053, 1058, 1523 to 1526; `functional-generation` D9, D11; `eponym-overlay` D1 (a fighting technique is kept by writing it down or teaching it, E3.8)

### M4i.1. The interim loop, headless (was D4)
Certify founding from a seed, a start the player picks (179), rounds and epochs, a birth
keeping the parent by default (183), expedition loss and restart under
[LR1](2026-11-09_lineage_rounds_plan.md#lr1-rounds-start-succession-end), the
boundary where every lineage adapts by grow-a-copy scoring over `fork_at` (684), a regional
collapse (225) played on elsewhere, and survival and creative modes.
- Done when: "Done headless, by draws: three epochs end to end from seeds nobody chose,
  receipts replaying to the same hash, controls for a collapse that does and one that does not
  happen."
- Needs: M3.1 to M3.3; the forks in Questions (move acts, a region that never held a level, the
  boundary candidate, a shared participant); M4i.3 for journeys that take route time;
  `sim` consumer reproduction in a real run (its tuning item) for epochs of stock length
- Rulings: 61, 179, 183, 225, 684
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:109-117`, `:124-139`.

### M4i.2. The switch, headed (was D5)
Section, HUD, succession and review lanes run over the `Session` runtime; legacy driving
removed. Certify in the headed host (case 680).
- Done when: "680's condition holds in the headed host: three epochs end to end at site grain
  on Cosmograph, both modes, receipts replaying."
- Needs: M3.1 to M3.3; M4i.1; `sim-host I3` (the mode host and its headed acceptance)
- Rulings: 671, 679, 680, 681, 686
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:118-123`, status line 5.

### M4i.3. Route-duration journeys
Native transit (817, 820 to 823): migration departs and arrives after the traversed route's
authored travel time; the traveller keeps ageing and paying upkeep, a paid birth shares the
remaining journey, and death carries the corpse to the destination. Native transit state,
scheduling and replay are to be verified; the old archives, the rejected reproduction
candidate, the eighty-world A1 matrix and headed certification remain open.
- Done when: not stated; owed
- Needs: the compile and test gate deferred under 826; M3.1
- Rulings: 817, 820, 821, 822, 823, 826
- From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:261-292`.

### Full M4

### M4.1. A declared process for generated bodies' step, terrain and birth inputs
Generated worlds declare spawn and arrival templates (889) and a global-collapse predicate
(891); generated bodies' step, terrain and birth inputs are ones "which no template can
satisfy" and need a declared process.
- Done when: not stated; owed
- Needs: `sim` generator and process definitions
- Rulings: 889, 891
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:5-14`.

### M4.2. Certify the generated worlds' templates and collapse predicate
Certify the spawn and arrival templates (889) and the global-collapse predicate (891), merged
but uncertified; the producer capture path (890) is built.
- Done when: not stated; owed (certification by draws, ruling 15)
- Needs: M3.1 to M3.3
- Rulings: 15, 889, 890, 891
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:5-14`.

### M4.3. Chosen-process `Edit` binding
Native process targets are site grain; carve and deposit still need a chosen-process
resolution binding to `Command::Edit { by }`. The Q16 perception and scene source (741's ray,
withdrawal of departed or refused inputs, an empty frame after withdrawal) is source changes
whose compile and test qualification is outstanding.
- Done when: not stated; owed (a gate of the full M4)
- Needs: M4i.2; `bodies` binding (contact and jointed collision admission); compile and test
  qualification of the Q16 source
- Rulings: 679, 740, 741
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:33-38`, `:327-343`.

### M4.4. Newborn placement and exact produced-output selectors
The biological newborn and `ForceBirth` placement source (847, 848: authored birth profiles,
the `AdvanceBirthSpatial` path, dev `ForceBirth` through an appended `BirthSpatial` command)
and exact produced-output native selectors (863). Both are source "uncompiled and untested";
"full M4/C11 acceptance remains open."
- Done when: not stated; owed
- Needs: the compile and test gate deferred under 826; M4.1
- Rulings: 826, 847, 848, 863
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:366-396`.

### M4.5. The web condition
After `mesocosm-core`'s deletion, the web condition that M2 set remains to be shown by draws.
- Done when: each family "runs in Cosmograph under its process definitions, conserves its
  accounts and replays identically, its `mesocosm-core` tests are ported or replaced by draws,
  every moved file is within the 600-line ceiling (ruling 193), `mesocosm-core` no longer owns
  it, and the level of the web it enables stays alive in most draws: producers alone, then
  with consumers, then with decomposers closing the loop (ruling 260), measured by
  persistence, turnover, collapse and the web's response to an intervention (267): disease, an
  overperforming lineage, or a keystone lost (283)."
- Needs: `sim` families certification and S1, S2
- Rulings: 193, 195, 260, 267, 283, 666, 667, 668, 677 to 680
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:258-268`.

### M4.6. SP7, the absorption join
Mesocosm's part of the place graph's join: full M4 in-site play over Ground and Places, of
which the existing slice only connects stands, walking and biological child placement through
the native spatial clock. "full M4, T2 and re-certification of the broader substrate remain
separate."
- Done when: the place graph plan's wording was "Done under the Mesocosm overlay plan's M2 for
  places" (SP7); no condition is stated here; owed
- Needs: M4.5; `place-graph-engine SP4` and `SP5`; `eponym-overlay E3` and `vtt-overlay V2`
  for the other two parts of the join; `place-graph-engine SP6` for T2
- Rulings: 89, 195, 681, 755, 776, 799
- From: `archive_docs/2026-10-28/2026-08-05_place_graph_engine_plan.md:3-9`, `:297-301`, `:532-555`.

### M4.7. Headed findings
Presentation integration (case 1161) consumes the shared L10 near-live/far-cached
selector and adaptive image refresh. An examined specimen requests live detail;
ordinary subjects follow projected size and held detail, with current roots
and depth independent of cached limb poses. Quality presets and examination
policy are Mesocosm's; native stepping, decisions and ecology keep their own
cadence. Examining is the played critter, the followed body and the dev focus,
the sim's examined region joining after M4.8 (1169). Opt-in wiring landed in
9e31bce4; the status below records what is built and what stays open.
Acceptance needs a headed generated scene
with motion, growth/injury invalidation and zoom reversal, showing the same
native outcomes across image settings and the measured refresh/switch costs.

Status, 2026-11-08: wired and run headed, and opt-in (Findings; the receipt
is in the presentation plan's receipt file).
- Examination: `hybrid_examined` keeps the played critter, the followed body
  and the dev inspection focus live (1169).
- Held detail: natively posed bodies hold live detail and cohort stand-ins
  hold only a sprite (1171). Until M4.8, the played body in a stand-in view
  stays a sprite even when examined.
- Light: bodies and their images take the tenant's sun scaled by
  `--body-light`, quantized by `--light-step`, default 1/32 (1170, 1177).
- Default: `--bodies hybrid` stays opt-in with 9e31bce4's values. It waits
  until the zoom dither no longer re-renders the whole scene (34–59 ms p95 per
  frame in run 4) and the loss of the smooth mode's contact gait is settled
  (1175, reopening 1172). A colour-path audit against the tenant comes next
  (1176).

Met:
- motion;
- zoom out and reversal;
- anatomy changes during the sprite phase;
- the same native hash at every checkpoint across six image settings;
- measured switch and refresh costs;
- rebake counts with the sun moving.

Still open: making hybrid the default (1175); which body look the shared
Still open: making hybrid the default (1175); the class key per-class body
styles vary by (1178, with Mark); and attributing a single sprite rebake to a
headed injury. The wound
receipt on the device covers injury; the headed run only counts anatomy
changes beside refreshes.
The mechanism, residency gates and probe evidence stay in
`2026-10-28_orthographic_voxel_presentation_plan.md` L10 and
`2026-10-28_place_graph_engine_plan.md` PG5.

To look at and tune in a real headed run:
- flow windows' births and deaths (the `mesocosm-runtime` readings) against the members'
  actual births and deaths;
- the generated 3x2 map layout;
- forced births on bodied lineages (dev `ForceBirth`; needs M4.4);
- DC5's colour and the critter review (the default creatures plan's residue);
- VB3 to VB5 visual acceptance on native bodies: pointing to a body and reading what happened,
  a life changing the picture so a descendant grows, and the integrated roster with its cost;
- the default roster meeting its three conditions on native bodies: "every fauna body senses
  and contracts, the kingdom floor holds, and the captures read as critters", with the
  habitat's canopy, contact and dressing that CP1 left open;
- P0's judgment, by Mark: whether the headed meal choice feels tense rather than clerical.

Body voxel scale against the ground cells is the same headed run's finding and belongs to
`orthographic-voxel-presentation`.
- Done when: not stated; owed (the roster's three conditions as quoted; P0 is Mark's judgment)
- Needs: a headed host run on native bodies; M4i.2
- Rulings: -
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:301-323`.

### M4.8. Dev intents and attention changes
The contract's dev side (end epoch, force birth, kill, place matter) and attention side (pin
and unpin any pointable thing; examine the region up close) remain a follow-on; pin and unpin
are in source only.
- Done when: not stated; owed
- Needs: `sim-host I3`
- Rulings: 113, 130, 210, 212
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:171-172`.

### M4. The played loop (W5's done-condition)
Rounds under directing, a birth keeping the parent by default, boundaries where every lineage
adapts against the web and the player revises in the shop, a local collapse played on, in both
modes.
- Done when: "from a seed nobody chose and a start the player picked, the headed host plays
  three epochs end to end on Cosmograph: rounds under directing, a birth keeping the parent by
  default, boundaries where every lineage adapts against the web and the player revises in the
  shop, and a local collapse played on; survival and creative modes both work; the receipts
  replay to the same hash" (original scope, 113). For unattended lives
  apply [S4](../../design_docs/2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare)
  and 1494 in place of the former distribution tolerance: check conservation,
  survival, perturbations and continuity through changes of detail.
- Needs: M3.1 to M3.3, M4i.1 to M4i.3, M4.1 to M4.5, EB1 and EB5 (where every lineage adapts)
- Rulings: 57, 61, 113, 124, 178, 179, 181, 182, 183, 225, 226, 229, 230, 680, 800
- From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:274-281`, `:128-160`.

### The epoch boundary (EB)

### EB1. Boundary certification
Broader invariant and headed certification of the native boundary, review, revision and
speciation, and the metabolic order of case 806.
- Done when a granted creature seat can inspect and draft at the boundary
  beside a character seat. A missing grant refuses the edit. Reviewing a
  candidate leaves the campaign clock alone. A requested world advance
  honours bound players' holds and replays once after consent (1268).
- Needs: `sim` lineages-family certification; the headed run (M4i.2)
- Rulings: 791, 797, 806
- From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:3`, `:750-754`.

### EB2. Plasticity as a life stage
Juvenile malleable and weak, mature capable and set; plasticity a depleting resource; `Stage`
(`Juvenile | Mature | Carrion | Spent`) gets mechanical teeth. Mark, ruled: "more ability to
develop, at the cost of the debuffs and vulnerabilities of youth." Stop rule: "Do not make
plasticity free. Youth buys change with capability." No juvenile cost exists in native code.
Revisions are priced flat for now (see Questions, plasticity).
- Done when: not stated; owed
- Needs: the plasticity question; the adaptation bridge for revising a developmental program
- Rulings: epoch plan §5 (Mark), stop rules
- From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:239-264`.

### EB3. Goals between epochs
The player picks from roughly five randomly generated goals, each "a guaranteed special event,
verified and rated against the world record." The generator that guarantees achievable, novel
and lineage-suited goals "is the expensive part of this plan and it wants bounding before it is
built: a goal that turns out to be impossible is worse than no goal at all, and a goal that is
trivially achievable is worse than either." Retroactive abnormality and selected goals are two
reward channels and both stay. Not built (native `goals/` is the society layer's).
- Done when: not stated; stop rule: "Do not offer a goal that has not been verified achievable
  and novel."
- Needs: the goal-failure question; `sim S5` (a generated run reaching the epoch board, 887)
- Rulings: epoch plan §4 (Mark); 887
- From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:209-237`.

### EB4. Speciation pays
A reward ladder (a boon to the running lineage; the right to fork, name the new line and claim
a distinguishing ability; "more at the top, unspecified for now"). Reward and split are the
same event. The top rungs are unspecified.
- Done when: not stated; owed
- Needs: -
- Rulings: epoch plan §2 (Mark)
- From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:88-101`.

### EB5. Significance
Code applies only the novelty (abnormality) gate; the quality and relevance gates (ruling 4)
are not applied. The judging organ is the hagiograph (`wing-organs`), not this plan. Two axes
stay empty by design (Symbiosis, Construction: nothing gives to another creature or changes
the enclosure; "Do not note a zero").
- Done when: not stated; owed
- Needs: the hagiograph (`wing-organs`)
- Rulings: 4, 280
- From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:183-206`, `:566-569`.

### EB6. Shared lineage authorship
Adopt-or-branch with immutable child revisions; agreement covers the heritable developmental
program, not the allocation mosaic (Mark, 2026-08-03). Revision and review are native
(`lineage/revise.rs`, `review.rs`); concurrent proposal handling and the rule for persistent
and asynchronous adoption are open.
- Done when: not stated; owed
- Needs: the adoption question
- Rulings: epoch plan §2 (Mark), 2026-08-03
- From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:103-131`.

### EB7. The coarse forward copy (case 1094)
At the adaptation phase each candidate is weighed by a copy run coarse over years of world
time, and the player picks among what prospered. The copy's horizon is stated in world time
(`rules::Span`), Mesocosm's `scoring` pace becoming a span, older saves reading ticks. The
review (`lineage/review.rs`) is what the player picks from.
- Done when: a candidate's copy runs a world year quickly enough for the phase (the bar
  measured before it is set, 1164), its pick scoring within a tolerance of the exact copy's
  best on horizons where both run (1165), measured on seeds 9, 3 and 7.
- Needs: a coarse step that pays (the one sim's cohort form, 1163, with case 1075's coarser
  rung as control), which waits on the mass law and the two-year bar (1166).
- Rulings: 684, 1075, 1077, 1083, 1094, 1163, 1164, 1165, 1166, ecology.1
- Implementation reading, 2026-11-03: the sim's S5.1 makes unattended boundary adoption explicit. An evaluation reports extinction at its horizon separately from whether it can rank candidates; identical terminal zero scores are not evidence that the approximation selected well. Ecological persistence, lineage reproductive success and hagiograph significance share observations, not one reward. Candidate diversity, exact goal witnesses and the learning-rule choice remain follow-on design; this pass does not replace the current ranking or offer repertoire.
- 2026-11-02: grouped execution plus E4's bands, the coarse copy today's machinery makes
  (`lineage/boundary/coarse_tests.rs`, `coarse_readout`), is slower than the exact copy, not
  faster: the played line's policy candidates at 20, 180 and 600 ticks took 6.8, 36 and 107 s
  against 4.8, 18 and 35 s exact, one replayed source per turn. It agreed on 12 of 14 turns
  at 20 ticks; at 180 and 600 all 14 agree, likely because the A1 web is gone by then and the
  candidates tie. Grouping saves little at about 1.2 members per state, and folding costs
  more than it saves. Replaying the source for every candidate (`boundary::score`) cost
  about seven times the copies' own ticks at 20; `ScoringSource` removes it. `standing` now
  counts a band's pool.

## Deferred and parked

- **NPC speciation**: an unplayed lineage splits on a significant event; the player's split
  stays the player's act (202). Waits on the rule for what counts as significant enough to
  split a line (EB5, and the unplayed-lineage naming question). From:
  `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:594-596`, `:483-494`.
- **Contested flow (carried P5)**: lift finite local resource results into the boundary's
  evidence. Waits on the full M4's boundaries where every lineage adapts against the web (182).
  Done when "niche overlap can cause a lineage to fail, distinct resource paths can coexist,
  and changing spatial access changes what a line's boundary weighs, without a global
  fitness-share rule; crossing the local resolution boundary conserves biomass and lineage
  state rather than rerolling the ecology." From:
  `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:678-686`.
- **Events carry place and tick**: sim events are stamped (203) and sited and an event's reach
  is a field on the graph (5, 84); naming a place is a location asserted when noted (ruling
  200 promotion) and events of note become tales (157). Place-naming is not located in code.
  Waits on the places family (M4.6). From:
  `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:584-608`.
- **Source qualification under 826**: M4.3, M4.4 and M4i.3 are source whose compile, test,
  fixture and tuning gate is deferred under ruling 826. Waits on that deferral being lifted.
  From: `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:366-396`.

## Questions for Mark

Directing forks (put back by the directing lane, 2026-10-09); each blocks M4i.1.
- **Which acts move a body between sites.** Native `Effect::Move` has a fixed destination, so a
  generated move needs a process per route; against starting again elsewhere by `Take`
  (`OnCollapse`). Playing on after a regional collapse needs a generated process that uses
  `Effect::Move`. Rulings 225, 817, 820 to 823. From:
  `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:128-129`, `:134-139`, `:244-247`.
- **Whether a region that never held a level has collapsed.** Ruling 225 says "a level gone";
  at site grain most generated founding draws show such regions on round one. The tests use a
  region as wide as the world. From:
  `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:138-139`, `:239-243`.
- **What a native lineage's boundary candidate is.** No native operation revises a lineage
  (`interim::no_candidates`). Ruling 684; needs the `sim` lineages family. From:
  `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:136-138`, `:244-247`.
- **Whether a participant entity can be shared by games beyond Mesocosm** (the VTT's players,
  Eponym's sophont player). Ruling 688. From:
  `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:132-133`.
- **Scorer readings not ruled**: the deliberative scorer's terms (needs fed times mood, nudge
  sway, priority, identity order for ties); "served" as no worse in mood and matter; the
  deep-time span as the world's own plus the player's added epochs; boundary initiative by
  members (legacy's complexity has no native reading; 797 and 806 later set it to the union of
  distinct catalogue functions). Ask whether to fold these into rulings. Rulings 683, 797, 806.
  From: `archive_docs/2026-10-28/2026-10-08_directing_interim_m4_plan.md:248-252`, `:217-226`.
- **Mesocosm contract readings**: (a) Mesocosm's handoff is empty, with no ruleset beside the
  sim, "unless a later rule adds a game-resolved outcome" (still stands); (b) the sixteen-intent
  split, where `Move/Metabolize/Consume/Graft/Deposit/Carve` become the critter's own acts,
  `Idle` loses its role, and `TakeControl/Resume` answer the birth checkpoint and `TakeControl`
  the death checkpoint (a reading of 61 and 178; built, never confirmed); (c) `voxel_profile`
  stays presentation's (the module exists). Rulings 61, 178, 202, 671, 679. From:
  `archive_docs/2026-10-28/2026-09-25_mesocosm_overlay_plan.md:175-192`, `:219-221`.

Epoch boundary (record: open, the record does not decide).
- **Does an unplayed lineage's speciation get a name?** If naming is the act, something must
  name NPC forks; a procedural name is a different kind of fact from a player's. The record names
  the condition (an unplayed branch needs a plan to grow and to compete or cooperate); the name
  is a denizen-style promotion (200) "still unruled for lineages". Rulings 57, 182, 200, 202.
  From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:649-650`, `:667-670`.
- **Can a goal be failed, or only unmet?** Failure implies stakes and a record; unmet implies it
  simply expires. From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:651-652`, `:670-674`.
- **Does plasticity apply to anatomy, temperament, or both?** Partly ruled by Mark, 2026-09-01:
  "flat first": a revision is priced flat; whether youth later buys developmental change more
  cheaply stays open, and the one place a multiplier would land is `program::express`. From:
  `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:652-657`, `:671-673`.
- **How does ancestral distance survive a world boundary?** Species ids mean nothing across
  worlds; cross-world distance needs the wing contract's subject identity
  (`wing-phenotype-contract`). From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:658-661`.
- **Who must adopt a shared continuation?** The same-session case is clear; persistent and
  asynchronous play needs a standing rule. Requiring every historical inhabitant would freeze
  old lineages; treating silence as consent would rewrite somebody else's continuation. From:
  `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:662-666`.
- **Does the old "exact reproduction choice and epoch-ending rule remain open" still stand?**
  The epoch rule's three kinds and deep time are in `rules/epoch.rs` and reproduction is native;
  only the boundary's own review, weighing of evidence and world readings is left. Rulings 451,
  452. From: `archive_docs/2026-10-28/2026-08-01_epoch_boundary_plan.md:45-48`.

## Findings

- **2026-12-28.** [Written movement](../../shared/cosmograph/src/directing/movement/written.rs)
  takes one optional input threshold per clause. [Step](../../shared/cosmograph/src/directing/movement/mod.rs)
  distinguishes an unavailable reading from zero. Neither a conjunction
  on particular recognized things nor a protected response bank follows
  from these weights. The [system tests](../../shared/cosmograph/src/systems/nerves_tests.rs)
  measure how many contracting cells a sense reaches. This is not yet
  a measure of retained experience.

- **2026-12-28.** [Learning](../../shared/cosmograph/src/directing/learn.rs)
  credits weights and act keys. The [movement rule](../../shared/cosmograph/src/directing/movement/mod.rs)
  scores a menu of steps. They do not yet represent a trait-bounded
  set of cue-dependent responses or a path from a teacher to a listener.

- **2026-12-20.** In `shared/cosmograph/src/directing/`,
  `infeasible.rs::aim` selects a target before `choice.rs::consider`
  scores an action. In isolated calls to `terms` and `LineagePolicy::score`,
  holding the other inputs fixed, every present target gave the same
  terms. A scorer sensitive to the target flag distinguished absence.
  This isolates the policy input, not the earlier feasibility or target
  search. Reweighting this input cannot teach a preference between two
  otherwise identical actions on different foods.

- **2026-12-20.** Under `shared/cosmograph/src/directing/`, `policy.rs`
  supplies an integer scorer with eight inputs and eight hidden units.
  `choice.rs::consider` adds nudge sway and a learned bonus by act.
  `learning_tests/tasks.rs` checks unprompted feeding after rewarded
  nudges against unnudged and nonlearning controls. This tests retention
  of a rewarded act, not transfer across changed targets and danger.
- 2026-11-08 (cases 1178, 1179, run 6): voxel mode now draws through Isometer's shared body pass, and the kiss3d voxel tenant is retired. The baseline is exact sRGB with no tonemap, for bodies and terrain alike. In the near view, hybrid and voxels differ in 0 px by more than 8 codes, against 39,546 in run 5, so the switch seam is gone.
  - Voxel mode itself differs from its old tenant picture by 39,546 px >8 / 720 >24 / mean 4.8 codes, as ruled.
  - The old look survives as a per-body style, `--body-display neutral`, which comes within 196 px of the old picture.
  - Native hashes match across five runs.
  - Smooth mode keeps its implicit renderer, which encodes exact sRGB through its target format and was never tonemapped.
- 2026-11-08 (run4): six settings gave the same native hash at all six checkpoints: hybrid default, voxels, half-scale hybrid, and light steps 0, 1/32 and 1/16. The final hash is 14367504932912879666. With `--sun sim`, these are the light-stamp changes and the refreshes during the ten ticks at zoom 768:

  | Light step | Stamp changes over 17 ticks | Refreshes at 768 |
  | --- | --- | --- |
  | exact | 18 | 30 |
  | 1/64 | 9 | 24 |
  | 1/32 | 5 | 21 |
  | 1/16 | 2 | 18 |

  Unlit (run3) had 18 refreshes at 768.
- 2026-11-08: M4.7's hybrid run used seed 1793177320550931600 in creative dev mode, paused, with 17 single-tick steps through zooms 96, 768, 96 and 512 (`mesocosm/testing/hybrid/m4-7.scenario`; captures in `Code/testing/isocosm/m4-7-hybrid/2026-11-08/run3/`).
  - Native hashes matched at all six checkpoints under `--bodies voxels`, `hybrid` and `hybrid --render-scale 2`; the final hash is 14367504932912879666.
  - At zoom 768, three of four bodies drew as sprites and the played body stayed live. Through ten ticks with nine anatomy changes, there were 18 refreshes and 101 KB of bake uploads.
  - Native worker p95 was 8.2 ms for hybrid against 11.3 ms for voxels.
  - The zoom-in reversal re-renders the whole scene for every dither frame: worker p95 37.0 ms over 8 renders, where voxels renders once.
  - These are single runs of wall time on a shared machine. No GPU duration was measured.
- 2026-10-31 (M3.5, the lineage policy): in A1 worlds (seeds 9 and 3, 160 founders, 30-tick
  epochs, variation 16, three candidates) the boundary committed a member's variant at most
  of the first four boundaries, the policy chose otherwise than the hand-written score in
  under 1% of decisions at first and about 3% by the third epoch, and the policy line held
  more matter than its hand-written twin at every boundary after the first (seed 9: 1177
  against 882 at the third; seed 3: 1069 against 744), with one member left at the sixth
  where the twin was gone. Both still collapse: the consumer booms (44 to 210 members by tick
  60), grazes its producers out and dies back by about tick 180; selection softened the bust
  and did not stop it. One run per seed; suggestive, not shown.
- 2026-10-31 (M3.5): the boundary scores a candidate by growing a copy 20 ticks forward, which
  rewards matter gained soon; in a world that overgrazes, that can select for greed. How far
  ahead a boundary looks bears on whether a line can learn to stabilize its ecology.
- 2026-10-31 (M3.5): in the stock test ecology a deliberative critter usually has one due
  Choice process a tick, so a policy only matters where processes compete (nudges, moves,
  shared periods); the boundary control needed a world with every Choice process due each
  tick. A boundary commits one candidate per line, so policy variants compete with recipe
  revisions.
- 2026-10-31 (M3.5): cost at the crate's opt-level 1: scoring one option takes about 93 ns;
  varying the policy by a member's draw, re-derived each decision, about 1.8 µs; an A1 world
  of about 170 members ran 90 ticks in 5.00 s with a policy against 4.85 s without (3%).
  Caching each member's variant would remove most of it. Draws split siblings into separate
  rows, a cost to grouped execution not yet measured.
- 2026-10-31: `eponym`'s workspace does not resolve offline: its `genet-taffy` patch asks for
  `=0.14.0` and genet main holds 0.16.0. M3.5's change there (`policy: None` in two
  `Lineage` literals in `eponym-play/src/founding.rs`) is unchecked by a build.
- 2026-10-30: `mesocosm-runtime`'s integration tests ran 56 passed and 36 failed at `76f8f5cc`, with four lib failures, the same with the frame call disabled (`sim-execution` Findings). Many pin behaviour the game has since changed (decision periods, D19). Fixing them is not a work item (Mark, 2026-10-30); the triage's groups 1 to 3 were settled at his word on 2026-10-31 (`sim-execution` D43 to D45).

- 2026-10-28: `mesocosm/crates` holds `mesocosm-genet`, `-phenotype`, `-runtime`, `-views`
  and probes; `mesocosm-core` is gone. `cosmograph::legacy` appears only in design docs, so the
  directing plan's "legacy driving" survey is stale. `mesocosm-runtime/src/runtime/translate.rs`
  lowers `cosmograph_overlay::mesocosm`, so the claim that the overlay crate is "depended on by
  nothing" is stale. No Rust file under `mesocosm/crates`, `eponym/crates` or
  `shared/cosmograph/src` exceeds 600 lines.
- 2026-10-28: habitability for a critter is read natively
  (`shared/cosmograph/src/directing/readings/habitable.rs`, citing 179 and 751; the interim
  `begin` waits for a habitable site). The 2026-10-09 fork on it is closed in code; the
  player-picked start still needs the headed run (M4).
- 2026-10-28: `OnCollapse` has `Stay` and `Elsewhere` (`directing/interim/mod.rs`) and
  `Effect::MovePaced` exists (`rules/effect.rs`), so the move-acts fork has both options
  expressed; the choice is Mark's. `no_candidates` is still the only boundary candidate
  supplier in `directing/interim`.
- 2026-10-28: `directing/interim/diag.rs` is still present (M3.4).
- 2026-10-28: done: wounds feed mood (227) (`directing/wound_tests.rs`). The Q3 items (the
  empty-choice retry 813, pass-start prey 454, seeded movement ties 958) are integrated with
  their tests (`choice_tests.rs`, `pass_start_tests`, `movement_tie_tests.rs`); not open unless
  certification finds otherwise. The 754 clause "or that the world holds within reach" is
  unbuilt. Generated-ecology consumer reproduction belongs to `sim`'s ecology tuning.
- 2026-10-28: `Command::Edit { by: Some(..) }` is handled in `mesocosm-runtime/src/glyphs.rs`
  and `terrain.rs`; the chosen-process binding itself is not confirmed. `perception.rs` and
  `voxel_profile.rs` exist.
- 2026-10-28: `shared/cosmograph/src/journey.rs` and `journey/` exist; their verification state is
  unknown (M4i.3).
- 2026-10-28: in `shared/cosmograph/src/lineage/` the boundary, review, revision, speciation,
  reckoning and tree exist; no plasticity or life-stage cost, no goal generator and no NPC
  speciation were found. `history.rs` stamps events (203).
- 2026-10-28: stale in the archived plans: the epoch plan's `mesocosm-core::{history, species,
  record, places, score}`, `World::end_epoch` and `Intent::Speciate` are deleted, with native
  equivalents in `lineage/`, `history.rs` and `reach.rs`; the overlay plan's "Proposed, not
  opened" labels and §4 absorption tables describe migration inventory that is finished; the
  directing plan's eight-tick epoch note is superseded by A1 consumer reproduction passing in
  `sim`.
- 2026-10-28: the isomere plan's M0 to M6 and the wing phenotype plan's W0 to W6 are other
  namespaces that reuse these labels; this plan's M labels are the overlay plan's only.

## Progress

- **2026-12-28.** Specified memory, readiness, locks and the separate
  edit and review paths (1484–1487). The behavior checks are open.

- **2026-12-28.** Added the trigger contract and checks to M3.6. These
  are design targets; no new behavior has been verified.

- **2026-12-28.** Aligned M3.6 and M4i.1 with the [creature world brief](../../design_docs/2026-12-28_creature_world_brief.md).
  These are design obligations, not new runtime behavior.

- 2026-12-20: Cases 1400–1401 distinguish suggestions, standing priorities
  and learned responses. The transfer test is planned, not a passing result.
- 2026-11-08: M4.7 wired and measured: Mesocosm examination hook, cumulative hybrid and anatomy counters on the probe, and a headed hybrid scenario. The default preset, held detail and lighting are still open.
- 2026-10-28: cut from the Mesocosm overlay plan, the directing and interim M4 plan and the
  epoch boundary plan.
- 2026-10-31: D1 to D3 recorded; M3.5 and M3.6 added, the lineage policy of case 1051.
- 2026-10-31: M3.5 built: the policy, members' draws, the adopting command, boundary candidates
  and a readout, its controls passing; Findings carry the readout and its cost.
