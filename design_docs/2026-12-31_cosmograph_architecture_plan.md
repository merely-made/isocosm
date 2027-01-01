# Cosmograph as a story generator

**Status · 2026-12-31: architecture plan.** Reading, not ruled. The
[vision](vision.md) sets the aim. The [doctrine](doctrine.md) and cited
decisions govern. [Findings](#findings) says what runs today. The contracts
below are proposals for joining those systems, not new cases or a report
of implementation.

**Cosmograph generates circumstances by changing what inhabitants can do
next.** The games let people notice, inhabit and alter different parts of
that history. A population may keep a place habitable for centuries. The
work can pass between species, become a custom, or cease while the place
still looks healthy. Each is a history worth following. None requires
anyone to have asked for a story.

[**RimWorld**](https://rimworldgame.com/) puts a storyteller in charge of supplying
incidents. Separate three jobs here. **Producing events** belongs to the
world's processes, including the world's own agency where its rules give
it one ([World 4](doctrine.md#world-4-the-world-is-a-generative-entity)).
**Attention** selects what matters to someone now. **Explanation** works
back from the evidence available to that observer. The GM, a creature, a
spell or a world with goals can deliberately intervene. A request for a
more interesting account cannot.

[Founding](#found-a-world-that-can-change-its-own-conditions) ·
[Scheduling](#compile-what-can-change-and-who-can-reach-it) ·
[Agency](#give-a-choice-to-the-right-subject) ·
[Settlement](#settle-rival-demands-once) ·
[Ecological feedback](#how-living-cover-changes-the-future) ·
[Evidence](#explain-an-outcome-without-inventing-its-causes) ·
[Games](#let-the-games-change-and-read-that-history) ·
[Host](#continue-the-same-world-across-machines-and-frames) ·
[Acceptance](#whole-world-acceptance)

## One passage through the simulator

Read this as a loop over world time. Each arrow has an owner. Environments
and populations can complete the loop without ever going through a mind.

```text
rules + founding conditions + established history
    -> Genesis, then the current Session: places, bodies, stocks, practices
    -> due work: where and when can something change, and for whom?
       | physical contact, flows, hazards and transitions
       | perceived possibilities -> choices, including human influence
    -> competing claims on the same lives, time, matter and space
    -> one accepted result
       | changed inputs + deadlines -> revise affected futures
       | changes + their support   -> continuing histories and traces
       | observations and reports  -> knowledge -> later choices
    -> permitted readings in each game -> new requests to the Session
```

The connection is **one process definition used in two directions**.
Before execution, ask which facts could change its outcome. After
execution, ask which of them actually entered the result, and how. A
conservative wake can cost extra work. Treating the same dependency
as a cause can make the explanation false.

### Where the information lives

These are interface shapes, illustrative rather than compile-ready. Extend
the [E6c opportunity, claim, settlement and wake](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit)
and [everyday-life evidence](2026-12-13_everyday_life_plan.md#from-a-vocabulary-to-interactions).
The names below describe their uses, not five new tables. A **cut** means
the facts at a particular point in the accepted order.

| Concept | Existing owner | What must pass across the boundary |
| --- | --- | --- |
| Process | [`rules::Process`](../shared/cosmograph/src/rules/mod.rs), [`Query`](../shared/cosmograph/src/rules/query.rs), [`Effect`](../shared/cosmograph/src/rules/effect.rs) and the native operator | Versioned operation and branch address; participant bindings, contact, requirements, clock and window, demands, possible effects, risk, interruption and failure. Compile once per definition revision. |
| Opportunity | E6c, the [chooser](../shared/cosmograph/src/directing/choice.rs) and [settlement rows](../shared/cosmograph/src/population/dynamics/rows.rs) | At a cut: subject or eligible share, act, target or available stock, means and path, earliest start, last useful start, duration, costs and limiting facts. Derive physical access and each observer's estimate separately. |
| Commitment | E6c claims, [projects](../shared/cosmograph/src/projects/mod.rs), [journeys](../shared/cosmograph/src/schema.rs), agreements and [goals](../shared/cosmograph/src/goals.rs) | Owning act and participants, claimed quantities and exclusive intervals, progress, paid costs, outstanding conditions, next check and release terms. Keep the continuing obligation in its owner. A goal can bind conduct without reserving goods. |
| Change | E6c settlement, [staging](../shared/cosmograph/src/stage/mod.rs), [population writeback](../shared/cosmograph/src/population/dynamics/commit.rs), [flows](../shared/cosmograph/src/flows.rs) and existing events | Accepted operation, date or interval, affected extent and subjects, actual before/after distinction or signed amounts, bound contributors with roles, method and uncertainty. Derive while the opening values still exist. Retain only what has a reader. |
| History thread | `goals::Thread` for actual goals; [record](../shared/cosmograph/src/simulation.rs), [knowledge](../shared/cosmograph/src/knowing.rs), [attention](../shared/cosmograph/src/attention/stream.rs) and game views otherwise | Query by dependency, purpose, relationship, practice or place, time range, branch and observer. Return supported changes, continuities, alternatives lost or regained, disputed readings and unresolved questions. Rebuild the answer. |

Use the world's branch, tick, command or native pass position and stable
action/effect address where present. Refer to a subject by its established
identity or the portion of the source population at that cut. Preserve
correspondence across splits and moves. A row index, frame, memory address
or current location cannot identify an earlier contribution.

The join between forward work and backward evidence is a **versioned
fact**, such as a particular part's tissue balance or the passability of
an edge for a given body. Illustrative data flow inside the sim:

```text
compile(operation, version) -> possible reads, writes and guarded branches
bind(reader, extent, cut)   -> actual fact keys and revisions, next check
settle(opening, claims)      -> grants, chosen branches, proposed writes
admit(validated writes)      -> changed keys with old and new revisions
    for scheduling: match old/new support to readers; revise their due work
    for history:    join actual inputs and grants to each realized change
```

Use the staged writes directly in both reductions before publishing.
The first needs keys even when there is nothing worth remembering. The
second can need gross transfers even when the net balance did not change.
Neither needs a global event bus.

## Feature targets and done-conditions

### Found a world that can change its own conditions

[Composition G](2026-12-28_composition_and_behavior_plan.md#g-procedural-composition)
owns reusable definitions (1505). Resolve the world's declared packs,
versions, seed, settings and historical assertions. Let the domain
compilers lower the same authored or generated definitions into geography,
material accounts, development, capabilities, processes and starting
distributions. Keep provenance through lowering. Validate units, sources,
bindings, clock domains, cost and effect branches and supported execution
forms before offering the resulting world to a game.

* Compute actual substrate, water, exposure, seasons and passage. Draw
  compatible forms and ranges against [regional inputs and local support](../mesocosm/design_docs/2026-10-28_sim_plan.md#local-support-at-founding).
  Distinguish possible entries, funded founders, established ranges and
  demonstrated renewal. A stipulated resident is a starting fact, not
  proof its grandchildren will survive. Report missing support and
  conflicts with hard requirements. Keep declared guarantees explicit.
* Found adults without replaying every childhood. Use **joint**
  distributions of age, developed form,
  health, repertoire, practice and ties conditional on descent, habitat,
  accessible opportunities and established past. Sample a coherent whole,
  reserving the corresponding share, stocks and relations once. Inferred
  competence is not a named lesson. Constrain by known injuries,
  promises and losses before drawing unspecified detail. Refuse an
  impossible binding rather than reroll a person. [**Watch Dogs: Legion**](https://www.gamedeveloper.com/design/how-watch-dogs-legion-s-play-as-anyone-simulation-works)
  connects generated detail to earlier encounters. Borrow the constraint
  on filling gaps, not casting a convenient resident for a plot.
* [Ecological roles](../mesocosm/design_docs/2026-10-28_sim_plan.md#s104-ecological-roles-and-founding-conditions)
  describe overlapping capabilities or measured contributions. A founding
  mixture can guarantee capacity, not continued performance. One member's actual
  parts, ports, timing, position, information and budget determine which
  work it can do. Measure who did it, who could substitute and which
  means they share. A vacancy persists until something really takes over.

**Done when** authored, generated and played origins use the same checks
across the living catalogue. Vary founding guarantees apart from ongoing
supply. Trace each established range, impossible requirement, surviving
function and recolonization to its actual support. Reopen and refine a
population without inventing a biography, duplicating scarce expertise or
losing a known exception.

### Compile what can change and who can reach it

Keep the three `Causation` shapes on `rules::Process`. A `Choice` goes
through the appropriate chooser. An `Agentless` process can run on a
field. A `Transition` can change who exists or how a group is constituted.
The separate [`process::Process`](../shared/cosmograph/src/process/mod.rs)
names functions such as intake and sensing. A mouth can support a meal;
it does not schedule one.

Compile two indexes beside the evaluator: **input to possible reader** and
**desired effect to possible means**. The second answers how a need might
be met; it proves nothing happened. Keep guards on conditional effects,
risk paths and commitments. Use the same stable addresses to identify
which branches ran. A change to a definition invalidates its compiled
uses at the admitted revision, never past results.

For native work outside `rules::Process` ([cell steps](../shared/cosmograph/src/cells/mod.rs),
journeys, population reducers, growth, arrivals and foreground results), expose
the same information from the operator that does the work. For example,
an edge transfer reads the source level, opening capacity, barrier and
destination; it writes both balances and reports the signed flux.
Do not manufacture a choice or an event per cell. A missing read
description requires conservative scheduling over the operator's possible
extent; an unbounded or unsupported operation must be reported, not
silently omitted from a cheaper model. For each saved rule set, expose
which operators have exact, reduced or unsupported forms. Keep unsupported
work on an admissible finer path where possible. If that path cannot
honor the world's rules, refuse the combination with the missing operation.
Switching games cannot silently switch the rules.

**Index overlapping extents, not a containment tree.** The same microbial
line can occupy bodies and soil; a body spans contacts; a lineage crosses
habitats; a habitat supports many lines. A catchment, wind path, road,
office jurisdiction and remembered territory need different intersections.
Join candidates by relevant channel and extent, then test actual passage,
direction, capability, contact duration and reachable fractions during
the window. A shared stock has one owner even where its extent overlaps
several queries. [One world at several resolutions](2026-12-14_cosmograph_simplification_plan.md#one-world-at-several-resolutions)
owns the accounting.

**Schedule the reader, not the writer's neighborhood.** Extend [filed
gates and timers](../shared/cosmograph/src/schedule/filed.rs) with dependencies keyed by
fact kind, subject or account, spatial support and revision. Include
negative reads (missing partner, blocked path, last substitute gone). Keep a
reverse index on candidate habitat and passage as well as existing
matches, or the first new connection can never wake its reader.

1. Find the next boundary from due passes, arrivals, expiries, seasonal
   changes, predicted threshold crossings and pending contact. For a
   constant rate, integrate to that boundary carrying the fractional
   remainder. If rates interact or may cross a consequential limit inside
   the interval, split there or retain the finer evaluation.
2. Close elapsed exposure under the old facts. Apply the admitted change
   at its ordered boundary. Query both old and new footprints, including
   paths depending on a changed edge and downstream arrivals. Recheck
   changed predicates; retire stale timers by revision. Coalesce duplicate
   wakes on the same reader, extent and date.
3. Recompute a reader's next possible change. Loss of access is effective
   now; a slow reader need not run its full process now. Schedule the
   earliest affected decision or threshold. Preserve the world's pass
   order. A feedback cycle needs a later pass or elapsed time. Refuse
   runaway work atomically rather than truncating its consequences.

**Done when** an exhaustive evaluation of the same model and the indexed
one agree, including absence becoming presence, topology splitting and
rejoining, brief windows entirely between two daily readings, stationary
resources under moving ranges and a clock boundary with no writer.
Unrelated sleeping regions add storage, not minute work.

### Give a choice to the right subject

[**The Sims**](https://www.gamedeveloper.com/business/the-replay-interviews-will-wright) lets things in the environment advertise
ways to meet needs. Here the offering is a query about a real provider.
[**Rain World**](https://www.gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i-) makes habitats attractive without assigning
obstacles to rooms. Suitability, remembered rewards and sensed danger can
bias where to go. The same terrain constrains actual travel even if the
traveller is mistaken. A possible meal, a perceived meal, an attempt and
a successful transfer answer four different questions.

Build perceived options from senses, habit, reports, expectations and
memory, including stale paths and false leads. Test known constraints
there. Check actual feasibility separately on execution. Otherwise a
hidden predator, vanished resource or revoked right leaks through the
list of choices. An unsuccessful search can cost time and teach something
if it actually took place. A failed validation cannot.

A response need not be deliberative. Let costly deliberation wake on a
new cue, failed expectation, changed drive or expired plan. Keep actual
contact tests due even when the decision policy stays asleep.

**Bind agency independently of detail.** For each decision, name the
subject, the domain it controls and the interval. Distinguish a body,
a shared mind, a member acting under a request, a true collective and a
statistical grouping. The last estimates activity; it acquires neither a
mind nor a right to speak. A world may have agency under its rules. A
watershed ordinarily has flows.

* For a real composite subject, borrow the bidirectional information
  pattern of [**TAG**](https://arxiv.org/html/2502.15425v4). Local policies report observations,
  deficits, confidence and outcomes over actual connections. The policy
  above sees those reports at its cadence and returns context, constraints
  or requested effort. Repeat at each real level. Charge signalling,
  respect delays and failed links, and read the prior cut on a cycle.
  A parent choosing a shared allocation and a member choosing its use
  own different decisions. Reserve the effort once. Do not apply a
  parent's proposed action and its child's response as two orders.
* [**Creatures**](https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp434.pdf) couples drives to learning through experienced
  consequences. Use that distinction in [adaptive policies](2026-12-28_composition_and_behavior_plan.md#l-adaptive-policies):
  separate a grown ability, knowing when to try it, valuing its likely
  result, practising it and paying for new structure. A policy may be
  recurrent and learned. Its activation cannot certify contact. Bind
  delayed credit to the actual learner, act, perceived result and support.
  Damage can block recall or destroy it. A recipient may benefit without
  a helper ever finding out.
* A loose faction can drift into agreement. Repeated relief, maintenance,
  care, teaching and correction can reproduce a practice in parts.
  Distinguish performing it, valuing it and knowing how to train others
  (1523–1526). Transmission needs actual contact or a readable record
  and a capable recipient. Losing the last teacher is different from
  losing the last worker. A polity needs a [constitutive act](2026-12-13_everyday_life_plan.md#how-a-group-acquires-authority);
  check the constitution, law and interpretation, recognition and tenure
  **at the act**. Keep rival claims dated. Later succession cannot
  authorize earlier conduct. Enforcement still requires people and means.

**Done when** severing a signal changes coordination without conferring
knowledge, a member can resist a request, and replacing the decisive
specialist can fail despite unchanged headcount. Distinguish drift,
constitution, operation and actual provision. Trace a practice through
turnover, loss, revival from a record and reconstruction from traces.

### Settle rival demands once

Use [Processes 7 and 8](doctrine.md#processes-7-time) and [daily
settlement](2026-12-24_daily_settlement_plan.md#the-model). A simultaneous
pass reads one opening state. Ordered passes may see previous commits.
Minute work at a followed site, hourly rings and distant days are ways to
do due work in eligible worlds, not independent owners of elapsed time.

**Gather.** For each affected interval group claims by overlap on a
source, occupied space, passage, participant or exclusive time. Include
earlier reservations and work already under way. A transfer and the time
to perform it form one bid on all required resources. If a fine contact
intersects an unfinished coarse interval, settle the elapsed portion
before it and join the conflicting claims at the common boundary. Do not
settle the whole day and then insert the contact.

**Resolve.** Within each connected set, apply the declared contest,
sharing, yield or trade rule. Bound simultaneous draws by the opening
supply. Sum costs across contests. Require all legs for an indivisible
act; reduce a divisible act only as its rules allow. Release unusable
claims and reallocate only where the rule permits. Keep full, partial
and failed outcomes distinct. Resolve ties by the world's keyed draws
and deterministic remainder rule, never by who was visible or visited
first. A credit cannot fund another draw on the same opening supply.

**Post.** Check invariants on the whole candidate. For each stock, closing
equals opening plus admitted receipts less actual debits, accounting for
conversion, waste, residues, reservations and transit. Track declared
external issue separately. For lives, count births, deaths, arrivals
and departures; residence and transit are disjoint. Balance each task's
exclusive time against available effort. Publish the complete moment,
changed facts, evidence and next deadlines together. Roll back provisional
draws, records and wakes with rejected work.

**Continue or interrupt.** Progress has an owner and an effective date.
On injury, refusal, exhaustion, changed access or expiry, recheck the
remaining requirements. Keep work done, elapsed time, spent tissue,
wounds and delivered goods. Release only the unused claim, or transfer it
under admitted terms. A physical interruption can precede discovery by
the planner. Preserve the purpose until that subject has grounds to
reconsider. Respect [Directing 4](doctrine.md#directing-4-the-chooser-and-the-bond)
on one choice and reconsidering an empty choice. An admitted failure can
spend effort; a refused request cannot. A retry is not a new chance to roll.

**Change detail.** Borrow [Rain World's abstract movement](https://candlesign.github.io/Rain-World-Devlog/Pages/057)
and [multilevel pedestrian simulation](https://ijcai.org/proceedings/2007/0206.pdf) for the distinction
between representing a group and realizing its members, separate from
TAG's control hierarchy. Retain joint access, condition, knowledge and
assignments where they affect an answer. Draw a member from that
remainder, subtract it before individual claims, preserve its outstanding
work and return it only once. A named life can be cheap. An anonymous share
at a bottleneck may need fine accounting. If a merge loses a binding
distinction, split or keep the exception. [Composition S](2026-12-28_composition_and_behavior_plan.md#s-behavior-across-scales)
owns the handoff and qualification rules. Key draws by world seed,
process, due time and the actual subject or physical opportunity. If a
storage split divides one opportunity, allocate its one result across
the pieces. A new decision model is a change of semantics, not a storage split.

**Done when** concurrent fine and coarse consumers cannot spend the same
meal, teacher, crossing or interval twice. Interrupt and resume on either
side of a due instant, during travel and after a partial exchange. Compare
the balances, protected lives, progress, next deadlines and evidence with
uninterrupted execution of the same model.

### How living cover changes the future

This is a dependency trace through the proposed operators. It specifies
which joins the engine must support, not which neighbors a world will
generate. [**Waking Mars**](https://www.gamedeveloper.com/design/road-to-the-igf-tiger-style-s-em-waking-mars-em-) makes [one species support
another](https://store.steampowered.com/app/227200/Waking_Mars/).
Extend that idea to the [whole food web](../mesocosm/design_docs/2026-11-02_ecology_from_bodies_brief.md)
by letting several processes read **the same physical change**.

| Accepted change | Who reads it, where and when | Return path |
| --- | --- | --- |
| Growth, grazing, fire, storm or cutting changes living tissue and occupied surface | Recompute local interception along light paths, clearance along affected passages, shelter over exposed stands and harvestable parts in reach. Base sunlight still follows world time. | Growth can shade competitors or shelter them; exposure changes encounters and grazing. Neither scenery nor an edible overlay owns a second crop. |
| Roots, litter and hosted life change storage, uptake and return | At actual contacts and decay intervals, match compatible ports, hosts, local nutrients and moisture. Settle both legs of exchange and any transit, competition or fee. | Mutualists can enable growth; lost partners, decomposition, infection or a switch to another resource can change which plants replace losses. |
| Interception, soil retention and evaporation change water movement | Integrate the water balance over the drainage network and atmospheric transport along wind paths. Apply runoff and downwind moisture on arrival, not at the source date. | Changed water and temperature alter dormancy, flowering, emergence and accessible range. The response can return by a different route. |
| Activity and seasonal windows overlap differently | Estimate encounters among compatible, reachable, active shares. Pollination, dispersal, mating, maintenance and parental care compete with travel and feeding. | Reproductive success changes which forms and practices recur. Migration moves organisms, carried life and information, altering distant cover and later generations. |
| Supply or access changes the work people sustain | Recheck actual workers, tools, permissions, alternatives and upkeep dates. Follow who learns, substitutes, leaves or keeps a route open. | Paths, cultivation, settlement, neglect and new agreements change the same crossings, tissue and water. |

The signs and delays come from the world's rules and state. A shared
cause can disable several apparent alternatives together. A closed path
need not end a dependency if another provider can arrive in time.
Recompute the feasible share **before the next deadline**, not just the
number of candidates. Distinguish losing redundancy, losing the last
means, missing the deadline and suffering the eventual harm.

**Done when** observed changes propagate over the generated extents at
the readers' own dates, with accounted sources and sinks. Check changing
and unchanged readers, reversal and delayed effects from hosts to regions
and back through descendants. Detect a broken return path even when
another process masks it in the final population total.

### Explain an outcome without inventing its causes

**At acceptance**, reduce the branch actually taken against opening
facts and granted claims. Pair the writer and its bound inputs with the
result before discarding temporary state. Use [actual transfers](../shared/cosmograph/src/flows.rs),
effect addresses, project steps, exposure intervals, handbacks and
population writeback. A pass can leave several changes. Multiple changes
can support one later outcome.

| Evidence | What an explanation can say |
| --- | --- |
| Effective operation, named contact, dated transfer or crossing | Which action or native process directly changed what, by how much, where and when. Preserve immediate `Event.cause` where supplied. |
| Consumed stock, realized competing grant, active guard, limiting capacity or integrated exposure | What supplied, enabled, competed with or constrained that result. Record the role, relevant value or bound and source revision. These can be many-to-many. Passing a guard does not establish it was decisive. |
| Statement, inferred motive, recollection, forecast or alternative history | Who holds that account and why, what is contradicted or unknown. An inference is not a direct cause. A comparison on a fork can test sensitivity, not add an event to the original. |

For a consequential interval keep its extent, opening and closing cut, responsible
process and model revision, represented population and exposure, actual
gross inputs, outputs and losses, limiting conditions, exceptional
events and uncertainty of the estimate. Compose only adjoining compatible
intervals. Preserve the boundary where a limit, support or obligation
changed. Equal opening and closing stock can hide total replacement.
A quantity from a mixed pool supports a source class or measured share,
not an invented chain of individual donors. Follow **dated versions** of
facts backward, so feedback through the same account does not create a
cycle of self-explanation.

For example, a canopy change can wake both a growth calculation and a
route search. If growth used less light, link the measured interception
to that calculation. If soil already limited growth, report the light
change separately from the binding soil limit. If the route still had
clearance, its recheck is not a consequence to tell as a lost road.

**The opportunity that disappeared.** Where a life, practice, project
or enduring dependency relies on a condition, watch the feasibility
predicate on its actual alternatives and deadline. At a relevant change
or clock edge compare the old and new answer. Record the lost means or
narrowed share against the underlying change or expiry if consequential.
If the path still exists but the earliest arrival is after the window,
time alone closed it. This needs neither an attempted act nor a synthetic
refusal. Preserve a coarse interval where the exact instant is unknown.
A later query may reconstruct a loss from sufficient retained facts;
otherwise report the gap. Never turn this into a foregone choice.
[Directing 7](doctrine.md#directing-7-arcs-and-goals) keeps learning of
the loss and changing one's mind on their own dates.

**Keep only what must survive.** Under [Schema 12](doctrine.md#schema-12-the-derivation-rule)
and [Record 2](doctrine.md#record-2-three-tiers-of-keeping), keep current
distinctions and pending consequences, roots of commitments, established
people and relationships, significant events and their supporting links.
Preserve significant events and legend losslessly. A live reference can
keep a stub after a body folds. Merge routine evidence at the owning
process into bounded summaries of flux and affected shares. If evidence
required for a commitment outlives its summary window, keep the link
and the supporting distinction with the commitment. Let the
record collect unreachable detail. Bound diagnostic capture separately.
Do not log every read, failed candidate or sensor sample.

Build the history query from the requested roots and interval. Trace
forward through what changed for dependents and backward through retained
support; index both directions from the same links. Follow recurrence,
maintenance, collapse, substitution and reversal as well as explicit
goals. Date a retelling, pin, promotion or new assertion as its own act.
A newly followed subject gets its surviving past, not a retroactive
distinguished career. Dropping an explanation cache cannot change a life.
If a fact can be rederived, keep the rule revision and inputs needed to
do so, or recover it by replay of that branch. Never run today's model
over an old population and call the estimate a recovered fact.

**Done when** a shared loss, simultaneous contributions and a season of
offsetting gains and losses can be explained at the warranted precision.
Remove a merely consulted fact from the explanation; remove one true
contributor and detect the missing support. Observe an opening and expiry
with nobody trying the act. Rebuild after collection without attributing
it to an uninformed person.

### Let the games change and read that history

Keep four questions separate: what happened, what this mind could know,
what this seat may inspect or do, and which permitted changes warrant
attention. Use [held observations and reports](../shared/cosmograph/src/knowing/statements.rs),
[care profiles](../shared/cosmograph/src/attention/care.rs) and the attended stream. Filter
before ranking, aggregating or following links. A seat cannot discover a
secret by a changed badge count, an unavailable button, a hidden causal
parent or a pause. Expose only the visible exterior on sight; internal
inspection needs its own grant.

For each followed concern ask what it depends on, what changed, when a
decision can still matter and how certain the reading is. Report a
maintained condition, a recovered alternative or a quiet interval as
readily as a threat. Combine repeated signals by affected subject and
decision window. Keep the supporting dates available for inspection.
A background specialist can become the most relevant person without
being on the roster, expensive to simulate or permanently famous.

| View of the same world | Influence and its limits | What can carry on |
| --- | --- | --- |
| [Mordial](2026-12-20_mordial_plan.md#e-a-founder-not-a-screenshot) | Pay for rhythm, territory, reproduction and trait acquisition at actual contacts. Keep the dated pulse result distinct from drawing a beat. | A compatible founder or learned movement preference, not inevitable later play. |
| [Mesocosm](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md) | Guide the lineage, deploy a party, suggest local acts and delegate standing priorities. Distant members act on their own evidence. | Reproduction, descent, acquired practice and options actually earned for review. An expedition ending need not end a line. |
| [Eponym](doctrine.md#eponym-1-lives-and-co-op) | Inhabit a particular life. Requests to companions can fail. Temporary driving requires the relevant authority and agreement. Release returns choice to that life. | Relationships, works, testimony, debts, inheritable goods and practices that can survive their author. |
| [Tabletop](2026-12-24_tabletop_application_plan.md) | The table chooses rules and whether to run wildlife. The edition or GM resolves what it owns. Admit the consequence once. World authoring requires authority, not merely hosting. | A changed site, institution, creature or custom affects later play under the world's saved rules. |

[**Majesty**](https://www.cyberlore.com/majesty/majesty-faq.htm) distinguishes incentives from orders. Separate
noticing advice, trusting its source, considering it, acting and learning
the result. A bond weights influence, not access to hidden facts. Combine
overlapping priorities once per response at the highest applicable rank.
Keep a declined nudge distinct from ignorance and from a failed attempt.
During play, teaching, effort, available tissue and growth still
constrain change. At review distinguish
natural descent from [earned template and subclade edits](doctrine.md#mesocosm-6-the-edit-and-its-sheet).
An edit allowance is not local stock. Recruiting an existing member
changes the roster. Growing a new one debits the shared, reachable
stock once, even when two seats ask at once. A change to the template
affects future development; it does not rebuild living adults.
Creative edits have their own admission, provenance and issue.
Biomass alone proves neither competence nor entitlement.

[**Ars Magica**](https://www.atlas-games.com/arsmagica/) changes the spotlight among people while
their association lasts. Let seasonal undertakings mature across those
changes of view. Borrow [**Noita**](https://noitagame.com/)'s shared material consequences,
not its resolution. [Magic](doctrine.md#processes-17-magic) names the
law, applicable place and time, power cost, affected matter and duration.
Separate support that must be renewed from changes that now sustain
themselves. When support ends, remove that contribution and recompute:
[a diverted river](https://www.redcap.org/page/Hermetic_Projects_Chapter_Seven%3A_The_Menagerie_of_Magical_Beasts) can keep flowing downhill.
[Stories about a place](https://www.redcap.org/page/Ars_Magica_Definitive_Edition%2C_Chapter_Twelve%3A_Realms) can feed an aura **if** that world
admits telling as an input. The telling must occur in the world. Reading
a history panel is not a ritual.

Within one world, switch seats over existing subjects. Across worlds
apply the [pipeline laws](2026-07-30_games_wing_founding.md#3-the-three-pipeline-laws):
use the same intake for played and generated histories; displace rather
than require prior play. Preserve origin and remap references. Surface
recognizable, supported signatures. Repeated choices under scarcity need
real alternatives and cause links to support a reading of values. Shape
alone cannot found a faction. Materials retain their distinct provenance.
Rights and private knowledge do not travel merely because a body does.

**Done when** different seats can give different supported accounts of
one history. Switch attention, let people die, change the sustaining
conditions of a spell or practice, and return through another mode.
Consequences remain available where admitted, while undisclosed facts
and lost knowledge stay unavailable.

### Continue the same world across machines and frames

[Session](../shared/cosmograph/src/history.rs) owns the accepted order. At the table use
[recorded host work](../cosmograph-host/src/world/recorded.rs) and the
[family journal](../crates/isonetry/src/family/journal.rs). Validate
requests against the facts and grants they depend on. Keep command
identity on retry. Pause wildlife on its [biological clock](../shared/cosmograph/src/population/dynamics/clock.rs)
without inventing missed effort on resume. A campaign time vote cannot
be charged again by a receiving seat.

Save the cut, each clock and settled-through position, balances and
fractional carries, in-flight claims, retained evidence, pending work,
model versions and distinctions needed for the next draw. Rebuild indexes
from these facts. Use [Final shape W5](2026-12-28_final_shape_plan.md#saved-paths)
for snapshots, shared history links and verified replay. Keep necessary
support reachable across tail expiry. On replacement, take the admitted
new starting state and invalidate dependent futures on that path.
Inspection and forecasts read an immutable cut or explicit fork.
Exchange batched values and grant-scoped handles at the host boundary
([Stack 13](doctrine.md#stack-13-the-contracts-discipline)), not calls
per organism or references into mutable sim storage.

Batch Rust work by due time, process, form and intersecting extent.
Use the [Shipyard awake-site index](2026-12-28_final_shape_plan.md#w5-awake-site-shipyard-cast-revision-counted-handoffs-and-resumable-state-snapshots)
for realized lives, packed columns for active claims and sparse
lists of exceptional lives. Cache compiled compatibility by relevant
revisions. Evaluate disjoint claim sets independently and merge in
canonical order. Bound each batch and yield between units of work;
publish only a complete cut. Measure visits, joins, changed rows,
materialized bodies, retained evidence and bytes copied as well as time.

* [**Bonsai**](https://github.com/scallyw4g/bonsai) motivates a continuous generated landscape;
  [**Svet**](https://github.com/IgorKonovalov/Svet) separates streaming and edits. Keep revisions of
  real geometry and [passage](../shared/isometer/crates/isometer-space/src/places/mod.rs)
  independent of page residency. Simplify the picture, never replace
  contact with a visual proxy. [Landscape](2026-12-20_isometer_landscape_plan.md#shared-contracts)
  owns that spatial boundary.
* [**Balaur**](https://github.com/balaurengine/balaur) pairs fixed-step physics with replay. Here
  Isometer's [motor](../shared/isometer/src/bodies/motor.rs) and Conatus
  resolve foreground mechanics. Check [`Handback`](../shared/cosmograph/src/spatial/handback.rs)
  against the body and terrain. Keep pose matter-neutral; settle bounded
  exertion once through native upkeep (1546). A frame does not grant
  movement, a wound or a second metabolism. Keep physics integration
  behind Conatus rather than adding a parallel Rapier world.
* Aim for 60 fps independently of sim throughput. [Host pacing](../cosmograph-host/src/drive/round.rs)
  submits work; Cambium/Genet presents disclosed cuts via the shared
  wgpu path, [Isometer's producer](../shared/isometer/src/producer/staging.rs)
  and [Netrender/Vello](../shared/isometer/Cargo.toml). Drop stale pictures,
  interpolate presentation and reduce visual detail. A missed frame
  cannot authorize a different ecological model. Measure queue
  delay, extraction, upload and rendering separately. Qualify the native
  worker and in-step paths and compare the same contract under web/Wasm
  callback budgets without assuming threads or synchronous GPU readback.

**Done when** save, resume, independent replay and authorized handoff
agree after long advances, interruptions, edits and pauses. Show actual
sim throughput and frame delivery on each target under sustained world
activity. A native worker type, a headless test or a smooth empty map
does not establish that result.

## Whole-world acceptance

Use [drawn evidence](doctrine.md#method-1-evidence-is-drawn-not-picked),
[Living world](2026-12-26_living_world_plan.md) and
[the existing comparison matrix](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare).
A staged intervention chooses its neighbors, alternatives, bottleneck
and horizon. It can isolate a fault. It cannot establish what histories
the generator produces.

* **Observe unarranged worlds.** Declare the sampling rule, catalogue and
  pack coverage, versions, observation windows and comparisons before
  inspecting results. Include worlds without players and ordinary play
  across simultaneous modes. Follow complete generated geographies,
  through the relevant seasonal, reproductive and institutional cycles.
  Report unused capabilities, failed starts, quiet periods and unfinished
  spans. Explain coverage gaps rather than selecting interesting survivors.
* **Read the history in both directions.** From sampled changes follow
  affected work, actual grants, substitutes and subsequent conditions.
  From sampled dependencies, including sustained ones, recover sources,
  reversals and losses with their precision and disclosure limits.
  Compare fixed regions, moving ranges and the world: turnover, renewal,
  viable function, resource flux, learning, lineage persistence and
  timing. Distinguish persistence by transfer from persistence by local
  reproduction. Check whether acting, waiting or maintaining something
  can change later access. Do not require a particular ending.
* **Use matched controls for attribution.** Fork real cuts to vary a
  source, route, season, support, intervention or knowledge independently.
  State the conditional expectation from the applicable rule. Compare
  directions, delays, uncertainty and compensating mechanisms across
  draws. Deliberately break a wake, duplicate a grant, lose an exception,
  expose a private source or count a regrouping as a birth. Require each
  corresponding check to fail. Keep negative results.
* **Distinguish equality from adequacy.** Same rules, detail decisions,
  admitted history and draw keys require exact replay across storage
  splits, workers, callback sizes, save points and render rates. Holding
  the action fixed, qualify foreground resolution in sim terms
  (Processes 1). Changing the chooser or cadence invokes cases 1494 and
  1508: conserve accounts and histories, measure persistence and responses
  to disturbances across seeds. Compare choices to diagnose, not to
  demand identical paths. Hold actual attention commands fixed when
  testing camera independence. Measure cost on the same active worlds.

## Findings

**2026-12-31 · Source on main.** These are boundaries of current evidence,
not acceptance of the design.

* **Founding.** [`livings`](../shared/cosmograph/src/generate/kingdom_draw.rs) raises the producer
  count to at least two fifths rounded up on that draw path.
  [Ecology](../shared/cosmograph/src/ecology.rs) can offer growth across composed forms but
  initially selects feed processes and prey by role.
  [Embodiment](../shared/cosmograph/src/bodied/feeding.rs) clears `target.among` when configuring
  port feeding; [repertoire](../shared/cosmograph/src/repertoire.rs) can widen sources again.
  Inspect the final [generated rules](../shared/cosmograph/src/generate.rs), not the initial
  list. Making guarantees explicit and deriving every realized niche
  from capability are different jobs.
* **Ecology and clocks.** [Starter](../shared/cosmograph/src/generate/starter.rs) combines A1,
  `real_time`, daily settlement and mutualism. [Partner matching](../shared/cosmograph/src/ecology/mutualism/partners.rs)
  intersects active emitted and admitted goods. [Daily growth](../shared/cosmograph/src/population/dynamics/day/growth.rs)
  includes exchange. [Mutualism](../shared/cosmograph/src/ecology/mutualism.rs) explicitly
  refuses `Rates::WorldTime`. That profile is distinct from `real_time`.
  [Daily compilation](../shared/cosmograph/src/population/dynamics/compile.rs) refuses, among
  others, climate, biological continuity and local reserves. Check the
  combination, not the features separately. The [canopy curve](../shared/cosmograph/src/population/dynamics/compile/canopy.rs)
  and [growth timing](../shared/cosmograph/src/population/dynamics/day.rs) do not settle the
  [open plant layout question](2026-12-24_daily_settlement_plan.md#open).
  Regional moisture feedback and dependable cross-model support remain work.
* **Scheduling.** [Passes](../shared/cosmograph/src/schedule/mod.rs), [opening reads and shares](../shared/cosmograph/src/schedule/frame.rs)
  and `Filed` already schedule and arbitrate real work. `Changed::between`
  compares entity facts, not every spatial or social dependency.
  [`lift` and `restrict`](../shared/cosmograph/src/population.rs) manipulate cohort intervals;
  [capping](../shared/cosmograph/src/population/dynamics/merge.rs) can combine unpinned groups
  and average birth times. `step_span` rebuilds [resident lists](../shared/cosmograph/src/population/dynamics/rows.rs)
  by scanning groups. Overlap-aware wakes and Final shape W5's awake-site
  index cannot be assumed from a working daily solver.
* **Decision and settlement.** [`execute.rs`](../shared/cosmograph/src/execute.rs) applies
  `Process.commitments` before outcome effects within the attempt. They
  are not a general reservation across time. `Receipt.facts_read` holds
  strings; `foregone` is gathered for `Run::Act` against the supplied
  target, not a census of routes or minds. `RiskOutcome` can be accepted.
  Noting an [`Event`](../shared/cosmograph/src/schema.rs) is conditional; its one optional
  cause supports the immediate chains in `goals.rs`. [Watch](../shared/cosmograph/src/watch.rs)
  and [joint ecological proofs](../shared/cosmograph/src/ecology/joint.rs) capture selected
  activity. They do not supply general many-source histories.
* **Agency.** [Body rules](../shared/cosmograph/src/rules/body.rs) compute response capacity.
  [Learning](../shared/cosmograph/src/directing/learn.rs) and [personal state](../shared/cosmograph/src/schema/learned.rs)
  handle act changes and pending credit. [Roads](../shared/cosmograph/src/directing/movement/roads.rs)
  consult member, subclade and lineage (1548). [Background departures](../shared/cosmograph/src/population/dynamics/day/crossing.rs)
  can depend on unfed turns. The [earlier forced comparison](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--living-tables-and-movement)
  agreed on roads alone and differed with competing meals. That is a
  diagnostic, not a current benchmark. The [tier tests](../shared/cosmograph/src/population/dynamics/tests/rings.rs)
  require minute equality for roads alone, not for the competing decision.
  [Boundary scoring](../shared/cosmograph/src/lineage/boundary.rs)
  compares holdings and members; [review](../shared/cosmograph/src/lineage/review.rs) offers
  commands. Those do not implement deed-based entitlement, recursive
  control or the full [descent and credit contract](2026-12-13_biological_continuity_plan.md#b3-what-an-epoch-can-learn).
* **History and attention.** [Institutional admission](../shared/cosmograph/src/institutions/admission.rs)
  handles proposals, approvals and operations. It does not settle all
  questions of recognition and succession. `profile_care` knows deployment,
  Mesocosm, Eponym and VTT, not a separate Mordial profile. The stream
  filters existing events by knowledge and attention or reach. Some
  affiliation tests consult current membership. Historical attribution
  needs the dated binding. Mesocosm's [`FlowWindows::absorb`](../mesocosm/crates/mesocosm-runtime/src/readings.rs)
  uses the change in living **group count** for births and deaths. A split
  alone can change that number. Use actual transitions for histories.
* **Host.** [Snapshot restore and replay](../shared/cosmograph/src/history/snapshot.rs) are
  distinct: v8 requires its image; accepted older versions replay.
  [Bookmark retention](../cosmograph-host/src/history.rs) bounds a working
  tail, not all materialized history. `Ticker` has worker and in-step
  execution. [Handback](../shared/cosmograph/src/spatial/handback.rs) checks
  the stand and has a bounded exertion settlement. The [root workspace](../Cargo.toml) still excludes several
  components. [Final shape](2026-12-28_final_shape_plan.md) owns integration.
  Unified mode delivery, end-to-end threaded performance, browser parity
  and the display target are not established here.

## Progress

- **2026-12-31.** Connected world formation, scheduling, settlement,
  evidence and game projections in one proposal. Identified where existing
  operators can supply the contract and where they cannot. Runtime work
  and acceptance remain with the linked owners.
