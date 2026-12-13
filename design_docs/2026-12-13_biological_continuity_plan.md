# Biological continuity across bodies, lineages and regions

**Status:** 2026-12-13, B1–B4 implemented (1338–1342). B5–B6 have
[implementation briefs](#implementation-plan-and-agent-briefs) for
cases 1353–1365. The runtime changes in those briefs are pending.
The campaign orders time. Cosmograph owns the organism, descent, nutrient
flows and learning. A played rhythm is a demonstration evaluated against
that world, not another clock advancing it.

## Decisions

- **D1, an ecological branch travels by descent (2026-12-13), refines ecology.2; promoted to case 1338.** Mark: "1a". "Carry the branch by descent. Local conditions shape expression and select among inherited variants."

  Links: area Ecology · draws on 1338 · summary Regional selection acts on inherited branches. Movement and redrawing a region do not change descent.

- **D2, nutrients have to reach the part (2026-12-13), refines bodies.5; promoted to case 1339.** Mark: "2a". "Move nutrients through connected tissue at limited rates. Shortage weakens the part, then costs tissue; fused pools share directly."

  Links: area Bodies and anatomy · draws on 1339 · summary Bound nutrient transport by the connected body. Fused reserves are local to the pool.

- **D3, practice earns fresh cultural credit (2026-12-13), refines processes.14; promoted to case 1340.** Mark: "3a". "Credit new learning once. Keep the individual’s history; further practice can earn more credit."

  Links: area Processes and rules · draws on 1340 · summary Only fresh learning can move the lineage by culture. Passing a habit at birth does not earn it again.

- **D4, progeny copy when to toggle (2026-12-13), new; promoted to case 1341.** Mark: "4a". "Copy a rhythm plus the conditions for each toggle. Only use senses and traits the offspring possess."

  Links: area Directing and play · draws on 1341 · summary A repeated phrase checks the descendant’s current senses and living functions at each toggle.

- **D5, existing anatomy sets the payment path (2026-12-13), refines bodies.5; promoted to case 1342.** Mark selected: "Keep existing anatomy. Route reserves where stores exist; bodies without stores keep paying from tissue."

  Links: area Bodies and anatomy · draws on 1339, 1342 · summary A body without stores pays directly from tissue. Local routing adds no organs.

- **D6, a branch inherits shared edits except where it specializes (2026-12-13), refines ecology.1; promoted to case 1353.** Mark: "hm. i do like the idea of isolation leading to specialization, like we see in the real world. i'll accept the recommendations." Selected: "Inherit shared edits except where the branch has specialized. Each branch drifts its own parameters; flag incompatible edits rather than discarding adaptations."

  Links: area Ecology · draws on 1353 · summary Specialized parameters stay local. Unchanged parameters follow the shared recipe.

- **D7, instincts and culture diverge with a branch (2026-12-13), refines processes.14; promoted to case 1354.** Mark accepted the recommendations (1353). Selected: "Branch both inherited behavior and culture. Each branch learns from its own members and credits each change once."

  Links: area Processes and rules · draws on 1354 · summary Branch members set their own policy and cultural baseline. A practice change counts once.

- **D8, only the work site sacrifices tissue (2026-12-13), refines bodies.5; promoted to case 1355.** Mark accepted the recommendations (1353). Selected: "Only the work site may sacrifice tissue. Remote stores can supply it, but a depleted site can stall despite a well-fed body."

  Links: area Bodies and anatomy · draws on 1355 · summary Reachable stores can fund growth and repair. Only the part doing the work can pay in tissue.

- **D9, material accumulates where the work happens (2026-12-13), refines bodies.5; promoted to case 1356.** Mark accepted the recommendations (1353). Selected: "Accumulate material at the work site across ticks. Finish only when fully funded; keep the material accounted for if interrupted or severed."

  Links: area Bodies and anatomy · draws on 1356 · summary Upkeep and work share route capacity per tick. Unfinished work holds physical material.

- **D10, isolation can found an ecological branch (2026-12-13), refines ecology.2; promoted to case 1357.** Mark selected: "Let sustained separation across generations create a branch naturally, even before traits diverge. Keep paid specialization as another route."

  Links: area Ecology · draws on 1357 · summary Generations apart can found a branch before traits diverge. Paid specialization remains available.

- **D11, isolation resets on breeding (2026-12-13), refines ecology.2; promoted to case 1358.** Mark selected: "A migrant must leave offspring in the other population. Visits and reopened routes alone don’t reset the count."

  Links: area Ecology · draws on 1358 · summary Only migrant reproduction resets pending separation.

- **D12, branch choices within a lineage turn (2026-12-13), refines ecology.1; promoted to case 1359.** Mark selected: "Give each branch its own stay-or-change comparison inside the lineage turn. Score shared edits across the whole lineage."

  Links: area Ecology · draws on 1359 · summary Local outcomes decide branch changes; the whole lineage judges shared edits.

- **D13, one ordered capacity per tick (2026-12-13), refines bodies.5; promoted to case 1360.** Mark selected: "Use existing process order and one remaining capacity per tick. Within a meal, repair before growth."

  Links: area Bodies and anatomy · draws on 1360 · summary Ordered bills share the remaining route capacity. Meal repairs precede growth.

- **D14, recover material from lost targets (2026-12-13), refines bodies.5; promoted to case 1361.** Mark selected: "Reclaim through reachable stores, spilling excess to the ground. With 6 mg held and 2 mg reachable room, recover 2 and spill 4."

  Links: area Bodies and anatomy · draws on 1361 · summary Permanent target loss returns material to reachable stores, then ground.

- **D15, home breeding sites define populations (2026-12-13), refines ecology.2; promoted to case 1362.** Mark selected: "Group by home breeding site within the same descent. A migrant breeding locally connects the populations; a scattered newborn alone doesn’t."

  Links: area Ecology · draws on 1362 · summary Home breeding sites distinguish populations within a descent. Scatter alone is not exchange.

- **D16, generations on both sides (2026-12-13), refines ecology.2; promoted to case 1363.** Mark selected: "Require a majority of living local descendants on each side to reach the threshold. Default to three generations."

  Links: area Ecology · draws on 1363 · summary Each side needs a strict majority of living local descendants at the world's depth, three by default.

- **D17, a job keeps its price (2026-12-13), refines bodies.13; promoted to case 1364.** Mark selected: "Keep the original quote until completion. Rest can contribute, but still leaves 2 mg and completes at most one cell per tick."

  Links: area Bodies and anatomy · draws on 1364 · summary Rest contributes at the existing quote, preserving its floor and completion limit.

- **D18, shared edits to inherited behavior (2026-12-13), refines processes.14; promoted to case 1365.** Mark selected: "Share deliberate edits only to unspecialized inherited weights. Drifting weights, learned preferences, credit and remainders stay branch-local."

  Links: area Processes and rules · draws on 1365 · summary Only deliberate changes to unspecialized inherited weights cross branch boundaries.

## Phases

### B1. Descent and local selection

Maintain heritable branch identity separately from location, the regional
biomass reading and a named species. A change to where a member lives can
change what it encounters and which variants thrive. It cannot be a birth.
The lineage rounds plan D34 owns paid branches; the field brief §§9–10
owns population aggregation. A fold must retain every difference that can
affect subsequent outcomes. An ordinal used for placement cannot confer
parentage. A mode that samples detail may only sample unresolved detail.

Done when two branches can occupy one site, migrate, reproduce and pass
through grouping and replay without ancestry changing at a region boundary.
Region changes alone must earn zero offspring credit. A named split remains
a separate choice. Check the same member before and after reopening.

### B2. Part nutrition

Apply lineage rounds D52 to the proportional upkeep bill (Bodies 5).
Separate a part's own and fused reserve from supply it can reach over
attachments. Constrain competing demands by the remaining route capacity.
Charge the payer once, including when multiple destinations use one path.
Read functional weakness locally before consuming tissue for the unpaid
share. A severed route cannot supply its far side. Preserve matter through
each debit, including when the last source runs out.

Done when equal totals with different connections give different local
outcomes, fused parts share directly, reopening retains the shortfall,
refeeding restores function, and both execution modes agree. Keep unselected
worlds readable under their recorded rules. Distinguish an empty store
from a body with no store in the same world (1342).

### B3. What an epoch can learn

Keep member learning, the share passed at birth (1058), and the cultural
share admitted to a lineage (1262) separate. Only settled new changes are
eligible. Fading, inheritance, another read and a second review cannot make
an old change fresh. Preserve the individual's response. Commit the result
before forward scoring (1292); retain fractional progress (1301).
See the creature lineages brief §6 for the policy and unit marks.

Done when a repeated boundary with unchanged evidence contributes nothing
again, a later successful act contributes anew, and a rejected candidate or
read-only preview cannot spend the evidence. Compare opposite signs, an
unpractised descendant, disabled culture and replay across the boundary.

### B4. A demonstrated phrase

The November 15 rhythm brief answers 3, 9, 15, 21 and 28 describe the
source. Record the trait key, its cycle and subdivision, the position in
the phrase, the desired on/off state and the observable conditions for
that transition. Re-evaluate against the descendant's own living parts
and sensory readings. Missing evidence is not a zero reading. A repeated
request for an already active trait cannot flip it back off. The receiving
game still owns the costs and acceptance of an act. A phrase cannot grant
an organ, issue an order to another seat or earn cultural credit on its own.

Done when the recorded pattern follows the same phase after save/load,
adapts to changed circumstances, skips unavailable senses and functions,
and handles multiple simultaneous meters without floating point drift.
This is the copying rule. The brief retains the separate game, world
settings, territory conversion, audio and founder export questions.

### B5. A shared recipe with independent branches

Isolation can precede specialization. Two groups with the same traits
can remain apart across generations, acquire separate branches and only
then come under different selection. A paid specialization can also start
a branch (lineage rounds D34). Neither event is a named species split.
Region boundaries are readings of biomass and routes, not family trees.

Keep the source branch, founding event and descent of each new branch.
Scope its current changes by lineage and inherited branch identity.
Resolve a member's development from the shared revision and the branch's
specialized parameters before drawing a newborn, checking a growth target,
reading a switch or scoring a candidate. Address the grammar rule and its
parameter (lineage rounds D57), not the position of the resulting part
after unfolding. An edit to a shared parameter reaches branches that
haven't specialized it. If an edit removes a rule a branch depends on,
show the conflict and preserve its last valid development. This is distinct
from conflicting proposals for the same lineage revision (1205).

Partition members **before** weighting by living count plus offspring.
Use the same population for a branch's inherited policy, fresh practice,
denominator, fractional carry and absorption history. Unassigned members
use the shared template. A branch's gains cannot enter a sibling by way
of an all-lineage average. A parent still hands on its personal share;
actual teaching and imitation remain separate acts (Processes 14).

Done when equal starting populations can branch through sustained separation
without a pre-existing trait difference. A region redraw, a journey and a
long pause without generations cannot by themselves cause a split. Check
that opposite changes survive instead of averaging away and that a shared
edit reaches both branches except at a specialized parameter. Refuse a
broken override without erasing it. With equal populations, +12 of fresh
practice per member on one side and zero on the other at one-third
absorption produces +4 and 0, never +2 on both. Check a second review,
migration, a birth, folding, speciation and save/replay for duplicate credit.

Within one descent, compare home breeding sites. Only a migrant leaving
offspring in the other population resets pending isolation (1358, 1362).
A majority of living local descendants on **each** side must reach the
world's generation threshold, three by default (1363). Within the existing
lineage turn, branches each compare changing against staying; shared edits
are scored for the whole lineage (1359). A deliberate shared behavior edit
reaches only unspecialized inherited weights (1365).

### B6. Material for growth and repair

| Work | Living part that receives material and may sacrifice tissue | Existing price |
| --- | --- | --- |
| Construct a missing part | Its attachment parent | Expressed cells at cell mass, weighted by kingdom |
| Repair a known lost cell | The wounded part | One cell mass |
| Revive a severed part | Its living attachment parent until revival | The recorded cell being restored, at its cell price |

Rest still repairs at most one cell per tick, for a quarter of its price
or an eighth in a healing lineage, rounded up to at least 1 mg. It must
leave 2 mg. A tombstone keeps its identity and needs its original space;
a lost allocation that was never recorded cannot be guessed.

Charge local and fused reserves, then reachable stores through the remaining
route capacity. A fused reserve does not fuse the parts' tissue. Only the
work site may contribute tissue after stores. A body without stores uses
that site's tissue directly (1342). Keep the construction fee distinct
from the matter that subsequently fills the part.

Account for work by body, living site, target and quoted price. Identify
a missing part by its developmental location and revision, a lost cell by
part and cell identity. Amount already delivered is held matter, not
spendable reserve or completed tissue. Debit each source once; share one
remaining transport budget per body and tick across upkeep and all work.
Validate the target again before completing it. Settle the price once and
only then attach the part or restore the cell. Interrupted work, death and
severing must leave the material somewhere in the world's accounts.

Done when a 6 mg job supplied only across a 2 mg/tick route holds 2 then
4 mg and completes on the third tick. If upkeep used 1 mg of that route
on tick one, it takes at least four ticks. Check two competing jobs, a
remote full store behind a cut, a depleted site beside healthy tissue,
a body without stores, rest at its floor and revival with a blocked seat.
Replay mid-payment in both execution modes. Count held material in total
matter, never twice, including after interruption or severing.

Use process order and one remaining capacity per tick. A meal repairs
before growing (1360). Keep the original price through completion, even
when rest contributes (1364). An interrupted job retains its material;
on permanent target loss, recover through reachable stores and spill
excess to the ground (1361).

## Implementation plan and agent briefs

**2026-12-13, proposed implementation for B5 and B6.** The decisions
above govern behavior. The names below are proposed interfaces, not
additional rulings or claims that the code exists. Paths are relative
to `shared/cosmograph/src/` unless prefixed by a repository directory.
Read B5 and B6 with these briefs. Keep B1–B4 working throughout.

### Dispatch and ownership

The integrating agent owns shared edits. Dispatch at most three jobs at
once, including background builds; a returned lane frees its slot. The three
agent columns identify file ownership within one simulation.

| Checkpoint | Descent and anatomy | Behavior and review | Body payments |
| --- | --- | --- | --- |
| Independent now | A1: provenance and separation evidence | P1: scoped policy reducer on existing branches | W1: measure actual transport and carry unused room across calls |
| Once the shared types compile | A2: inherited development, A3: founding | P2: scoped decisions and admission | W2: work ledger and payment |
| Once the owners agree on effective development and target identity | A4: birth and specialization lifecycle | P3: boundary, editor and continuation | W3: completion, interruption and transfer |
| Joint verification | Same descendants and effective recipes | Same adopted policies and offers | Same matter, work and route use |

Hand off a contract as soon as its checks pass. W1 needs no lineage
code. P1 can use founders from `Genesis::found_branch` before A3 exists.
W2 needs A2's target descriptor, not a completed split. Finish all three
through the joint checks below.

- **Dispatch A1, P1 and W1** on the existing interfaces. Return pure
  evidence transitions, scoped reductions and junction usage respectively.
  The integrator can prepare shared types in parallel, queuing the build
  when a slot frees up.
- **Publish the adapters.** A2 and P2 use the same scoped membership
  iterator. W2 can implement the ledger against the target type while A2
  supplies its resolver. Land A3 after A1, A2 and P1 can produce one
  validated starting state. Connect A4 and P3 to that state.
- **Integrate W3** with W2 and A4 for target changes, fragment transfer
  and resorption. P3 consumes W3's accounting in the final score check.
  Test all three together before claiming B5 or B6 complete.

**Common brief for each agent.** Read the cited cases and the source at
the checkout head. Own only the named files and adjacent focused tests.
Use the parent for shared-file changes. Return the callable interface,
what changed, checks and a failing or rejected control, and the next
consumer. Preserve dependency selections. Pause the affected operation
at an unanswered design fork and report its alternatives together. Keep
a maximum of three tasks including builds; coordinate Cargo with the
integrator. Visible changes include a capture of the actual screen.

### Shared integration contract

The integrator publishes these types and adapters before the second row.
Let lane owners implement their algorithms in separate modules behind
these contracts. The integrator alone edits `schema.rs`, `simulation.rs`,
`simulation/{preimage,witness}.rs`, `history.rs`, `history/{command,dispatch}.rs`,
`journal.rs`, `band.rs`, `population.rs`, `execute.rs`, `stage/mod.rs`,
`stage/staged/{births,parties}.rs`, `meaning/mod.rs`, `probe/aggregate/doing.rs`
and shared module declarations. Keep the independent implementations
out of these files. Split at the existing responsibilities before a file
would exceed 600 lines. At the planning cut `schema.rs` already has 578.

| Contract | Producer → consumer | Invariant |
| --- | --- | --- |
| `Scope { lineage, branch: Option<Branch> }` | A1 → all lineage readers | Branch uses the inherited origin and key. Absent means unassigned members **only**. A separate whole-lineage query serves shared edits and scheduling. |
| `EffectiveDevelopment { scope, source, overrides, stage, digest }` | A2 → birth, switching, growth, W2 | The digest identifies the resolved grammar, active switches and recipe; it cannot be just the lineage revision. |
| `BoundaryInput { tick, since, scope, source, members }` | Integrator → A2, P1, P2 | Immutable grouped counts, parent credit and evidence from one source. Never rebuild the denominator from residents. |
| `WorkState { jobs, routes, last_rest }` | W1–W2 → both runners | Per member. Transfer across group lift and save; never copied into a new child. Debits and route use publish together or neither does. |

Encode sorted records, not composite object keys in JSON. Use canonical
order for reductions, hashes and replay. Include all consequential fields
in exact grouping, member traces, state witnesses, rollback and both
execution modes. Preserve historical bytes and behavior when the rules
are absent. `history.rs` currently replays save versions 3–6 from genesis
and commands. An omitted empty field alone cannot protect an old replay
whose **rules** would change. Give changed semantics a versioned admission
path, retain the recorded old path and refuse ambiguous data. Exercise
old saves with branches, learning and local reserves already enabled.

For each lineage, validate all affected scopes against one accepted
pre-boundary state. Publish changes with source identity and a deterministic
result, then allow scoring. Use explicit scoped commands or an atomic
boundary entry with equivalent checks. Preflight command capacity and
all revisions before consuming any practice or payment. A failed last
operation must roll back the first. Keep a session fork, an ecological
branch and `Command::Speciate` distinct in history.

### Plan A. Descent and effective development

**A1 · Evidence.** Cases 1338 and 1357: "Carry the branch by descent."
"Let sustained separation across generations create a branch naturally,
even before traits diverge." Own `lineage/branch.rs`, its submodules
and `lineage/offspring.rs`. Key a population by current descent scope and home
breeding site (1362). Keep home separate from current residence, journey and
newborn scatter. Track a separation window per pair, the source of a
migrant that breeds, and depth from verified parentage within that window.
Reset the affected pair only on the migrant's accepted local offspring
(1358). A visit, settlement alone, an unused route or a scattered newborn
is insufficient. Preserve histories for other pairs. Pending evidence
is distinct from inherited branch identity.
A moved member retains ancestry. Keep dormant and travelling members
identifiable without counting them as new recruits.

The integrator supplies accepted biological birth facts from stage commit,
including the parent when counted births suppress `sim:child`. Audit
`stage/ecology.rs`, fragment births and `probe/aggregate/doing/journey.rs`
separately. A project output, a dead fragment or a refused birth is not a
new generation. Tick counts and a proportional share of old offspring are
not parentage. Separate groups before folding when their evidence differs.

At the boundary count living local descendants, weighted by actual
member count, not drift weights. For each side of the same window require
a nonempty denominator and `qualified > descendants / 2` with integer
division. Qualified means at least the world's generation depth, three
by default (1363). Grouping must preserve the depth distribution; a mean
or a maximum is insufficient. Track window identity so resetting one
pair cannot reuse pre-exchange generations. Process only observed home
groups and preserve evidence in transit.

**Return:** one source produces the same evidence in individual and grouped
execution. Ten siblings add one depth, a grandchild adds another. A long
wait, a failed birth and a regional split add none. Reopen a partially
observed separation and reproduce its next update. With ten local
descendants each, 6/10 and 5/10 at depth three must wait; 6/10 on both
sides qualifies. Change the world threshold and repeat. A migrant breeding
just before qualification must reset that pair; scattering the same
number of newborns without migrant breeding must not.

**A2 · Shared edits and drift.** Case 1353: "Each branch drifts its own
parameters; flag incompatible edits rather than discarding adaptations."
Own `lineage/{grammar,revise,program}.rs`, `rules/grammar.rs`,
`validation/recipe.rs` and a new development reducer below `lineage/drift/`.
P1 owns the policy reducer; the integrator owns their common `lineage/drift.rs`.

- Preserve rule identity through insertion, nesting and editing. Give each
  override a source revision, stable rule or recipe address, typed field
  and bounded value. An ordinal in an unfolded body cannot serve as that
  address. Preserve direct recipes as well as grammar-backed ones.
- Record heritable parameter draws at their source. Under lineage rounds
  D57, reduce those values by scope and reproductive weight, **before**
  unfolding. A measured segment count cannot recover an arm count or
  spacing. Audit every `Rule` variant: repeat length; branch interval,
  depth and taper; differentiation position; radial arms; allocation
  limits; and bounded values nested in switches. Distinguish numeric
  parameters from structural references, partner occupancy, deposit
  accounts, fuse membership and linked partition geometry. Preserve
  unsupported fields unchanged and report missing variation sources.
  Never average enum tags or infer missing historical draws. Preserve linked allocations and validate the combined result.
- Reapply specializations to each proposed shared revision. Reuse
  `regrown`, lexicon and recipe validation. Preserve a specialized value
  even when a shared edit happens to equal it. On a deleted or incompatible
  address, report the affected branch and field; keep its valid revision.
  Record accepted source and overrides in the program history.

**Return:** inserted and reordered rules keep their intended targets;
opposite shifts survive, unaffected fields follow shared edits, and an
invalid socket, partition or removed rule cannot silently reset a branch.
Check that the source birth draw, the unfolded recipe and the program
readback agree after replay.

**A3 · Founding.** Case 1357 and lineage rounds D34: "Keep paid specialization as
another route." Own the founding reducer under `lineage/branch/` and
`lineage/draft.rs`. Make eligible natural groups and paid founder selections
produce a common proposal: parent scope, source revision, member selection,
cause, evidence or authorized cost, effective starting development and
policy. Derive unique branch keys from accepted events. Validate membership
and scope before one atomic publication. Simultaneous children must see
the same parent, even if one has already been enumerated.

Keep the editor quote separate from the physical construction bill.
`draft::cost` prices extra weighted adult mass and `budget` quotes a share
of holdings. Neither debits a persistent shared balance. Coordinate with
[lineage rounds LR9](../mesocosm/design_docs/2026-11-09_lineage_rounds_plan.md#lr9-shared-lineages-and-adopt-or-branch)
for spending authority. The integrator owns the cross-cutting debit;
A3 supplies the quote and P3 the authorized choice. Bind the payer,
scope, proposal digest, balance revision and cost to the founding
transaction. Exercise two simultaneous purchases against the same balance:
the second cannot spend funds already used by the first. Never present
a preview, a free rename or a budget check as payment.

**Return:** existing branches can specialize without waiting for a natural
split. A qualifying separation can split identical forms. A paid change
charges once; duplicate, stale and over-budget choices leave all
balances and members intact. Reconnection does not rewrite descent.

**A4 · Readers and lifecycle.** Own `inherit.rs`, `inherit/cache.rs`,
`meaning/births.rs`, `switching.rs` and `lineage/speciate.rs`. Resolve
development for the actual member through both `Parties` adapters, the
cached and uncached birth paths, growth and staged switches. The birth
cache already checks full development equality: test alternating siblings
against the uncached path before changing its key. Explicit speciation
takes the founder's effective development and policy into its own line.
Never clone the sibling registry or duplicate an unspent practice batch.

**Return:** siblings with the same soma and different effective recipes
produce the right children under both cache paths. Switching, migration,
speciation, folding and a subsequent birth preserve identity. Existing
adults do not instantly remodel on adoption. W2 can distinguish a changed
growth target even with an unchanged body revision.

### Plan P. Behavior and adaptation review

**P1 · Reduction.** Case 1354: "Each branch learns from its own members
and credits each change once." Own `lineage/drift/pool.rs` and
`directing/{policy,learn,choice}.rs`. Feed a common scoped weights iterator
to the policy and development reducers. Start founder branches from the
resolved policy after founding settings are applied. Resolve policy for
the actor when expressing drives, adding act bonuses, choosing, counting
and showing decisions. Keep own practice, seeded expression and the share
handed down at birth distinct. Never read a later unassigned drift as if
it were a branch's own result.

Distinguish deliberate shared policy edits from local adoption (1365).
Keep an authored source and an explicit set of specialized inherited
weights. Propagate an authored change only to untouched weights. Drift,
acquired act preferences, earned shifts, residue and absorption history
remain local. Test two branches with equal numeric weights but different
specialization histories; equality is not permission to overwrite.

Bind fresh credit to scope, prior baseline, boundary interval, share, member
identities, weights and signed changes. Keep fractional residue, batch
identity and count per scope, including a net-zero batch. Validate both
new and unchanged receipts against their source. Consume only admitted
members' practice; never charge a trial. A previously accepted batch
must not become fresh after splitting, even when two branches start with
identical policies.

**Return:** +4/0 in B5, including act preferences as well as drives.
Test opposite signs, zero share, fading, inherited weights, repeated review,
saturation, equal branch names with different origins, an extinct group,
a tampered residue and a valid sibling receipt submitted to the wrong scope.

**P2 · Selection.** Own `lineage/{boundary,review}.rs`,
`lineage/boundary/source.rs` and `directing/interim/borrowed.rs`. Preserve
lineage complexity order. Route autonomous and played adaptation through
the same post-drift state (1292). Keep today's distinction between
autonomous candidate suppression under drift and player policy offers.
Filter members by scope **before** ranking, deduplication or a candidate
limit. Within one lineage turn, compare each branch against its own stay
option. Evaluate shared edits against the whole lineage (1359). Carry
scope through the baseline, proposed edit, score and accepted choice.
A branch cannot lose its choice merely because a sibling has more mass.
Validate overlapping proposals against their common source before
publication; surface incompatible edits rather than relying on loop order.

Keep unassigned and all-member measurements distinct. An empty scope
cannot stand in for the shared baseline. Verify the all-unbranched
case still has one ordinary lineage turn.

A `ScoringSource` is reusable only for the same history. Score independent
copies, include the scope in trial identity and refuse a stale offer after
a birth, split, revision or competing acceptance changes the source.
Keep the existing matter-then-member comparison and count pooled member
matter once. W2 must expose a physical total separately from spendable
balances so moving matter into a job cannot manufacture a scoring loss.

**Return:** a branch-local rescue and a conflicting whole-lineage outcome
are distinguishable. Reverse candidate enumeration and compare like-for-like
scores. Previews leave the live witness unchanged. A stale final command
cannot partially commit a boundary. Verify both the played and unplayed
entry points, including rounds where the player lacks a body.

**P3 · Host and editor.** Own `mesocosm/crates/mesocosm-runtime/src/`
review and `continuation/{admission,read,restore,scoring}.rs`, plus
`mesocosm/crates/mesocosm-genet/src/review.rs` and affected host consumers.
Use A3's admission, not a host-side state edit. Show the affected branch
or shared lineage, inherited versus specialized values, conflicts,
comparison baseline, price and resulting balance. Restoring a pending
choice must verify scope, authority, revision and commands; matching a
display name or list position alone is insufficient. Keep the world rule
`--culture N/D` independent of branch assignment.

**Return:** two identical labels with different scopes cannot be exchanged.
Reopen before and after a paid choice. Confirm that a refused choice
preserves the draft, personal practice and balance. Check the real review
screen and update the user guide where controls change.

### Plan W. Construction and repair

**W1 · One transport budget.** Case 1356: "Accumulate material at the work
site across ticks." Own `shared/wing-functions/src/carriage.rs`,
`systems/carry.rs` and `pooling/rent.rs`. Extend the existing traversal
to report actual constrained junction use alongside supplied and delivered
amounts. Endpoints alone cannot identify a shared trunk. Map internal edges
back to body part IDs. Track consumed capacity by member, tick and stable
part; rebuilding a network or lifting a member must not reset it. Pass only
the remaining capacity to subsequent nutrient requests. Preserve physical
refeeding when functional output is zero.

The integrator wires the staged and aggregate operations. Read-only
queries compute plans. Only successful publication consumes route room.
Carry the same usage through multiple actions on the same tick and
across a save; start a fresh allowance on the next tick. Preserve local
and fused direct reserve use. Follow the existing due tick, priority,
turn and identity order in `schedule/mod.rs` (1360), including repair
before growth in a meal. Do not give every process a new budget or
globally reorder direct commands. If two queued 6 mg jobs remain eligible
on a shared 2 mg/tick path with no other source, the first finishes on
tick 3 and the second on tick 6. Reject stale staged writes or recalculate
against the live remaining budget before they can overdraw it.

**Return:** two destinations using one trunk cannot each obtain its full
capacity, even across separate bills. A refused stage and a preview leave
the next transfer unchanged. A cut, a fused pool, a collapsed function
and refeeding all retain the B2 controls.

**W2 · Payment and completion.** Case 1355: "Only the work site may
sacrifice tissue." Own `meaning/{grow,heal,carriage}.rs`, `growth.rs`,
`harm/{healing,rest}.rs`, `validation/body.rs` and a work ledger module.
Key a job by living site and target: effective development plus intended
situs for construction, or part, cell and recorded loss for repair.
Record price, payment mode, settlement account and amounts held by source.
Reject duplicate targets, invalid losses, negative room and overpayment.

On an eligible work act locate the existing job before checking initial
fullness: a tissue payment itself opens room. Validate the host, switches,
target and seat. Calculate outstanding price, route only that amount, then
take only eligible local tissue. Move actual contributions into held
matter. Keep the B6 rest floor and enforce the completion limit per tick,
not per call. Recheck and settle the fee once before attachment or recorded
restoration in the same transaction. Keep hand-fill a separate conversion.
Update healing and room readings for the net outstanding work. A trait
alone does not schedule a work act. Keep unrelated basal extension separate.

**Return:** reproduce both B6 funding sequences and the existing cell
and limb price tests. A partly funded job grants no organ or restored
function. Exercise a storeless body beside a hungry stored body, a healthy
neighbor unable to donate tissue, blocked revival, changed switches with
the same lineage revision, and competing rest and feeding requests for
the same loss. Show one target and one payment history.
A 12 mg quote with 6 mg held still needs 6 mg even if rest would quote
2 mg for a fresh job (1364). Rest can advance it with at most one
completion per tick and must leave 2 mg. Also switch in the other
direction: never reprice a job begun at rest.

**W3 · Conservation and transfer.** Case 1356: "Keep the material
accounted for if interrupted or severed." Own `flows.rs`, `schedule/frame.rs`,
`harm/fragments.rs`, `harm.rs`, `meaning/effects.rs`, `graft/branch.rs`
and the crowd accounting in `probe/crowd/`. A4 owns the resorption call
in `switching.rs`; the integrator owns shared stage and birth hooks.

- Count held matter once per member in simulation totals, stage checks,
  body load, animal standing and independent crowd totals. Keep it out
  of spendable books. Record source → work and work → settlement as
  separate flow legs, with actual part debits on the first leg.
- Check staged jobs and tick use in `fits` and frame reconciliation, not
  only account balances. Preserve custody checks, runner multiplicity,
  exact grouping, journaling and rollback. Never attach a second copy of
  work or its funds to a newborn.
- On severing, follow the material with its physical owner using the
  fragment's ID remap. Empty tombstones hold none. Distinguish interrupted
  work from an impossible target. Reconcile live fragments, dead hunks,
  resorption, grafts, eaten parts, death in transit and subsequent decay.
  On permanent target loss reclaim through reachable stores within
  remaining capacity and spill excess to ground (1361): 6 mg held with
  2 mg reachable room yields 2 recovered and 4 spilled. Resolve the
  physical owner before cancellation. A blocked seat is temporary.
  Account for every release even where the actor has no resident site;
  return ambiguous off-site ownership for a ruling rather than guessing
  a destination.

**Return:** compare independent crowd totals and native grouped and
individual runs on the same actions. Stop mid-payment, reopen and complete.
Break the ID remap, duplicate a child ledger and submit two staged writes
against one remaining allowance; each must be caught by a test that
compares source, work, destination and total matter, not just the final sum.

### Integration checks and dispatch stops

The integrator owns command/history changes, branch-specific founding
settings, the shared tick and accounting fields, and final integration.
For the world setting, wire the generator and validation in `generate.rs`
and `rules/` to Mesocosm's `world_rules.rs`, host config and saved setup.
Check authored worlds, pure tissue-only worlds and generated mixed worlds.
The current local-reserve validator needs a reserve-backed upkeep process.
Do not manufacture a store or require the routing flag to represent a
local tissue payment.
Use the same authoritative session for the following checks.

1. **Branch × work.** Start a job, save, migrate, then change a shared
   rule while one branch overrides it. An unaffected target retains its
   quote. An impossible target recovers exactly once. A newly occupied
   seat waits. Reopen before and after the edit: source balances, held
   material, identity, booking time, next target and branch policy agree.
2. **Branch × review.** With identical starting forms and equal scores,
   break isolation by an accepted migrant birth on only one pair.
   Simulate the same birth on a trial copy: the live window must not
   reset. A rejected or repeated proposal changes neither ancestry nor
   earnings. Contrast a shared behavior edit with independent local drift.
3. **Payment × scheduling.** Exercise repeated same-tick acts against
   one trunk, including a failed stage followed by a valid one. Compare
   every flow leg in both modes and the independent crowd implementation.
   Save at the bottleneck and replay after folding. A newborn never gets
   a parent's jobs; a live fragment keeps its mapped physical material.
4. **Compatibility.** Retain unselected-world hash controls and explicitly
   test old selected-world saves. Exercise the Mesocosm resume path and
   Eponym provenance reader against both old and new state. Verify that
   the host cannot submit a different branch under the same label.

Run from the repo root with the checkout's stable Cargo target. These
are commands for the implementing agents, not claims of new passing tests:

```powershell
cargo test --manifest-path shared/cosmograph/Cargo.toml --lib -- lineage:: inherit_tests:: directing::learning_tests:: directing::policy_tests:: pooling:: band:: journey:: systems::
cargo test --manifest-path shared/cosmograph/Cargo.toml --test growth --test harm --test births --test grammar --test bodied
cargo test --manifest-path shared/wing-functions/Cargo.toml
cargo test --manifest-path mesocosm/Cargo.toml -p mesocosm-runtime --lib
cargo check --manifest-path mesocosm/Cargo.toml -p mesocosm-genet --all-targets
cargo check --manifest-path eponym/Cargo.toml -p eponym-play --all-targets
cargo check --workspace --all-features --all-targets
prek run --all-files
```

Check the names actually selected, including each new negative control.
Report unrelated baseline failures separately. At integration require
the relevant suites, verified held pins or ruled changes and, for visible
changes, the host capture. Keep evidence outside the public tree.

**Return for a ruling, without blocking independent work:** the shared
budget contract for paid specialization if LR9 has not supplied it;
a conflict between simultaneously qualifying groups whose histories are
not mutually separable; an unresolved physical destination off site.
Do not turn a world setting into a hardcoded implementation default.
The isolation depth defaults to three generations.

## Findings

2026-12-13. A region is recomputed from sites. The drift reducer weighs
living cohorts plus offspring. A positive change in local biomass is not
evidence of a birth. Likewise, a proportional split of a cohort count
cannot identify an individual parent. The scheduler already separates
body-relative process periods and lineage decision intervals. Neither
is a recording of when a player turned a trait on or off.

2026-12-13. In `shared/cosmograph/src/`, `lineage/branch.rs` reads variants
by descent, but `lineage/drift.rs` and `lineage/drift/pool.rs` both start
from one lineage. The recorded offspring totals in `lineage/offspring.rs`
count births by tick, not generations of descent. `meaning/births.rs` and
`meaning/grow.rs` request development by lineage. The landing calculation
in `meaning/carriage.rs` knows the attachment and `harm/healing.rs` knows
the living repair host. Yet `meaning/grow.rs` and `meaning/heal.rs` total
whole-body funds and call ordinary spend. `pooling/rent.rs` bounds routes
within one bill; that does not yet bound all bills in a tick.

2026-12-13, implementation planning at `409c728d`. The subclade test in
`inherit_tests.rs` calls `Command::Speciate`; it does not exercise two
branches in one lineage. `inherit/cache.rs` already compares development
as well as revision. `lineage/grammar.rs` can offer rule changes, but
`lineage/drift.rs` restores tagmata for complex grammars rather than
learning their parameters. `lineage/boundary.rs` chooses one winner per
lineage today. The branch reducer and comparison scopes are separate work.

`shared/wing-functions/src/carriage.rs` reports supplies and deliveries
per operation. It does not report the junctions for a later operation to
charge. `stage/mod.rs` checks competing matter changes, not job or route
claims. `probe/found/body/physiology.rs` already orders healing before
growth in a meal. `tests/bodied/healing.rs` in the Cosmograph workspace
checks that adding a trait alone does not install a work process.

## Progress

2026-12-13. Recorded the four answers against the existing plans.

- **B1.** Assign a born founder with `Genesis::found_branch`. Inspect
  `Entity::branch` or `lineage::branch::selection` for the distribution of
  expressed variants, living counts, offspring and current residents.
  Branches preserve existing variation through grouping. This does not
  issue a paid branch edit or automatically turn population clusters into
  species. A lineage still owns the common developmental template.
- **B2.** `Founding::local_reserve = Some(per_cell)` selects finite carriage
  for bodied WorldTime worlds with reserve-backed plant upkeep. Authored
  worlds set `Rules::local_reserve` and `Carriage`. A paired reserve/tissue
  spend draws local stock, then fused stock, then shared routes. Upkeep
  records the unmet share on each part. Transport for refeeding remains
  possible when the part's functional output has fallen to zero.
  A1, tissue-only bodies, construction and repair retain their existing
  accounting. B6 specifies the change to growth and repair.
- **B3.** In Mesocosm, `--culture N/D` enables learning and drift and
  selects `Learning::absorb`. The ordinary learning flag leaves the new
  share off. The policy carries signed fractions in units of 2^-32 and a
  receipt for the current practice batch. A successful policy adoption
  consumes the batch. The personal weights and the birth share remain.
- **B4.** `directing::rhythm::Phrase::record` validates a demonstrated
  toggle against a living body. Copy the serialized phrase and call
  `requests` with the receiving body, absolute pulse and accepted active
  functions. The result is a list of desired changes. Nothing here
  advances a world or admits the acts on the game's behalf.

2026-12-13. D6–D10 settle branch inheritance, local behavior and culture,
the payer, work across ticks and natural branching. B5 and B6 specify
the missing simulator behavior separately from the landed contracts.

2026-12-13. D11–D18 settle exchange, scoring, process order, cancellation,
population identity, generation threshold, price continuity and deliberate
behavior edits. Plans A, P and W divide implementation and ownership.
The dependency audit is complete; these plans have not landed in Rust.
