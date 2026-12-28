# How worlds are composed and creatures learn

**Status · 2026-12-28: plan.** Four contracts across the games, not a
report of a running controller. [Findings](#findings) separates the existing
paths from the gaps. The [vision](vision.md) sets the scope: environments,
populations and subjects all act on the same world.

**Read by question.** [What can I compose?](#g-procedural-composition)
[What grows with the body?](#m-developmental-control)
[What changes with experience?](#l-adaptive-policies)
[What survives a change of scale?](#s-behavior-across-scales)

For the player controls: [the priority sheet](#l3-priorities-delegation-and-choice),
[teaching](#l4-what-can-cross-lives) and [overlapping roles](#l5-learning-a-role).

A growth rule can add a branch. That can change where a sense reaches,
which actions can be attempted, and how much coordination the creature
can afford. A successful use can change a connection. Repeated use can
change the body that supports it. The world records *which of those
things happened*. Neither a design, an animation nor a neural score is
evidence that an action succeeded.

## Decisions

- **D1, a common composition language (2026-12-28), refines schema.8 and applies host.2; promoted to case 1505.** Mark: "(Recommended) One composition language with domain-specific operations. Authors and generators can exchange reusable subgraphs; each domain compiles its own native rules." Use the same reusable definitions for authored and generated content. Each domain compiles its own operations.

  Links: area The sim's schema and saves · draws on 1505 · summary Use the same reusable definitions for authored and generated content. Each domain compiles its own operations.

- **D2, local controllers grow with the body (2026-12-28), refines bodies.16 and applies stack.12; promoted to case 1506.** Mark: "(Recommended) Growth produces local controllers and their connections. Gaits are inherited starting patterns; feedback and practice can change coordination. Keep mechanical limits and foot placement in the shared motor." Development supplies controllers and connections. Feedback can change coordination within shared mechanical limits.

  Links: area Bodies and anatomy · draws on 1506 · summary Development supplies controllers and connections. Feedback can change coordination within shared mechanical limits.

- **D3, practice changes the structure of a personal policy (2026-12-28), refines directing.4 and bodies.10; promoted to case 1507.** Mark: "Practice can also create and retire processing units during life, paid for by the body. Keep acquired changes distinct from inheritance." Practice may change weights, connections and processing units at bodily cost. Personal structure is not an inherited edit.

  Links: area Directing and play · draws on 1507 · summary Practice may change weights, connections and processing units at bodily cost. Personal structure is not an inherited edit.

- **D4, different choices at different scales (2026-12-28), refines processes.6 and applies processes.1; promoted to case 1508.** Mark: "3, 1 for inspiration if that works (or broad similarity with differences is ok too!), but three is totally fine!" Option 3 governs: qualify different choice models by ecological outcomes and preserved histories. Option 1, common options and eligibility with grouped choices compared to individuals across seeds, is inspiration. Choice distributions need not match. Option 3 was “Allow different behavior models by scale. Qualify them on ecological outcomes and preserved personal history rather than matching decision distributions.” Option 1 was “Keep the same competing options and eligibility rules. Allow grouped estimates of choices, checked against individual behavior across seeds, with exact accounting.”

  Links: area Processes and rules · draws on 1508 · summary Allow different decision models by scale. Require ecological outcomes and preserved histories rather than matching choice distributions.

- **D5, practice-induced growth varies by lineage (2026-12-28), refines bodies.10; promoted to case 1509.** Mark: "Let each lineage regulate whether, when and how much practice can induce growth, within physical and resource limits." Development controls whether, when and how much tissue practice can induce. Actual growth and upkeep need local resources.

  Links: area Bodies and anatomy · draws on 1509 · summary Development controls whether, when and how much tissue practice can induce. Actual growth and upkeep need local resources.

- **D6, a lock protects against replacement, not injury (2026-12-28), refines bodies.10 and directing.4; promoted to case 1510.** Mark: "(Recommended) Follow the damage. A broken signal path can leave a memory unreachable; destruction of its physical support can erase it, even if locked." Trace support and access separately. Damage can make a memory inaccessible or destroy it despite a lock.

  Links: area Bodies and anatomy · draws on 1510 · summary Trace support and access separately. Damage can make a memory inaccessible or destroy it despite a lock.

- **D7, explicit recall priorities and environmental cues (2026-12-28), refines directing.4; promoted to case 1511.** Mark: "3, until the suggestions are good enough, then perhaps 2, 1 for creatures the player isn't directing? i pictured environmental triggers that you could tie to abilities, which would also work off a prioritization system like a rimworld work tab. but that might be naive! a node based editor would probably work just as well, idk" Option 3: explicit priorities govern recall. Learning can suggest changes. Option 2, learned ranking influenced by standing advice, is a possibility, not an automatic transition. Option 1 is autonomous learned ranking.

  Links: area Directing and play · draws on 1511 · summary Use explicit priorities and environmental triggers for recall. Learning may propose changes.

- **D8, teaching can convey a construction pattern (2026-12-28), refines processes.14 and applies bodies.10; promoted to case 1512.** Mark: "Also let teaching convey a construction pattern within compatible lineages. The receiver must pay to grow it and the pattern stays acquired." A lesson can carry a construction pattern. The recipient pays for its own realization. The result remains acquired.

  Links: area Processes and rules · draws on 1512 · summary A lesson can carry a construction pattern. The recipient pays for its own realization. The result remains acquired.

- **D9, delegate a priority sheet to the creature (2026-12-28), refines directing.4 and mesocosm.2 and applies bodies.1; promoted to case 1513.** Mark: "let me delegate to the creature, so i can always get baseline behavior. that's a mode, and you can base it on a cleared priority sheet so they'll set their own, or off an existing one they'll modify as they go. that's something I always wanted from rimworld: colonists that learn their job (making those titles they have actually useful). here, i could see separate individuals assuming composable ecological roles (or, i guess, like character traits that they assume and release as their internal conditions change w/rt the external conditions?) within their abilities and temperaments, like a bigger than average one might be a grazer / defender, or a fertile one that manages young might be a breeder / brooder that gets food brought to it from others...? idk!" Delegate from a cleared sheet or let the learner change an existing one. Overlapping roles as descriptions of changing contributions are a reading under 1201 and 1421.

  Links: area Directing and play · draws on 1513 · summary Delegate from a cleared sheet or let the learner change an existing one. Overlapping roles as descriptions of changing contributions are a reading under 1201 and 1421.

- **D10, one table and node view for recall (2026-12-28), refines host.2 and applies directing.4; promoted to case 1514.** Mark: "(Recommended) One editable priority table with environmental conditions per ability. Open a row as nodes for compound conditions; edits work both ways." The priority table and the node view edit the same condition, in both directions.

  Links: area Host and network · draws on 1514 · summary The priority table and the node view edit the same condition, in both directions.

- **D11, compatibility for teaching across lineages (2026-12-28), refines processes.14 and ecology.7 and amends case 1053; promoted to case 1515.** Mark: "(Recommended) Allow teaching across lineages when the learner can reproduce the required functions and connections. Teach the pattern, not the teacher’s weights; otherwise imitate the act." Compatible learners can be taught construction patterns across lineages, not the teacher's weights. Otherwise imitate the act. Watching alone still cannot convey an organ.

  Links: area Processes and rules · draws on 1515 · summary Compatible learners can be taught construction patterns across lineages, not the teacher's weights. Otherwise imitate the act. Watching alone still cannot convey an organ.

## Phases

These are four obligations on existing owners, not a build order.
**Reading, not ruled:** the logical records, proposed algorithms and
checks below implement the decisions. Names in tables denote data,
not new public types, file formats, crates or player terminology.

### G. Procedural composition

**G1. The same source for an author and a generator.** A reusable definition
declares what it accepts and produces. A graph can itself be an operation.
A worldset supplies a versioned vocabulary, admissible combinations,
distributions, required facts and limits. A class of entities is a family
of possible constructions satisfying those constraints. One member may be
drawn, another designed exactly. Both must pass the same checks.

| Record | Required content |
| --- | --- |
| Definition | Stable key, version, owning domain, parameter schema, exposed ports, operations, connections, outputs, expansion limits and explicitly stateful sites |
| Operation | Stable key within its definition, versioned domain operation or reference to a specific definition, parameters, locks and local draw keys |
| Port | Direction, value kind, units and frame, multiplicity, optionality, meaning of absence, reading or claim, and when the value is available |
| Connection | Output and input addresses, relation, explicit conversion or delay where applicable; several producers require a declared combining operation |
| Occurrence | Source revision and expansion path, local overrides, actual bindings, owning subject or place and accepted changes. Distinguish two uses of the same definition |
| Compiled result | Native records, dependency revisions and a two-way index from source occurrences to their contributions. A diagnostic names the failed contract, its input and the contributing path |

For instance a growth rule can output attachment sites. A sense can
consume a site and offer a directional reading. A control input can take
that reading; it cannot consume the attachment or an omniscient query
about a hidden target. A water budget in a watershed and a stock in a
settlement can exchange through an explicit transfer with compatible
units and a named payer. Drawing a wire does not authorize a debit.

**G2. What a connection means.** Keep the editable recipe distinct from
the networks it describes. Evaluate same-step value dependencies in
dependency order. Reject a same-step algebraic loop with the actual path
unless a named, bounded domain solver owns the whole operation. Repetition
and branching expand inside a rule with a measurable bound. A ring road,
a closed circulation path or reciprocal kinship is a legal result. A
recurrent connection reads the preceding committed state or a delayed
sample. A physical joint loop is a constraint for the mechanics solver.
Grouping for display or storage never introduces a causal edge.

| Domain | Generate or bind | Execute as |
| --- | --- | --- |
| Entities and classes | Required functions, permissible variations, stage rules, material and attachment requirements | Native templates, body maps, growth grammar, actual parts and transport systems |
| Environments | Terrain, materials, water and climate, sources, sinks, conditions, neighborhood and boundary rules | Cells, active field updates, implicit neighbors, passages and directed routes. Odor reach, fluid exchange and travel can differ over the same ground |
| Processes | Participants, target roles, requirements, intervals, scarce claims, risk, outcomes | Cosmograph queries, commitments, process definitions and ordered settlement, with an explicit resolver where a ruleset leads |
| Effects | Source, gate, cost, affected extent, duration, stacking, expiry and disclosure | Checked transfers and changes, scheduled work and observations. Visible manifestation can differ by observer |
| Structures and collectives | Component recipes, supports, holdings, memberships, roles, obligations and decision rules | Constructed occurrences, accountable stocks and relations; a collective gets a chooser only where it really has joint agency |
| Control and learning | Sensors, processing sites, state, signal paths, outputs and permitted adaptation | Compiled local circuits and policy tables. An organism may coordinate without a deliberative chooser |

Share the source language, type checking, identity, provenance and
inspection. Domain owners choose storage, update rules and cost. A field
need not allocate a node per cell. A transport capacity is not a neural
weight. A neural controller is an explicit architectural commitment for
adaptive control and policy, not a substitute for accounting, spatial
solvers or authored laws. A rule can constrain what a learner can do
without becoming a learned weight. The editor does not run the world.

**G3. Compile, preview, admit.** Resolve dependencies by version, check
port kinds, scope, rights and units, then expand with draws keyed by world
seed, definition and occurrence, rule and purpose. Keep unchanged siblings'
draws stable under reordering and unrelated additions. Fail explicitly on
missing definitions, exhausted bounds or incompatible bindings. Explain
which constraint failed; do not silently substitute a different seed.

Compile to the same native request as a direct command. Preview on a
read-only cut with revisions, costs, unavailable inputs, affected instances
and alternatives. Recheck against the accepted cut before committing.
Shared edits flow only where the subject's rules permit them. A detached
building, a wounded adult and an unborn descendant have different update
rules. A stale or ambiguous correspondence is a conflict, not permission
to re-create the subject. Record the accepted change and its source;
reopening an inhabited world never redraws its rules.

The founding editor, [tabletop layout](2026-12-24_tabletop_application_plan.md#arranging-shells)
and [world viewer](../mesocosm/design_docs/2026-10-28_sim_host_plan.md#h9-the-world-graph-viewer)
use the same correspondence. Pick a result to see what produced it or a
rule to see affected results. Moving a diagram card edits layout only.
Offer ordinary forms and direct tools for the same operations. The author
can inspect a permitted design; a playing seat sees only admitted evidence,
including in error text, previews and counts.

**G4. Bind across domains.** A definition of a habitat can expose
seasonal water level, substrate and usable surfaces. An entity family
can require a medium and express structures that exploit it. A process
can bind an actual consumer, a reachable stock and an available tool or
organ. Its effect transfers only what that binding secured. The changed
stock can alter the next offer, and an observer may notice it later.
These edges carry different things: a design parameter, a world reading,
a reservation, an admitted transfer and a perception. They cannot be
collapsed into one mutable value.

Keep a contribution's asserted or derived status (Schema 1). For a
persistent effect, distinguish the definition from each activation:
source and beneficiary, responsible resolver, actual targets, start,
next due event, remaining obligation and end condition. Require the
domain's rule for combining concurrent applications, loss of a target
and cancellation. Expiry releases the outstanding claim, not a second
copy of what was consumed. A worldset can supply an operation without
promising that every campaign enables it.

**Done when:** round-trip authored, generated and mixed definitions through
editing, native admission and reopen in every domain above. Verify the same
inputs and bindings give the same native result through the editor and a
direct request. Change one shared rule with a local override and a detached
copy; check only eligible uses change. Trace a changed watershed through
habitat, accessible food, movement and downstream stocks. Break a unit,
a delay, a grant, a required reference and an expansion bound independently;
each refusal points to the cause and leaves state and draw history untouched.
A cyclic drainage or circulation result must not fail the recipe cycle check.


### M. Developmental control

**M1. Grow coordination with the parts.** [Phenotype](../mesocosm/design_docs/2026-10-28_wing_phenotype_contract_plan.md)
expresses what actually developed. Cosmograph binds a control rule to
each matching function there. A signal can affect only what it reaches.
Development can yield reflexes, coordination between distant parts,
both, or neither. A chooser can set a direction and effort without a
table of all the joints it will ever have.

| Record | Meaning and lifetime |
| --- | --- |
| Inherited motif | Origin mark, required function and local frame, inputs, processing sites, allowed targets, neighbor selectors, starting couplings and adjustable ranges. Shared recipe, separate occurrences |
| Developed occurrence | Motif origin + persistent growth path (including copy, branch and side) + living bearer. Bind sense, actuator, attachment and signal endpoints on a particular body revision |
| Signal path | Actual route, direction, reach, delay in simulation time, capacity and active gates. A slow chemical path may modulate readiness long before it can correct a missed step |
| Actuator | Working tissue, anchors, direction and range, strength, leverage, shared load group, cost and feedback. Several actuators can act on one joint or one action use several parts |
| Controller state | Per-occurrence activation, oscillator phase if rhythmic, delayed samples, current contact, effort and error. Persist learned adjustments separately (L) |

A repeated segment can couple to its predecessor and successor. A branch
can join its parent and neighboring branches. Symmetry maps directions
and may reverse a phase offset. Radial copies can close a ring. On fusion
resolve which functions actually joined; a common support still has one
capacity. Differentiation or a stage switch can remove a target or change
its job. Partition and injury can break a route while leaving both ends.
Bind by relation and function, never by a fixed slot such as left hind leg.

The development pass must emit correspondence, including retirements,
splits, continuations and new origins. An inherited mark identifies a
design, not which of six copies learned. An array index, optional `situs`,
part ID, bone index or collider handle is insufficient across revisions.
Rebind surviving, compatible occurrences and their personal state. Start
new ones from their own recipe. Drop invalid pending signals and contacts;
report the loss of support to L. A graft brings the functions it can join,
not a claim on the donor's mind. Distinguish actual division of one mind
([case 1411](2026-12-14_cosmograph_simplification_plan.md)) from a broken
limb. Save the correspondence needed to resume without rerolling it.

**Binding to a voxel body.** Keep four correspondences: living part to
attachment frame, frame to mechanical degrees of freedom, controllable
directions to actuators, and placed volume to draw joints. Each binding
carries its source revision and local axes. A hinge can have two opposing
actuators; a rigid plate can follow its parent without either. Branching
and long soft structures may need several bends and distributed contact.
The attachment tree supplies rest frames, not the whole constraint or
signal graph. Cross-links add constraints, not extra parents.

Feed solved transforms to rigid volumes and to the skin relative to
their bind frames. Verify the rest pose reproduces the developed volume
and a loaded contact stays put through skinning. A draw limit is not a
biological limit. Exercise a body beyond a single skin's joint capacity:
report that limitation at the draw boundary, preserve the entire control
graph and compare all transforms across any draw partitions.

**M2. One motor, variable circuits.** [Final shape W4](2026-12-28_final_shape_plan.md#w4-shared-60-hz-motor-circuit-locomotion-terrain-foothold-ik-and-places-grain-minute-foraging)
owns the shared 60 Hz executor. Its gait rows initialize cyclic relations,
not eligibility. A pulse generator can use preferred phase differences
and adjust from observed load and contact. Other actions can be tonic,
triggered or aperiodic. The same binding supports walking, gripping,
climbing, undulation, pushing with a column of tissue, fins and wings.
A form needs a means to exchange force with its surroundings. A fin in
air, an unsupported trunk or a purely passive form cannot get propulsion
by selecting a preset. Involuntary drift remains possible.

| During a foreground step | Authority |
| --- | --- |
| Accept an aim, effort envelope and allowed targets | Autonomous action, permitted drive, table move or other native commitment. Advice is still an ask; replaying a scene does not issue another action |
| Deliver due samples | Local stretch, angle, load, slip, contact, pain, available support and sensed environment through live paths. Missing, late and measured zero are distinct |
| Update simultaneously | Read prior state and arrivals, combine local feedback, received drive and neighbor signals, emit bounded requests, queue delayed output and commit next state together. Storage order must not let a signal cross extra parts |
| Resolve one mechanical step | Combine requests sharing a resource before exertion. Respect joint stops, strength, supply, support, terrain, inertia, friction and collisions. Anchor a planted sole; use W4 two-bone placement on applicable chains. Resolve bends, distributed contact and medium forces by the actual binding, not dummy soles |
| Return feedback | Measure achieved motion, work, failed reach, load, slip, lost support and impact against the request. L can change timing or recruitment from this error. Neither a weight nor a player can raise a physical limit |

For a cyclic unit, for instance, maintain a preferred phase difference
per neighbor. Advance its phase by cadence times elapsed world time,
plus the bounded sum of corrections toward those offsets from arrived
samples, plus a contact correction. Wrap the result to one cycle. Losing
a neighbor removes its contribution, not the other units' phase history.
A mistimed step can therefore change *this* cycle; repeated mistiming can
also change *future* preferred offsets through L. Use actual contact and
slip rather than the position the controller requested. A non-rhythmic
controller need not synthesize a phase.

The host may interpolate skin, voxels and idle motion between steps.
It must not put a drawn sole through a support and report purchase. A
stalled body can spend effort. A broken support invalidates the contact;
reacquire or submit only a legal result. Collision handles in the
[debris adapter](2026-12-28_falling_debris_plan.md) locate the struck body.
They do not decide what its parts can do or where injury is recorded.

**M3. One settlement.** At the simulation boundary submit the attained
geometry and contacts with actor, site, body and terrain revisions.
`Handback` checks reach, support, occupancy and contacts. Keep that path
matter-neutral. Associate effort, actual transfers, injuries and learning
evidence with the same attempt through the responsible native processes.
A refused stale submission confers neither travel nor practice. A valid
attempt that failed to move can still commit costs and teach. When an
impact interrupts a move, count work already admitted once, invalidate
the obsolete remainder and rebind. Record accepted outcomes in sim units
so replay does not depend on the renderer or frame rate.

[Bodies](../mesocosm/design_docs/2026-10-28_bodies_plan.md) BO2 supplies
strength and static load limits, BO7 admissible geometry, BO13–15 binding,
BO17 dynamic loads and coordinated part use. Coarse travel uses the
resulting capabilities, not a hidden run of this loop (S).

**Done when:** trace a single changed rule through developed parts, reachable
signals, actuator requests, actual contacts, accepted costs and revised
capability in all three seats. Exercise asymmetric and odd counts, radial
loops, growing and lost branches, grip under load, slow signals, legless
motion in and out of its medium and a passive body. Change contact timing
without changing the recipe: coordination must respond, and practice must
survive a compatible rebind. Sever a route, permute storage, replay at
different render rates and submit an old revision. Check which signals
arrive, which supports slip, and exactly which costs and changes stick.

### L. Adaptive policies

#### L1. How the policies fit together

A policy is how a subject chooses
among possibilities it can recognize. A local controller is how the
body tries to carry one out. The same ideas of typed signals, stable
origins, bounded state and learning apply to both. They have different
inputs, time scales and evidence of success. A neural score never
establishes that an act is legal. A lineage need not run a second chooser
alongside each member: it supplies the starting policy and receives only
the changes allowed to cross a boundary.

**Reading the control loop** (illustrative data flow):

```text
lineage + branch + birth variation ---> inherited starting policy
development + funded practice --------> working senses, units and effectors

perception + sheet + supported memories -> ready responses
needs + advice + ready responses -------> personal chooser -> aim
aim + local feedback -------------------> developed controllers -> requests
requests + real support and loads ------> shared motor -> attained motion
admitted outcome + what was perceived --> personal credit and practice
```

The return path can change the individual immediately under the learning
rule. It reaches a shared policy only by the channels in [L4](#l4-what-can-cross-lives).

| Owner | Persist | Must not stand in for |
| --- | --- | --- |
| World or campaign | Versioned percept vocabulary, units, processes, physical constraints, cost and learning rules | A subject's knowledge |
| Lineage and subclade | Inherited development and policy motifs, marked units and connections, starting weights, local specializations, cultural contributions and fractional residue with source | The current contents of any one mind |
| Individual | Effective birth basis and accepted revisions, learned adjustments, added and retired units, connections, support allocations, responses, triggers, locks and evidence | An automatic edit to the lineage |
| Decision or ongoing attempt | Perceived alternatives, recurrent context, pending signals, commitments, expected results and outstanding credit by attempt and interval | A new heritable trait or an extra learning example on reload |

#### L2. What a learner can change

Express the applicable inherited
basis, local specialization and member differences by origin, not by
position. Overlay personal additions and retirements on the developed
network. Compile only the reachable and funded paths. Use distinct
addresses for inherited units, repeated occurrences and personal births.
Keep an origin when storage is compacted; a new unit never revives an
old unit's weights, debts or pending rewards by reusing its address.

A processing unit transforms inputs and can have state. A connection
says which value arrives where, with gain and delay. A learned response
names a recognizable condition and an action, possibly using many units.
A single unit can contribute to several responses. Counting hidden units
is not a way of counting memories. A changed gain, new connection,
recruited processor, remembered tactic, newly ready tactic and new piece
of tissue are six different changes.

**Support and growth.** The lineage's development rules specify which
functions can be recruited, what pattern of use can induce growth, at
which stages and places, and how much. A lineage can forbid induced growth
yet allow reorganization of spare capacity. A permissive one still needs
live anchors, a supply route, material and upkeep. These are properties of
the lineage, not a universal practice threshold or a reward that buys
tissue directly.

| Proposed change | Admission and settlement |
| --- | --- |
| Use an existing pathway differently | Check signal and processing budgets. A weight change does not mint capacity |
| Recruit a processor or connection | Reserve a compatible share of uncommitted support, including its operating cost. If insufficient, ask development for the shortfall under the lineage rule |
| Grow support | Compete locally with maintenance, repair and other growth. Debit actual growth through native allocation; activate only on a funded revision. A failed request cannot leave an unfunded unit |
| Retire, prune or resorb | Release only the retiring allocation. A shared dependency still serves its other users. Return matter only for actual resorption. Voluntary eviction must respect locks, including indirect eviction by pruning |

Index support both ways: from a memory or processing unit to its actual
support and access paths, and from each affected part to its dependents.
Track **stored**, **reachable**, **ready** and **applicable** separately.
A pathway cut can leave a stored response inaccessible. Repair can restore
access to what survived. Destroying the necessary physical support can
erase even a locked response. Replacing that tissue creates capacity, not
the lost contents. Check surviving alternative support before declaring
loss. A record of the deed can outlast the knowledge.

With six memories and room for three ready, remove support for two
identified memories, one locked. Trace those particular losses rather
than dropping the lowest-ranked two. Repeat by severing only the access
path: storage, locks and upkeep persist. Reconnect and recover access
without another lesson. Test an induced-growth rule switched off, limited
by stage, short of food, and competing for tissue with repair. Deduct
shared tissue once even if it supports several functions.

#### L3. Priorities, delegation and choice

[Mesocosm M3](../mesocosm/design_docs/2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play)
owns the deliberative path. Assemble feasible combinations of act,
place, target and binding before reducing them to a winning target.
Represent alternatives by what this subject could distinguish; keep
opaque IDs for execution. Distinguish absent, unobserved, remembered
and reported cues. A copied player's omniscient view would train the
wrong animal.

**Recall is not action selection.** A priority sheet (D7, D9–10)
governs competition for readiness. A standing preference about what to
*do* is advice. A lock protects retention. These are separate controls.

| Record | Required information |
| --- | --- |
| Sheet | Owner and addressed scope (lineage, subclade or member), revision, authority to edit, explicit or delegated mode, origin of the active priorities |
| Row | Stable key, known response and ability, cue for recall, conditions for use, priority, author or learner and source revision. Show required senses, target or place, current match and reason for exclusion |
| Delegation | Member, start and basis (cleared or a specific sheet revision), evolving personal changes, evidence and current revision. Two recipients of one sheet can diverge |
| Suggestion | Proposed change, prior version, supporting and contrary observations, situations gained or lost. Distinct from an accepted edit |
| Decision reading | Perceived inputs including unknowns, reachable responses, places available, competing ranks, ready set, applicable actions and declined or blocked alternatives |

In **explicit** mode apply the player's ranking to recall. Learning can
suggest a change; it cannot silently rewrite a row. In **delegated**
mode the member sets and revises priorities from its own needs, sensed
conditions, temperament, practice and consequences. Delegate from a
cleared sheet for baseline behavior, or from an existing one for the
member to adapt. Clearing removes assigned priorities, not memory,
locks, inherited tendencies, acquired ability or experience. Baseline
therefore means *this individual without the imposed ranking*, not an
untrained animal. A camera move, tier change or withdrawal of a local
request is not a change of mode.

Keep the submitted sheet distinct from personal revisions. Show what
was set, what changed and why. Taking direct responsibility for the
sheet again must identify which version the player is editing. Do not
propagate a member's changes to its siblings. Respect the existing scope
and branch rules; present which actual learners an edit can reach (1487).
A creature without assigned guidance can act on its own even if never
given a sheet.

**One editor, two views.** Show abilities against conditions and priority
in the table. Open a row as a graph of typed tests on sensed facts,
known places, recognized targets and their combinations. Keep one
definition and revision for both views (G). A compound expression that
does not fit a cell stays intact, with a readable summary and a path
back to its nodes. Changing a rank must not flatten that expression.
Preview which observed cases would change, including unknowns and false
alarms, within disclosure. A player cannot turn a private host fact into
an environmental trigger by connecting a node.

Recall uses reachable memories and sensed cues to fill at most the
available places, including when candidates outnumber them. Check the
full trigger, including all required place and target conditions, and
feasibility separately at use. Unknown is not a match. A response can
be known and unreachable, ready but inapplicable, or applicable but
declined. Reassess on relevant changes, not on a panel redraw. A priority
cannot invent a response, reserve a body part or force an act.

Let the general chooser weigh doing something else, waiting or pursuing
an existing commitment. A movement policy can rank eligible steps and
staying given a movement opportunity. It supplies neither an all-purpose
chooser nor joint commands. The motor receives an admitted aim, not a stream of
ground truth. Bind the resulting attempt to its actual outcome.

| Evidence | Eligible update | Broken control |
| --- | --- | --- |
| Sensed slip after exertion | Local coupling, timing or recruitment on the paths actually used | A dropped render frame or a planted foot drawn in a preview |
| A paid demonstration | Preference under observed conditions, including an attempted move that was blocked | Counting a blocked attempt as arrival or recording a refused suggestion as compliance |
| A later consequence the actor can connect to a choice | Credit to that alternative, cue and contributing pathways within the world's learning horizon | Paying every candidate for one outcome or learning the hidden cause without evidence |
| Repeated demand on limited capacity | A proposed structural change with its own cost and predicted use | A new hidden unit created implicitly by fitting a table or by opening the inspector |

Keep eligibility for credit separate from whether the outcome is good.
Update a bounded personal difference from the signed outcome and the
inputs active for that choice. Where consequences arrive late, match the
pending attempt, purpose and interval; expire or settle it once. Treat
recognition of a new context and improved actuator timing as separately
measurable. The explanation should identify candidate, perceived cue,
advice, learned influence, physical refusal and subsequent change where
known. Show comparisons with guidance removed without making a second
choice or claiming a weight proves intent.

#### L4. What can cross lives

Keep these routes distinct even if two
numerical results happen to agree.

| Route | What can arrive | What the receiver must supply |
| --- | --- | --- |
| Reproduction | Inherited design from actual parents. At a hybrid cross align inherited units by mark, averaging matches and taking unmatched or unmarked units whole (1302). The separate birth share is one third of each parent's compatible learned change under the existing rule (1058) | Its own development and expression. Apply a delta only to a compatible basis. The birth share does not copy an acquired unit or count as new practice |
| Imitation | A witnessed act and perceived conditions, or compatible adjustments from successful kin through the existing mechanism | Its own senses, means of acting and feedback. Observing an action cannot reveal a hidden circuit |
| Teaching | A deliberate, paid lesson can convey a construction pattern (D8). The result is acquired | A compatible realization with time, working connections, support and upkeep, under the learner's own growth rules |
| Culture | Newly earned eligible changes within the receiving branch, through the world's absorption share, off by default | Its own starting policy and credit account. A lasting habit, a birth and a copied command are not fresh work |
| Lineage review | Options earned by play, including by a nonbreeder. A deliberate accepted edit can make a design heritable (1399, 1487) | Apply shared edits only to unspecialized inherited weights. Preserve local preferences, drift and residue. Do not revise living memory retroactively |

Case 1053's act-only boundary is amended by D11. Across lineages
compare required functions and connections with what the learner can
reproduce, not species names or unit indices. Teach the pattern where
compatible, never the teacher's weights. Otherwise the learner can
imitate the observable act using its own means. Different ancestry need
not prevent pattern teaching; shared ancestry cannot make an injured
or unsuitable body execute it.

A taught pattern identifies the required functions, relative connections,
input and output meanings and support needs. Resolve those requirements
against the learner's own body, not the teacher's part addresses. Record
teacher, recipient, occasion, pattern revision, what was conveyed,
costs and the realized correspondence separately. Paying for a lesson
does not certify a working circuit. A failed binding cannot silently add
an inherited unit, invent a sense or bypass a lineage's growth limit.
Test a successful teaching, an unaffordable one and a pupil missing a
required connection, then breed the successful pupil and inspect the
offspring's actual basis.

[Mordial F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule) owns
paid demonstrations, deterministic refits, earned versus edited records
and movement tests. Extend [B3 and P1](2026-12-13_biological_continuity_plan.md)
to that evidence. Track scope, old basis, source interval, member, fresh
delta and remainder through each acceptance. The direct lineage write
in the present movement path is not the target for branched populations.
Refitting a record for inspection, migration, restoring a snapshot and
watching a replay contribute nothing. An autonomous subject can learn
from real consequences without inventing a player.

#### L5. Learning a role

**Reading, not ruled (D9, 1201, 1421).** Distinguish
a role in a transaction (carrier, recipient), an ecological description
(grazer, defender) and a commitment to particular work (feeding these
young). A title can summarize a real specialization without becoming
a job imposed by the simulation. Several descriptions can apply at once.

For each observed contribution keep subject, opportunity, act, beneficiary
where known, time, conditions, effort and realized result. Read recent
and sustained contributions relative to opportunities. Show what a member
has learned, what it is doing now and what prevents it doing more. A lack
of threats means no recent opportunity to defend, not proof of lost skill.
The causal change is in learned priorities, skills, practice, condition,
social expectations and commitments. Removing the displayed title must
leave future decisions unchanged.

- A large grazer with the means and disposition to defend can learn
  which signals justify interrupting feeding. Its energy reserve,
  injuries, who is present and past outcomes can change that balance.
  Observe grazing and successful defence separately. Size alone earns
  neither description.
- Fertility, actual reproduction and care of young are distinct. Read
  brooding from care, including care by a non-parent. A provider must
  perceive a need or receive a signal, choose to help, secure and carry
  food, reach the recipient and transfer it. Charge effort, losses and
  forgone feeding to the right individuals. Record what reached the
  brooder or young. A title cannot transfer matter, make a stranger
  aware of hunger or manufacture a collective mind.

When young mature, danger passes or local food fails, the same member
can relinquish one activity without forgetting it. Keep actual promises
and interrupted care distinct from a falling preference. At population
scale (S) keep the overlap of contributors, recipients and dependent
young. Count each body once and each actual delivery once.

#### Acceptance for adaptive policies

**Done when:** compare the same individual under explicit ranking,
delegated from blank and delegated from an existing revision. Check
six remembered, three ready and more than three competing cues. Change
a compound condition in each view and verify the other, including after
save, offscreen activity and re-entry. Confirm that suggestions alone
cannot change explicit priority, and that two delegated learners can
diverge without editing their source. Break a provider's route and
verify the effect on actual intake and care; rename a role and verify
unchanged decisions.

Holding inherited structure fixed, show a changed weight,
a rewired connection, a paid addition and a retirement, each separately
observable after reload. Change only a perceived target difference and
recover conditional preference with advice removed. Hide the cue or swap
opaque IDs as controls. Test movement and non-movement choices, delayed
outcomes and a technique shared between driven and autonomous play.
Preserve a new personal circuit across a compatible body revision but not
as a birthright. Compare siblings, split branches, hybrids with reordered
units, disabled culture, a second review without practice and fresh work
afterward. The accounts must identify exactly what changed, for whom,
what it cost, what was transmitted and why.

**Parameters still to specify in world rules:** how measured functions
convert to supported work and memory, learning and retirement criteria,
delay, cost, recency, tie handling and numerical bounds. The illustrative
six remembered and three ready are test inputs, not default capacities.

### S. Behavior across scales

**S1. One account of what happened, different ways of deciding.** A
change in detail changes the work done to predict an outcome. It does
not change who is entitled to an act, make an unavailable resource
available or give a subject information it could not have had.

| Where | Model it may use | What crosses the boundary |
| --- | --- | --- |
| Watched action | M's 60 Hz control inside a commitment | Admitted stand, contacts, effort, injury and measured outcomes; a frame is not a decision |
| Attended site | Individuals on the minute clock, indexed by awake site (W5 target). L and native action competition when due | Actual aims, obligations, outcomes and personal changes. Route over Places with body-derived capability, not limb sweeps |
| Surrounding ring | Hourly exposures, conditional shares, actual commitments and exceptional lives | Counts and joint changes by affected group, particular events where people or claims require them |
| Distant site | Daily opportunities, rates, hazards and flows | The same conserved accounts, durable distinctions and dated events at lower evaluation cost |

A group's chooser may estimate departures after feeding while the
minute chooser ranks a meal against travel. Keep a common description of
requirements, costs, perceptions, options and consequences where useful;
it makes disagreement intelligible. Agreement on how many elect to set
out is not required. A model still needs to represent competition. It
cannot spend the same hungry animal's entire interval eating *and*
travelling or send the landlocked share down a waterway.

**S2. Conditional estimates and exact transactions.** Partition by
place and reachable opportunity, lineage and branch, form, stage,
condition, applicable knowledge, habit and outstanding claims *where
they affect an outcome*. Keep the overlap between them. Equal margins
for hunger and access do not imply the hungry can eat. A sampled
estimate carries its population, occasion, conditioning observations,
model revision and uncertainty. Unknown is different from observed zero.

Use the actual interval's opening cut and already scheduled events.
Allocate finite stocks and time to eligible demand in native settlement
order. Split by realized outcomes before merging. Account for gains,
losses, waste, movement in transit, births, deaths and fractional carries.
Record a changed hazard or opportunity for its next dependent process.
A change to water can alter viable habitat, pressure on a food stock,
movement, exposure to predators, waste and regrowth. Check all of these
against the same material accounts, including transfers across sites.
A plausible mean can still hide a broken chain of causes.

**S3. Change of detail.** At a cut identify the last interval settled,
pending claims, owner of each balance, next due times and in-flight work.
Settle each interval once. Drawing a member out subtracts its count and
accounts from the source; folding in discharges or transfers its claims.
Use the same subject for a named relation, protected history, assignment,
promise, injury, active lesson or particular journey. Keep that detail
outside a merge if the grouped record can't carry it. Preserve established
variation and associations. Reconstruct only genuinely unspecified detail
from the conditioned remainder with stable draws. A regrouped row key is
not a birth or a death.

Keep the personal changes in L, including known losses, the active
priority mode and sheet revisions, and unused learning credit. Reduce anonymous practice only onto the share with a
supported opportunity and outcome. A rate estimate cannot name a witness,
invent a player demonstration, teach the entire lineage or convert a
personal structure into an inherited one. At re-entry bind the actual
surviving body. Resume a continuing commitment from its admitted state;
when no precise contact was simulated, acquire a checked stand rather
than imagining a prior footfall. Store durable distinctions, due work,
correspondence, revisions and credit in the resumable snapshot. They
must survive expiry of the bounded log tail.

#### S4. What to compare

| Comparison | Acceptance |
| --- | --- |
| Same founding, record, decisions about detail and model versions | Exact replay, independent of presentation, worker partition, save point or how elapsed time is delivered |
| Same action resolved at finer grain | Processes 1 still applies. Compare the conditional outcome in sim terms, and reject unlawful handbacks. Keep E10 D64–65's whole-run comparison; the per-body race was retired |
| Same movement evaluator, same options and readings | Mordial F checks destination ranking, seeded sampling error and option-order stability. A different decision to travel is outside this test |
| Different choice models or intervals | Processes 6: conservation, survival across seeds, response to disturbances, draw-out/fold-back invariance and continuity of particular histories. Compare choices to diagnose differences, not as a required distribution match |

**Done when:** compare minute, ring and day outcomes across seeds in
ordinary worlds and under controlled disruptions (loss of predators,
increased grazing pressure, flooding, exhaustion of a local stock and
loss of a route). Name expected effects from the applicable rules before
comparison. Report survival, net flows, timing, affected groups, rare
losses and countervailing causes, not only final totals. Retain the forced
meal/travel contrast alongside the roads-only control. Investigate a broad
disagreement by separating eligibility, competing demand, choice and
resolution. Reject a broken conservation account, impossible move,
missing causal response or rerolled history even if choice shares match.

Exercise both handoff directions mid-journey and mid-learning, at exactly
a due tick, on retry and after the log tail rolls over. Count evaluations
as well as represented members. Replaying the minute chooser for every
unattended life fails the work constraint. Implement and check these
boundaries in [daily settlement](2026-12-24_daily_settlement_plan.md),
[population execution](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md)
and [continuity](2026-12-13_biological_continuity_plan.md).

## Findings

- **2026-12-28 · Composition.** The [founding controls](../mesocosm/crates/mesocosm-genet/src/app/bench/founding/view/anatomy.rs)
  and [growth rules](../shared/cosmograph/src/rules/grammar.rs) work with
  native structures. [The inspection graph](../cosmograph-host/src/endpoint/graph.rs)
  projects geography, ecology, society and polities. [Functional networks](../shared/wing-functions/src/lib.rs)
  already have nodes, operators and supply debits. Preserve those domain
  owners and Cosmograph's [processes](../shared/cosmograph/src/rules/mod.rs),
  [queries](../shared/cosmograph/src/rules/query.rs) and [effects](../shared/cosmograph/src/rules/effect.rs).
  These paths do not yet exchange one reusable typed definition.
- **2026-12-28 · Control.** [Development](../shared/cosmograph/src/development.rs),
  [growth](../shared/cosmograph/src/growth.rs), [nerve reach](../shared/cosmograph/src/systems/nerves.rs),
  [leg geometry](../shared/isometer/crates/isometer-core/src/legs.rs)
  and [handback](../shared/cosmograph/src/spatial/handback.rs) supply
  parts of M. [Grafting](../shared/cosmograph/src/graft/branch.rs) clears
  `situs`. End-pose admission checks revisions, reach and contacts and
  explicitly rejects a matter change. Neither an address nor a legal
  stand proves that a controller grew or did the work.
- **2026-12-28 · Rigging.** [Skeleton construction](../shared/isometer/crates/isometer-render/src/skinned/skeleton.rs)
  already follows mesh placements and ancestor joints. The [skin](../shared/isometer/crates/isometer-render/src/skinned.rs)
  limit is 128 joints; [a vertex](../shared/isometer/crates/isometer-render/src/skinned/mesh.rs)
  has four weight slots. `legs::chains` looks for a terminal foot,
  lower and upper segments with specific proportions and offsets. That
  recognizer can serve its special case but cannot enumerate every
  actuator on an arbitrary form.
- **2026-12-28 · Learning.** [The founding scorer](../shared/cosmograph/src/directing/policy.rs)
  starts with eight hidden units over eight inputs. It is feed-forward.
  [Choice](../shared/cosmograph/src/directing/choice.rs) calls `aim` before
  scoring the process. [Learned](../shared/cosmograph/src/schema/learned.rs)
  holds weight and act deltas, pending and fresh credit, not a developed
  network. [Learning](../shared/cosmograph/src/rules/learning.rs) defaults
  to a third passed at birth and zero cultural absorption. The marks and
  hidden changes in [§6.4](../mesocosm/design_docs/2026-12-02_creature_lineages_foundation_brief.md#64-hidden-units-hybrids-capacity)
  are targets, not fields on those current records.
- **2026-12-28 · Movement.** [W7](2026-12-26_living_world_plan.md#w7-a-lineages-movement-rule)
  enables movement learning for new played starters and Mordial, including
  autonomous lineages, not every campaign. [Roads](../shared/cosmograph/src/directing/movement/roads.rs)
  fall back from member to lineage. [Session fitting](../shared/cosmograph/src/directing/movement/session.rs)
  can absorb into that lineage when drift and absorption permit. Compare
  [scoped policy credit](../shared/cosmograph/src/directing/policy/scoped.rs).
  The [daily compiler](../shared/cosmograph/src/population/dynamics/compile.rs)
  still refuses biological continuity. A separate successful run of each
  is not evidence for both in one world.
- **2026-12-28 · Scale.** In the [existing forced comparison](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--living-tables-and-movement),
  destinations matched with feeding deferred. With meals due each
  background clock kept 12 of 68 home, the minute clock zero. That
  difference is neither a starter migration rate nor evidence that
  twelve particular animals ate. The [test](../shared/cosmograph/src/population/dynamics/tests/rings.rs)
  compares minute to day only with meals deferred. Keep both controls.

## Progress

- **2026-12-28.** Specified the four contracts, reconciled their owning
  plans and preserved the distinction between existing mechanisms and
  proposed integration. This records design work only.
