# Cosmograph as a story generator

**Status · 2027-01-02: architecture and implementation plan.**
[Implementation and existing work](#implementation-and-existing-work)
maps [D1 to D49](#decisions) (1549 to 1586 and 1597 to 1607) to
running code, planned changes and gaps. [Rounds 8 to 10](#implementation-rulings-for-rounds-8-to-10)
settle eleven implementation choices. [D37 and D38](#individual-composition-and-interacting-payloads)
lift two restrictions. [Composition and Behavior D24 to D33](2026-12-28_composition_and_behavior_plan.md#genetic-instructions-and-recursive-agency)
settle the common instructions, learning and recursive agency (1587 to 1596).
[Composition D34 to D43](2026-12-28_composition_and_behavior_plan.md#implementation-rulings-for-the-five-instructions-and-recursive-agency)
settle the corresponding implementation decisions (1608 to 1617).
[D44 and D45](2026-12-28_composition_and_behavior_plan.md#the-genome-as-built)
establish sixteen levels and counted bodies (1618, 1619).
See [implementation by owner](2026-12-28_composition_and_behavior_plan.md#implementing-the-instructions-and-recursive-agency).
[The vision](vision.md)
sets the aim. The [rulings](doctrine.md) govern behavior. The proposed
implementation and checks are distinct from [what runs today](#findings).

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
**Following a history** selects evidence to keep. **Explanation** works
back from what the observer may know. Neither directs the world.
A GM, a creature, a spell or a world with goals can intervene.

**Today:** looking at a rendering and admitting an examination are
different operations. A [pinned or examined place](../shared/cosmograph/src/attention.rs)
can join the [minute sites](../shared/cosmograph/src/population/dynamics/mod.rs)
and change its neighbors' clocks. The decision models can then give
different answers (1508). **Ruled (D2):** following a history must not
take that path. A camera motion is passive only insofar as it sends
no such command.

[Founding](#found-a-world-that-can-change-its-own-conditions) ·
[Implementation and existing work](#implementation-and-existing-work) ·
[Scheduling](#compile-what-can-change-and-who-can-reach-it) ·
[Agency](#give-a-choice-to-the-right-subject) ·
[Settlement](#settle-rival-demands-once) ·
[Ecological feedback](#how-living-cover-changes-the-future) ·
[Evidence](#explain-an-outcome-without-inventing-its-causes) ·
[Games](#let-the-games-change-and-read-that-history) ·
[Host](#continue-the-same-world-across-machines-and-frames) ·
[Acceptance](#whole-world-acceptance)

## Decisions

Mark, 2026-12-31: "1A, 2A, 3A, 4C." These answers govern the design.
The proposed mechanisms and checks below describe how to meet them.

- **D1, established dependencies (2026-12-31), refines directing.7 and record.2; promoted to case 1549.** Mark: "1A". Record consequential losses and recoveries of established dependencies even without intention or attempt.

  Links: area Record and history · draws on 1549 · summary Record consequential losses and recoveries of established dependencies even without intention or attempt.

- **D2, keep evidence without changing simulation detail (2026-12-31), refines directing.5 and record.2; promoted to case 1550.** Mark: "2A". Following a history retains relevant evidence from then on at the detail produced, without changing simulation detail or disclosure.

  Links: area Directing and play · draws on 1550 · summary Following a history retains relevant evidence from then on at the detail produced, without changing simulation detail or disclosure.

- **D3, preserve consequential structure (2026-12-31), refines processes.6; promoted to case 1551.** Mark: "3A". **Representation refined by D10 below.** Preserve structure that changes function even in unattended groups. Draw a common body only among functionally equivalent arrangements.

  Links: area Processes and rules · draws on 1551 · summary Preserve structure that changes function even in unattended groups. Draw a common body only among functionally equivalent arrangements.

- **D4, who can take a released share (2026-12-31), refines processes.8; promoted to case 1552.** Mark: "4C". Each process declares whether an unused share can pass to another claimant in the same opportunity.

  Links: area Processes and rules · draws on 1552 · summary Each process declares whether an unused share can pass to another claimant in the same opportunity.

**Architecture review, 2026-12-31.** The next four rulings resolve A to D.

- **D5, attention that changes the solver (2026-12-31), refines directing.5 and record.2; promoted to case 1553.** Mark (A): "Record the switch and its responsible attention as a protected contributing condition, not proof it changed any particular outcome."

  Links: area Directing and play · draws on 1553 · summary Keep the solver switch and the attention responsible as protected context, not proof of a particular effect.

- **D6, source shares across a merge (2026-12-31), refines processes.6 and record.2; promoted to case 1554.** Mark (B): "Keep source shares and their contributions through merges. Let evidence alone use those links rather than reserving whole groups; keep live obligations and other protected distinctions intact."

  Links: area Processes and rules · draws on 1554 · summary Retain source contributions through merges by reference. Preserve live obligations, protected identities and functional differences.

- **D7, which changes to index (2026-12-31), refines processes.7 and applies sim-execution D11; promoted to case 1555.** Mark (C): "Index rare changes, arrivals and threshold crossings. Run frequent work on its own clocks; capture evidence at settlement."

  Links: area Processes and rules · draws on 1555 · summary Use selective wakes and periodic work. Record actual contributions at settlement independently of the wake index.

- **D8, one home for the execution contract (2026-12-31), applies method.5; promoted to case 1556.** Mark (D): "Keep the contract in E6c. Have the architecture plan describe the connections, with commitments and history as distinct uses."

  Links: area Method and documents · draws on 1556 · summary E6c owns the execution contract. The architecture plan connects it to continuing obligations and historical evidence.

**Implementation, round 1, 2026-12-31.** Mark: "1a+c, 2c with a as needed, 3a+c, 4a with c as an analytical query. Let's record those"
The [case record](2026-09-18_wing_design_plan.md) keeps the alternatives.
These answers settle the four choices, not the proposed algorithms.

- **D9, what determines simulation detail (2026-12-31), refines processes.6 and processes.7; promoted to case 1557.** Mark: "1a+c". Adjust detail separately by process category and refine where interactions require it. Preserve followed sites, one accepted order and exact accounts.

  Links: area Processes and rules · draws on 1557 · summary Adjust detail separately by process category and refine where interactions require it. Preserve followed sites, one accepted order and exact accounts.

- **D10, physical detail in background populations (2026-12-31), refines processes.6 and applies ecology.5 and bodies.3; promoted to case 1558.** Mark: "2c with a as needed". Estimate background capabilities statistically by default. Retain functional differences and detailed anatomy as needed. This qualifies D3.

  Links: area Processes and rules · draws on 1558 · summary Estimate background capabilities statistically by default. Retain functional differences and detailed anatomy as needed.

- **D11, reasoning out an untried strategy (2026-12-31), refines schema.6 and directing.4 and applies directing.7; promoted to case 1559.** Mark: "3a+c". Only minds with the requisite faculties can devise new strategies by bounded reasoning from known effects and prerequisites.

  Links: area The sim's schema and saves · draws on 1559 · summary Only minds with the requisite faculties can devise new strategies by bounded reasoning from known effects and prerequisites.

- **D12, discovering an undeclared dependency (2026-12-31), refines record.2 and directing.7 and applies processes.6; promoted to case 1560.** Mark: "4a with c as an analytical query". Discover reliance from actual interactions. Query potential dependencies on demand, separately from live checks of substitutes.

  Links: area Record and history · draws on 1560 · summary Discover reliance from actual interactions. Query potential dependencies on demand, separately from live checks of substitutes.

<a id="implementation-rulings"></a>

**Implementation, rounds 2 to 7, 2027-01-01.** Mark: "I think I'm good with your recommendations on all 24, including the combinations. Let's record those."

The combinations below are the final recommendations accepted by that
answer, not individual quotations. The [case record](2026-09-18_wing_design_plan.md)
keeps each question and all three alternatives. The answers settle
architecture, not specific algorithms, numerical settings or delivery.

**Round 2. What constitutes a living world?**

- **D13, Q5: Testing a founding ecology (2027-01-01), refines world.8 and applies ecology.3; promoted to case 1561.** A+C. Screen for support analytically and test the candidate through relevant seasons and recruitment on a disposable simulation. Keep the unaged opening.

  Links: area World generation · draws on 1561 · summary Screen for support analytically and test the candidate through relevant seasons and recruitment on a disposable simulation. Keep the unaged opening.

- **D14, Q6: Rates in world time (2027-01-01), refines processes.7 and ecology.5; promoted to case 1562.** A+C. Derive biological and environmental intervals from physical and biological properties in common world time. Allow explicit authored departures.

  Links: area Processes and rules · draws on 1562 · summary Derive biological and environmental intervals from physical and biological properties in common world time. Allow explicit authored departures.

- **D15, Q7: An anonymous life before recognition (2027-01-01), refines processes.6 and applies schema.6 and schema.12; promoted to case 1563.** A+C. Establish scarce capabilities, ties and historical distinctions early. Draw remaining details together when needed from the conditioned population.

  Links: area Processes and rules · draws on 1563 · summary Establish scarce capabilities, ties and historical distinctions early. Draw remaining details together when needed from the conditioned population.

- **D16, Q8: Microbial communities (2027-01-01), refines ecology.6 and applies processes.6 and world.4; promoted to case 1564.** A+B+C at different resolutions. Microbes have descent, variation, competition and dispersal. Use concentrations, capacity and host effects at coarse resolution; realize internal habitats and individuals as needed.

  Links: area Ecology · draws on 1564 · summary Microbes have descent, variation, competition and dispersal. Use concentrations, capacity and host effects at coarse resolution; realize internal habitats and individuals as needed.

**Round 3. How do environments and their inhabitants change one another?**

- **D17, Q9: Overlapping environmental networks (2027-01-01), refines world.4 and world.7 and applies ecology.2; promoted to case 1565.** A+C. Use overlapping networks suited to each process. Account for transfers explicitly and subdivide where gradients, contacts or changes require.

  Links: area World generation · draws on 1565 · summary Use overlapping networks suited to each process. Account for transfers explicitly and subdivide where gradients, contacts or changes require.

- **D18, Q10: Means of displacement (2027-01-01), refines ecology.4 and applies bodies.3; promoted to case 1566.** A+C. Derive displacement from actual means, attachment, transport and cost. Distinguish individual locomotion from collective movement by growth, redistribution, propagules or cooperation.

  Links: area Ecology · draws on 1566 · summary Derive displacement from actual means, attachment, transport and cost. Distinguish individual locomotion from collective movement by growth, redistribution, propagules or cooperation.

- **D19, Q11: Travel between decisions (2027-01-01), refines processes.16 and ecology.4; promoted to case 1567.** A+B+C. Schedule arrivals independently. Reassess at meaningful stops, continue valid chosen itineraries across legs and use timed network flows for populations with exceptional journeys retained.

  Links: area Processes and rules · draws on 1567 · summary Schedule arrivals independently. Reassess at meaningful stops, continue valid chosen itineraries across legs and use timed network flows for populations with exceptional journeys retained.

- **D20, Q12: What magic changes (2027-01-01), refines processes.17 and applies processes.4 and world.4; promoted to case 1568.** A+B+C. Magic can change ordinary facts, add world-specific conserved quantities, fields and needs, or temporarily change rules within a bounded extent with precedence, upkeep and expiry.

  Links: area Processes and rules · draws on 1568 · summary Magic can change ordinary facts, add world-specific conserved quantities, fields and needs, or temporarily change rules within a bounded extent with precedence, upkeep and expiry.

**Round 4. How does competing work resolve?**

- **D21, Q13: Where different clocks meet (2027-01-01), refines processes.7 and processes.8; promoted to case 1569.** A+C; B only where coupling is inseparable. Settle elapsed work at the interaction, resolve competing claims together and resume. Schedule fully specified transfers between independent processes. Use the finest participating clock temporarily only for inseparable coupling.

  Links: area Processes and rules · draws on 1569 · summary Settle elapsed work at the interaction, resolve competing claims together and resume. Schedule fully specified transfers between independent processes. Use the finest participating clock temporarily only for inseparable coupling.

- **D22, Q14: Complete bids for several resources (2027-01-01), refines processes.8; promoted to case 1570.** A+C. Resolve connected claims as complete bids. Require every input together for an indivisible act. Scale work proportionately only if explicitly divisible.

  Links: area Processes and rules · draws on 1570 · summary Resolve connected claims as complete bids. Require every input together for an indivisible act. Scale work proportionately only if explicitly divisible.

- **D23, Q15: What undertakings secure (2027-01-01), refines processes.2 and directing.9 and applies processes.8; promoted to case 1571.** A+C. Reserve only secured resources, occupied time and committed participants. Honor contingent reservations, queues, appointments and priority rights where enforceable.

  Links: area Processes and rules · draws on 1571 · summary Reserve only secured resources, occupied time and committed participants. Honor contingent reservations, queues, appointments and priority rights where enforceable.

- **D24, Q16: Alternatives after failure (2027-01-01), refines directing.4 and applies processes.7 and processes.8; promoted to case 1572.** A+C. Allow preselected conditional alternatives and physically timely reflexes or trained responses. Charge attempts and preserve the decision budget.

  Links: area Directing and play · draws on 1572 · summary Allow preselected conditional alternatives and physically timely reflexes or trained responses. Charge attempts and preserve the decision budget.

**Round 5. How do minds and collective agents work?**

- **D25, Q17: Time spent thinking (2027-01-01), refines schema.6 and directing.4; promoted to case 1573.** A+C. Ordinary thought fits a decision period. Extended reasoning occupies simulated time and attention; equipped minds can overlap it with routine action subject to interference.

  Links: area The sim's schema and saves · draws on 1573 · summary Ordinary thought fits a decision period. Extended reasoning occupies simulated time and attention; equipped minds can overlap it with routine action subject to interference.

- **D26, Q18: Planning through independent choices (2027-01-01), refines directing.7 and directing.9 and applies schema.6; promoted to case 1574.** A+C. Plan conditionally through another's choices using beliefs and alternatives. A shared plan needs real communication and agreement.

  Links: area Directing and play · draws on 1574 · summary Plan conditionally through another's choices using beliefs and alternatives. A shared plan needs real communication and agreement.

- **D27, Q19: Learning from delayed consequences (2027-01-01), refines record.3 and schema.6 and applies directing.4; promoted to case 1575.** A+B+C depending on the mind. According to the mind, use bounded outstanding experiences, decaying traces of recent activity and retrospective reinterpretation from later evidence.

  Links: area Record and history · draws on 1575 · summary According to the mind, use bounded outstanding experiences, decaying traces of recent activity and retrospective reinterpretation from later evidence.

- **D28, Q20: Control in a recursive subject (2027-01-01), refines processes.12 and applies schema.5, schema.6 and mesocosm.7; promoted to case 1576.** A+B+C governed by the subject's organization. Use actual communication paths and one owner per decision. Direct assignment requires legitimate control; shared internal state requires an organization that supports it.

  Links: area Processes and rules · draws on 1576 · summary Use actual communication paths and one owner per decision. Direct assignment requires legitimate control; shared internal state requires an organization that supports it.

**Round 6. How does the world acquire a history?**

- **D29, Q21: Establishing reliance (2027-01-01), refines directing.7 and applies record.2; promoted to case 1577.** A+C. Establish reliance when use, outstanding needs and alternatives show that losing support would impair function. Keep degrees including occasional, partial, seasonal and indispensable support.

  Links: area Directing and play · draws on 1577 · summary Establish reliance when use, outstanding needs and alternatives show that losing support would impair function. Keep degrees including occasional, partial, seasonal and indispensable support.

- **D30, Q22: Practical substitutes (2027-01-01), refines directing.7 and applies processes.6 and processes.8; promoted to case 1578.** A+B+C. Test joint capacity against shared supplies, obligations, access and deadlines. Report physical capacity apart from expected replacement given willingness, reliability and relationships.

  Links: area Directing and play · draws on 1578 · summary Test joint capacity against shared supplies, obligations, access and deadlines. Report physical capacity apart from expected replacement given willingness, reliability and relationships.

- **D31, Q23: Explaining an outcome (2027-01-01), refines record.2 and applies record.4 and schema.12; promoted to case 1579.** A+C. Keep dated roles for contributions: supplied, enabled, constrained, displaced, interrupted or maintained. Compare alternatives on isolated forks of retained states.

  Links: area Record and history · draws on 1579 · summary Keep dated roles for contributions: supplied, enabled, constrained, displaced, interrupted or maintained. Compare alternatives on isolated forks of retained states.

- **D32, Q24: Subjects of a history follow (2027-01-01), refines record.2 and directing.5 and applies directing.7; promoted to case 1580.** A+B+C. Follow actual identities and continuities, functions or relationships across changing participants, and conditions or questions through gaps, recovery and recurrence.

  Links: area Record and history · draws on 1580 · summary Follow actual identities and continuities, functions or relationships across changing participants, and conditions or questions through gaps, recovery and recurrence.

**Round 7. How does the whole thing remain computationally affordable?**

- **D33, Q25: Admitting a process at scale (2027-01-01), refines processes.5 and applies processes.6, processes.7 and schema.8; promoted to case 1581.** A+C. Declare inputs, effects, boundaries and available methods. Derive reductions where applicable, specialize as needed and run finer work selectively where a reduction is missing.

  Links: area Processes and rules · draws on 1581 · summary Declare inputs, effects, boundaries and available methods. Derive reductions where applicable, specialize as needed and run finer work selectively where a reduction is missing.

- **D34, Q26: When to refine estimates (2027-01-01), refines processes.6 and ecology.3 and applies ecology.5; promoted to case 1582.** A+B+C. Refine for consequential uncertainty. Use configurable error limits by estimator family and periodic detailed samples to measure and correct estimates.

  Links: area Processes and rules · draws on 1582 · summary Refine for consequential uncertainty. Use configurable error limits by estimator family and periodic detailed samples to measure and correct estimates.

- **D35, Q27: Retaining expensive detail (2027-01-01), refines directing.5 and applies processes.7; promoted to case 1583.** A+C. Retain representation for a configurable multiple of the relevant period. Extend deterministically while recurrent interactions make reconstruction costlier than retention.

  Links: area Directing and play · draws on 1583 · summary Retain representation for a configurable multiple of the relevant period. Extend deterministically while recurrent interactions make reconstruction costlier than retention.

- **D36, Q28: Units of parallel work (2027-01-01), refines processes.7 and applies stack.13; promoted to case 1584.** A+B+C nested. Nest persistent geographical regions and scheduled transfers, independent interaction sets per pass, and reproducible batches of like operations.

  Links: area Processes and rules · draws on 1584 · summary Nest persistent geographical regions and scheduled transfers, independent interaction sets per pass, and reproducible batches of like operations.

### Individual composition and interacting payloads

2027-01-01. Mark, on both restrictions: "When did we set those restrictions? I’m ok with not having those restrictions at all"
[History and dates](../mesocosm/design_docs/2026-08-29_elements_and_traits_memo.md#history-of-the-two-restrictions).

- **D37, per-organism composition (2027-01-01), refines bodies.5; promoted to case 1585.** An organism may have its own composition vector. Account for each quantity of matter once. Lineage and part remain available. The permission does not require a vector for every member.

  Links: area Bodies and anatomy · draws on 1585 · summary An organism may have its own composition vector. Account for each quantity of matter once.

- **D38, interactions between payloads (2027-01-01), refines ecology.6; promoted to case 1586.** Payloads may act on one another as well as on bodies. Effects follow from interacting properties. The restriction on the target of an effect is lifted, not the requirement to account for its inputs.

  Links: area Ecology · draws on 1586 · summary Payloads may act on one another as well as on bodies. Effects follow from interacting properties.

### Implementation rulings for rounds 8 to 10

2027-01-01. Mark: "I think I'm good with your recommendations on all 11, including the combinations. Let's record those and reconcile the implementation plan accordingly."

The combinations below are the final recommendations covered by this
answer. The [case record](2026-09-18_wing_design_plan.md) preserves the
questions and alternatives in summary. Q32 and Q39 were retired. Their
implementation readings add neither cases nor decisions. These eleven
answers concern general simulation, not a separate vote on genetics.

**Round 8. Identity and competition.**

- **D39, Q29: Stable realization of a life (2027-01-01), refines processes.6 and applies directing.5; promoted to case 1597.** A. At an unchanged world state, distinguishing members in any order reveals the same joint allocation, including correlated traits and carried substances.

  Links: area Processes and rules · draws on 1597 · summary At an unchanged world state, distinguishing members in any order reveals the same joint allocation, including correlated traits and carried substances.

- **D40, Q30: Competition for complete bids (2027-01-01), refines processes.8 and applies processes.12; promoted to case 1598.** A+C. Rank complete bids by opportunity, traits, condition and seeded variation. Admit compatible winners in order. Only an actual coordinator can optimize what it controls.

  Links: area Processes and rules · draws on 1598 · summary Rank complete bids by opportunity, traits, condition and seeded variation. Admit compatible winners in order. Only an actual coordinator can optimize what it controls.

- **D41, Q31: When contingencies compete (2027-01-01), refines processes.8 and applies processes.2 and directing.4; promoted to case 1599.** A+C. Primaries precede contingencies. Use only remaining and properly released resources. Established cooperation can allocate its own conditional work jointly.

  Links: area Processes and rules · draws on 1599 · summary Primaries precede contingencies. Use only remaining and properly released resources. Established cooperation can allocate its own conditional work jointly.

**Q32 retired.** [Changes of governing rule](#make-a-definition-executable)
apply D20, D21 and D23, [Processes 17](doctrine.md#processes-17-magic).
A+C is a reading, not another ruling.

**Round 9. Ecological representation and deep time.**

- **D42, Q33: Where an adult's experience comes from (2027-01-01), refines world.8 and processes.6 and applies schema.6; promoted to case 1600.** A+B+C. Distinguish comparable developmental histories, supplied starting distributions and accumulated population experience. Condition inferred proficiency on actual access and history.

  Links: area World generation · draws on 1600 · summary Distinguish comparable developmental histories, supplied starting distributions and accumulated population experience. Condition inferred proficiency on actual access and history.

- **D43, Q34: Encounters at low abundance (2027-01-01), refines ecology.4 and applies processes.6; promoted to case 1601.** A+C. Search can fail at positive abundance. Base encounters on actual exposure and search conditions; allow protection through refuges, traits and changing preferences.

  Links: area Ecology · draws on 1601 · summary Search can fail at positive abundance. Base encounters on actual exposure and search conditions; allow protection through refuges, traits and changing preferences.

- **D44, Q35: Learning better population estimates (2027-01-01), refines ecology.3 and applies processes.6; promoted to case 1602.** A+C. Founding may select versioned profiles. Allow deterministic calibration within each world across comparable structures and circumstances. Date consequential corrections.

  Links: area Ecology · draws on 1602 · summary Founding may select versioned profiles. Allow deterministic calibration within each world across comparable structures and circumstances. Date consequential corrections.

- **D45, Q36: Historical epochs and computational intervals (2027-01-01), refines record.7 and applies processes.7; promoted to case 1603.** A+C. Historical epochs can lengthen greatly. Worldsets and periods can set their length and end conditions. Adapt computational intervals within them.

  Links: area Record and history · draws on 1603 · summary Historical epochs can lengthen greatly. Worldsets and periods can set their length and end conditions. Adapt computational intervals within them.

**Round 10. Knowledge, learning and history.**

- **D46, Q37: Inquiry as an aim (2027-01-01), refines schema.6 and applies directing.7; promoted to case 1604.** A+C. Equipped subjects can seek knowledge for its own sake. Beliefs can motivate costly uncertain attempts; only actual access and observation support discovery.

  Links: area The sim's schema and saves · draws on 1604 · summary Equipped subjects can seek knowledge for its own sake. Beliefs can motivate costly uncertain attempts; only actual access and observation support discovery.

- **D47, Q38: Learning from ambiguous evidence (2027-01-01), refines record.3 and applies schema.6; promoted to case 1605.** A+C, with B available to particular learning mechanisms. Share bounded credit among plausible experiences. Some mechanisms may withhold attribution. Allow error and later correction.

  Links: area Record and history · draws on 1605 · summary Share bounded credit among plausible experiences. Some mechanisms may withhold attribution. Allow error and later correction.

**Q39 retired.** [Shared shortfalls](#derive-reliance-and-history-from-the-same-result)
apply D23 and D29 to D31, [Directing 7](doctrine.md#directing-7-arcs-and-goals).
A+B+C is a reading, not another ruling.

- **D48, Q40: Follows while a reader is away (2027-01-01), refines record.2 and directing.5; promoted to case 1606.** A+C. Campaigns retain authorized matches while readers are away. Keep personal follows private and archive permissions independent. Recheck disclosure at each read.

  Links: area Record and history · draws on 1606 · summary Campaigns retain authorized matches while readers are away. Keep personal follows private and archive permissions independent. Recheck disclosure at each read.

- **D49, Q41: When a decision can use information (2027-01-01), refines directing.4 and applies processes.7; promoted to case 1607.** A+C. New information informs the next eligible decision pass after transmission and processing. Supported reflexes and interruptions can act sooner at real cost.

  Links: area Directing and play · draws on 1607 · summary New information informs the next eligible decision pass after transmission and processing. Supported reflexes and interruptions can act sooner at real cost.

## One passage through the simulator

**Proposed.** Read this as a loop over world time. Each arrow has an owner. Environments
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

**Ruled (D8).** [E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit)
owns Opportunity, Claim, Settlement and Wake. Their fields are proposed,
not four shared Rust types already in use. A **cut** is one position in
the accepted order. The connections below show how existing owners would
use those interfaces.

* **Process → Opportunity.** Compile [rules](../shared/cosmograph/src/rules/mod.rs),
  [queries](../shared/cosmograph/src/rules/query.rs), [effects](../shared/cosmograph/src/rules/effect.rs)
  and native work by definition revision. The [chooser](../shared/cosmograph/src/directing/choice.rs)
  uses perceived options; [settlement rows](../shared/cosmograph/src/population/dynamics/rows.rs)
  need actual access. Test each against its own inputs.
* **Commitment → Claim.** [Projects](../shared/cosmograph/src/projects/mod.rs),
  [journeys](../shared/cosmograph/src/schema.rs) and agreements keep
  participants, progress, paid costs, release terms and the next check
  across cuts. They issue claims for work due now. A [goal](../shared/cosmograph/src/goals.rs)
  can change conduct without reserving goods. A claim can be instantaneous.
* **Settlement → changed facts and evidence.** At [staging](../shared/cosmograph/src/stage/mod.rs)
  or [population writeback](../shared/cosmograph/src/population/dynamics/commit.rs),
  one accepted settlement can change several facts. Pair the actual
  delta with its dated contributors [below](#explain-an-outcome-without-inventing-its-causes).
  This is a reading of the result, not a replacement settlement record.
* **Wake → due work.** A wake asks a reader to reconsider. A check can
  produce nothing. It is not evidence of an effect.
* **History → query.** Follow [everyday-life evidence](2026-12-13_everyday_life_plan.md#from-a-vocabulary-to-interactions)
  by branch, subject or dependency, interval and observer. Use
  `goals::Thread` for real goals. Rebuild other threads from retained
  evidence through [knowledge](../shared/cosmograph/src/knowing.rs) and
  [attention](../shared/cosmograph/src/attention/stream.rs).

**Proposed join.** Identify a fact at the cut where it was used: branch,
tick, command or native pass position, operation and effect address,
established subject or share of a dated population. A location or row
index cannot identify a past contribution. Carry correspondence through
splits, moves **and merges**. Identifying a dated input for explanation
does not require maintaining a revision counter on every scalar.

```text
compile(operation, version) -> possible reads, writes and guarded branches
bind(reader, extent, cut)   -> actual inputs and next check
settle(opening, claims)      -> grants, chosen branches, proposed writes
admit(validated writes)      -> changed values at this cut
    for scheduling: match old/new support to readers; revise their due work
    for history:    join actual inputs and grants to each realized change
```

Use the staged writes directly in both reductions before publishing.
The first needs keys even when there is nothing worth remembering. The
second can need gross transfers even when the net balance did not change.
Neither needs a global event bus.

## Implementation and existing work

**2027-01-01.** Cosmograph already advances one population, admits
actions, conserves stocks and replays history. The missing connection is between
**who can use something, who got it and what now depends on it**.
Today each solver answers some of those questions for itself.
Joining logs afterwards cannot give a minute action and a day of growth
the same opening supply, or recover which exchanges sustained a population.

**Reading, not ruled.** Each row gives the primary implementation home
for its decisions. Read across for existing work, the change to that work
and the missing capability. The links below give the code boundaries and
checks. Rows are not a build order. The [rulings](#decisions) govern
behavior; the proposed division of Rust work can change.

| Work and decisions | Reuse on main | Change in existing work | Missing across the system |
| --- | --- | --- | --- |
| [Definitions](#make-a-definition-executable) · D33, D20 | Process rules, effect traversal, guards, physical operators | Composition G and S7: bind methods and local rule changes to the same definitions | Coverage of native and reduced execution, maintained rule overrides |
| [Founding](#connect-founding-to-ongoing-ecology) · D13, D14, D42 | Generated forms, joint runs, starter and campaign checks | S9 and Living world W1, W4, W5, W8, W10: separate experience sources, opening and trial; resolve rates once | Conditional adult repertoires and seasonal admission on playable rules |
| [Living environments](#connect-founding-to-ongoing-ecology) · D16, D17, D43 | Cells, climate needs, host turnover, uptake and return | S9, S10 and W3: conserve transfers, derive encounters from exposure and effort | Low-density misses, regional moisture feedback and microbial continuity across hosts and ground |
| [Physiology](#physiology-in-the-shared-simulator) · D37, D38; Composition D24 to D29, D34 to D38, D44 and D45 | Form grammar, part ledgers, ports, shared genome step, personal variants and counted bodies | Composition G/M/L, S8 and daily rows: bind instructions to live parts and actual transfers | Support through injury, collection of copying debt, finite stocks, mixtures, particles and gates at each operation |
| [Movement](#carry-lives-and-work-through-changing-places) · D18, D19 | Learned roads, routes, journeys and arrival index | W7 and daily S5: separate physical eligibility from preference | Timed dispersal, itineraries and interruption across both methods |
| [Populations](#carry-lives-and-work-through-changing-places) · D3, D6, D10, D15, D34, D39, D44 | Cohort intervals, growth rows, lift, restriction and capping | Composition M/S and daily structure: carry joint variation and retained exceptions | Order-independent realization, dated calibration and source continuity across merges |
| [Due work](#choose-work-without-changing-its-date) · D7, D9, D35, D45 | Filed gates, timers, settlement windows and site protection | Simplification, daily compilation, E5 and S5.1: separate process clocks from epoch ends | Cross-domain wakes, adaptive intervals and deterministic retention |
| [Contested work](#settle-across-methods) · D4, D8, D21, D22, D23, D24, D40, D41 | Pass frames, account and meal sharing, project inputs, day reductions | E6c: bring demands together before spending and return one result | Ranked complete bids, enforceable rights and conditional allocation across methods |
| [Minds and groups](#connect-minds-to-actual-work) · D11, D25, D26, D27, D28, D46, D47, D49; Composition D30 to D33, D39 to D43 | Choices, learned weights, taste traces, explicit goals, division of a shared mind, knowledge and institutions | Composition L and Everyday life: carry intentions, faculty limits and authority into choice | Inquiry, paid vigilance, observation-based credit, conditional plans and composite continuity |
| [Reliance](#derive-reliance-and-history-from-the-same-result) · D1, D12, D29, D30 | Actual transfers, requirements and explicit obligations | Receiving processes and S4: maintain support and compare alternatives | Inferred dependence, joint substitute test and loss without an attempt |
| [Historical evidence](#derive-reliance-and-history-from-the-same-result) · D2, D5, D31, D32, D48 | Events, reports, forks, attention windows and streams | S4 and game readers: separate protected facts, belief, permissions and interest | Many-source histories, offline subscription retention and protected solver-switch attribution |
| [Execution and hosts](#what-acceptance-must-cover) · D36 | Journal, snapshots, host cuts, family replay | E2/E3, S6 and Final shape W5/W6: partition evaluation, preserve one accepted order | Reproducible parallel settlement and continuation across those boundaries |

### Where the new state belongs

**Proposed.** Keep the existing [`Genesis`, `State` and `Simulation`](../shared/cosmograph/src/simulation.rs)
split. This is also the dependency between the changes above.

* `Genesis` supplies resolved rules and initial populations. Include the
  chosen estimator versions and founding distributions with their sources. Compile
  against the effective rules, including the climate processes added by
  `Simulation::new` before validation. Retain a reference to that revision
  when a saved consequence can outlast a change of rules.
* `State` owns what can still change the next result. Extend `through`
  beyond one time per site where methods diverge. Carry outstanding
  deliveries, requirements and rights with the owning process, population,
  project or agreement. Keep experiences with the mind. An integer carry
  that changes the next award belongs here even if a cache computed it.
  So do non-derivable allocation constraints, learned population distributions,
  effective corrections, epoch progress and unprocessed observations.
* A trial runs on a separate `Simulation` and cannot train or advance the
  opening world. The live `Simulation` can discard compiled readers, active membership indexes,
  candidate lists, frames and route searches between accepted operations.
  Test the split by rebuilding them all from a saved cut, including a
  partial journey and an unresolved need. Require the same next result.
* [`Session`](../shared/cosmograph/src/history.rs) binds the branch, accepted
  order and retained evidence to that state. Store contribution links
  alongside the facts they explain. Keep campaign follow scopes and their
  matching references with the branch's retention data, apart from world
  state and the reader's local view. Do not overload `State.record`:
  [record standings](../shared/cosmograph/src/stage/staged/mod.rs)
  answer a different question. A projection can be rebuilt only as far
  back as the evidence survives.

### Make a definition executable

Extend [Composition G](2026-12-28_composition_and_behavior_plan.md#g-procedural-composition)
at rule validation. [`Process::effect_declarations`](../shared/cosmograph/src/rules/effect/kind.rs)
already walks commitments, outcomes, risks and both sides of `When`.
Retain the branch path as well as the leaf. Reuse the
[effect addressing](../shared/cosmograph/src/ecology/independence/types.rs)
where it fits. Walk the guards, computed amounts, bindings and target
queries too. A declaration covers both alternatives. Execution reports
only the one taken.

Feed the same analysis to [`Gates::of`](../shared/cosmograph/src/schedule/filed.rs),
[`framed`](../shared/cosmograph/src/schedule/mod.rs), the means a mind
could know and [`read_process`](../shared/cosmograph/src/population/dynamics/compile.rs).
Keep the evaluator authoritative. Add explicit adapters for work outside
these declarations, including growth, cells, arrivals and handback. Test
coverage by enumerating the variants and native entry points: compare
declared possibilities with actual reads and effects in diagnostic runs,
including risk, absent targets and changes of branch. A new variant must
be handled or report why it cannot run. An empty dependency set is not
a safe catch-all.

Extend [S7](../mesocosm/design_docs/2026-10-28_sim_plan.md#s7-conditions-and-modifiers)
for [magic](#let-the-games-change-and-read-that-history). Ordinary effects
use existing postings. Additional quantities need units, conservation
checks and readers. For a temporary law, resolve the applicable definition
over place and time before choosing a method.

**Q32, reading of D20, D21 and D23.** At activation, a crossing, failed
maintenance or expiry, close elapsed work under the previous rule. Keep
paid costs, completed transformations and valid claims. Each process
distinguishes requirements at initiation, during work and at completion.
Invalidate affected uses. Recheck only what remains under the new law.
Save and reload across overlapping laws, including loss of support:
a completed transfer stands, a continuing condition can lapse and an
unmet completion condition can block the result. This does not prescribe
when every biological effect tests its gates.

### Connect founding to ongoing ecology

[S9 owns the trial and handoff](../mesocosm/design_docs/2026-10-28_sim_plan.md#from-trial-to-play).
Use the final lowered repertoire and usable territory for both the
analytical test and the ordinary run. Keep requested composition fixed.
A generator floor or a compatible port does not supply food. The
[starter's](../shared/cosmograph/src/generate/starter.rs) stretched A1
rates and [WorldTime's mutualism refusal](../shared/cosmograph/src/ecology/mutualism.rs)
cannot be reconciled by selecting a different flag. Have the rule producer
derive rates and authored exceptions once. Give both schedulers the
resulting durations, quantities per interval and carries. Check a full
cycle with acquisition, upkeep, exchange, maturity, births and return
enabled together. Compare elapsed charges across split intervals and
report renewal separately from consuming founding stores.

**D42.** Keep the [sources of adult experience](../mesocosm/design_docs/2026-10-28_sim_plan.md#from-trial-to-play)
apart from that test. A founder may have a developed skill but no known
teacher. A newly available faculty supplies capacity, not practice.

**D43.** Connect [SC1](../mesocosm/design_docs/2026-10-28_sim_plan.md#sc1-the-consumers-functional-response-soil-m1)
to the [daily search and meal calculation](2026-12-24_daily_settlement_plan.md#search-before-a-meal).
Determine who actually meets before making competing claims. A fruitless
search can spend time, teach a seeker and change the next choice without
a bite. A successful encounter is still not an award.

Use the [cover and water accounts](#how-living-cover-changes-the-future)
to join landscape edits, climate, roots, hosted life and growth. Store a
transfer at the source, in transit or at its recipient exactly once.
When a watershed subdivides, apportion stocks, remap endpoints and keep
outstanding deliveries. Invalidate reach and exposure without relabelling
the air above it. A changed wind can affect a distant reader before the
next local growth turn. Follow the result back through shade, water use,
decomposition and recruitment, not just through a map update.

[Hosted turns](../shared/cosmograph/src/spread/hosting.rs) already move
quantities. Give the transferred share a population source and a habitat
in the host or outside it. Reuse descent, variation and the same extraction
rules for a community that divides, competes, disperses or outlives its
host. Derive concentration from that occupied habitat. Test host death,
soil residence, uptake by a different line and a second release. Reconcile
the original shares, descendants, losses and matter at each boundary;
a finer internal habitat must replace its portion of the coarse stock.

### Physiology in the shared simulator

**Ruled, Composition D24 to D29.** [Five instructions](2026-12-28_composition_and_behavior_plan.md#five-genetic-instructions)
express inherited biology. Linked instructions can change structure.
New substances derive from founded laws; equivalent uses need not mean
a common origin. Separate a property of tissue from a carried stock.
A felt benefit can teach without real recovery. A physically identical
signal can acquire different meanings.

**Ruled, Composition D34 to D38.** Pairing filters guide generation.
At birth account for both the inherited mutation budget and copies made.
At use, distinguish regulated demands from duplicated influence on choice.
After selecting the lot and contact, distinguish mixtures, particles and
separate deposits. Check the conditions of each operation at its own date.
[Composition](2026-12-28_composition_and_behavior_plan.md#one-contact-several-results)
defines the checks, including what outlasts a trigger.

**Built.** In new starters [Grow uses development alongside four genome row types](2026-12-28_composition_and_behavior_plan.md#where-the-implementation-rulings-stand).
Reuse the shared step, mutation controls and per-body state. A row source
does not yet identify the organ that must still be working. A reusable
dose cannot stand in for a finite holding. Connect those to admission
and settlement rather than adding an independent physiology engine.

**Reading, not ruled.** [Compile every use](2026-12-28_composition_and_behavior_plan.md#from-catalogue-to-working-body)
and bind it to the applicable revision and live support. [Catalogue translation](2026-12-28_composition_and_behavior_plan.md#translating-the-catalogue)
separates a supported construction from any one use, including
feeding. [What can go](2026-12-28_composition_and_behavior_plan.md#what-can-go)
identifies special cases that could become compiled results.
[S8](../mesocosm/design_docs/2026-10-28_sim_plan.md#s8-the-trophic-grammar-on-native)
owns what a physical exchange delivers. A single definition can connect
an internal store, a receptor, a response and the environmental stock
that reaches another body. The two organisms need not read that stock
the same way. Neither gains knowledge of its source merely by contact.

Use the [ordinary execution path](#make-a-definition-executable).
Compile the possible participants and effects once per effective recipe.
Bind actual parts, quantities, exposure, timing and learned responses
to the living subject or [represented share](2026-12-24_daily_settlement_plan.md#physiology-between-decisions).
Feed scarce inputs and competing uses to [E6c](#settle-across-methods).
Record the actual delivery, the later reaction and any perceived
consequence at their respective dates. Keep them distinct: a cue
can remain after the active substance is gone, and a harmful change
can occur unnoticed. A learned association may be wrong.

**Done when** a generated exchange can change an unattended population,
leave a trace in a place and affect later choices after the original
source has died. Follow it through a change of detail, a merge, a save
and a return to play. Reconcile moved and transformed stocks exactly.
Changing only who sensed it can change later conduct but cannot change
the transfer already made. Compare [whole worlds](#whole-world-acceptance)
for effects on renewal, substitution and inherited variation.

### Carry lives and work through changing places

[Road preference](../shared/cosmograph/src/directing/movement/roads.rs)
and [daily crossing](../shared/cosmograph/src/population/dynamics/day/crossing.rs)
need the same physical check before scoring a move. Bind displacement to
support, propulsion or a carrier, available passage, cargo and effort.
Transport can move an attached passenger without giving it the carrier's
ability. Keep colonization by offspring distinct from moving an adult.
Connect aggregate departures to [journey arrivals](../shared/cosmograph/src/journey.rs);
take travellers out of local supply until arrival. Recheck the remaining
route and prior authorization at each stop. Exercise a second leg before
the next daily boundary, a closed passage and an individual drawn out
mid-route. Compare travellers, arrivals and actual costs by route,
including [parallel borders](../shared/cosmograph/tests/border_arrivals_1057.rs).

Carry the [capabilities](2026-12-28_creature_world_brief.md#capability-inventory)
together, not as independent head counts. Extend [`lift_shared` and `restrict_logged`](../shared/cosmograph/src/population.rs), [day rows](../shared/cosmograph/src/population/dynamics/rows.rs)
and [`Stand::joins` and `fuse`](../shared/cosmograph/src/population/dynamics/merge.rs)
on **both** sides of the conversion:

* **D39.** Condition a seeded joint allocation on established lives,
  scarce abilities, obligations, relationships and the actual remaining
  population. Include correlated contents. Recover a member's share
  against that common basis, not by giving the next observer the residue
  of whoever was extracted first. Account for the combination once when
  lifted. Return it as changed or keep the bearer distinct. Preserve
  enough correspondence to answer later queries without realizing all
  members. An actual transfer can change the answer.
* Require the fallback merge as well as the preferred one to preserve
  protected differences. Pass correspondence to the record before
  replacing IDs. Test the [cap and repeated merge checks](#settle-rival-demands-once)
  with and without live obligations. Historical interest alone changes
  retained links, not the number of groups.
* Have [daily structure](2026-12-24_daily_settlement_plan.md#structure-through-the-day)
  return a capability estimate and its uncertainty to the reader. Refine
  an ambiguous share **before** it changes a grant or threshold. Compare
  matched detailed samples without spending play draws. Track errors by
  form, age, damage and estimator family, including bias across repeated
  merges. Under **D44**, start from a versioned founding profile where
  supplied. Apply dated corrections only to comparable structures and
  circumstances. Selection of detailed samples must be repeatable without
  any player looking. [Composition S4](2026-12-28_composition_and_behavior_plan.md#s4-what-to-compare)
  still tests population behavior separately.

**Extraction check.** Reproduce [the two-member cut](#findings). Lift
either first, both together and one after saving the other. Compare
holdings **by member**, joint traits, bindings, residual pool and next
physical draw. Require the same answers with storage split or merged.
Different command logs need not match. Hold the actual world and solver
history fixed; separately change a stock or advance under active attention.
Do not freeze later outcomes to pass the order check.

### Choose work without changing its date

The [current switch](../shared/cosmograph/src/population/dynamics/mod.rs)
answers whether a resident's **site** is settled. The [new question](2026-12-14_cosmograph_simplification_plan.md#when-detail-can-change)
is which method owns this process on this share through this instant.
Keep a site summary where all the answers coincide. Maintain membership
on arrival, exit, split, merge, birth and death. Replace the repeated
[resident scan](../shared/cosmograph/src/population/dynamics/rows.rs)
and scan for particular lives with those memberships. Compare the
maintained sets with a rebuilt census after each transition and reload.

Keep [Filed](../shared/cosmograph/src/schedule/filed.rs) for work it
can already find. Attach rare changes to the reader's actual reach,
including paths that might open. Keep upkeep and similarly busy work
on periods. At a change, close the old interval once, revise affected
deadlines and pass only overlapping work to [E6c](#settle-across-methods).
[E5](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e5-crossings-and-the-tier-line)
can keep the richer representation around after the interaction. Base
extensions on reproducible recurrence and work estimates. Releasing a
cache is neither death nor the end of a journey.

**D45.** [Deep time](../mesocosm/design_docs/2026-10-28_sim_plan.md#s51-adaptation-in-unattended-deep-time)
gives this scheduler two different ends: the next historical boundary
and the safe extent of the current computation. Publish a review or
epoch checkpoint at the former, not every time turnover, uncertainty or
a pending transition shortens the latter. Respect an earlier genuine
end condition, including one reached during a long advance.

The seven [world refusals](../shared/cosmograph/src/population/dynamics/compile.rs)
are a concrete integration list. A finer method can cover a gap only
where the two methods can exchange actual work. Keep refusals until that
holds; also check unsupported periodic processes and local body failures.

| Current refusal | What a method must exchange with the rest of the world |
| --- | --- |
| Counted births | Parent shares, offspring counts, inherited differences, copying costs, provision, place and first due time; compare with realized children. |
| Biological continuity | Actual descent scope, practice, work and transport through the [shared integration contract](2026-12-13_biological_continuity_plan.md#shared-integration-contract). |
| Capacity-bound spreads and item custody | Destination room, overflow routes, lot identity and access. Check both independently and together: an available quantity need not be an available lot. |
| Local reserves and root stores | Accessible source, local withdrawal, storage limit, return and fractional carry. Distinguish material inside a host from material available in soil. |
| Climate | Exposure, environmental transfers and dated changes of need at the affected extents, including during a day. |

[Biological continuity](2026-12-13_biological_continuity_plan.md)
has B1 to B4 and opt-in work from I0 and row 1. Preserve
[the pause on rows 2 to 4](2026-12-26_living_world_plan.md#order)
until the rules have a daily form. Selective minute execution alone
does not meet that condition. Use the [combined admission and wake
checks](#compile-what-can-change-and-who-can-reach-it) to expose
remaining global costs.

### Settle across methods

[E6c owns the integration](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#joining-minute-and-daily-work).
Its [contest rules](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together)
apply D40 and D41 before any method posts an award. Pass in the real
opportunity, claimants, requirements, prior rights, authorized scope of
coordination and prepared branches. Return the actual selected branch
and why competing work could not proceed. The work that crosses **out**
of that contract is just as important:

* Executing a granted action must account for the chosen method's actual
  yield, fees and waste. Return those to the source and recipient, not
  the requested quantity. Record accepted failure costs even when yield
  is zero. Rejected operations leave neither costs nor evidence.
* Give the [project](../shared/cosmograph/src/projects/mod.rs), journey,
  agreement or other continuing activity its own remaining work, held
  inputs, release conditions and next check. Reconcile them after
  interruption, succession, loss of access or expiry. An appointment
  enforced by a custom can lose its force without moving a single item.
* Return the outcome to the deciding subject through what it can actually
  learn. A spare grant, an already chosen response and another opportunity
  to deliberate are three different things. Combine [the D4 checks](#settle-rival-demands-once)
  with a conditional response and a lost right. Require the correct
  participant, one bill for each attempt and the original decision budget.

### Connect minds to actual work

[Composition L](2026-12-28_composition_and_behavior_plan.md#l-adaptive-policies)
owns faculties and learned responses. [Everyday life](2026-12-13_everyday_life_plan.md#how-an-ambition-becomes-an-action)
owns purposes and plans. Extend [choice](../shared/cosmograph/src/directing/choice.rs)
to compare the proposed next act with routine actions. Include inquiry as a possible
end (D46), even when there is no further use for the answer. When reasoning
continues, carry the unresolved intention, grounds, alternatives, time
and attention already spent into the next decision. Put incompatible
uses of that time into settlement. A predicted reply can guide a branch;
only a real reply can bind a collaborator.

Replace the single pending slot in [`Learned`](../shared/cosmograph/src/schema/learned.rs)
where the mind needs overlapping experience. Keep [taste traces](../shared/cosmograph/src/genome/memory.rs)
as a possible association, not a second award for one improvement.
Feed [learning](../shared/cosmograph/src/directing/learn.rs)
dated perceptions, outcomes and reports. Apply [bounded credit and
pass eligibility](2026-12-28_composition_and_behavior_plan.md#one-contact-several-results)
(D47, D49; Composition D39 and D40) per learner. Retain bounded associations, expectations and
revisions according to faculty. Keep personal learning,
what others can learn by observing, and [what survives into a later
epoch](2026-12-13_biological_continuity_plan.md#b3-what-an-epoch-can-learn)
distinct. Check two overlapping efforts with reports arriving in reverse
order, a false report corrected later, an interrupted thought and a
creature that lacks the planning faculty. A result withheld from that
mind cannot train it from the history index.

Apply [the same decision boundary](#give-a-choice-to-the-right-subject)
to [composite subjects](2026-12-28_composition_and_behavior_plan.md#a-subject-made-of-subjects).
Bind a decision to its current holder, authority, communication path
and time. Resolve requests, binding assignments and
shared internal state through that binding. Use [institutional admission](../shared/cosmograph/src/institutions/admission.rs)
for real collective acts. Replay across [office turnover](2026-12-13_everyday_life_plan.md#how-to-check-institutional-continuity):
an earlier report keeps its author, a revoked mandate cannot command, and
an informal faction still acts through its members. Test a severed signal
separately from revocation. The same distinction applies when a world
can itself choose rather than merely respond to forces.

### Derive reliance and history from the same result

There are three consumers of a realized contribution, with different
lifetimes. Implement them separately from diagnostics such as
[flow capture](../shared/cosmograph/src/flows.rs).

* **The beneficiary's process** updates its outstanding requirement,
  reserves and live sources from actual service. Bind to a dated share
  before [growth rows](../shared/cosmograph/src/population/dynamics/day/growth.rs)
  pool gains. Use the [bounded check and spill rules proposed here](#explain-an-outcome-without-inventing-its-causes)
  for deterioration or recovery even if nobody tries to act. Retiring
  evidence must not retire a live need.
* **The substitute check** asks the same feasibility code as settlement
  about reachable supply remaining by the deadline. Run it read-only
  with shared staff, passage and stock constraints intact. Compare
  capacity with and without the support, then estimate likely uptake
  separately. **Q39, reading of D23 and D29 to D31:** a shared provider
  shortfall is joint exposure. A person's likelihood is a forecast with
  assumptions, secured priority an entitlement, actual delivery an outcome.
  Vary priority at a fixed deficit. Asking whether an unused provider
  could substitute spends no play draws, reserves nothing and creates
  neither reliance nor a future job. Compare
  incremental checks with recomputation on retained cuts, including an
  index forced to spill.
* **The record** reduces actual causes and conditions across cuts, with
  precision and access limits. Bind a solver change to the effective
  active attention and interval, not to everyone looking at a view.
  Use [S4](../mesocosm/design_docs/2026-10-28_sim_plan.md#s4-keeping-collection-and-memory)
  for retention and collection. Keep passive follow roots separate from
  [`inspect`](../shared/cosmograph/src/simulation.rs). Test collection
  through absence, tail expiry, provider replacement and a gap in service.
  [Personal and archive follows](#let-the-games-change-and-read-that-history)
  (D48) may match the same evidence under different grants. Compare a
  retained fork without changing the original account or anyone's knowledge.

Replace net group counts in [Mesocosm readings](../mesocosm/crates/mesocosm-runtime/src/readings.rs)
with gross accepted births and deaths. Require zero for pure regrouping
and both counts for offsetting changes. Feed [the four views](#let-the-games-change-and-read-that-history)
through the same protected history, projected for the actual seat and
subject. Keep Mordial's paid pulse, Mesocosm's earned review, Eponym's
temporary delegation and the table's authorized edit distinct at input.
A change of view cannot repeat payment or carry a private explanation
to another seat.

### What acceptance must cover

**Reading, not ruled.** Put the new facts in the operation that can still
reject them. A hook on a single effect or event would miss most of the
following work. The table names the changes needed on each path.

| Boundary | Implementation and failure check |
| --- | --- |
| [`commit_resolved`](../shared/cosmograph/src/stage/publication.rs) | Capture actual effects alongside staged writes. Include geometry, travel, births, spread and custody on the paths that apply them. Exercise both the direct and candidate paths. A rejected candidate must expose nothing, even after an inner commit. |
| [Day writeback](../shared/cosmograph/src/population/dynamics/commit.rs), [handback](../shared/cosmograph/src/spatial/handback.rs), [pulse](../shared/cosmograph/src/directing/rhythm/pulse.rs), [commands](../shared/cosmograph/src/history/dispatch.rs) | Give native writes the same contribution and invalidation paths. Bind to their real source, not an invented player act. Check equal transfers in opposite directions: two contributions, zero net change. |
| [`begin` and `finish`](../shared/cosmograph/src/simulation.rs), [Session](../shared/cosmograph/src/history.rs) | Journal due positions, holds, correspondence, support, learning and retained evidence with the physical changes. Make them available to later ordered work in the candidate only. Tie command effects to the accepted entry; ordinary advancement also needs a position without a command. Fail after an earlier pass succeeded. Repeating must match a clean run. |
| [Saved image and replay](../shared/cosmograph/src/history/snapshot.rs) | Include state needed for continuation in the image and the appropriate [preimages](../shared/cosmograph/src/simulation/preimage.rs) and [witnesses](../shared/cosmograph/src/simulation/witness.rs). Rebuild indexes, scratch searches and queues derivable from it. Test each supported reader. Mark unknown past contributions unknown rather than reconstructing fictitious evidence. |
| [Recorded sections](../cosmograph-host/src/world/recorded.rs) and [family journal](../crates/isonetry/src/family/journal.rs) | Publish the accepted cut and corresponding product changes together. Force a shorter retry, a duplicate delivery, a stale cut and a section refusal. Compare accepted changes at equal world time, including save and resume on both sides of a mixed transfer. Check full replica state separately from permitted seat views. |

[Execution E2 and E3](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e2-draw-keys)
own draw identity and parallel evaluation. [S6](../mesocosm/design_docs/2026-10-28_sim_plan.md#s6-sharding-and-merge)
owns geography and crossing transfers. Partition the *same* due work,
not entire private copies of a region. Exchange scheduled deliveries,
gather connected contests across borders, batch independent evaluations
and publish in the accepted order. Retain unfinished evaluation across
callbacks privately. Test repeated opportunities by one actor at one
tick, a moved partition boundary, worker interruption and a slow renderer.
Compare the same [world and history](#whole-world-acceptance) against
serial execution, including continuations and the next decision.

### Work already underway and limits of the plan

* [Composition and behavior](2026-12-28_composition_and_behavior_plan.md)
  is on main as design work alongside existing partial implementations.
  [Final shape](2026-12-28_final_shape_plan.md) has separate integration
  work on workspace layout, body geometry, local terrain revisions, routes
  and host panels. Reconcile [the branch overlap](#findings) at integration,
  especially [body rules](../shared/cosmograph/src/rules/body.rs).
  Reuse geometry invalidation, not as a substitute for stock or authority
  changes. A route cache does not enforce a journey's eligibility.
* [W5](2026-12-28_final_shape_plan.md#w5-awake-site-shipyard-cast-revision-counted-handoffs-and-resumable-state-snapshots)
  already has snapshot work on main. Keep the ruled Shipyard home for
  realized lives separate from [E9's unresolved record storage](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e9-stores-per-component).
  A save, an awake index and a long-term record have different lifetimes.
  Neither a worker host nor that storage decision establishes parallel
  speed or browser parity.
* **Engineering still open:** how to compute stable joint draws and
  ranked awards, implement divisibility, choose search curves, bound
  estimator error, calibrate, limit deep-time steps and measure processing
  delays and retention costs. The five instructions are settled. Their
  encoding, implementation of variation, state layout, number of active
  quantities and controller design remain open. Use the
  [feature checks](#feature-targets-and-done-conditions) for each change
  and [whole-world acceptance](#whole-world-acceptance) for the result.

## Feature targets and done-conditions

These are **proposed** implementations unless marked **today** or
**ruled**. The checks are requirements, not results.

### Found a world that can change its own conditions

[Composition G](2026-12-28_composition_and_behavior_plan.md#g-procedural-composition)
owns reusable definitions (1505). Resolve the world's declared packs,
versions, seed, settings and historical assertions. Let the domain
compilers lower the same authored or generated definitions into geography,
material accounts, development, capabilities, processes and starting
distributions. Keep provenance through lowering. Validate units, sources,
bindings, clock domains, cost and effect branches and supported execution
forms before offering the resulting world to a game.

**Ruled (D13 to D16).** [S9](../mesocosm/design_docs/2026-10-28_sim_plan.md#local-support-at-founding)
screens support and tests seasons and recruitment on a copy. Preserve
the original, including its next draw. [Living world](2026-12-26_living_world_plan.md#w5-daily-populations-and-real-lifespans-on-for-new-worlds)
relates growth, consumption, maturation and environmental cycles in
world time, including explicit departures. Establish scarce competencies,
relationships and historical distinctions early; draw ordinary variation
jointly when needed. Microbial populations cross hosts and ground. A
concentration and a realized inhabitant can describe the same population,
not two supplies to draw on.

**Proposed checks and bindings:**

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
across the living catalogue. Extend the [founding checks](../shared/cosmograph/src/generate/density.rs).
Reopen identical inputs and compare ranges, obligations and accounts
exactly. Force a conflict with a protected person and require rejection
without a partial write. Vary guarantees apart from ongoing supply. Trace each established range, impossible requirement, surviving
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

**Ruled (D17 and D33).** Give each process its physical network, transfer
boundaries and available methods. Subdivide where contacts, gradients or
changes demand it. Declare inputs and effects even for native operators.
Derive reductions where applicable; allow specialized methods and
selective finer execution. A missing reduction is different from an
unrepresentable rule.

**Index overlapping extents, not a containment tree.** The same microbial
line can occupy bodies and soil; a body spans contacts; a lineage crosses
habitats; a habitat supports many lines. A catchment, wind path, road,
office jurisdiction and remembered territory need different intersections.
Join candidates by relevant channel and extent, then test actual passage,
direction, capability, contact duration and reachable fractions during
the window. A shared stock has one owner even where its extent overlaps
several queries. [One world at several resolutions](2026-12-14_cosmograph_simplification_plan.md#one-world-at-several-resolutions)
owns the accounting.

**Ruled (D9).** Set resolution by process category and refine the work
linked by actual dependencies. Keep the followed site's minute protection
and the [seat rule through downtime](2026-12-28_final_shape_plan.md#time-votes-and-full-replicas-d17d20).
A history follow is still passive. One clock orders the results.

**Proposed implementation of D33.** Make [daily admission](../shared/cosmograph/src/population/dynamics/compile.rs)
answer for a process, affected share and interval, rather than infer
support from a world switch. Map each periodic and native operator to
its inputs, writes, possible boundaries and supported methods. Include
effects conditional on a failed attempt. Start from the due readers
and follow the claims that can change their answer before the next
boundary. Stop at an independent balance, a sufficient estimate or a
dated delivery. Reopen the affected work on arrival. If a coupling
cannot be separated, include all of it even across sites. Do not clear
a global refusal until all affected work has a valid owner.

**Cost constraint.** The older [E1 probe](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e1-waking)
put the ceiling at 14% of scheduling. Strain, upkeep and hazards
wrote almost every member every tick. [Execution D11](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#decisions)
dropped a proposed re-choice cache for a saving estimated at 0.6 of 93.6 seconds. Neither measured
today's hourly and daily solver. Sparse changes between places could
avoid broad work there; daily batching could also leave less to save.
The earlier results argue against inferring a speedup from fewer checks.
Keep D11 in force.

**Ruled (D7).** Index rare changes, arrivals and threshold crossings.
Frequent work runs on its own clocks. Capture evidence at settlement.
A balance can change every tick and support an explanation without
every write invalidating the schedules of all potential readers.

**Proposed.** Extend [filed gates and timers](../shared/cosmograph/src/schedule/filed.rs).
For a changed passage, find readers over the old and new footprint.
Include possible habitat and passage, so a missing partner can become
reachable. For periodic upkeep, read the balance when due. When a
withdrawal crosses a requirement for another process, wake that reader
at the crossing, not on every earlier debit. If a crossing cannot be
predicted safely, check on the writer's clock or split the interval.
Capture actual transfers at settlement even when the threshold never
changes. Retain them at the precision the record requires.

1. Find the next boundary from due passes, arrivals, expiries, seasonal
   changes, predicted threshold crossings and pending contact. For a
   constant rate, integrate to that boundary carrying the fractional
   remainder. If rates interact or may cross a consequential limit inside
   the interval, split there or retain the finer evaluation.
2. Close elapsed exposure under the old facts. Apply the admitted change
   at its ordered boundary. Query both old and new footprints, including
   paths depending on a changed edge and downstream arrivals. Recheck
   changed predicates; discard timers whose basis changed. Coalesce
   duplicate wakes on the same reader, extent and date.
3. Recompute a reader's next possible change. Loss of access is effective
   now; a slow reader need not run its full process now. Schedule the
   earliest affected decision or threshold. Preserve the world's pass
   order. A feedback cycle needs a later pass or elapsed time. Refuse
   runaway work atomically rather than truncating its consequences.

**Done when** [scheduler tests](../shared/cosmograph/tests/schedule.rs)
compare indexed work with exhaustive evaluation of the same model.
Require identical accepted outcomes, deadlines and draws. Include
missing partners arriving, topology splitting and rejoining, brief
windows entirely between two daily readings, stationary
resources under moving ranges and a clock boundary with no writer.
Extend [ring tests](../shared/cosmograph/src/population/dynamics/tests/rings.rs)
to change one category's resolution across a site boundary. Check that
a coupled reader sees the transfer once, unrelated work in the same
place keeps its period and a followed site keeps its minute turns.
Exercise the seven refusal categories separately and together, recording
which operator ran or why the combination still cannot run.
Unrelated sleeping regions add storage, not minute work. Against the
current filed scheduler, hold command histories and detail fixed across
quiet, high-turnover and disrupted regions. Measure index maintenance,
false wakes, scans, resident bytes and total time per simulated day.
A lower wake count alone establishes no speedup.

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

**Ruled (D46, D49).** Curiosity, experiment and inquiry can motivate
uncertain, costly action. Received information counts from the next
eligible decision pass after transmission and processing. A wake is not
an extra turn. A supported reflex or interruptible undertaking can
respond sooner at its own cost. A committed action cannot be retracted.
Keep contact tests due even while deliberation sleeps.
**Composition D39** lets an urgent signal move a capable mind's next
deliberation forward at its expense. Preserve the spent opportunity,
recovery and the value of vigilance even when a place runs by the day.

**Ruled (D11).** An ambition can be unprecedented (1345) without its
owner knowing a route to it. Only a mind with the inherited or developed
faculty can work back from known effects to an untried strategy. Others
can still learn, associate and act.

**Ruled (D25 to D27).** Extended reasoning competes for world time and
attention. A capable subject can continue a routine through it or lose
the thread under interference. Plans can branch on expected responses.
Only real communication and agreement make a plan shared. [Composition L](2026-12-28_composition_and_behavior_plan.md#l-adaptive-policies)
distinguishes outstanding experiences, decaying credit and reinterpretation.
The mind determines which apply. **D47** bounds credit for an ambiguous result among
plausible experiences. A mechanism can defer attribution. A mistaken
association can persist even after reflective judgment changes.
**Composition D40** compares expectation with what the subject could
observe. Distinguish observed absence from an expired window. Learning
a sequence and its steps does not multiply a single reward.

**Proposed.** Use the [subject's model](2026-12-13_everyday_life_plan.md#how-an-ambition-becomes-an-action),
not the full index of possible effects. Bound the search by the faculty
available now. Keep the desired result, believed means, unmet conditions,
sources and uncertainties separate from the real inputs to the next act.
Offer that act to [`consider`](../shared/cosmograph/src/directing/choice.rs)
against routine responses. Reconsider at an eligible pass on new evidence
or incapacity. Discard the search when its grounds change. Keep a continuing intention
and its believed prerequisites if they affect later choices; a learned
[act weight](../shared/cosmograph/src/schema/learned.rs) cannot represent
them. A fact the subject cannot know can block execution without
changing its beliefs. An analytical dependency query (D12) is not a sense.

**Bind agency independently of detail.** For each decision, name the
subject, the domain it controls and the interval. Distinguish a body,
a shared mind, a member acting under a request, a true collective and a
statistical grouping. The last estimates activity; it acquires neither a
mind nor a right to speak. A world may have agency under its rules. A
watershed ordinarily has flows.

* **Ruled (D28).** Use real channels. A component can receive an action
  assignment within actual control. Internal state can be shared only
  where the organization supports it. A law neither moves a limb nor
  gives its author a citizen's observations.
* **Ruled (Composition D30 to D33).** Members can [constitute the subject above them](2026-12-28_composition_and_behavior_plan.md#when-agents-make-another-agent)
  by sustaining a way to perceive, decide and commit shared resources.
  Their interests may conflict or their reinforcement may align. Follow
  organization and supported state across turnover. Distinguish independent
  membership, fusion and asymmetric incorporation. Preserve the origins of
  conflicting memories without promoting either account to world fact.
* **Ruled (Composition D41 to D43, 1411).** [Date and identify the subject](2026-12-28_composition_and_behavior_plan.md#a-subject-made-of-subjects)
  by the first report answered with a decision and subsequent continuity.
  Check mutual obligations and access to memory across faculties. Carry
  unresolved experience through real division and distinct habits through
  fusion. Neither follows from a population storage operation.
* **Reading, not ruled.** Borrow [TAG's interface between levels](https://arxiv.org/pdf/2502.15425#page=4).
  The reports, available actions and results of that subject come
  from the members' real organization. A binding procedure among them
  can itself be the higher policy. Count the resulting commitment once,
  whether the procedure is distributed or a supported coordinator
  decides. Signal delays and due work run on world time.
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

**Who can play the world?** [World 4](doctrine.md#world-4-the-world-is-a-generative-entity)
and cases 1010, 1079 and 1248 distinguish three settings. In one, fields
and processes alone produce events. In another, the GM or the world's
disposition can also direct those processes through ordinary intents.
In the third a world mind has its own goals and chooses. Its temperament
responds to what happens to the world, its cycles and epochs, not the
identity of its inhabitants. The world's agency is its storyteller.

**Proposed:** bind world acts to the saved setting. Give a choosing world
the observations its rules admit, its own decision period and the levers
it actually has. Submit a change in weather, disease pressure or a cycle
through the affected process. Changing wind redirects subsequent transport;
it cannot create water or rewrite yesterday's rain. Retain the initiator
and accepted forcing separately from downstream effects. Test the same
request in all three settings, including missing authority and an exhausted
source. Reading a story supplies neither an intent nor a reward.

**Done when** severing a signal changes coordination without conferring
knowledge, a member can resist a request, and replacing the decisive
specialist can fail despite unchanged headcount. Distinguish drift,
constitution, operation and actual provision. Trace a practice through
turnover, loss, revival from a record and reconstruction from traces.
Extend [goal tests](../shared/cosmograph/tests/society_goals.rs) with a
severed report path: compare dated adoptions, actual work and delivered
reports, requiring zero credited lessons or orders from an absent signal.
Vary planning faculty and knowledge independently. Only the equipped,
informed mind can derive a previously unperformed combination. Withhold
an intermediate effect: the search must not discover it from the true
rules. Check that a denied request spends only the costs actually incurred
and leaves the proposed later steps unexecuted.

### Settle rival demands once

Use [Processes 7 and 8](doctrine.md#processes-7-time) and [daily
settlement](2026-12-24_daily_settlement_plan.md#the-model). A simultaneous
pass reads one opening state. Ordered passes may see previous commits.
Minute work at a followed site, hourly rings and distant days are ways to
do due work in eligible worlds, not independent owners of elapsed time.

**Ruled (D18 and D19).** Require the actual means of displacement, not
a mobility class or motive. Distinguish a body travelling from a range
shifting by reproduction or cooperation. Schedule arrivals independently.
Check current conditions at meaningful stops; a chosen itinerary can
continue without another deliberation. Preserve transit and exceptional
journeys in population flows. See [the current daily limit](2026-12-24_daily_settlement_plan.md#open).

**Ruled (D21 and D23).** Settle at the actual interaction and resume the
remainders. Schedule transfers fixed in advance between otherwise
independent processes. Only inseparable coupling temporarily takes the
finest participating clock. Secure only actual reservations, occupied
time and committed participants; future needs compete. Apply queues,
appointments and priority rights through their real enforcement.

**Gather.** For each affected interval group claims by overlap on a
source, occupied space, passage, participant or exclusive time. Include
earlier reservations and work already under way. A transfer and the time
to perform it form one bid on all required resources. If a fine contact
intersects an unfinished coarse interval, settle the elapsed portion
before it and join the conflicting claims at the common boundary. Do not
settle the whole day and then insert the contact.

**Ruled (D4).** Each process declares whether an unused share is
available to another eligible claimant in the same opportunity.
Expiring access does not destroy unspent matter.

**Ruled (D22, D40, D41).** Rank incompatible complete bids by actual
opportunity, condition, traits and seeded variation. Settle compatible
winners in rank order. An indivisible act gets all inputs together;
only expressly divisible work scales. Respect yield, sharing, trade
and secured rights. Primaries precede contingencies on the remainder,
including only releases permitted by D4. A real coordinator may optimize
what it controls, including joint conditional work within an established
undertaking. Outsiders still compete under the ordinary rules.

**Proposed check.** Exercise [E6c's contest](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together)
across different methods and partitions. Retain distinct full, partial and
failed results with their original costs. Neither splitting a storage row
nor moving a worker boundary adds a chance.

**Ruled (D24).** An unsuccessful actor can follow an already selected
branch of the same undertaking or respond with a timely reflex or
trained contingency. Preserve its decision budget. Charge each actual
attempt against remaining time and stocks. Passing an unused share to
another claimant under D4 does not authorize another choice by the loser.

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
at a bottleneck may need fine accounting.

**Ruled (D10 refining D3).** Estimate a background population's physical
capabilities statistically by default, using form, age and holdings.
Retain functional distinctions as needed, down to anatomy where a
summary fails. An approximation may diverge; it cannot erase established
injury, a particular life, material balances or a binding difference.
Equal tissue alone cannot certify equal light capture, locomotion or
reach. See [daily structure and the cap](2026-12-24_daily_settlement_plan.md#structure-through-the-day)
and [Composition S](2026-12-28_composition_and_behavior_plan.md#s-behavior-across-scales).
Changing the model differs from repacking the same state.

**Ruled (D34 and D35).** Refine before consequential uncertainty changes
a distinction, threshold, allocation or opportunity. Apply estimator-family
limits and [periodic detailed checks](2026-12-24_daily_settlement_plan.md#structure-through-the-day)
as well. Retain costly representation under [E5](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e5-crossings-and-the-tier-line)
by relevant period and recurrence. Keeping a body available cannot prolong
its life, its eligibility or a particular solver's authority.

**Today.** Daily settlement [protects identities](../shared/cosmograph/src/population/dynamics/commit.rs)
through [`band_identities(true)`](../shared/cosmograph/src/band.rs),
including legend participants and record holders. [`Daily`](../shared/cosmograph/src/population/dynamics/mod.rs)
defaults to 64 groups per place. Protected groups count. If eligible
merges run out, [`cap`](../shared/cosmograph/src/population/dynamics/merge.rs)
reports `over_cap`. A merged interval gets new IDs. Its pooled stock
cannot say which prior share contributed which amount.

**Ruled (D6).** A historical reference alone keeps the source share
and its contribution, not a live population group. Keep obligations,
protected identities and distinctions required under D10 intact. A history
follow therefore cannot consume a group slot or prevent a legal merge.

**Proposed.** At writeback, before retiring source intervals, link
each dated share to the new interval with count and transferred balances.
Keep the link with the retained evidence, outside the live identity set.
Compose links over splits, moves and repeated merges. Trace quantities
only to the precision retained: after mixing, do not identify a particular
survivor from a proportion. Collect unreachable links under Record 2.
If a binding distinction cannot survive a merge, keep the exception
and count any excess over the cap.

**Done when** concurrent fine and coarse consumers cannot spend the same
meal, teacher, crossing or interval twice. Interrupt and resume on either
side of a due instant, during travel and after a partial exchange. Compare
the balances, protected lives, progress, next deadlines and evidence
**exactly** with uninterrupted execution of the same model. Extend
[scheduled meals](../shared/cosmograph/tests/scheduled_meals.rs) with
two bids on one unit. The winner loses required access, the other
remains eligible. Vary only D4: one transfer if allowed, zero otherwise,
with identical sunk costs and no repeated draw. Reverse input order and
require identical results within each rule. Extend the [cap tests](../shared/cosmograph/src/population/dynamics/tests/world.rs)
with split, move, merge twice, save and draw out. Reconcile every
retained source count and balance exactly. Require the same protected
distinctions and commitments under a cap of one and the default. Measure
peak excess groups separately from bytes of retained links. Vary only
the historical reference and require identical live groups, merge choices
and cap tallies. Replace that reference with a binding obligation and
verify that its actual bearer and outstanding work survive.

### How living cover changes the future

This is a dependency trace through the proposed operators. It specifies
which joins the engine must support, not which neighbors a world will
generate. [**Waking Mars**](https://www.gamedeveloper.com/design/road-to-the-igf-tiger-style-s-em-waking-mars-em-) makes [one species support
another](https://store.steampowered.com/app/227200/Waking_Mars/).
Extend that idea to the [whole food web](../mesocosm/design_docs/2026-11-02_ecology_from_bodies_brief.md)
by letting several processes read **the same physical change**.

**Today.** [Ecology](../shared/cosmograph/src/ecology.rs) credits
`sim:energy` from sunlight. [Climate needs](../shared/cosmograph/src/climate.rs)
read a water condition; that reading is not a conserved atmospheric store.
[Daily compilation](../shared/cosmograph/src/population/dynamics/compile.rs)
refuses climate. The three-year [persistence figures](#findings) do not
qualify that combination.

**Ruled:** living cover can change rain downwind (1428). **Proposed
accounting:** use [S9's regional balance](../mesocosm/design_docs/2026-10-28_sim_plan.md#s9-worlds-that-demand-different-strategies)
and [landscape connectivity](2026-12-20_isometer_landscape_plan.md#regional-geography-and-voxel-edits).
Isometer supplies geometry and connections. Cosmograph owns quantities,
not the weather display or the map.

| Quantity | Owner and units | Stored state and transfer |
| --- | --- | --- |
| Soil and basin water | Cosmograph's local material accounts, integer units of `world:water` mass. [Cell density](../shared/cosmograph/src/cells/rules.rs) converts filled volume to mass. | Finite water held by a soil volume or basin, capacity and pending flows. Debit uptake, evaporation and outflow at source. Fine cells replace the corresponding coarse amount. A connected sea is a supply boundary; account separately for exchange and isolated water ([World 7](doctrine.md#world-7-the-volume-is-the-worlds-body)). |
| Atmospheric moisture | S9's regional air and wind processes, the same mass units. | Store available water by region and directed transfers by quantity, departure and arrival. Evaporation and transpiration credit air from actual withdrawals. Wind debits origin into transit. Only arrived mass can rain out into surface accounts. |
| Light and capture | [Ecology 5](doctrine.md#ecology-5-light-and-life) and [WR1](../mesocosm/design_docs/2026-10-28_sim_plan.md#wr1-light-credit-as-a-world-rule). Dimensionless illumination and intercepted fractions; integer `sim:energy` credits per tick. | Derive illumination from rules, place and time. Estimate interception under D10 or use retained layout where necessary. Keep the spendable energy balance and fractional carry, not a second light stock per plant. Split incident supply among surfaces before crediting capture. |

For an unattended region, integrate only to the next changed cover,
capacity crossing, wind change or arrival, splitting a day when necessary.
Carry integer remainders and pending water across the boundary. Read
the resulting exposure at each local growth or dormancy turn. Until
the daily operator can account for these exchanges, report the unsupported
combination. Measure long spans with climate enabled separately.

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
another process masks it in the final population total. Extend
[flood accounting](../shared/cosmograph/src/cells/tests/flood.rs) and
the S9 wind reversal check. At every cut require zero unexplained mass
across stores, bodies and transit after boundary exchange. An isolated
dry source contributes zero; in-flight rain cannot be spent. Repeat
across a save and changed spatial partition. Compare the same accepted
flows exactly; compare different ecological models as [below](#whole-world-acceptance).

### Explain an outcome without inventing its causes

**Ruled (D31).** Date actual roles: supplied, enabled, constrained,
displaced, interrupted or maintained. A counterfactual uses an isolated
fork of retained state. Its result is not evidence of what happened here.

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

**Ruled (D1).** Record consequential losses **and recoveries** of
established dependencies independently of goals, attempts and witnesses.
Do not enumerate everything a body might ever do.

**Ruled (D12).** Discover undeclared reliance from actual interactions,
including autonomous exchanges outside anyone's view. Repetition can
show a habit without showing dependence. Check real substitutes for
established support in the running world. Explore potential dependencies
beyond that only as an analytical query.

**Ruled (D29 and D30).** Establish reliance when actual use, outstanding
requirements and alternatives show that losing support would impair the
function. One use may suffice. Preserve partial, seasonal, occasional
and indispensable reliance. Test capacity jointly. Report what could
physically replace the support separately from what is likely given
relationships, reliability and willingness. Neither forecast is consent.

**Proposed: discover from work already done.** At a realized transfer,
service or exposure, the owner of the receiving process joins the
beneficiary or share, function, due window and amount actually used to
its source. Reduce repeated contributions into the current support for
that function, carrying mixed shares under D6. Use the receiving rule
to test what the beneficiary needs, how long its reserves last and
what portion could still be supplied in time. A binding requirement
or commitment can already establish the need. Repetition alone cannot.
Where the evidence is incomplete, report observed use and uncertainty
rather than inventing necessity. Registration is independent of attention.

For example, [compatible ports](../shared/cosmograph/src/ecology/mutualism/partners.rs)
only identify candidates. Join [daily exchange](../shared/cosmograph/src/population/dynamics/day/growth.rs)
at the actual quantity given and received after fees, before rows are
pooled. Do the equivalent at ordinary [transfers](../shared/cosmograph/src/flows.rs).
A second provider sharing the same depleted store cannot cover both
claims. Keep the loss of a source, the resulting shortfall and subsequent
harm distinct even when they occur in different generations.

* Coalesce to at most one standing check per distinct **dependent share,
  required function, extent and decision window** in that live state.
  Store the last feasible share, limiting fact and next deadline. Owners
  share checks with identical conditions. Query alternatives by current
  reach on change, not a permanent row per possible route or provider.
* On a relevant change or expiry compare what could arrive in time
  before and after it. Distinguish loss of a means, lost redundancy,
  last access, partial recovery and a restored function. Preserve a
  coarse interval when that is all the model supports. A closed window
  is neither a refusal nor an act passed over. [Directing 7](doctrine.md#directing-7-arcs-and-goals)
  dates discovery and reconsideration separately.
* Rebind on movement and succession. Keep failed support while reliance
  persists, so a return is visible. Retire the check when the need ends.
  Limit the **index**, not the number of real dependencies. If its
  configured row or byte budget fills, mark the affected partition for
  a batched scan of the owning records at each relevant boundary, including
  deadlines. Finish before publishing; never drop a loss or silently
  postpone it. Report peak rows, bytes, scanned records and spills.
* For an analytical query, bind possible providers to a specified
  world cut, extent, function and horizon. Return possibilities, limits,
  assumptions and unknowns under the caller's grants. Discard scratch
  work. Do not register a relationship, reserve capacity, consume a
  world draw, inform a mind or add an event.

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

**Done when** a shared loss, simultaneous contributions and a season
of offsetting gains and losses can be explained at the warranted
precision. Remove a merely consulted fact from the explanation; remove
one true contributor and detect the missing support. Compare unlimited
indexing, one available slot and scanning alone. Require identical losses, recoveries, due dates and
accepted state through an unwitnessed closure, a substitute arriving
too late and a reopening. Include a merely possible use that never
became a dependency. Rebuild after collection without attributing an
attempt to anyone. Hold repeated use fixed and vary reserves, shared
capacity and delivery dates. Detect an unwitnessed loss without a goal or
agreement. An on-time substitute can prevent the shortfall. Run potential
queries between the same commands and require identical state, histories,
knowledge, future work and draw keys, with private providers still hidden.

### Let the games change and read that history

Keep four questions separate: what happened, what this mind could know,
what this seat may inspect or do, and which permitted changes warrant
attention. Use [held observations and reports](../shared/cosmograph/src/knowing/statements.rs),
[care profiles](../shared/cosmograph/src/attention/care.rs) and the attended stream. Filter
before ranking, aggregating or following links. A seat cannot discover a
secret by a changed badge count, an unavailable button, a hidden causal
parent or a pause. Expose only the visible exterior on sight; internal
inspection needs its own grant.

**Ruled (D2, D32 and D48).** A follow can track an entity, lineage, place or
institution through its actual continuity, a function or relationship
through changing parties, or a condition or question across gaps and
recurrence. Losing a provider need not end a function. An interruption
in the function need not end the question. Authorized subscriptions retain matches
in the campaign during absence. Private follows need not be public.
Institutional and campaign archives have independent permissions.

**Proposed retention path.** To follow a migration,
relationship, practice or changing forest, bind the reader and permitted
scope to the current branch and start cut. At each acceptance retain
references to matching evidence at the detail produced. Share bounded
summaries across readers. This is a [record](doctrine.md#record-2-three-tiers-of-keeping)
root, not a [play pin](../shared/cosmograph/src/attention/care.rs) or a
reason to prevent a population merge. Store the support outside the live
scheduler and its identity set. Earlier history uses surviving evidence
only. Resume from the saved cut. On unfollow release this root alone;
on every read recheck disclosure. A daily estimate stays a daily estimate.
Test departure before a provider changes, loss of the original permission
during absence, and return after collection. Compare each permitted
projection, including hidden counts, with a connected reader under the
same grants. Removing one root must leave independent archives intact.
Require unchanged simulation work, solver selection and facts.

**Ruled (D5).** When active attention changes the solver, keep the
switch and the attention responsible as protected contributing evidence.
It explains which model ran. It does not establish what would have
happened under another model or make the observer the actor.

**Proposed.** At the effective switch, link the branch, cut, affected
sites and previous and new models to the admitted [window commands](../shared/cosmograph/src/attention.rs)
and responsible participants. Link subsequent settlement intervals to
the model in force. Two seats can hold one site awake. A redundant pin
is not another switch. On release, distinguish the command date from
the later expiry of the buffer and check other reasons to stay awake.
Disclose each link only to authorized readers; a public consequence
does not disclose a private observer.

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
not its resolution.

**Ruled (D20).** Distinguish ordinary effects, additional world-specific
conserved quantities, fields and ecological requirements, and temporary
rule changes. The latter require bounded extent, precedence, upkeep and
expiry. [Magic](doctrine.md#processes-17-magic) names the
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

**Done when** two seats can give different supported accounts of
one history. Compare with and without a history follow: retained evidence
may differ, but decisions, draws, tier changes, due times and physical
state must match exactly. Extend [attention](../shared/cosmograph/tests/attention.rs)
and [rings](../shared/cosmograph/src/population/dynamics/tests/rings.rs)
with two seats pinning and releasing one site across a save. Require
the same tier transitions on replay, zero disclosure of another seat's
private activity and no switch for a redundant pin. Check the dated
support for each actual switch, including a delayed release. Reject an
explanation that credits a viewer with a creature's decision. With different
active commands use case 1508. Let people die, change the sustaining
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

**Ruled (D36).** Persistent regions provide locality and exchange scheduled
transfers. Interactions determine what can run independently within a
pass, even across boundaries. Batch like work within that constraint.
Require identical accepted results across native threads, browser workers
and a single resumable worker. Vector or GPU paths qualify only under
that same contract.

**Proposed.** Batch Rust work by due time, process, form and intersecting extent.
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

**Done when** [snapshot restore and replay](../shared/cosmograph/src/history/snapshot.rs)
and authorized handoff agree exactly on accepted order, balances,
pending work and retained evidence after long advances, interruptions,
edits and pauses. Include a history follow that straddles a save and
an arrival due immediately after it. Show actual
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
* **Test the interfaces together.** At a contested transfer across regions
  compare the scheduled and interacting paths where both are valid.
  Cross a boundary mid-journey, interrupt a conditional plan and let
  spell support expire during a change of detail. Require the same
  accepted order, effort, transit and due work across host partitions.
  Withhold a delayed report: actual deliveries must stay unchanged
  through the cut, while only informed minds may revise their beliefs.
  Follow identity, service and condition across the same provider loss.
  Require distinct answers without changing the underlying run.
* **Carry the same world through deep time.** Vary internal subdivision
  around real reviews and a change of historical period. Check checkpoint
  dates, adaptation opportunities, dated corrections and the next draw
  across save and continuation. Turn passive subscriptions on and off:
  require unchanged calibration samples and world outcomes. Reverse
  extraction order at fixed cuts, including rare specialists. Record
  search failures separately from lost contests and missing habitat.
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
  demand identical paths. For the [four measures of web health](doctrine.md#ecology-3-the-webs-health)
  use the saved world's declared limits. Report the seed set, horizon,
  denominators, spread and failures. A missing bound leaves a measurement,
  not a pass. Hold active attention commands fixed when testing camera
  independence. Measure cost on the same active worlds.

## Findings

**2027-01-01 · Rounds 8 to 10.** [Daily meals](../shared/cosmograph/src/population/dynamics/day/meals.rs)
clamp the calculated turns to at least one after positive supply and turns;
the bid and final award can still be zero. [Deep adaptation](../shared/cosmograph/src/directing/interim/deep/adaptation.rs)
reads `epoch_ticks`; [Session](../shared/cosmograph/src/history.rs) checks
epoch multiples. Neither is adaptive historical scheduling. [Attended
events](../shared/cosmograph/src/attention/stream.rs) filter existing events
by visibility and interest, not standing retention during absence.

**2027-01-01 · Physiology.** [Current data and limits](2026-12-28_composition_and_behavior_plan.md#findings)
distinguish shared inheritance, port compatibility, an immediate defence
reading and act-based credit from the common language and learning paths
in cases 1587 to 1592. The [implementation audit](2026-12-28_composition_and_behavior_plan.md#implementation-audit-2027-01-01)
also distinguishes existing division from general continuity. The rulings
do not establish runtime behavior or performance.

**2027-01-01 · Implementation audit.**

* The declarations in [Query](../shared/cosmograph/src/rules/query.rs),
  [Effect](../shared/cosmograph/src/rules/effect.rs) and
  [Command](../shared/cosmograph/src/history/command.rs) span 37, 41
  and 61 variants respectively. These are inventories, not three sets
  of schedulable processes. The [effect walker](../shared/cosmograph/src/rules/effect/kind.rs)
  already descends into both arms of a conditional. The [ecology
  address](../shared/cosmograph/src/ecology/independence/types.rs)
  distinguishes phase and path. Neither declares all reads or reports
  which branch actually supplied a later result.
* [S9's two founding paths](../mesocosm/design_docs/2026-10-28_sim_plan.md#from-trial-to-play)
  differ on which state goes to play. [E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#joining-minute-and-daily-work)
  identifies the separate grants on either side of the minute/day boundary.
* **Active inspection order.** [`lift_shared`](../shared/cosmograph/src/population.rs)
  assigns the lifted member what remains after integer shares for the
  intervals on either side. Reversing two same-tick inspections of a
  two-member group with three pooled units switched later individual
  holdings from 12 and 11 to 11 and 12. Total matter was identical.
  Repeating the original order reproduced the original holdings.
  Unlike passive following, reversing inspections changes the command
  history. Repeating one order tests repeatability; the difference
  between orders at that unchanged cut is the gap under D39.
* [`commit_resolved`](../shared/cosmograph/src/stage/publication.rs)
  can still fail after an inner commit, and [handback](../shared/cosmograph/src/spatial/handback.rs)
  also calls `commit` directly. [`command_inner`](../shared/cosmograph/src/history.rs)
  appends its entry after `recorded` succeeds. `advance_recorded` uses
  an outer journal around epochs. [Host advance](../cosmograph-host/src/world/recorded.rs)
  can retry a shorter span on an operation-budget refusal. These are
  distinct boundaries for recording and publishing evidence.

**2027-01-01 · Rounds 2 to 7.** The [journey index](../shared/cosmograph/src/journey.rs)
has scheduled arrivals. [Daily movement](../shared/cosmograph/src/population/dynamics/day/crossing.rs)
uses mood, due turns and destination choices; it does not implement
general multi-leg journeys. [Projects](../shared/cosmograph/src/projects/mod.rs)
support reserved inputs. [Frame](../shared/cosmograph/src/schedule/frame.rs)
allocates accounts and meals, not arbitrary all-input bids. A selected
[blocked meal](../shared/cosmograph/src/directing/pass_start_tests/empty.rs)
does not reopen ordinary choice. That remains a control for D24.

[Learned](../shared/cosmograph/src/schema/learned.rs) holds one optional
pending act and time. [Vitals](../shared/cosmograph/src/genome/vitals.rs)
separately keeps recent smells and learned preferences. Neither stores
the expected outcome and observation coverage. [Session forks](../shared/cosmograph/src/history.rs)
provide a starting point for comparisons, not a complete causal record.
Neither these paths nor the existing checks below demonstrate recursive
control, sustained rule overrides, calibrated estimation or parallel parity.

**2027-01-01 · Implementation boundaries on main.**

* [`followed` and `minute_places`](../shared/cosmograph/src/population/dynamics/mod.rs)
  select sites. [`plan`](../shared/cosmograph/src/population/dynamics/compile.rs)
  can reject daily work globally for [seven feature categories](2026-12-24_daily_settlement_plan.md#the-model)
  before individual process support is considered. Those are different
  from a particular body failing local admission. The `final-shape`
  integration branch has site-local geometry revisions in
  [`site_geometry.rs`](../shared/cosmograph/src/spatial/site_geometry.rs)
  where main still keys on a terrain digest. Reuse that invalidation
  work on integration. Geometry freshness does not settle D9.
* The `composition-behavior` branch is already in main. The separate
  `final-shape` branch uses 1545 to 1551 for different cases. D10
  amends **main's** 1551 (physical structure), not the branch's 1551
  (edit authority). Reconcile those citations by subject on integration
  and regenerate the registers under [DOC_POLICY](DOC_POLICY.md#11-decisions-and-doctrine).
* [`Row`](../shared/cosmograph/src/population/dynamics/rows.rs) already
  carries tissue, bite, a canopy curve and knowledge. The [measured
  layout discrepancy](2026-12-24_daily_settlement_plan.md#structure-through-the-day)
  calls for qualification, not blanket reconstruction or acceptance.
* [`serves_need` and `consider`](../shared/cosmograph/src/directing/choice.rs)
  match effects to needs and score candidate actions. `schedule::plan`
  prepares execution, not a creature's strategy. Neither establishes D11.
* [Flow capture](../shared/cosmograph/src/flows.rs) is opt-in. Daily
  exchange updates row gains, losses, ground and tallies. Neither port
  compatibility nor a net tally identifies continuing reliance. D12
  needs accepted contributions from both paths even with capture off.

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
  and [growth timing](../shared/cosmograph/src/population/dynamics/day.rs) still lack the
  [qualified background representation](2026-12-24_daily_settlement_plan.md#structure-through-the-day) (D3 refined by D10).
  Regional moisture feedback and dependable cross-model support remain work.
* **Persistence.** In the [December 27 W4 comparison under living-world D7](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-27--d7),
  27 of 28 unattended starters with microbial return were occupied at
  three years and 16 retained at least half the founding population.
  Without return the counts were 24 and 10. These are historical outcomes
  for those rules, not survival requirements, new measurements or evidence
  for coupled climate.
* **Scheduling.** [Passes](../shared/cosmograph/src/schedule/mod.rs), [opening reads and shares](../shared/cosmograph/src/schedule/frame.rs)
  and `Filed` already schedule and arbitrate real work. `Changed::between`
  compares entity facts, not every spatial or social dependency.
  [`lift` and `restrict`](../shared/cosmograph/src/population.rs) manipulate cohort intervals;
  [capping](../shared/cosmograph/src/population/dynamics/merge.rs) can average birth times.
  `fuse` removes the old intervals, pools balances and inserts a fresh
  interval. The rollback journal is not a durable correspondence map. `step_span` rebuilds [resident lists](../shared/cosmograph/src/population/dynamics/rows.rs)
  by scanning groups. Overlap-aware wakes and Final shape W5's awake-site
  index cannot be assumed from a working daily solver.
* **Decision and settlement.** [`execute.rs`](../shared/cosmograph/src/execute.rs) applies
  `Process.commitments` before outcome effects within the attempt. They
  are not a general reservation across time. [Process](../shared/cosmograph/src/rules/mod.rs)
  has no general D4 substitution term. `Receipt.facts_read` holds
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
  agreed on roads alone. With competing meals each background clock
  kept 5 of 11, 4 of 20 and 3 of 10 home on three seeds where the minute
  clock kept zero. These are aggregate shares, not identified eaters,
  migration rates or proof a particular pin changed an outcome. The [tier tests](../shared/cosmograph/src/population/dynamics/tests/rings.rs)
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

- **2027-01-02.** Reconciled the starter genome, daily grouping and
  division with [Composition's coverage map](2026-12-28_composition_and_behavior_plan.md#where-the-implementation-rulings-stand).

- **2027-01-02.** Applied Composition D34 to D43 to physiology, decision
  timing, learning and identity. General D1 to D49 unchanged. Design only.

- **2027-01-01.** Recorded Q29 to Q41 except retired Q32 and Q39
  as D39 to D49 (1597 to 1607). Applied both readings and reconciled
  implementation owners, open choices and acceptance. Design only.

- **2027-01-01.** Linked the implementation, coverage audit and
  transition checks for inherited biology and composite subjects.

- **2027-01-01.** Applied Composition and Behavior D24 to D33 to
  physiology, agency and remaining implementation choices. Design only.

- **2027-01-01.** Linked physiology and recursive control to the
  instruction, catalogue and subject contracts in Composition and
  behavior. Proposals under existing rulings.

- **2027-01-01.** Recorded D37 and D38 (1585, 1586). Connected the proposed
  physiology to execution, evidence, S8 and population settlement. Design only.

- **2027-01-01.** Mapped D1 to D36 to implementation owners and missing
  work. Connected S9 founding and E6c settlement to existing paths,
  acceptance, saved state and game readers. Design only.

- **2027-01-01.** Recorded Q5 to Q28 as D13 to D36 (1561 to 1584).
  Reconciled the owner plans and checks. Algorithms and numerical
  settings not specified by those answers remain open. Design only.

- **2027-01-01.** Connected the December 31 implementation rulings (1557 to 1560) to their code paths, existing owners and proposed checks. Design only.

- **2026-12-31.** Cases 1553 to 1556 settle the four review questions.
  Connected clock changes and merged shares to protected evidence,
  separated wake indexing from settlement and kept the contract in E6c.
  Implementation and measurements remain with the linked plans.
- **2026-12-31.** Recorded cases 1549 to 1552. Distinguished passive
  retention from solver selection, corrected the execution contract's
  status and specified tests against the earlier measurements. Design
  work only.
- **2026-12-31.** Connected world formation, scheduling, settlement,
  evidence and game projections in one proposal. Identified where existing
  operators can supply the contract and where they cannot. Runtime work
  and acceptance remain with the linked owners.
