# How worlds are composed and creatures learn

**Status · 2027-01-02: in progress.** Cases 1557 to 1560, 1563, 1572 to 1578,
1581 and 1582 clarify G, L and S. Cases 1585 and 1586 permit
individual composition and interacting payloads. [D24 to D33](#genetic-instructions-and-recursive-agency)
settle the [five instructions](#five-genetic-instructions), what can evolve,
what can be learned and [when agents make another agent](#when-agents-make-another-agent).
[D34 to D43](#implementation-rulings-for-the-five-instructions-and-recursive-agency)
settle ten implementation questions (1608 to 1617). Division already
falls under 1411. The [implementation plan](#implementing-the-instructions-and-recursive-agency)
maps them to code, [catalogue translation](#translating-the-catalogue)
and [removals](#what-can-go). Its proposed mechanisms also apply
[Cosmograph rounds 8 to 10](2026-12-31_cosmograph_architecture_plan.md#implementation-rulings-for-rounds-8-to-10).
[The genome](#the-genome-as-built) runs in new starters (D44 and D45,
1618 and 1619). See [the implementation audit](#where-the-implementation-rulings-stand)
for the parts of D34 to D43 that run today and the remaining obligations.
The repair under 1411 passed local tests and awaits integration.
[Findings](#findings) separates existing paths from the gaps. The [vision](vision.md) sets the scope: environments,
populations and subjects all act on the same world.

**Read by question.** [What can I compose?](#g-procedural-composition)
[What grows with the body?](#m-developmental-control)
[What changes with experience?](#l-adaptive-policies)
[What survives a change of scale?](#s-behavior-across-scales)

For the player controls: [the priority sheet](#l3-priorities-delegation-and-choice),
[teaching](#l4-what-can-cross-lives) and [overlapping roles](#l5-learning-a-role). See also
[care and coordination](#concern-coordination-and-relief),
[rotation and apprenticeship](#how-others-learn-to-cover) and
[how customs outlive their founders](#l6-how-a-group-keeps-a-practice).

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

- **D12, care can motivate action (2026-12-28), refines directing.4 and applies bodies.9; promoted to case 1517.** Mark: "(Recommended) Caring about particular others can itself be a drive. Lineage, temperament, bonds and experience shape whose outcomes matter, including partners of other species." A member can value outcomes for particular others, including across species. Concern is distinct from the ability to provide care.

  Links: area Directing and play · draws on 1517 · summary A member can value outcomes for particular others, including across species. Concern is distinct from the ability to provide care.

- **D13, coordination depends on the creatures involved (2026-12-28), refines directing.4 and applies directing.9 and mesocosm.7; promoted to case 1518.** Mark: "(Recommended) Let capacity vary. Some react to unmet need, some learn who usually helps, and some can signal intent, request relief or arrange a handoff." Reacting, anticipating help, signalling and arranging a handoff have distinct requirements. Independent helpers need not share a mind.

  Links: area Directing and play · draws on 1518 · summary Reacting, anticipating help, signalling and arranging a handoff have distinct requirements. Independent helpers need not share a mind.

- **D14, composing priorities for a way of working (2026-12-28), refines mesocosm.2 and directing.4 and applies schema.8; promoted to case 1519.** Mark: "Also let the player save, combine and delegate such bundles explicitly as parts of a priority sheet. Each recipient needs the abilities." Learn related priorities together. Players can also save, combine and delegate bundles. A recipient still needs the underlying abilities and responses.

  Links: area Mesocosm · draws on 1519 · summary Learn related priorities together. Players can also save, combine and delegate bundles. A recipient still needs the underlying abilities and responses.

- **D15, learning to cover for a specialist (2026-12-28), refines processes.13 and mesocosm.2 and applies processes.14; promoted to case 1520.** Mark: "Also let a player request rotation, shared practice or apprenticeship. Members still weigh those requests against actual needs." Members can learn the value of keeping alternatives practised. Players can request rotation, shared practice or apprenticeship. Competence requires actual learning.

  Links: area Processes and rules · draws on 1520 · summary Members can learn the value of keeping alternatives practised. Players can request rotation, shared practice or apprenticeship. Competence requires actual learning.

- **D16, partial delegation (2026-12-28), refines mesocosm.2 and directing.4; promoted to case 1521.** Mark: "(Recommended) Yes. I can keep selected rows or bundles under my control and delegate the others. A creature can suggest changes to mine, but not write them." Keep explicit rows or bundles beside delegated ones. Suggestions cannot rewrite player priorities.

  Links: area Mesocosm · draws on 1521 · summary Keep explicit rows or bundles beside delegated ones. Suggestions cannot rewrite player priorities.

- **D17, overlapping priorities compete by response (2026-12-28), refines directing.4 and host.2; promoted to case 1522.** Mark: "(Recommended) Rank individual responses together. The highest applicable priority for a shared response counts once. I can inspect and edit the combined order." Rank distinct responses together, using the highest applicable priority once. The combined order is inspectable and editable.

  Links: area Directing and play · draws on 1522 · summary Rank distinct responses together, using the highest applicable priority once. The combined order is inspectable and editable.

- **D18, a custom learned in parts (2026-12-28), refines schema.7 and processes.14 and applies directing.3; promoted to case 1523.** Mark: "(Recommended) Yes. Let each learn its part from the others’ responses. A custom can persist even if nobody knows the whole arrangement." Members can sustain a custom by learning complementary responses from each other, even within one subclade and without anyone knowing the whole.

  Links: area The sim's schema and saves · draws on 1523 · summary Members can sustain a custom by learning complementary responses from each other, even within one subclade and without anyone knowing the whole.

- **D19, learning to value a practice (2026-12-28), refines schema.4 and applies schema.5 and processes.13; promoted to case 1524.** Mark: "(Recommended) Some can learn that the practice itself matters. They may approve, object or spend effort correcting others, depending on temperament, ties and experience." Valuing a practice differs from predicting it. Some members learn to approve, object or spend effort correcting others without acquiring authority over them.

  Links: area The sim's schema and saves · draws on 1524 · summary Valuing a practice differs from predicting it. Some members learn to approve, object or spend effort correcting others without acquiring authority over them.

- **D20, passing on how to train replacements (2026-12-28), refines processes.13 and applies processes.14 and mesocosm.2; promoted to case 1525.** Mark: "(Recommended) Yes. Members can learn, initiate and pass on the training arrangement itself, even if it costs them productive trips." Members can initiate and transmit a way of training successors. Learning the work and learning to train others have separate costs and outcomes.

  Links: area Processes and rules · draws on 1525 · summary Members can initiate and transmit a way of training successors. Learning the work and learning to train others have separate costs and outcomes.

- **D21, what survives the last practitioner (2026-12-28), refines schema.7 and applies record.3 and directing.4; promoted to case 1526.** Mark: "(Recommended) A surviving record can teach what it actually conveys to a capable reader. A worn path or layout can prompt reconstruction. Distinguish revival, reconstruction and continuous practice." A capable reader can revive what a surviving record conveys. Reconstruction from traces, continuous practice and independent invention have distinct histories.

  Links: area The sim's schema and saves · draws on 1526 · summary A capable reader can revive what a surviving record conveys. Reconstruction from traces, continuous practice and independent invention have distinct histories.

- **D22, matter-neutral Handback with a bounded native Exertion witness (2026-12-29), refines stack.12 and applies processes.1 and bodies.3; promoted to case 1546.** Mark: "(Recommended) Keep Handback matter-neutral for pose admission, and attach a bounded integer Exertion witness (attempted distance, slip/stall work 0..1024, active effector PartIds) settled by the actor's native locomotion/upkeep process in the same tick and capped by single-tick metabolic rate" Keep pose admission matter-neutral and settle bounded foreground exertion once through native upkeep within the single-tick metabolic ceiling.

  Links: area Stack and engine · draws on 1546, 232, 1234, 1489, 1506 · summary Keep Handback pose admission matter-neutral and settle an optional bounded Exertion witness once through native upkeep within the single-tick metabolic cap.

- **D23, subclade-scoped MovementRule and strictly personal motor-circuit offsets (2026-12-29), refines processes.14 and applies bodies.16 and directing.8; promoted to case 1548.** Mark: "(Recommended) Move MovementRule onto subclade ScopedPolicy (matching cases 1354 and 1365), while keeping M2 motor-circuit phase/recruitment offsets strictly personal and acquired during life (reset to the grown motif recipe at birth, heritable only via deliberate lineage-round motif edits)" Scope `MovementRule` to subclades alongside `LineagePolicy` while keeping `M2` motor-circuit timing offsets strictly personal during life.

  Links: area Processes and rules · draws on 1548, 1058, 1354, 1365, 1488, 1506, 1507 · summary Scope MovementRule to subclade ScopedPolicy while keeping M2 motor-circuit offsets personal during life and reset to the grown motif recipe at birth.

### Genetic instructions and recursive agency

Mark, approving Q1 to Q10 (2027-01-01): "I think I'm good with your recommendations on all 10, including the combinations. Let's get those into the plans and doctrine."

The letters give the final recommendations covered by this answer.
The [case record](2026-09-18_wing_design_plan.md) keeps the alternatives.
These decisions govern what can happen, not the layout of a genome,
a particular controller, numerical settings or removal of code.

**Round 1. What can evolution invent?**

- **D24, Q1: The language of inherited biology (2027-01-01), refines schema.8 and bodies.6 and applies bodies.3; promoted to case 1587.** A. Grow, Produce (including release), React, Respond and Wire are the common language. Traits combine them. Extend it only for an otherwise inexpressible operation.

  Links: area The sim's schema and saves · draws on 1587 · summary Grow, Produce (including release), React, Respond and Wire are the common language. Traits combine them. Extend it only for an otherwise inexpressible operation.

- **D25, Q2: Structural variation and linkage (2027-01-01), refines bodies.11 and applies ecology.1; promoted to case 1588.** A+C. Linked instructions can travel together and diverge internally. Allow duplication, deletion, recombination and reconnection as well as parameter changes.

  Links: area Bodies and anatomy · draws on 1588 · summary Linked instructions can travel together and diverge internally. Allow duplication, deletion, recombination and reconnection as well as parameter changes.

- **D26, Q3: New substances after founding (2027-01-01), refines ecology.6 and applies processes.15 and world.8; promoted to case 1589.** A+C. Set fundamental properties and transformation laws at founding, leaving the products open. New combinations derive their properties. Independent sources can converge in function without losing provenance.

  Links: area Ecology · draws on 1589 · summary Set fundamental properties and transformation laws at founding, leaving the products open. New combinations derive their properties. Independent sources can converge in function without losing provenance.

- **D27, Q4: Material properties and carried substances (2027-01-01), refines ecology.6 and applies bodies.5 and bodies.14; promoted to case 1590.** A. An inherent property follows the material. A carried substance can be made, moved, accumulated and exhausted separately. Account for the matter once.

  Links: area Ecology · draws on 1590 · summary An inherent property follows the material. A carried substance can be made, moved, accumulated and exhausted separately. Account for the matter once.

**Round 2. What can a mind learn?**

- **D28, Q5: Misleading relief (2027-01-01), refines schema.6 and applies directing.4 and record.3; promoted to case 1591.** A+C. Felt relief can teach even while a need persists. Pleasure, sensed recovery and later understanding can reinforce independently or disagree.

  Links: area The sim's schema and saves · draws on 1591 · summary Felt relief can teach even while a need persists. Pleasure, sensed recovery and later understanding can reinforce independently or disagree.

- **D29, Q6: Meanings of signals (2027-01-01), refines bodies.10 and applies processes.14 and mesocosm.7; promoted to case 1592.** A+C. Signalling conventions can evolve or be learned. Inherited meanings can specialize, change or differ between receivers.

  Links: area Bodies and anatomy · draws on 1592 · summary Signalling conventions can evolve or be learned. Inherited meanings can specialize, change or differ between receivers.

- **D30, Q7: Interests within a larger mind (2027-01-01), refines processes.12 and applies schema.2 and schema.6; promoted to case 1593.** A+C. Autonomous constituents can pursue and learn from their own objectives. Organization determines alignment; shared reinforcement can evolve.

  Links: area Processes and rules · draws on 1593 · summary Autonomous constituents can pursue and learn from their own objectives. Organization determines alignment; shared reinforcement can evolve.

**Round 3. How does a new individual come into existence?**

- **D31, Q8: An emergent decision-maker (2027-01-01), refines schema.2 and applies bodies.1 and processes.12; promoted to case 1594.** A+C. Agents can form another subject by sustaining a shared way to perceive, decide and commit resources. Inherited structure can predispose them. Their interaction can implement the whole method.

  Links: area The sim's schema and saves · draws on 1594 · summary Agents can form another subject by sustaining a shared way to perceive, decide and commit resources. Inherited structure can predispose them. Their interaction can implement the whole method.

- **D32, Q9: Continuity through replacement (2027-01-01), refines bodies.1 and applies record.2 and record.3 and mesocosm.7; promoted to case 1595.** A+C. Identity follows continuing organization and supported state through even complete turnover, subject to what that form of life requires.

  Links: area Bodies and anatomy · draws on 1595 · summary Identity follows continuing organization and supported state through even complete turnover, subject to what that form of life requires.

- **D33, Q10: Fusion, incorporation and independent members (2027-01-01), refines record.3 and applies bodies.1 and bodies.17 and processes.12; promoted to case 1596.** A+C, with B where members remain independent. Minds can fuse, retaining supported memories from both with origins and contradictions, or one can persist and incorporate some of the other’s faculties or memories. A larger subject can also preserve independent minds.

  Links: area Record and history · draws on 1596 · summary Minds can fuse, retaining supported memories from both with origins and contradictions, or one can persist and incorporate some of the other’s faculties or memories. A larger subject can also preserve independent minds.

### Implementation rulings for the five instructions and recursive agency

**2027-01-02.** These Q numbers belong to the implementation questions,
separate from [the design round](#genetic-instructions-and-recursive-agency)
and [general simulation decisions](2026-12-31_cosmograph_architecture_plan.md#decisions).
The [case record](2026-09-18_wing_design_plan.md) keeps the options.
Mark's answer:

> I'd take most of these as recommended, change three, merge two and drop one.
>
> **Change**
>
> - **2, mutation:** A+C, plus a small copying cost per instruction. With a fixed budget per birth, useless filler would shield the useful parts for free.
> - **6, urgent signals:** A+C, if an early decision uses up the next one. Vigilance also has to pay off in places that run by the day, or it gets bred out there.
> - **9, birth of a composite:** A, but dated from the first time a report goes in and a decision comes out, even "do nothing". Recognize it only once it has lasted a while, or every passing mob gets a birth and a death.
>
> **Merge 7 and 8** into one rule: learn from the gap between what was expected and what was actually observed. 7A is already ruled (case 1605), so only 7C is open, and I'd say yes to it. Today a creature marks down any walk that hasn't paid off within 12 ticks, which teaches it not to travel.
>
> **Drop 11.** Case 1411 already gives both minds the full experience, so the code just needs to catch up.
>
> **Agree:** 1A, 3AC with a ceiling on how much duplicated inputs can sway a choice, 4AC with B for particles, 5AC and 12AC. For 10AC I'd add a test: two systems are one subject when each is bound by the other's commitments and can draw on its memory.
>
> The genome build already follows A on 1, 2, 3 and 5, so agreeing there costs little rework.

Mark's clarification of that answer, including the options on silence:

> 1A. 2AC with a small copying cost per instruction. 3AC with a ceiling on duplicated inputs into a choice. 4AC, with B for particles. 5AC. 6AC, where an early decision uses up the next one and vigilance pays off in places run by the day. 7C and 8AC as one rule: learn from the gap between expected and observed (7A is case 1605). 9A, dated from the first report in and decision out, recognized once it lasts. 10AC, where two systems are one subject when each is bound by the other's commitments and can draw on its memory. 11 is covered by case 1411, so fix the code. 12AC.

This clarifies D40 and applies 1411. [Build status](#where-the-implementation-rulings-stand)
is a separate question from which choices govern.

**Round 1. From genome to organism.**

- **D34, Q1: Catalogue pairings (2027-01-02), refines schema.8; promoted to case 1608.** A. Pairing filters guide generation. Judge authored and evolved uses by their instructions, physical support and world rules.

  Links: area The sim's schema and saves · draws on 1608 · summary Pairing filters guide generation. Judge authored and evolved uses by their instructions, physical support and world rules.

- **D35, Q2: Mutation and the cost of copying (2027-01-02), refines bodies.11; promoted to case 1609.** A+C, with a small copying cost per instruction. Draw an inherited mutation budget per birth, then select eligible instructions or linked groups. Local stability can evolve. Each instruction copied costs a little, even if never expressed.

  Links: area Bodies and anatomy · draws on 1609 · summary Draw an inherited mutation budget per birth, then select eligible instructions or linked groups. Local stability can evolve. Each instruction copied costs a little, even if never expressed.

- **D36, Q3: Duplicate expression and choice (2027-01-02), refines bodies.10; promoted to case 1610.** A+C, with a ceiling on duplicate input influence. Each expressed copy makes its own demand. Regulation can suppress, amplify or balance expression. Bound the combined sway of duplicated inputs on a choice.

  Links: area Bodies and anatomy · draws on 1610 · summary Each expressed copy makes its own demand. Regulation can suppress, amplify or balance expression. Bound the combined sway of duplicated inputs on a choice.

- **D37, Q4: Mixtures, particles and deposits (2027-01-02), refines ecology.6 and applies processes.2; promoted to case 1611.** A+C with B for particles. Withdraw freely mixed contents proportionally, carrying fractional shares forward. Sample particles. Keep actual coatings, pockets, deposits and compartments separate.

  Links: area Ecology · draws on 1611 · summary Withdraw freely mixed contents proportionally, carrying fractional shares forward. Sample particles. Keep actual coatings, pockets, deposits and compartments separate.

**Round 2. From experience to choice.**

- **D38, Q5: Conditions on the operation they govern (2027-01-02), refines processes.4; promoted to case 1612.** A+C. Check requirements when the work they govern occurs. Delivery, reaction and continuation can differ. An initiated change can sustain itself after the trigger ends.

  Links: area Processes and rules · draws on 1612 · summary Check requirements when the work they govern occurs. Delivery, reaction and continuation can differ. An initiated change can sustain itself after the trigger ends.

- **D39, Q6: An early decision spends the next one (2027-01-02), refines directing.4 and applies processes.7; promoted to case 1613.** A+C, spending the next decision and retaining the benefit at daily scale. An equipped mind can use its next deliberation early on an urgent signal. Charge recovery. Costly vigilance must retain its opportunity to help under daily settlement too.

  Links: area Directing and play · draws on 1613 · summary An equipped mind can use its next deliberation early on an urgent signal. Charge recovery. Costly vigilance must retain its opportunity to help under daily settlement too.

- **D40, Q7 and Q8: Learning from expectation and observation (2027-01-02), refines record.3; promoted to case 1614.** Q7 and Q8 merged; 7A applies under 1605, 7C and 8A+C together. Penalize an observable miss. Otherwise leave it unresolved or let it fade. Minds can differ in what silence, uncertainty and source reliability lead them to expect. Learn from the gap between expectation and observation. Capable minds can learn a strategy and its steps. An expired interval alone is not an observed failure.

  Links: area Record and history · draws on 1614 · summary Learn strategies and steps from expected versus observed outcomes. Penalize an observable miss, not a timeout. Minds may interpret silence differently.

**Round 3. How agents compose.**

- **D41, Q9: When a composite begins (2027-01-02), refines schema.2; promoted to case 1615.** A as amended. Date a persistent composite to its first decision in response to a report, including deliberate inaction. Recognize it only once its organization has lasted.

  Links: area The sim's schema and saves · draws on 1615 · summary Date a persistent composite to its first decision in response to a report, including deliberate inaction. Recognize it only once its organization has lasted.

- **D42, Q10: One subject or overlapping subjects (2027-01-02), refines processes.12; promoted to case 1616.** A+C, with the reciprocal test. Systems form one subject when each is bound by the other's commitments and can draw on its memory. Independent organizations may overlap. Faculties can integrate or separate.

  Links: area Processes and rules · draws on 1616 · summary Systems form one subject when each is bound by the other's commitments and can draw on its memory. Independent organizations may overlap. Faculties can integrate or separate.

**Q11 dropped.** [Case 1411](2026-12-14_cosmograph_simplification_plan.md#decisions)
already covers the shared past, including unfinished expectations.
The [implementation audit](#where-the-implementation-rulings-stand) distinguishes the three cut paths.

- **D43, Q12: Conflicting habits at fusion (2027-01-02), refines record.3; promoted to case 1617.** A+C. Retain supported habits separately at fusion. Context, strength, reliability and current circumstances shape one decision. Experience can reconcile, specialize or suppress the responses.

  Links: area Record and history · draws on 1617 · summary Retain supported habits separately at fusion. Context, strength, reliability and current circumstances shape one decision. Experience can reconcile, specialize or suppress the responses.

**The genome as built**

- **D44, sixteen chemical levels in every body (2027-01-02), refines bodies.5 and applies schema.8 and ecology.6; promoted to case 1618.** Mark: "it seems we can modify those 16 basic chemicals. That's a good place to start. So yeah, everybody should carry 16 chemical levels, 8 of them come into all life." Which eight are shared, and their numbers, are readings. A world keeps its own copy of the table and may change it.

  Links: area Bodies and anatomy · draws on 1618 · governs cosmograph::genome · summary Every body carries sixteen chemical levels, eight common to all life. They are a starting point and a world can change them.

- **D45, a big population is bodies (2027-01-02), refines processes.6; promoted to case 1619.** Mark: "Probably the bodies, but it kind of, I guess that is, I don't know, I mean, something weird about, referring to, an aggregate as one entire body. [...] Number 2. Yeah, it should just be bodies." A body counts for a whole number of members and is stepped as one body. Sixty-four to a place is the default of `Daily::groups`.

  Links: area Processes and rules · draws on 1619 · governs cosmograph::population::dynamics · summary A big population is bodies that each count for many, not a row of averages. Each keeps its own levels, memories and genome.

## Implementing the instructions and recursive agency

**2027-01-02 · Implementation map.** The starter now runs the genome.
The main gap is the connection between **where an instruction came
from, what still supports it and who can use its result**. A line can
give a body a bite dose. Removing the part that supplied the row
doesn't remove that dose from the compiled program. The same distinction
matters one level up: losing a messenger can cut off a report without
dissolving the subject that would have acted on it.

| Responsibility | Reuse now | Change in that owner | Missing across owners |
| --- | --- | --- | --- |
| [Grow and descent](#from-catalogue-to-working-body) | Catalogue, grammar, form parameters, lineage genome, per-body variant, birth cache | Keep each use, not just a set of trait and effect keys. Bind expansion paths to living parts. | Correspondence through injury, repair, stage changes and recombination; one support check for generation, authors, evolution and preview. |
| [Produce and React](#one-contact-several-results) | Compiled rows, levels, gut and carried doses, place emissions, material ledgers | Distinguish a reusable dose profile from an exhaustible amount. Charge actual copies and expression against real resources. | Conserved mixtures, sampled particles, located deposits, interdependent transfers and operating conditions. |
| [Respond and Wire](#one-contact-several-results) | Triggers, urges, bounded taste credit, existing choices and motor circuit | Bind a cue to a receptor, a decision owner, a dated attempt and what that learner observed. | Paid early deliberation across clocks, comparison with expectations, strategy credit and correction. |
| [Subjects composed of subjects](#a-subject-made-of-subjects) | Personal knowledge, relations, agreements, institutions and the specific division path | Bind each decision to its working contributors, obligations and authority. | Detect continuing organization, route reports and returns, distinguish overlap from integration, carry state through turnover and fusion. |
| [Execution and recovery](#one-implementation-at-several-resolutions) | Shared program and step, counted bodies, scheduler, journal and save | Reconcile contacts, interrupted work and exceptional members at their actual dates. | Selective refinement, jointly settled claims and continuation of duties and learning across changes of detail. |

These are changes to [composition](#g-procedural-composition),
[developmental control](#m-developmental-control),
[learning](#l-adaptive-policies) and [scale](#s-behavior-across-scales). The [instruction table](#five-genetic-instructions)
specifies inputs and outputs, the [catalogue mapping](#translating-the-catalogue)
accounts for the vocabulary, and the [removal tests](#what-can-go) say
when the old answers can go. Names below describe responsibilities, not
approved Rust types or save formats.

### The genome as built

**In code, 2027-01-02.** [Founding](../shared/cosmograph/src/genome/found.rs)
installs the genome for new starters with ecology and bodies. A founding
with `genome: None` still uses the older rules. D44 sets sixteen levels
per body with eight shared; D45 establishes whole numbers of members
per representative body. Particular numbers below describe the current
settings, not further rulings.

| What runs | Ownership and limits |
| --- | --- |
| [Grow](../shared/cosmograph/src/lineage/form.rs) | Development and form still build the parts. Grow is **not** a fifth variant in [Gene](../shared/cosmograph/src/genome/row.rs). The other four instructions run alongside that grammar. |
| [Assembly](../shared/cosmograph/src/genome/sheet.rs) | Five base entries plus founding and repertoire keys feed `Draft`. [Rows](../shared/cosmograph/datasheets/genome/rows.toml) supply executable instructions. `by` describes another implementation; `wants` names a missing operation. Neither generates code. |
| [Chemistry](../shared/cosmograph/datasheets/genome/chemicals.toml) | Fuel, water, nutrient, scarce, hurt, alarm, calm and growth are shared. The first four read existing holdings or conditions; rows cannot write these readings. Lines draw particular chemicals; the world also names aged, fibre, carrion and dung. |
| [Inheritance and state](../shared/cosmograph/src/genome/vitals.rs) | `Lineage::genome` is shared. `Vitals::own` can override it and descend. `Cohort::vitals` carries levels, gut and carried doses, traces, memories, activity and debt. The [program](../shared/cosmograph/src/genome/compile.rs) resolves rows to local indices on demand. Save the facts, rebuild the program. |
| [Produce, React and Respond](../shared/cosmograph/src/genome/step.rs) | One step updates chemistry, decay and responses. [Minute](../shared/cosmograph/src/genome/minute.rs) and [day](../shared/cosmograph/src/genome/day.rs) both call it. Day can skip steady stretches. A response requests work through existing operations or affects readiness. It is not a grant. |
| [Contact](../shared/cosmograph/src/stage/staged/meal/taste.rs) | With the genome enabled, flesh, skin and bite supply doses; tough or spoiled food can expose the eater. Spines and armour remain physical. Air and ground emissions can affect neighbours. A chemical profile is not an inventory of matter. |
| [Wire](../shared/cosmograph/src/genome/choice.rs) and [taste](../shared/cosmograph/src/genome/memory.rs) | Urges modify existing choices. Routes can differ by smell. Relief and hurt distribute credit across up to four **distinct recent smells**; repeats refresh a trace. Up to eight learned values influence similar smells. A newborn receives attenuated preferences, not pending tastes. |

**Seeing it.** Mesocosm's side panel shows the
[insides](../mesocosm/crates/mesocosm-views/src/insides.rs) of the creature
you play, watch or follow: its levels, what it carries, what it remembers
by smell and which rows are at work. A button hides it, and so does
`--no-insides`. It reads
[`genome::reading`](../shared/cosmograph/src/genome/read.rs). A row set off
by a passing event, such as a meal, shows only through what the body is
doing.

**What the reading establishes.** Use the program's row index for
inspection. It identifies an instruction in this compiled genome, not
a lasting address for a particular organ. A current reading is not
evidence that a transfer was granted, a mind noticed it or a different
subject may see it.

### Where the implementation rulings stand

**Built** means the named path exists. **Still owed** describes work or
a test of the ruling, not an additional decision. The detailed contracts
below are implementation proposals except where marked ruled.

| Question | Built | Still owed and how to tell |
| --- | --- | --- |
| 1A · D34 | Generator pairing preferences are separate from catalogue references. The genome can combine entries outside those preferences. | Validate the supported **use**. An off-list combination with a working outlet should function; an on-list name without that outlet should fail explicitly. Entries alone do not demonstrate either result. |
| 2AC · D35 | [Mutation](../shared/cosmograph/src/genome/mutate.rs) draws from an inherited rate per birth and weights the target by steadiness. Related rows can copy or disappear together. Newborn debt includes every copied row, silent or active. | Retain the bill through refusal and short payment, including a counted birth. Extend correspondence beyond contiguous row groups to Grow and recombination. Test silent filler against the same inherited budget. |
| 3AC · D36 | Independent copies, level controls and an outlet limit exist. Wire bounds repeated reader-to-urge contributions with `pull`. | Bind limits to the actual shared outlet and sensory origin. Test two paths to one input against truly independent observations. Charge what was expressed. |
| 4AC + B for particles · D37 | Separate dose locations and a [stock withdrawal](../shared/cosmograph/src/matter/stock.rs) primitive. | Carry mixed fractions across withdrawals, sample actual particles and debit the contacted deposit. Repeated small draws, a single draw and an interrupted transfer must account for every unit. |
| 5AC · D38 | Stage, event, level and control checks exist; a swallowed dose can act later. Some contact profiles are fixed at compilation. | Bind catalogue conditions to delivery, reaction and continuation separately. Change a condition after initiation; only work still requiring it stops. |
| 6AC · D39 | Readiness, hiding and movement responses exist on current clocks. | Move a real decision forward, spend the next opening once and charge vigilance and recovery. Compare a timely and a late alarm in both clocks, including a switch between them. |
| 7C + 8AC · D40, 7A under 1605 | Bounded taste associations coexist with the older single pending act. | Compare expected and observed outcomes, including observable absence. Learn a sequence and its steps within the same credit. Silence outside coverage cannot punish travel. |
| 9A · D41 | Entities and procedures can persist and receive information. | Retain the first report that elicited a decision, including deliberate inaction. Recognize only after persistence; save and restore between those dates. |
| 10AC · D42 | Agreements and institutions already express particular obligations and authority. | Test memory access **and** binding commitments in both directions. One-way reporting, shared members or a common genome cannot merge two subjects. |
| 11 · existing 1411 | [Direct wounds](../shared/cosmograph/src/harm.rs) and [staged cuts](../shared/cosmograph/src/stage/staged/harm.rs) pass pending acts and tastes to a living shared-mind fragment. One flag covers a whole action. [Daily hazards](../shared/cosmograph/src/population/dynamics/day/harm.rs) omit the handoff. | Integrate the locally tested repair: identify each birth at the cut, preserve both daily successors and offer past practice to culture once (1340). Extend the same rule to richer expectations and distributed subjects. |
| 12AC · D43 | Individual habits and learned values exist. | Genuine fusion must preserve opposed habits with context, source, reliability and strength for one decision. Population merging is not mental fusion. |

**Scale check.** The two clocks share a step, not a decision history.
The [daily solver](2026-12-24_daily_settlement_plan.md#physiology-between-decisions)
estimates meals and apportions outcomes to counted bodies. Disabling
`learns_by_the_day` suppresses new daily tastes, not inherited preferences.
[Grouping](../shared/cosmograph/src/population/dynamics/merge.rs)
compares adjacent eligible candidates using age and vitals, penalizes
different personal genomes and draws a representative by head count.
A finite penalty does not protect an irreplaceable variant or a mind.
Keep exact obligations separate from this sampling (D45, 1508).

**Evidence boundary.** The [genome tests](../shared/cosmograph/src/genome/tests/mod.rs)
exercise entry coverage, founding, mutation, limits, body responses,
matter under both clocks and a steady skip. The [world comparison](../shared/cosmograph/src/genome/tests/world.rs)
round-trips state into a clone; it is not full command replay.
The local repair extends the [division tests](../shared/cosmograph/tests/harm/division.rs)
to daily and mixed-action checks. Ordinary offspring, dead tissue and
unshared fragments are controls. [Cultural absorption across
save](#implementation-audit-2027-01-01) still fails its independent
comparison. Use [the joint checks](#one-implementation-at-several-resolutions)
for delivery of the whole plan.

### From catalogue to working body

**Compile each use.** Keep [authored definitions](../shared/cosmograph/src/catalog/types.rs),
[generated combinations](../shared/cosmograph/src/catalog/generate.rs),
validation and the native [function registry](../shared/cosmograph/src/process/registry.rs).
Use [G1's operations and ports](#g-procedural-composition) to express a trait once. At each use attach
the actual effect, site, conditions, timing, costs and source. Under D34,
[`sensible`](../shared/cosmograph/src/catalog/generate.rs) can prune generated
pairs. Its `only` list is not an admission test for authors or evolution.
Check syntax and references, then the actual operation and its support.
Contrast a working off-list use with an on-list use missing its outlet.
Count shared construction once; distinct uses can share the same sensor.

| Handoff | Proposed change | Result to check |
| --- | --- | --- |
| Catalogue → [repertoire](../shared/cosmograph/src/repertoire.rs) | Replace the ladder of flag arguments in [lowering](../shared/cosmograph/src/repertoire/lower.rs) with one compilation against available rules. Emit the template, optional root, supported functions, operations by site and a diagnostic for every unbound use. | Account for all 296 trait and 339 effect references in today's catalogue. Recompute the inventory as definitions change. A refusal names the unsupported operation. It does not count as implementation. |
| Repertoire → [founders](../shared/cosmograph/src/bodied/catalogue.rs), [revision offers](../shared/cosmograph/src/lineage/repertoire.rs) and [preview](../shared/cosmograph/examples/lineage_preview.rs) | Use the same compiled capabilities for all three. Keep a derived mouth filter for feeding. Compare the effective operations, binding sites, costs and timing when distinguishing constructions, not the debug print of a food port. | The eye and nose can share anatomy but differ in inputs. Two equivalent implementations can share compiled work without losing either source. Check explicit selections as well as the generated roster. |
| Descent → Grow | Extend [effective development](../shared/cosmograph/src/lineage/continuity.rs) and [A2/A4](2026-12-13_biological_continuity_plan.md#plan-a-descent-and-effective-development) with linked instructions. Apply the actual scope, stage, inherited changes and field bounds before unfolding. Keep [form parameters](../shared/cosmograph/src/lineage/form.rs) for typed values, not the contents of a life. | Reordering leaves targets intact. Copying establishes a distinct origin. Recombining cannot redirect a local override by accident. An intact but useless pathway can be inherited. |
| Grow → live occurrences | Use [development](../shared/cosmograph/src/development.rs), [ordinary births](../shared/cosmograph/src/meaning/births.rs), [provisioned births](../shared/cosmograph/src/stage/staged/births.rs) and M1. Associate each origin and expansion path with the realized part and its support. Resolve again after growth, injury, repair, graft or a stage switch. | A reused part address cannot revive an old state. Removing one path leaves other users of the part working. Transfer actual provisions once. A newborn inherits neither an unfinished thought nor personal motor compensation. |

**What crosses the compiler boundary (proposal).** Extend `Lowered`
with a table of operations indexed by kind and use. Derive each `Entry`
and `Template` from it. Feed [Draft](../shared/cosmograph/src/genome/sheet.rs)
the bound uses. Keep shared row **definitions** once, but attach each
distinct use to its operation and source. Resolve a `by` reference to a
real provider or report it as unbound. Keep `wants` diagnostic only.
Update `Lowered::validate`, which currently rejects kinds without a
port. A sense with no food port still requires working tissue.

Keep the source address (definition revision, origin, site, use) for
diagnostics and descent. At expression add the expansion path and the
realized part. Compile dense local indices for
running those connections. A saved reference uses the stable address,
not an index into a particular build. Feed the same description to the
minute process, the reduced method and the inspection view. The last
shows only permitted information.

**Share code, not lives.** Cache the compiled tables by effective definition,
operation versions and applicable world rules. Share organs' immutable
layout when [the birth cache](../shared/cosmograph/src/inherit/cache.rs)
can do so. The key for sharing layout is not the key for sharing behavior.
Keep the admitted basis and inherited differences with the member or
represented share. Bind only realized sites. Allocate mutable stores,
delays, learning and local state where required. Do not copy the entire
program, instantiate every possible wire per member or run a gene
interpreter every minute.

Use the existing [revision history](../shared/cosmograph/src/lineage/program.rs)
for accepted edits, extended with the structural changes and their sources.
Birth draws belong with births. A preview, a later lineage edit or a fresh
lookup of the current display form cannot retroactively change an adult's
experience. Invalidate affected compiled entries for future uses. Rebind
a living subject only for an applicable change, retaining state by origin,
compatible purpose and surviving support. A broken route can prevent use
without destroying its endpoint. Account for displaced matter and paid
work even if the old operation disappears.

**Copy and expression have different prices (D35, D36).** At reproduction
draw the inherited budget once, then select eligible origins or linked
groups under their inherited variability. Preserve [A4's bounded parameter changes](2026-12-13_biological_continuity_plan.md#plan-a-descent-and-effective-development).
Charge the birth for each instruction actually copied, including silent
ones. Compare otherwise identical births with and without inert copies.
Extra copies incur cost even with a warm cache. Splitting the same birth
work across rows neither repeats the budget nor changes the bill. Keep the fractional
remainder. Book a whole unit only against an accepted debit; if refused,
keep the unpaid obligation or refuse the dependent work under its terms.
Test empty reserves, retry, a cohort split and a save before collection.

At expression, regulate each copy's demand before competing for live
support. Two copies requesting three each from one outlet of capacity
four can together get at most four. A second reference to one occurrence
still requests three. In Wire, retain the input's origin through copies
and bound their **combined** influence on a choice. Test repeated copies
against distinct observations and against suppression. Clamping the
final score alone can still let copies swamp every other input.

### One contact, several results

**Produce and React.** Keep three identities separate: what a product
is, where it came from and which holding contains it. Only a separately
held amount needs a balance. Derive a reusable description
from its constituents and the applicable transformation law. Keep actual
sources on the contributions, not in the equivalence test for a use.
For new products, propose a sparse breakdown of an existing material
holding by product and location. The breakdown partitions the accounted
amount; an unclassified remainder stays explicit. A product moved into a
separate account leaves the parent holding. An inherent property is a
reading of the material, never another balance. A novel combination
cannot declare a new conserved quantity.

* Bind a release to the actual store, outlet, carrier and destination.
  Bind a conversion to co-located inputs, capacity, unused support and
  products including residue. Generate ordinary [effect work](../shared/cosmograph/src/meaning/effects.rs)
  where it fits. Extend the checked conversion path where it cannot
  express the balance. Keep own-lineage restrictions on synthesis and
  digestion. Do not add a second material book beside [typed flows](../shared/cosmograph/src/flows/composition.rs).
* Keep [partner matching](../shared/cosmograph/src/ecology/mutualism/partners.rs)
  cheap by indexing offers and receivers by properties and carrier at
  places of contact. Expand actual candidates only for due work. A match
  can be out of stock or spoken for. Recheck the quantities and terms at
  settlement, including both legs of an exchange.
* Use [routed debits](../shared/cosmograph/src/stage/staged/parties.rs),
  the actual [meal grant](../shared/cosmograph/src/stage/staged/meal.rs)
  and [S8](../mesocosm/design_docs/2026-10-28_sim_plan.md#s8-the-trophic-grammar-on-native).
  Carry the same breakdown through competing uses, death, soil, hosting,
  graft and transport. Do not create a process per pair of products or
  species.
* A release can end with material in the world and a signal in transit.
  Moving the material costs once. More than one receiver can sense it.
  If reception consumes some, that use competes too. Cutting the path
  affects future delivery, not what arrived earlier.

**Contact determines what can leave (D37).** After selecting the lawful
lot and contacted part, restrict the withdrawal to reachable deposits.
For a free mixture keep fractional shares with the balance between
withdrawals. For particles sample actual available contents at the
contact. A coating in a different pocket contributes nothing. Check
one draw of six against six unit draws from an unchanged 9:1 mixture:
require equal total composition and remainder with no intervening inputs.
For particles test conservation and reproducible sampling, not identical
bites. Retry a refused transfer and resume mid-withdrawal without losing
a fraction or rerolling a contact.

**One result can have several dates.** Put the offered amount only in
the claim. The grant sets the upper bound for release. An accepted
transfer changes the reachable stock at delivery; a later reaction uses
only what remains. At each contact wake only affected readers. A
receiver can miss the product, learn the wrong association or report
a later effect to a group. Its report is another dated observation,
not a second transfer. Use the accepted contributions for history,
not the proposal, the wake or the learner's explanation.

**Bind each gate to its operation (D38).** Compile a requirement with
the delivery, later reaction, continuing interval or completion it governs.
Change tolerance between exposure and onset, then during the response.
Only work still requiring that condition changes. Test removal of the
trigger both for a maintained effect and for one that initiated a lasting
change. Settle elapsed work; preserve prior damage, spent stock and any
continuing change that still has its own support.

**Respond and Wire.** Feed [senses](../shared/cosmograph/src/senses.rs)
with a sample at an actual receptor: measured feature, frame, availability,
date and uncertainty. Preserve the existing environmental readings.
Use [reach](../shared/cosmograph/src/reach.rs) for event propagation
where applicable, not to move matter. A call, a lingering trail and an
explicit [report](../shared/cosmograph/src/knowing/statements.rs) can
reach different audiences. Only deliver what a receiver can perceive.
Interpretation and trust belong to the receiver.

Feed the resulting pressures, expectations and reachable actions into
[offers](../shared/cosmograph/src/directing/offers.rs) and the existing
[choice](../shared/cosmograph/src/directing/choice.rs). A belief can
produce a failed attempt. A policy can score, predict, communicate or
regulate; it cannot admit the effect. Preserve explicit priorities,
advice and consent. Give an accepted aim to the existing [motor circuit](../shared/isometer/src/bodies/motor/circuit.rs).
Use M3's admitted contacts and [exertion](../shared/cosmograph/src/stage/staged/exertion.rs),
not animation or a second simulated action, for feedback.

**An alarm can move a decision, not create one (D39, 1607).** After
an eligible signal reaches a capable mind, charge readiness and recovery.
If it deliberates early, mark the next ordinary opportunity spent on
that subject or share. A second report cannot spend it again. Preserve
this through [a change of clock](2026-12-24_daily_settlement_plan.md#physiology-between-decisions).
Keep reflexes, already selected branches, ongoing effort and new
deliberation distinct in [E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together). In a
daily span retain the exposed share, next due opportunity, readiness
interval, debit and recovery end. Resolve the signal before an affected
contest. Compare vigilant and unwarned shares under the same exposure:
an early warning must be able to help before the day's losses are fixed.

**Ruled (D40, 1605, 1607).** For one perceived improvement, bound the credit
shared among plausible experiences by this learner's evidence. Some
mechanisms can withhold attribution until they can distinguish candidates.
Allow mistakes and later correction without instantly erasing habits.
Preserve independent paths for pleasure, sensed recovery and reflection,
and separate learners at different levels. Use information at the next
eligible decision pass after delivery and processing. A supported reflex
or interruption can respond sooner at real cost, not by taking another turn.

Compare the expected result with **what the learner could observe**.
A missed call can count if it listened through the expected interval.
Loss of contact is not an observed failure. Leave the association
unresolved or let it fade. Vary the mind's expectations about silence
with uncertainty and the reliability it attributes to a source. An
equipped mind can learn the whole strategy and particular steps from
that comparison, within the same credit limit.

**Proposed.** Keep [taste traces](../shared/cosmograph/src/genome/memory.rs)
as one fast association, not an independent award for the same relief.
Extend [Learned](../shared/cosmograph/src/schema/learned.rs) at the
[crediting point](../shared/cosmograph/src/directing/learn.rs). Index
outstanding experience by learner and attempt, with the perceived cue,
target features, expected outcome and interval, means of observation,
coverage and any recognized sequence. Match feedback by source, time
and what the subject could connect to that attempt. Settle each
contribution once. Keep recent traces and later reinterpretation where
the mind allows. Finishing one reward path must not close the others.
Use [L4](#l4-what-can-cross-lives) for transmission. Recollection, a
message relayed through three members and loading a save are not three
new successes to absorb at the next epoch.

**Check.** Give two plausible attempts one ambiguous result. Mere
precedence cannot give each the full reward. Contrast deferral with
mistaken attribution. Later deliver a discriminating report to only one
learner, then repeat it through a second channel. Test correction without
another historical success. Put processing just before or after an
eligible opening; only the former can inform that decision. Compare
before and after save, including the remaining credit. Contrast a delayed arrival, a visible
failure and an unobserved result beyond the old horizon. A long journey
must not earn a penalty merely because the learner is still travelling.
Compare a recognized sequence with equally recent unrelated acts.

### A subject made of subjects

**Reuse the decision, not a fixed hierarchy.** Production and sensing
can work without a chooser. A controller can coordinate parts without
a self. An individual may belong to several organizations. Use the
[existing entities, relations and polities](../shared/cosmograph/src/schema.rs)
for their respective facts. Give an actual composite a continuing
identity, distinct from this interval's membership list or cohort ID.
Add the missing link between the subject and what implements its
decisions. Use [the same interface](#when-agents-make-another-agent)
whether the implementation is one organ, cooperating members or an
authorized office.

**Proposed connection to Wire.** The genome can supply a receptor,
a report route or a controller. It cannot identify the speaker, give
consent or bind another life by itself. Resolve the actual participants
and their working paths in state. Wire reads delivered observations
and prior state. Send a request or exercise a granted control through
the same process admission as an individual. Return the accepted result
only to reachable learners. Repeat that interface between any adjacent
levels; a subject can contribute to several others without pooling
their memories. This is where recursion belongs, not in a population row.

| Work to implement | Where it belongs | Boundary that must hold |
| --- | --- | --- |
| Detect and maintain organization | Re-evaluate an affected set of working connections on formation, lost support, membership change or expiry. Trace a continuing observation path, a way to decide and a way to commit real resources. Keep supporting origins and the state carried forward. | The participating network can itself be the decision method. Neither an authored parent node nor a central brain is required. An aligned faction still needs [constitution](2026-12-13_everyday_life_plan.md#how-a-group-acquires-authority) to act as a polity. |
| Locate authority at use | Resolve subject, domain, interval, deciding procedure, participating roles and actual grants. Adapt [social agreements](../shared/cosmograph/src/social/terms.rs) and [institution checks](../shared/cosmograph/src/institutions/policy.rs) where they apply. Keep bodily control usable independently of the society feature. | One owner per choice. Two organizations can request the same work; neither can spend the other's grant. A changed electorate or revoked mandate can invalidate pending authority without invalidating a delivered observation. |
| Run a due decision | Feed dated observations up and constraints, influence or legitimate assignments down. A neural policy can combine local state and incoming messages, producing requests, reports and next state. A distributed binding procedure returns its decision directly. | Use the previous committed state or actual delivery time on feedback edges. Reject unsupported same-instant cycles under G2. Do not run another chooser over the same binding decision. A child still decides what remains its own. |
| Return the result | Relate each request to the work actually performed. Let the parent observe the returned result through its real channels. Route local and shared reinforcement only over supported links to the relevant attempts. | A single delivery can help the group and hurt a member. Do not credit twice via two reports, infer that everyone learned, or reward agreement as completion. |
| Carry or change identity | Generalize [division](../shared/cosmograph/src/knowing/division.rs), [held statements](../shared/cosmograph/src/knowing/statements.rs) and [continuity](2026-12-14_cosmograph_simplification_plan.md) together. Determine what organization continues, what ceased and who succeeds before assigning state. | Use the [four outcomes](#when-agents-make-another-agent), not a union of member data. Preserve incompatible memories with source and holder. Sharing supported past experience does not duplicate stocks or rights. |

**Date formation separately from recognition (D41).** Retain the first
report and the decision it produced for a candidate organization, with
the method, support, decision date and evidence of continuity. A chosen
“do nothing” counts; an idle pass does not. If it lasts, recognize that
same organization and date its beginning to that first decision. If it
dissolves too soon, keep actual acts without inventing a birth and death.
Test interruption and save between the two dates. Recognition never
backdates a grant, reallocates an act or constitutes a polity.

**Count subjects before assigning work (D42).** Where the same members
run two methods, trace whether each must honor the other's commitments
and can draw on the other's retained experience. Test each direction.
Shared membership, reports alone or one-way control do not establish
integration. Allow faculties to separate and independent organizations
to integrate as their continuing state and obligations change. A temporary
broken link need not end the organization.

**Bind by decision, not by membership alone.** Keep a dated binding
from (subject, decision domain) to the supporting members or organ,
the method, its available observations and its authority. Index the
binding back from the live links that support it. Process a lost link
only for those bindings; recompute reach before declaring the method
lost. A second path may carry on. A decision can issue a request to
another subject or invoke an effector under its own control. Resolve
the former at the recipient's next applicable opportunity; the latter
does not buy an extra decision. Link the request, attempt and return
without conflating distinct choices. Where several controllers constitute
the policy, keep their state without duplicating it in the parent.

**Publish a transition between minds atomically.** At the cut, settle elapsed
work. Record predecessors, continuing subjects and successors with dated
support. Carry faculties, memory and access only along the actual
correspondence. Resolve in-flight reports, grants and unfinished attempts
against that correspondence. Preserve paid costs; release only claims
that have actually ended. A member that departs intact keeps its own experience.
An old address cannot silently redirect a private message or reward to a
new occupant. On refusal, restore everything, including pending work.
The record may retain evidence unavailable to any surviving mind.

**Learning crosses the cut differently from action.** On true division
(1411) both successors retain unresolved expectations from the shared
past. Deliver subsequent evidence only along its actual paths. Test a
late result reaching one successor after reload. The historical attempt
and its bill still occur once; neither a normal newborn nor a departing
ally inherits that pending experience. At genuine fusion (D43) keep
conflicting habits with their contexts, strengths, reliability and
sources. Test opposite responses to one cue: one decision, both traces
still available, then specialization or suppression with new experience.
Do not average them at the cut.

**Done when** independent cuts to a report path, membership, an essential
organ and a mandate distinguish stale information, replacement, lost
support and lost jurisdiction. Contrast temporary isolation with real division,
complete turnover with re-creation, and integration with two independent
minds serving a larger subject. Check who can decide, spend, remember
and learn after each transition. Include a member shared by two groups.

### One implementation at several resolutions

**Compile the same work for both paths.** Extend the [process compiler](2026-12-31_cosmograph_architecture_plan.md#make-a-definition-executable)
with each bound operation's reads, possible effects, due boundaries and
available methods. Use [E6c](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit)
for competing work. Its four records are proposals, not a second API to
implement here. Emit ordinary claims for real operations, not every
intermediate signal. Do not let an index of possible dependencies stand
in for evidence of what actually happened.

| Changed input | Recompute | Preserve |
| --- | --- | --- |
| Inherited revision, enabled world rule or closed-over parameter | Only the affected compiled definitions, coarse methods and derived signatures | Older bases still in use, earned differences, saved choices |
| Body topology, support, role or mandate | Affected bindings, routes, opportunities and executable requests | Surviving state by origin, sunk costs and original dates |
| A transfer, new exposure, lost contact or arriving message | Settle the affected interval to contact. Update the changed amounts and reconsider affected boundaries | Other processes' clocks. Index arrivals, rare changes and crossings, leaving frequent work on periods |
| A change of representation | Rebuild local indexes from the accepted state and hand off outstanding work at the cut | Subject continuity, settled totals, correlated differences and dated evidence. A cache miss must not roll another life |

For [minute work](../shared/cosmograph/src/schedule/mod.rs), bind reads
to the opening frame. Resolve claims before publishing state changes.
Extend both [framed merging](../shared/cosmograph/src/schedule/frame.rs)
and [publication](../shared/cosmograph/src/stage/publication.rs):
combine deltas to stocks, serialize or jointly resolve competing updates
to one controller, and queue delayed outputs once. A later writer must
not overwrite an earlier debit or credit.

For [ring and day work](2026-12-24_daily_settlement_plan.md#physiology-between-decisions),
share the compiled operation across equivalent forms. Batch independent
uses; advance predictable amounts to the next valid boundary. Keep
mutable quantities and the joint distribution of consequential
differences with the represented shares. An exact topology or live
commitment can require a finer binding. When no reduction applies,
run the affected dependency set finely. The current global refusals
remain until the missing methods or local fallback exist. Do not bypass
the continuity pause or remove followed-site protection.

**Save facts, rebuild indexes.** Extend [State](../shared/cosmograph/src/simulation.rs),
[journal](../shared/cosmograph/src/journal.rs), [witness inputs](../shared/cosmograph/src/simulation/preimage.rs)
and [snapshots](../shared/cosmograph/src/history/snapshot.rs) together.
Keep reachable source revisions and overrides, owned balances and
breakdowns and fractional balances, active bindings with lasting consequences,
delays, spent decisions, recovery, expectations, observed gaps and learned
changes. Keep membership, authority and the distinct dates and evidence
of formation and recognition. Derive compiled tables, reverse lookups, queues of
predictable crossings and presentation from those facts. If removing a
cache changes the next accepted result, the missing input is state.

Version changed behavior as well as data. Load supported older records
under their original meanings. On explicit migration preserve established
results, identify unresolved bindings and never manufacture an old
exposure or teacher. Do not silently reinterpret a historical defence
score as a stored amount. Check ordinary resume separately from replay
from genesis and a fork with a shared prefix.

### Acceptance and removal

**One audit by use.** Extend [catalogue checks](../shared/cosmograph/src/catalog/tests.rs)
and [repertoire tests](../shared/cosmograph/src/repertoire/tests.rs)
to join every part, trait, effect site and occurrence to the emitted work
or a named gap. Check gate direction, timing, costs and the opposite
condition. A diagnostic makes missing work visible; it does not satisfy
a required use. A new combination of supported instructions should need
data, without another branch in feeding, choosing or daily settlement.

**Retire a shortcut by replacing its callers.** For the [candidates below](#what-can-go)
compare the old result and the compiled one on the same inputs without
committing both. Require exact unchanged grants, dates, balances and
continuations. For deliberately changed semantics test the contrast:
empty versus inherent, unseen versus absent, immediate relief versus
delayed harm, compliance versus attempted control. Keep a compact fast
path when it computes the same answer. Remove independent logic from
runtime, generation, previews and reduced methods once its uses pass;
retain old interpretation only where a supported record needs it.

**Check the whole simulation.** Extend the [division fixtures](../shared/cosmograph/tests/harm/division.rs),
[collective controls](../shared/cosmograph/tests/society_collective/strategy.rs)
and [settled-world checks](../shared/cosmograph/tests/settled_days.rs).
Interrupt before and after a delivery, injury, membership change, fusion
and a due decision. Compare rejection rollback, cold and warm caches,
worker partitions, saves, full replay and continuation. Require the same
accepted history under the same model, including the next pending work.
Compare different resolutions under [S4](#s4-what-to-compare), across
generated worlds, with the actual cost of movement, growth, learning,
accounting and recovery. Count shared definitions, mutable bytes by
share and by realized life, active connections, due evaluations, contested
claims, forced refinements and time per simulated day. A gain that comes
from dropping a required connection, rare life or obligation fails.

**Engineering still open.** Choose the encoding and sharing layout,
draw algorithm, accounting units and size of the small copying charge,
way to group duplicate inputs and value of the ceiling. Measure estimator
error, processing and recovery times and the persistence interval for
each kind of organization. D44 sets sixteen levels with eight shared;
that does not fix their meanings, the number of instructions, controller
size or the grouping threshold.

## Phases

These are four obligations on existing owners, not a build order.
**Reading, not ruled:** the logical records, algorithms and checks below
are proposals for meeting the decisions. Names in tables denote data,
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

**Ruled (1581).** Each process supplies inputs, effects, boundaries and
available methods. Use the same definition to derive applicable reductions
or bind a specialization. Explicitly retain finer execution for unsupported
reductions. Confirm that a newly composed effect reaches both the
[scheduler and record](2026-12-31_cosmograph_architecture_plan.md#where-the-information-lives)
with identical meaning, including its conditional branches.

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


#### Shared physiology

**Ruled.** [D37 and D38](2026-12-31_cosmograph_architecture_plan.md#individual-composition-and-interacting-payloads)
permit both individual composition vectors and effects between payloads.
They do not require every life to carry a fixed list of chemicals.

[D24 to D27](#genetic-instructions-and-recursive-agency) settle the common
language and what can change. Set the world's basic properties and
transformation laws at founding. Its first inhabitants need not exhaust what those
laws can produce. Distinguish three facts:

* **What it does.** Derive properties from the combination. Two products
  can serve the same use and differ in other respects.
* **Where it came from.** Keep the actual sources and transformations.
  Convergence does not restore an extinct source or its history.
* **What carries it.** Bitterness can follow the tissue itself. A coating
  or stored product can move and run out separately. A reading of either
  cannot create another stock. [S8](../mesocosm/design_docs/2026-10-28_sim_plan.md#s8-the-trophic-grammar-on-native)
  owns transfers and conversions.

**Reading, not ruled.** In
[Creatures](https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp434.pdf)
emitters, reactions and receptors connect development, drives and
learning. Borrow the connections. Make the same derived substances
available inside and outside bodies through actual transfers. Borrow
[shared interaction rules](https://gamesbeat.com/the-legend-of-zelda-breath-of-the-wild-makes-chemistry-just-as-important-as-physics/)
rather than an authored outcome for each pair.

[Five instructions](#five-genetic-instructions) compile to three kinds
of work: development, reactions and signals. [Translate the catalogue](#translating-the-catalogue)
by what a part actually does. [Remove duplicate rules](#what-can-go)
where the compiled result can take over. [Compose subjects](#when-agents-make-another-agent)
through the same working connections.

**Keep the fact separate from the response.** Reserve depletion can
raise hunger; a second signal can suppress the felt need without refilling
the store. Body maintenance still charges the real reserve. A plant or
fungus can regulate growth, send signals or sustain a network without a
deliberative chooser. Bind possible responses to faculties, not kingdoms.
A compatible exchange changes the prospects of both partners only if it
takes place. Stable cooperation still depends on timing, access, cost
and competing uses.

**Learn from the contact as perceived.** At choice, keep the sensory
features actually available (for example odor, size and movement),
uncertainty, internal state, selected act and expectation. At feedback,
join subsequent perceived changes to eligible experiences under
[L2](#l2-what-a-learner-can-change) and architecture D27. A similar cue
can evoke a response learned elsewhere. Neither a hidden lineage ID nor
the authoritative explanation becomes a sensory feature. A learned
association can affect the next choice without changing the physical
properties of what was sensed.

##### Five genetic instructions

**Ruled, D24 and D25.** Grow, Produce, React, Respond and Wire are the
common instructions. Add another only where composition cannot express
the operation. A trait is a reusable bundle. Linked bundles can pass
together while their instructions can diverge. Vary parameters and allow
duplication, deletion, recombination and reconnection. Keep physically
possible failures distinct from malformed definitions.

**Reading, not ruled.** A catalogue part is one arrangement of bundles. A living part is what the creature
actually managed to build. It can express several functions, fail at
some, and lose one without losing the others.

Use G1's definition, operation and port records. The five instructions
are ways to write them, not five new simulators. An inherited row has an
origin within a versioned definition, a selector (where and how many),
an expression condition (stage, local inputs, support), parameters and
typed connections. Spell out the source and recipient, unit, delay,
combination rule and meaning of absence on each connection. Distinguish
a missing *required definition* (reject), a lost *binding* (suspend or
retire that use) and a valid reading of zero. A selector for both sides
of a body expands to two occurrences, not two writers to one cell.

A row selects a checked operation, not an arbitrary callback named
after the desired behavior. A rate can depend on declared inputs;
it cannot search the world for a partner or edit another ledger.
If the world lacks excavation, writing “dig” on a Wire output exposes
that gap. It does not close it.

| Instruction | Arguments beyond the common fields | Result and boundary |
| --- | --- | --- |
| **Grow** | Parent attachment and local frame, bounded pattern of copies, developmental operation, shape parameters, cell allocation by function, build and upkeep demands, stage changes | Submit growth against reachable supplies. On admission expose the new part, capacity, paths and local controller sites with M1 correspondence. A recipe for a gland cannot secrete. Injury can leave its store but disable its outlet. |
| **Produce** (including release) | Source store or named conversion, supported rate or amount per trigger, destination, carrier, route and limits | Compile to a transfer, or to **React** for manufacture followed by transfer if needed. Issue only what was made or available. Account for retained product, actual export and loss to a named sink. A cue carried by that material is a reading, not another debit. |
| **React** | Where inputs meet, quantities in and out per extent of work, required but unspent support, rate law, capacity, divisibility and residual products | Request one connected operation. Settle the admitted extent against rivals, write all deltas together, carry rounding residue. A gate or reusable tool is not a consumed input. The same operation can run in a part, a body, a host habitat or the ground. |
| **Respond** | Accessible reading (amount, amount per occupied volume, flux, damage, light, strain), filter, curve or switch, delay, persistence and target parameter | Turn a local measurement into a signal such as felt need, readiness or a rate change. Keep adaptation and on/off state with the receptor. An absent volume yields an unavailable sample. A receptor that binds material needs an accompanying transfer or reaction. |
| **Wire** | Source and destination selectors, allowed channel, gain and delay, integration or local policy, initial state, adjustable connections and learning rule | Connect transduced signals to other units, a controller, candidate score or report. Update funded state, return a request or influence. The chooser, motor and world still own selection, attainable motion and actual effect. |

**What this compiles to.** Grow uses [development](../shared/cosmograph/src/development.rs)
and the [grammar](../shared/cosmograph/src/rules/grammar.rs). Repeat,
branch, radiate, differentiate, accrete, fuse, partner, partition and
stage switches remain useful operations within it. A deposit describes
material work, even where a grammar places its source. Produce and React
use [scheduled processes](../shared/cosmograph/src/rules/mod.rs), native
transfer and transformation under [S8](../mesocosm/design_docs/2026-10-28_sim_plan.md#s8-the-trophic-grammar-on-native).
Respond and Wire use M and L. A response can operate alone. A network
can be recurrent without making every receptor an agent.

The existing [15 functions](../shared/cosmograph/src/rules/body.rs)
describe *what is there to work with*. They are not rival instructions:

* `support`, `adhesion`, `grip` and `contract` supply structure,
  attachment and force. A motor uses them; a wire cannot replace them.
* `intake`, `store`, `circulate`, `gate`, `secrete` and `excrete`
  constrain what can enter, remain, travel or leave.
* `fix` and `respire` support conversions. `sense` and `conduct`
  support observation and transmission. `reproduce` supplies capacity,
  not a guaranteed offspring.

**Inheritance and cost.** Use [FormGenome](../shared/cosmograph/src/lineage/form.rs)
for inherited values and variation, not chemicals. Its scalar, turn,
count, choice and flag parameters can change a branch count, release
rate, receptor curve or starting connection. Keep linkage, bounds,
streams for form, color, pattern and motion, and the actual
[policy scope](../shared/cosmograph/src/directing/policy/scoped.rs).
Resolve the inherited revision and permitted overrides by origin.
Record a copy's new origin and its source. On recombination, reconnect
by origin and compatible ports, not row position. Deletion can leave
a well-formed receptor with nothing to detect. Do not quietly supply
its missing partner or reject the descendant because it fares poorly.
Reject invalid units or undefined required operations. Validate the
expanded result before accepting an edit. A changed rule for descendants cannot edit a living
adult. An acquired function needs its own source. In particular
[secrete](../shared/cosmograph/src/rules/body.rs) is acquired, not a free
starting function because Produce occurs in the recipe.

Share compiled tables by effective revision. Group like operations by
input layout and method. Bind local indices to living occurrences and
store only changing quantities, outstanding work and differences there.
A body composition entry is either an owned amount or a reading of
named accounts. Never add a total to its parts. Individuals sharing a
recipe can have different contents, wiring and experience.

**One timeline.** Compile reads for scheduling and claims for settlement
separately. With a known trajectory, schedule the next crossing only up
to the next possible change of inputs. An earlier delivery, lost path
or competing draw ends that prediction. Settle elapsed work, then
recompute. Run continuously changing work on its own periods. A new
reading can wake a response without forcing a deliberation. On feedback
use G2's delay or bounded solver, not row order. A release, contact,
conversion and recognition can have four dates. Save due work, residue,
delayed signals and pending credit. [E6c](2026-12-31_cosmograph_architecture_plan.md#settle-across-methods)
owns the proposed execution records; a gene owns none.

**Illustrative binding, not a file format.** A two-sided forager can
both follow and maintain a trail. One inherited definition expands
across the body and into processes at the places it visits:

| Row | Binding at runtime |
| --- | --- |
| Grow | For each anterior side, develop a sensor with its own origin, direction and path to conducting tissue. Bind an outlet only on a working release path. |
| React | At a supported store, convert available material to trail stock plus residue according to the world's recipe. Supply the named stock, not a “trailing” flag. |
| Produce | On an admitted marking effort, move stock through the outlet to the contacted surface. The surface now owns it and its subsequent decay. |
| Respond | Each sensor samples only the surface in its reach at its own time. Output a dated strength and confidence. A damaged side is missing, not a clean surface. |
| Wire | Compare the available signals in the body's frame. Feed directional evidence and current need into the route policy. Separately connect a successful return to a candidate marking effort. Credit follows perceived results. |

The surface couples unrelated travelers without naming partners. A
creature can read a trail it cannot make, maintain one it cannot read,
or exploit a trail made by another lineage. A functioning collective
needs [more than that](#when-agents-make-another-agent).

For example, let a store offer six units and a competing use leave four
for release. Three reach a second body and one stays on the ground.
If each conversion takes two delivered units and returns one retained
and one waste unit, the recipient has one unconverted, one retained and
one waste. Together with the ground unit these account for all four.
A responding circuit can suppress appetite or learn avoidance; neither
can reverse those entries. This is illustrative arithmetic, not a rate.

##### Translating the catalogue

**Reading, not ruled.** Keep the [source catalogue](../shared/cosmograph/datasheets/catalog)
and [combination rules](../shared/cosmograph/src/catalog/generate.rs).
The change is what comes out. A part recipe combines the instructions
from its traits with the effects bound to its sites. Compile **each**
declared use, not the first one that makes a port. Merge identical
references to one occurrence, not genuinely separate contributions.
Produce a diagnostic per unbound use. Supporting a part's shape does
not establish its effects.

Here is the translation by job for the current 80 trait keys and 68
effect keys (prefixes omitted). Read across as possible bindings, not
a new compatibility table. Catalogue preferences guide generation (D34).
Some rows require world processes that do not exist yet.

| Trait bundles | Effects needing a binding | What the instructions provide and what the world does |
| --- | --- | --- |
| broad-leaf, needle-leaf, c4-fixation, shade-tolerance | shade-cast, smother-mat | Grow exposed surface. Respond to available light and React at the supported rate. Actual cover changes light for neighbors through geometry. |
| deep-root, broad-root, scarce-nutrient-uptake, nitrogen-fixation | soil-draw, deep-draw, scarce-draw, nitrogen-deposit, aerate-soil | Grow access and transport. React on reachable stocks and Produce returns. Soil depth, disturbance and distinct supply accounts belong to the site. |
| rigid-stem, woody-tissue, fire-resistant-bark, cell-wall-fibre, silica-grit, large-body | tough-matter, bulk-immunity, slow-litter, root-turnover | Grow material and structure. Contact, load, disturbance, size exclusion and decay read actual properties, including after death. |
| storage-body, resprouting, drought-tolerance, cold-tolerance, dormant | regrow-after-bite | Grow storage. Respond to damage and environment, regulate consumption, release real reserves and fund replacement growth. |
| fast-growth, high-fecundity, semelparous-burst, runner, seed-bank | bank-germination, fire-seed-release | Respond to stage, stores and triggers. Allocate between survival, growth and reproduction. Birth, survival and descent stay world facts. |
| wind-seed, floating-seed, burr-seed, fleshy-fruit, spore-cloud, pollen-load | pollen-pickup, seed-attach, spore-burst, seed-release, scatter-propagule, sugar-reward | Grow a carrier or attachment. Produce a paid release or reward. Wind, water, another body and subsequent establishment determine travel and success. |
| hollow-conduit, hyphal-net, mycorrhizal-sheath, nectar-gland, exudate-gland | nutrient-for-sugar-swap, exudate-trade, nutrient-handout, nectar-reward | Grow connected stores and outlets. Bind each direction of exchange to Produce or React. Check compatible carriers, contact and delivery independently of benefit. |
| jaw, grinding, piercing, broad-mouth, gripping-limb | graze-producer, take-prey, grip-hold, grind-tough, pierce-armour, suck-sap | Grow reachable effectors. Wire attempts where controlled. Mechanics settles contact and penetration; intake transfers only the portion won. |
| plated-armour, thick-hide, chitin-shell, spine, breakaway-limb | armour-threshold, spine-prick, shed-part | Grow resistance, edges and attachments. Respond where release is regulated. Contact, separation, damage and ownership survive without a mind. |
| dead-stock-mouth, scavenging, coprophagy, litter-feeding, decomposer-eating | scavenge-fresh, scavenge-aged, eat-decomposer, eat-dung, eat-litter, category-harm | Separate what can enter, what can be used, what hurts and what looks worth trying. Grow access, React on delivery, Respond to cues, Wire preference only where supported. |
| digestive-enzyme, cellulase, lignin-breaker, detox-tolerance, gut-symbiont-chamber | digest-wood, detoxify, gut-unlock, nutrient-rich-flesh, fresh-carrion, dung-deposit, flesh-ageing, rot-to-soil | Grow a compartment. React on the actual contents, Produce returns. A living partner must actually be present. Residues can keep changing after the producer dies. |
| alkaloid, tannin, cyanogenic, venom, sting-cell, decomposer-toxin | toxin-bite, sting, inject-venom, toxic-litter | Grow support. Produce into a store, transfer through the contact that happened, React locally. Keep mechanical injury, delivered load, resulting harm and sensed warning separate. |
| allelochemical, antibiotic, anti-parasite-chemistry, immune-response | allelopathic-inhibit, resist-infection | Produce, React and Respond at an actual exposure. The target can be another payload. The recipient's state matters independently of the source's identity. |
| host-entry, host-feeding, host-aid, vector-bite, pathogen-load | enter-host, host-feed, host-aid-gift, transmit-pathogen, trophic-transmission, release-pathogen | Grow interfaces. Transfer stocks or actual occupants through contacts. Hosted lives retain their own descent, costs and opportunities. A host response does not grant the guest control. |
| keen-sense, scent-tracking, warning-colour, camouflage, lure, alarm-signal | warning-display, camouflage-hide, lure-bait, alarm-signal, track-prey | Grow visible surfaces or sensors. Produce a carried cue where needed. Respond to what arrives. Wire interpretation and learned expectation. A display cannot write its observer's belief. |
| fast-legs, ambush, burrowing | flee-burst, ambush-strike, burrow-refuge | Grow effectors, Respond to opportunity, Wire aim and coordination. Travel, excavation and attack need time, actual work and a world operation. |
| brood-care | nurse-young | A need or recognized relationship can recruit a response. Wire a choice, then transfer what the caregiver can provide. Kinship, perception, competing obligations and learning are separate. |

**Where an effect goes.** On [catalogue records](../shared/cosmograph/src/catalog/types.rs),
keep kingdom weights, shape and function defaults for generation; keep
models, analogues and category for editing and explanation. Translate
`admits`, `emits` and `unlocks` to typed access, transfer or capability,
not success. Bind strengths to measured support, attack or defense;
light response to a rate input. Resolve `via` and `needs` to actual
implementations. Replace declared reader names as execution evidence
with compiled dependencies. Charge construction once per built unit;
a quoted `cost_mg` is not automatically a fee on every use.

Bind contact, eating, being eaten, death and soil to distinct participants
and times. Preserve target, gate polarity, onset, intensity, duration,
decay and stacking where specified. A death release can be funded only
by what remains. Schedule later work on the surviving carrier or place.
Neither a missing operator nor a failed transfer can be repaired by
calling the effect a trait.

**Read actual recipes across the table:**

* `resprouting-tuber` combines storage, regrowth and drought response.
  Its bite and death bindings compete for the same stock. A lost
  connection can prevent regrowth without erasing the tuber.
* `grazer-lips` binds eating **and** return to soil. `tannin-leaf` and
  `detox-gut` change the consequences of what gets through. `trail-nose`
  can supply information, not a promise of edible prey. Let two possible
  foods share a cue. A learned avoidance may transfer to the harmless
  one even though the physical effect does not.
* `mycorrhizal-root` can expose an exchange and an exudate use. A
  `hyphal-mat` needs branched reach even before deciding what it can
  deliver. A `wind-pod` needs release and carriage even if it has
  nothing resembling a mouth.

##### What can go

**Reading, not ruled.** The main simplification is to remove competing
answers to the same question. Keep useful compiled shortcuts. Remove
each as a *source of behavior* only when its replacement covers the uses
on the right. This is a deletion test, not a claim that the proposed
compiler runs.

**Remove the duplicate decision, not its consumers.** In particular, The genome
already replaces some meal harm and supplies taste, urges and readiness.
Keep those paths. Remove the second explanation for a particular effect
only after its supported routes, consumers and inactive-genome rules
are accounted for.
[port activation](../shared/cosmograph/src/mosaic/ports.rs) checks live
support, [nearby offers](../shared/cosmograph/src/directing/offers.rs)
also use `serves_need`, and [guard](../shared/cosmograph/src/ecology/guard/read.rs)
reads exchange metadata. Switch these readers to the compiled facts
before deleting the old source. Keep direct recipes and noncatalogue
worlds working. A compatibility adapter can read an old recipe without
letting both systems post changes.

| Candidate for removal or narrowing on main | Replacement and what must survive |
| --- | --- |
| The mandatory `IntakePort` in [repertoire admission](../shared/cosmograph/src/repertoire.rs), the special `tissue` escape for senses and port-only equivalence in [founder selection](../shared/cosmograph/src/bodied/catalogue.rs) | Admit a supported construction independently of feeding. Compare functional outputs, not just food ports. Keep compact prefilters for genuine mouths and exchanges. [Final shape W3](2026-12-28_final_shape_plan.md#w3-readable-micro-voxel-creature-anatomy-unified-body-shading-and-3d-vtt-wildlife) owns preserving shape identity. That alone cannot supply the missing behaviors. |
| The six public `lowering` variants as separate combinations of feature flags | Use one checked compiler and an explicit rules context. Convert the [preview](../shared/cosmograph/examples/lineage_preview.rs), [canopy checks](../shared/cosmograph/src/trophic/canopy_light.rs) and existing refusal tests. Keep only wrappers needed by callers. |
| The chain of trait and effect name tests in [`feeding_port` and `guard_organ`](../shared/cosmograph/src/repertoire/lower.rs), including the special regrowth combination | Compile all supported uses and gates to indexed capabilities. A leaf can shade, feed and defend. Keep geometry, the 15 body functions, actual stores, mechanical resistance, viable growth, severing, contact and payment. Derive a fast regrowth flag if useful. |
| [`Guard::toxic`](../shared/cosmograph/src/ecology/guard/read.rs) as a separate source of harm from secreting cells, and blanket tolerance for a modeled payload | Distinguish a property of bitten tissue from a separately delivered dose (D27). Use actual contact, transformation, susceptibility and timing. Preserve the intended defense, its price and nonchemical injury. Do not apply both shortcuts and reactions. A different result for an empty reservoir is intended, not a rounding error. |
| Hand-listed good names in `exchange` and independent biological rules for each partnership | Compile offers, intake, conditions and costs from the same bindings. Keep [`supplies` and `bargain`](../shared/cosmograph/src/ecology/mutualism/partners.rs) as possible matchers, real carriers, simultaneous terms, physical transport, settlement, actual partners and reliance. The [16-good mask](../shared/cosmograph/src/process/port.rs) is not a body inventory limit. |
| [`serves_need`](../shared/cosmograph/src/directing/choice.rs) guessing biological benefit from effect shape and a catch-all matter case | Compile the physical maintenance requirement, felt pressure via Respond and believed relief via Wire separately. Keep named needs, explicit account and campaign goals, welfare readings and actual conditions of survival. Hunger can be suppressed in a starving body. |
| A fixed eight-input scorer as the only neural shape; one [pending act](../shared/cosmograph/src/schema/learned.rs) as the whole explanation of delayed learning | Express the small scorer as one motif. Keep cheap direct weights and act biases when sufficient. Replace blanket expiry penalties with D40. Bind to perceived features, attempt, expectation and observed result under L2. Retain [learned differences](../shared/cosmograph/src/directing/learn.rs), [route knowledge and scoped movement](../shared/cosmograph/src/directing/movement/roads.rs), practice, teaching and authorized transmission. |
| The lineage marker as the sole test for mind division | Preserve its existing meaning for historical records. Resolve actual organization through the same transition logic on direct, staged and daily cuts. Keep the checks for living successors, memory capacity and source identity. |
| Separate handwritten definitions of what the same creature can do at different scales | Derive the inputs and limits for [daily methods](../shared/cosmograph/src/population/dynamics/compile.rs) from the same rows. Keep specialized kernels, correlated distributions and exceptions. Refine where a threshold, joint obligation or particular history is at risk. A reduced method is still work to implement and qualify. |

**Behavior is not another trait switch.** For each actual opportunity,
distinguish physical access, registration, expected benefit, preference,
commitment and outcome. A movement rule can score perceived destinations;
[choice](../shared/cosmograph/src/directing/choice.rs) still weighs moving
against eating, tending, resting or continuing a project. Directions
are parameters of an attempt, not four inherited instincts. A trained
reflex may respond locally within its limits. Recall, a priority sheet,
a nudge and a plan can bias the same chooser. Only an equipped mind can
reason from known effects. Neither a strong signal nor a plan supplies
another subject's consent. Teaching, custom, offices and claims are
history and organization, not genome fields.

Keep [Part, Entity and Lineage](../shared/cosmograph/src/schema.rs),
their identities and the facts tested by other rules. A named trait
can remain an editor bundle, an inherited marker, a condition asserted
by a ruleset or a derived description of working abilities. Only the
last follows loss of support automatically. Distinguish the anatomical
[process registry](../shared/cosmograph/src/process/registry.rs) from
a scheduled `rules::Process`. The five instructions replace neither.

**Done when** linked instructions can pass together, a copy can diverge
and a recombined set retains its actual sources. Reconnect just one
copy; delete its input and keep the valid but ineffective descendant.
Reject a mistyped connection. Derive a product absent at founding from
two independent sources. Test equivalent use, distinct origins and exact
accounts through save and reload. Wash off a coating and empty a store
separately: neither change removes an intrinsic property of intact tissue.

A catalogue audit accounts for every authored and generated
part, every trait contribution and each effect at each site. Compare
bindings against source, not just admitted part counts. Every required
use has an owner, unit, support, timing and method or a specific refusal;
adding a sense cannot erase a trade. Preserve the difference between
the two grazer recipes in [Findings](#findings) even if both pass
the same food filter. Compare old and compiled behavior
on unchanged semantics at fixed inputs and draws. Require identical
accepted transfers, charges, targets and continuations there. For changed
semantics assert the intended difference directly: block the outlet,
exhaust the store, remove the partner, disconnect the receptor and swap
only the cue independently. Interrupt contact and sever a part. Holding
delivery fixed, a lost receptor changes response, not the delivered
amount. Changing only a cue can change a learned choice without
changing the reaction. Check delayed credit after two contacts. Reload
before feedback and require identical outstanding experiences and
updates. Compare with learning disabled and a subject unable to detect
the cue. Preserve established facts on save migration without inventing
old exposures. Apply [population checks](2026-12-24_daily_settlement_plan.md#physiology-between-decisions)
and [S4](#s4-what-to-compare) to behavior over generated worlds.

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
geometry, contacts and optional bounded integer `Exertion` witness
(`attempted_milli`, `slip_work` in `0..=1024`, active effector `PartId`s; D22,
case 1546) with actor, site, body and terrain revisions. `Handback` checks
reach, support, occupancy and contacts and stays strictly matter-neutral.
Settle admitted exertion, actual transfers, injuries and learning evidence
once through the actor's native locomotion/upkeep processes within the
single-tick metabolic rate. A refused stale submission confers neither travel,
cost nor practice. A valid attempt that failed to move can still commit costs
and teach. When an impact interrupts a move, count work already admitted once,
invalidate the obsolete remainder and rebind. Record accepted outcomes in sim
units so replay does not depend on the renderer or frame rate.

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

**Ruled (1559).** A particular inherited or developed faculty permits
bounded planning from known effects. Other minds can still learn
associations. A strong learned response need not involve planning.

**Ruled (1573, 1574 and 1576).** Budget ordinary reasoning inside a
decision. Extended thought takes time and attention; allow routine
activity concurrently only where the mind supports it, with interference.
A forecast can branch on another subject's responses. A joint plan needs
communication and agreement. In a real composite subject exchange
observations, deficits, priorities, constraints and outcomes over actual
paths. Assign an action directly only within legitimate control. Share
state only where organization supports it. Keep one owner per decision.

**Checks.** Sever a report path, revoke authority and divide a shared mind
independently. Distinguish missing information, forbidden assignment and
separate memories. Interrupt extended thought while walking; account
for elapsed time once, retaining actual motion and any surviving intent.

**Reading, not ruled.** Give [reasoning about a purpose](2026-12-13_everyday_life_plan.md#how-an-ambition-becomes-an-action)
the subject's current capacity and believed effects. Return a candidate
next response to L3. Do not give a planner another choice that tick.
Track any cost through the same body as other activity. Test loss and
recovery of the faculty independently of learned responses, knowledge
and ability to perform the act.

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

##### When agents make another agent

**Ruled, [D30 to D33](#genetic-instructions-and-recursive-agency), D41 and D42.** The
members can **implement** the next subject. What matters is a continuing
way to perceive, decide and commit shared resources. It can emerge from
their interaction. An inherited structure can favor it without prescribing
it. Autonomous members can have their own objectives and learn from
different results. They may develop shared reinforcement. A regulator
need not have interests; a common reward need not confer authority.
Use [formation and integration](#a-subject-made-of-subjects) to date
a continuing subject and distinguish it from overlapping organizations.

**Reading, not ruled.** To the next level, expose senses, a limited
repertoire, continuing state and actions with uncertain results. Inside,
each can be the work of several other subjects.

[TAG §3 and Algorithm 1](https://arxiv.org/pdf/2502.15425#page=4)
wrap a level of agents as the environment (`LevelEnv`) for the level
above. Policies use observations from below and actions from above;
communication functions send messages and rewards up. Adjacent levels
can have many connections. That is an interface for coordination. The
[paper's discussion](https://arxiv.org/pdf/2502.15425#page=8) explicitly
says the depth and connections were specified in advance. It does not
tell us when a swarm becomes a subject, how a colony divides or who
may commit its stores.

**Three different arrangements** can produce the same visible movement:

* Members follow local cues. A trail forms, but nobody chooses for the
  group. A summary of the flow is adequate for some questions.
* Members jointly decide. Their exchanges and a binding procedure turn
  several local preferences into one commitment. The procedure **is**
  the higher policy. Its state may be distributed among members and
  durable markings. A neural network can implement some or all of it.
* A coordinating organ or authorized office chooses from reports. Its
  policy has actual support, time, jurisdiction and failure modes. It
  implements the group's decision in that domain, not a second vote on
  top of an already binding collective decision.

A reflex or a filter need not be a choosing subject. Two agents
coordinating by a signal need not form a third. For a genuine composite,
name the continuing bearer, what it can decide together, what implements
the decision and how a result binds it. [Colony organization](doctrine.md#mesocosm-7-colonies)
and [political authority](2026-12-13_everyday_life_plan.md#how-a-group-acquires-authority)
supply different answers. A faction can align without constituting a polity.

**Use the same boundary recursively.** These are bindings of G1, M1,
L1 and the world's existing relations, not a parallel tree of entities.

| At a decision boundary | What the next tier can use | What must exist underneath |
| --- | --- | --- |
| Subject, domain and interval | A continuing source of reports and addressee for requests | Dated membership, actual control or consent, decision procedure, support and succession. A shared member can serve several groups. A particular choice has one owner. |
| Observation | A stamped reading or report, its age, uncertainty and missing inputs | A source, encoding, channel, travel time, expiry and receiver. Combining duplicate reports does not multiply supplies or let a listener read the world ledger. |
| Repertoire | Conditional offers of work, duration, joint demands and dependencies | Capable members, contact, routes and competing uses. Combine shared capacities jointly. A forecast of willingness is not a reservation. |
| Downward influence | A target, priority, constraint, request or authorized assignment, with scope and lifetime | The route to each addressed receiver, authority at use and its remaining choices. An allocation is distinct from the member's method of using it. |
| Return and memory | Attained work, shortfall, refusal or pending result, as known | Settled contributions and actual observations. Keep each learner's goals, predictions and credit separate. A group may benefit while a member loses. |

For a biological organization, **Grow** lays down support and interfaces.
**Produce** and **React** maintain stores and change shared surroundings.
**Respond** makes local readings. **Wire** can carry an observation up,
let peer controllers coordinate or carry a target down. A nest trail
can be persistent shared state without being shared memory of everything
each worker has seen. Where the channel is speech, a practiced routine
or an institution, use the same ports with different implementations.
A gene need not encode a law. A sixth instruction saying “be an agent”
would supply none of these connections.

**Neural implementation.** For each due controller, collect delivered
peer and lower reports by relation, preserving direction and identity
where relevant. Combine them with its own state and admitted context
from above. Evaluate the funded circuit once for that decision. Route
its outputs to local candidates, messages and revised state. Repeated
members can share weights without sharing activation or credit.
Combination can itself be learned, but the circuit cannot include an
unconnected observation or spend a represented member twice. If a
binding decision is realized by the network of members, expose its
result as the composite's output. Do not evaluate a second circuit to
approve it. A vote can expose the same interface without learning.

**Trace across two boundaries.** At a colony event, delivered reports of
the nest's condition and incoming food can change a collective allocation
between tending and gathering. The deciding process may itself consist
of workers responding to one another. A call travels over an actual
trail. A worker receiving it still has its own condition, obligations
and knowledge of routes. Its selected journey sets a direction and
effort for its locomotor controllers. Local support and slip can change
the attainable stride. Only an achieved crossing changes arrival;
only delivered food changes the nest's stock. The controllers can
adjust coordination, the worker can revise its route preference, and
the colony can change subsequent calls using different evidence. A lost
trail can delay the last change even after the stock has changed.
That same colony can be a participant in another organization without
exposing the contents of each worker's mind.

**One settlement, not a recursive clock.** Replace a synchronous call
down through the whole stack with dated deliveries and due decisions.
Use the latest admissible reports. A reply cannot affect its own
premise. Resolve competing commitments together at contact; a parent
request and the child performing it refer to the same work. Debit the
actual bearer once, plus genuinely separate costs of communication or
deliberation. Roll a result up by contribution, not another transfer.
Keep the world's causal account distinct from any learner's credit.
A disconnected member can continue local work within surviving grants.

**What continues (D32, D33, D42 and D43).** Follow the organization and the state
it actually supports. A form can require a particular organ or survive
replacement of every original member. Neither attachment nor loss of
contact alone changes the number of minds. Distinguish:

| Resulting organization | Whose experience survives |
| --- | --- |
| Independent members constitute a larger subject | They remain learners. The composite has only what its method and channels support. |
| Two minds integrate into one | The fused mind may retain memories from both. Preserve conflicting recollections and their sources and keep supported habits distinct even when they pull in opposite directions. |
| One mind incorporates part of another | Follow the continuing mind. Trace the particular faculties or memories acquired; do not import the other's entire experience by default. |
| A shared mind actually divides (1411) | Each successor retains the whole experience still held, including pending expectations, then learns separately. Daughter stocks partition. |

**Proposed handling.** At growth, departure, fusion, incorporation,
fission or succession, rebind surviving endpoints and
revalidate outstanding authority. Keep costs already paid and delivered
reports; route or expire things still in flight by their actual path.
Keep [mind continuity](2026-12-14_cosmograph_simplification_plan.md)
distinct from splitting or merging a cohort.
A queen's death can end reproduction without making her the previous
owner of every decision. Aggregate or expand the implementation behind
a boundary only if it preserves binding choices, capacities, delays,
losses and protected history under [S](#s-behavior-across-scales).
Neither following a member nor grouping a population creates authority.

**Done when** the same boundary accepts a distributed decision and a
coordinator, and a mere crowd cannot commit a shared stock. Cut the
upward report, expire the call, withdraw a member's mandate and injure
an effector independently. Expect stale knowledge, missing influence,
refused authority and reduced performance respectively. Give two groups
the same worker: concurrent claims cannot spend two intervals. Save
between dispatch and arrival, change membership, then resume. Compare
accepted dates, mandates, debits, delivered reports and pending learning
exactly with uninterrupted execution under the same model. Change
detail separately and check the protected facts, not identical tactics.

Give a member and its group conflicting feedback, then connect a shared
reward. Check who learns and who can spend in both arrangements. Preserve
identity across complete supported turnover and a temporary outage.
Contrast loss of an indispensable support. For each row above check
decision ownership, accessible memories, origins and obligations before
and after reload. Neither attachment nor a change of solver grants access.
An integrated mind can remember two incompatible reports without either
becoming world truth.

#### L2. What a learner can change

**Ruled, D28 and D29.** Felt relief can reinforce a choice while the
underlying need persists. Pleasure, sensed recovery and later understanding
can teach independently, with different signs. A mind can learn to distrust
its own relief, or never connect the harm to the act. A signal must travel,
but its meaning can evolve or be learned by senders and receivers.
An inherited interpretation can specialize or change. Two populations
can read the same call differently; another species can exploit it.

**Reading, not ruled.** Distinguish sensing the carrier, interpreting
the cue and trusting the sender. Record which feedback reached this
learner, through which path, for which attempt and when. Never infer
sensed recovery from a hidden ledger entry.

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

**Ruled (1572).** Failure can activate a preselected alternative in
the same undertaking, a reflex or a trained contingency. Check triggers,
remaining time, actual bodily means and costs. Keep the decision budget
and every expense. A failed choice without such a branch cannot simply
take the next ranked row. Check both with and without a released grant.
[Primary bids and contingencies](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#what-runs-together)
(1598, 1599) govern the resulting contest. An alternative can be ready
and still lose access. Authority to optimize a group's allocation extends
only to the resources it controls.


[Mesocosm M3](../mesocosm/design_docs/2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play)
owns the deliberative path. Assemble feasible combinations of act,
place, target and binding before reducing them to a winning target.
Represent alternatives by what this subject could distinguish; keep
opaque IDs for execution. Distinguish absent, unobserved, remembered
and reported cues. A copied player's omniscient view would train the
wrong animal. Under [1604](2026-12-13_everyday_life_plan.md#how-an-ambition-becomes-an-action)
an equipped subject can value discovery itself. Vary a hidden result
without changing perceived options. Compare admitted unsuccessful effort
with validation refusal.

**Recall is not action selection.** A priority sheet (D7, D9–10, D14, D16–17)
governs competition for readiness. A standing preference about what to
*do* is advice. A lock protects retention. These are separate controls.

| Record | Required information |
| --- | --- |
| Sheet | Owner and addressed scope (lineage, subclade or member), revision, authority to edit, explicit or delegated control of each part, origin of the active priorities |
| Row | Stable key, known response and ability, cue for recall, conditions for use, priority, author or learner and source revision. Show required senses, target or place, current match and reason for exclusion |
| Delegation | Member, start and basis (cleared or a specific sheet revision), evolving personal changes, evidence and current revision. Two recipients of one sheet can diverge |
| Suggestion | Proposed change, prior version, supporting and contrary observations, situations gained or lost. Distinct from an accepted edit |
| Decision reading | Perceived inputs including unknowns, reachable responses, places available, competing ranks, ready set, applicable actions and declined or blocked alternatives |

One sheet can mix the two modes (D16). For **explicit** rows and
bundles apply the player's ranking to recall. Learning can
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

**Compose a sheet (D14, D16–17).** A bundle is a reusable part of the
sheet, not a job, memory slot or sequence of commands. An animal can
learn that several priorities work well under recurring conditions.
Repeatedly needing warmth, a call for relief and vigilance while brooding
can make the three worth recalling together. Test their joint usefulness
against the alternatives they displace. The member can change its own
bundle, suggest one for player review or cease using it without forgetting
the responses. A player can also save, combine and delegate bundles (G).

| Record | Contents |
| --- | --- |
| Bundle definition | Key and revision, optional context, member rows, relative priorities, required response and ability references; include the typed cue definitions, not a copy of somebody's memories |
| Use on a sheet | Source revision and occurrence, recipient scope, actual response bindings, retained or delegated control by bundle or row, basis and permitted local changes |
| Combined reading | One entry per distinct known response with all contributing uses, matches and unknowns, highest applicable rank, current access, readiness and reasons. Derive it from the sheet and this member's state |

**Resolution, proposed implementation.**

1. Bind each occurrence to what this recipient knows and can support.
   Distinguish a missing ability, a never-learned response, damage,
   dormancy and temporary inability to act. Show partial applicability;
   assigning a bundle cannot install a memory or create a teacher.
2. Evaluate each contribution's context and recall cue with that member's
   evidence. A shared response keeps its distinct paths to activation.
   Alternative contexts need not both hold. Within one path every
   required condition still applies. Never combine half the conditions of
   one use with half of another to get a match.
3. Group matching contributions by bound response identity, **not**
   display name, bundle or merely the same act. Count the highest
   applicable priority once. Keep all sources tied at that priority for
   inspection. Rank these distinct responses together and fill at most
   the supported ready capacity. A matching bundle cannot reserve a block
   of places. Preserve the complete applicable conditions at action time;
   a high recall rank does not waive a target test.
4. The combined order is editable. Preview which underlying contributions
   an edit would change, including a lower one that would become the
   highest. Record the explicit edit against the selected sources and
   revisions, not a cached sort position. A change of context can expose
   a different source later. A delegated adjustment changes only its
   authorized use. Applying a suggestion to a retained row takes an
   explicit player edit. Show both when another bundle outranks it.

Illustrative ordering, larger numbers first. The player retains brooding;
defence is delegated. Assume both contexts apply and three ready places.

| Response | Brooding | Defence | Effective |
| --- | ---: | ---: | --- |
| Warm young | 9 | | 9, ready |
| Watch for danger | 6 | 8 | 8, ready once |
| Call for relief | 7 | | 7, ready |
| Intercept | | 5 | 5, dormant |
| Retreat | | 4 | 4, dormant |

If the member raises interception to 10, the call becomes dormant even
though its 7 is unchanged. Retaining a row controls **who edits it**, not
a guaranteed ready place. When the defence context ends, vigilance still
has its brooding priority of 6. The table and graph must explain both
changes. A locked call remains remembered in either state.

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
Compare each perceived signal with the expectation it bears on (D40).
Use its sign, timing and the inputs active for that choice. Match delayed
feedback to the attempt, purpose and interval;
credit a contribution once. An early reward need not close a later path. Treat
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
| Participation | Responses shaped by what partners actually do, including how they train replacements ([L6](#l6-how-a-group-keeps-a-practice)) | Opportunities and feedback. A partner need know only its own part. Neither a lineage credit nor an explicit lesson is required |
| Study | What an accessible record still conveys | Access, interpretation, ability and practice. Inferring a method from traces is reconstruction |
| Lineage absorption | Newly earned eligible changes within the receiving branch, through the world's absorption share, off by default | Its own starting policy and credit account. A lasting habit, a birth and a copied command are not fresh work |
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
and movement tests. Build on the existing subclade `MovementRule` on
`ScopedPolicy` (D23, case 1548). Use [B3 and P1](2026-12-13_biological_continuity_plan.md)
for transmission: local practice belongs to its own scope and deliberate
shared edits touch only unspecialized weights. Keep `M2`
motor-circuit phase and recruitment offsets strictly personal and acquired
during life, resetting newborns to the grown motif recipe so injury
compensations never pass at birth. Refitting a record for inspection,
migration, restoring a snapshot and watching a replay contribute nothing. An
autonomous subject can learn from real consequences without inventing a player.

#### L5. Learning a role

**Scope.** D12–15 refine care, coordination, bundles and practice;
D16–17 specify how control and ranking work in [L3](#l3-priorities-delegation-and-choice).
The mechanisms below are proposed under those decisions and 1201, 1421
and 1513. Distinguish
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

##### What difference would I make here?

**Reading, not ruled.** A member can be the best at two things and
still be the one who should stop doing one of them. Learn separately:

1. *What can I accomplish, at what cost?* Condition this on the living
   body, equipment, practice, route and current environment.
2. *What tends to happen without me?* Condition this on what this member
   can tell about other activity, the people or signals it recognizes,
   their past reliability, and when help is likely to arrive.
3. *Which differences matter to me?* A fact about someone else's welfare
   is different from a reason to help. Use the member's actual drives
   and relationships, not the global ledger.

The group relevant to an act is not necessarily a roster. A brooder's
dependents, the animals that can hear a call, the carriers able to reach
a nest before nightfall and those eating from the same store can be
different, overlapping sets. Derive these from relations and local
conditions. A newcomer too far away to help is not relief. A familiar
provider from a different lineage can be. Two separate groups can draw
on one provider's time.

| Reading | What it contains | What changes it |
| --- | --- | --- |
| Opportunity | Affected subject or place, process, possible change, amount or risk, time window, access and alternatives | Birth, weaning, weather, inventory, broken passage, predation, condition or a completed act |
| Member's evidence | Sensed condition or report, source, age, uncertainty, known recipient and route, what else the member could observe | Contact, changes in the local signal, elapsed time or a conflicting report. A missed observation is not a failed delivery |
| Expected contribution | For a feasible response in context: chance of completion, time, cost, expected effect by the deadline, what others might accomplish, uncertainty and evidence count | Experience with that response and with the alternatives. Distinguish confirmed absence, likely absence and unknown |
| Undertaking | Actual participants, progress, outstanding claims, carried goods, release or interruption and any successor | An accepted act, not a priority change, title or predicted arrival |
| Specialization | Opportunities, attempts, successful effects, time spent and recipients by context, with effort, skill and reasons for switching separately available | Real activity over time. Keep a recent reading and learned competence distinct |

An opportunity is a query over the existing world. An estimate belongs to
a particular observer. An undertaking is a fact. A specialization is a
reading. Avoid allocating an object for every possible pairing.

**How the choice changes.** For each feasible alternative estimate the
outcomes this member values by the relevant time, after other likely work.
Compare with the next feasible use of the same time and parts, including
continuing, resting or abstaining. Charge delay, exposure, travel, effort,
lost progress and obligations once. This is a comparison inside the
member's policy, not a group total fed to each member. Simple organisms
can approximate it with a threshold on a local cue. Richer policies can
distinguish partners, routes, time and consequences.

For interchangeable deliveries, additional benefit stops at the remaining
need. For continuous guarding it is the added **interval covered**, not
the number of guards. For a load requiring two bearers the second helper
can make the *first* one's effort useful. For a supply chain, additional
gathering can be worthless while transport is the bottleneck. Use the
actual process to describe combinations. A universal penalty for another
worker being present would suppress cooperation precisely when needed.

**Worked contrast, illustrative units, not tuning or a simulation run.**
One interval permits carrying or defending, not both. Six empty storage
places can be filled before a spoilage deadline. A different stock of four
is at risk. Assume equal effort and equal value per unit placed or saved.

| Member | Can bring | Can protect |
| --- | ---: | ---: |
| A | 6 | 4 |
| B | 5 | 1 |

Alone, A brings six. With B carrying, A can add one by carrying or four
by defending. A defending and B carrying secure nine. The reverse secures
seven. Both carrying secure six. If the shortage grows to eleven, both
carrying secure eleven. The better carrier changes activity twice without
a change in skill or a new title.

If B has set out and A thinks B has probability `p` of bringing five on
time and otherwise brings nothing, the added benefit of A carrying is
`6 − 5p`. At 80% reliability that is two; at 20% it is five. Compare with
four for defence. This is why a blocked road can change A's work before
anyone starves. The threshold in this arithmetic belongs only to these
inputs. A does not get the true odds or know about a blockage it has
not perceived.

The seven-unit arrangement can persist too. With A carrying, B adds one
by defending and nothing by also carrying. With B defending, A adds six
by carrying and at most three more by defending. Neither individually
benefits from switching first. Changes of company, interrupted routines,
learning or a genuine coordinated exchange can reveal a better arrangement.
Do not make the simulation silently pick nine.

##### Concern, coordination and relief

**Who matters (D12).** A creature can care about the condition of a
particular other, including a partner of another species. Start with
lineage and temperament; let recognition, bonds and experience change
which outcomes matter and by how much. Concern can be unequal or
one-sided. Do not equate it with the player's influence bond, shared
lineage, a whole group's prosperity or an entitlement to anyone's time.

**Reading, not ruled.** For a candidate act distinguish the actor's own
expected consequences from the changes it cares about for each recognized
other. Combine those with the actor's concern, risk and alternative uses
of time. A hungry member can decline an expensive delivery. A member with
a reason to help can learn from seeing distress relieved despite losing
food. If it sees the handoff but cannot observe the recipient's later
condition, it can learn the route worked, not that the recipient thrived.
Use the actor's evidence even when mistaken. Keep the actual transfer and
the truth of the effect in the world's accounts.

For a provider feeding a brooder, evaluate the trip, acceptance and intake.
For a brooder nursing young, separately apply existing parental care
constraints (Bodies 9), including hunger, parentage, weaning and the
actual form of provision. The provider's concern does not make it a
parent. The brooder may be a non-parent able to warm or protect young
without qualifying to nurse them. Two benefits can motivate a delivery;
there is still only one debit of that food.

**How much coordination is possible (D13).** These capabilities can
coexist and vary by signal, partner and setting, not by a global
intelligence level.

| Available means | What can change the choice | What can go wrong |
| --- | --- | --- |
| Local response | Cold, distress, an empty store or a fading trace crosses this member's response threshold | Several members respond before the cue subsides |
| Anticipation | Familiar activity or a reliable arrival pattern reduces expected shortage | An absent specialist is still expected for a while |
| Signal | A call, trail or visible departure suggests help is needed or on its way, subject to range, reliability and delay | A call is missed, stale, mistaken or ignored |
| Deliberate relief | One asks, another agrees, they cover a transition and the successor takes over | Agreement without arrival leaves a gap. Interrupted work and carried stock remain attributable |

A signal of intent, an accepted obligation, actual presence, transfer of
responsibility and successful performance are different events. Reuse the
[request and agreement rules](2026-12-13_everyday_life_plan.md#from-a-purpose-to-a-request)
where the parties can make agreements. An ordinary animal can respond to
a call without entering a contract. No group-wide list of promises is
silently available.

##### How a difference becomes a specialization

The lineage policy supplies predispositions and learning capacity.
Variation in body, appetite, tolerance for danger, sensory access,
temperament and early experience means two members need not encounter
the same choice. Even twins can get different opportunities because
one is nearer or acts first. Under exactly symmetric conditions expect
some duplicated efforts or gaps. Break otherwise equal choices with the
individual's established draws, never iteration order or a fixed rank
assigned to a member ID.

**Where that learning lives.** In the member's policy, keep observed
features of likely help separate from the features of the member's own
ability. For example, use time to need, usable load, journey duration,
recent calls, expected arrivals before the deadline and reliability of
those signals. Each has a known or missing indication. A simple form
might have just a signal intensity and a response threshold. A richer
one can retain predictions between observations.

An illustrative update for a bounded prediction is
`new = old + rate × (observed − old)`, with fixed-point rounding and a
carried remainder. Update only the relevant output on new evidence.
For timely help, observe whether the expected contribution arrived by
the deadline. For amount, observe how much was usable. For effort, use
the actual cost, even on failure. Keep the number and age of comparable
cases. A prediction based on one occasion is less well supported than
the same figure after many. Unseen outcomes remain unknown. The learner
can use these differences to value a response *before* the next trip.

The same expectations help determine what is worth **keeping ready**
and what is worth **doing**, at different times. A brief opening for a
rare, urgent rescue can justify readiness even when rescue is almost
never chosen. Compare the benefit of being ready in time with the next
response that would be displaced. Rank actions only when an opportunity
arrives. In explicit mode a better forecast does not silently move a retained row.
It can change the member's own delegated priorities. Neither
operation rewrites the player's original sheet, prior deeds or a lock.

**Ruled (1575).** Match credit to the mind. A bounded collection of
outstanding experiences can coexist with a continuous decaying activity
trace. A mind capable of retrospective understanding may reinterpret
older experiences from reports, recollection or later evidence. This goes
beyond the single pending act in [Learned](../shared/cosmograph/src/schema/learned.rs).
Test two overlapping attempts with feedback in reverse order. Distinguish
a faded association, an explicit match and a mistaken interpretation.
Neither a hidden outcome nor a replay may teach the learner. See [ambiguous feedback](#one-contact-several-results)
for how much evidence can teach and when it can affect another choice.

**Proposed record of an attempt.** Keep the actor, occasion, intended
effect and affected party, context known then, alternatives actually
available, predicted effort and result, other help expected by when,
commitment if any, and outstanding observations. Link later evidence by
attempt and effect. A delivered unit of food has one transfer. Several
participants can learn different things from it.

| What this individual observed | Update | Do not infer |
| --- | --- | --- |
| It carried a load quickly but found the store full | Handling skill, cost estimate and evidence for leaving later or taking another route | That it is a bad carrier or gave anyone a meal |
| A familiar provider signalled, then arrived too late at high water | Confidence in timely help on this route under these conditions | A global judgment that this partner is unreliable |
| A different animal provided while it guarded | Expected coverage when it does something else | Its own delivery success |
| A watcher detected an approach, called, and young took shelter | Link the observed threat, signal and response to the attempt | Every uneventful watch prevented a death |
| It left, lost contact and heard nothing more | Its own effort; let forecasts age | That the others succeeded or failed |

Learn separate predictions for own execution, consequences under
different choices and likely actions of others. Fit the difference
between expected and observed results only where the result is known.
For example, track on-time arrivals among **observable opportunities**,
conditioned on route and cue. Use comparable occasions when the member
stayed away to learn what happens without it. The unchosen alternative
has no observed outcome on this occasion. Keep uncertainty where the
member only saw itself do the work. Distinguish the last delivery from
three retellings of the same one. Delayed credit needs to identify its
attempt; a later unrelated meal cannot reward an earlier failed rescue.

Share context across recurring situations, not just named partners.
An animal that recognizes calls but not individuals can learn a cue's
reliability. Recognition and repeated contact can support a more specific
expectation. A newcomer need not be treated as the missing expert.
A helper can learn to exploit another's activity, avoid a competitor or
free time for a third activity even when the other animal learns nothing
and has a different aim.

Where the skill or bodily process allows it, practice can lower the cost or improve the success of a particular
response. Successful service changes local need, so others get fewer
occasions to practise the same thing and more to practise something
else. Those two effects together can produce specialization. The learned
change is conditional: *with this route open and these calls answered,
I can stay here*. A permanent bonus for taking one action cannot express it.
Keep adaptation of coordination, acquired skill, learned preference and
inherited capacity separate (M, L2, L4).

##### What changes when membership or need changes?

Separate response time, learning time and development. A call can
change the current choice. One late arrival is evidence, not a new
profession. Repeated experience changes a forecast or a delegated
priority. Practice, lost use and bodily change affect competence and
cost over their own spans. Descent or a review follows L4. These are
dependencies on events and existing clocks, not five new schedulers.

| Change | Immediate evidence and response | What may persist |
| --- | --- | --- |
| Birth, new dependent or seasonal scarcity | More calls, stock falling sooner, longer uncovered intervals. Additional helpers may be useful even if the first is excellent | More frequent readiness for carrying or vigilance; less time for growth, rest or other work |
| Reliable specialist arrives | First observe activity or receive a credible report. A member freed from duplicate work can exploit another opportunity | A conditional preference for the new division, not automatic deference to a title |
| Injury, departure or death | Some members see it. Others wait for a missing signal, a missed expected return or fresh distress. Track the coverage gap and actual interruption | A substitute can improve, a gap can remain or the group can disperse. The predecessor's competence is not transferred |
| Route closes, shared resource fails | Reassess all help using that route or resource together. Three carriers relying on one crossing are not three independent backups | A detour, new food source or change of partner may be more valuable than another carrier |
| Young mature, threat recedes, specialist returns | A need ends or is met earlier. Recheck remaining use before starting another trip. Honour existing obligations | Old expertise can go dormant. A trained substitute may now be better; the former division need not return |
| Group splits or two groups meet | Separate actual locations, signals, accessible stocks and obligations. Predictions can remain stale on both sides | Local habits can diverge or compete. Reunion can require learning who still does what, not a redistribution by roster size |

Limit synchronized reversals without forcing an efficient allocation. Evaluate from the same world cut with
each member's own evidence. Honour travel and work already under way.
Compare the remaining benefit of continuing with a switch, including
*future* costs of interruption, not sunk effort. Urgent danger can
outweigh those costs. An announced intention can change a prediction;
only an accepted claim can reserve a resource, and only a resolved
transfer fills a store. On interruption retain what was already spent,
what is left to do and who has actually taken over.

**Readout.** Beside a priority, let the player see what changed: “usually
brings food; stayed to guard because the crossing was open and two loads
were expected.” Distinguish expectation from actual arrivals, and use
only evidence the seat may see. Compare times able to respond, times
chosen, completions, effort and observed effects by relevant condition.
A low count could mean blocked access, a shortage of opportunities,
reliable alternatives or unwillingness. Describe multiple roles from
those contributions. A highly skilled former provider and an available
novice need not be the same animal.

**At population scale.** Preserve the overlap between abilities,
obligations and locations. If six members can carry and four can guard,
and three can do both, only seven distinct members can offer either.
If none overlaps there are ten. Equal skill totals do not imply the same
response to loss. Split the eligible shares by actual use of time,
shared failure sources and observed outcomes before updating them (S).
Follow individual dependents, continuing commitments and consequential
partnerships wherever the existing retention rules require it. A cohort
does not observe its own census. A coordinated colony can pool resources
and issue calls under Mesocosm 7; unrelated co-residents cannot do that
merely because they share a place.

##### How others learn to cover

**D15.** A member can learn that a second capable helper is worth
maintaining. A player can request rotation, shared practice or an
apprenticeship. Each participant still weighs real needs and risks.
The request itself neither reserves a worker nor teaches a response.

**Reading, not ruled.** Compare the lost work and exposure of learning
now with the value of covering a later absence. Use experienced delays,
disruptions and credible warnings. A recurring shortage can also change
how a member values spare skill. Where the world offers neither the
capacity nor the incentive, the group can remain dependent on one
expert. Two trained substitutes with the same blocked route cannot
supply independent cover.

| Request | What participants weigh | Evidence that it worked |
| --- | --- | --- |
| Rotation | Which duty and occasion, how long relief is needed, who can leave other work and the risk at the transition | The replacement actually takes responsibility, the original is relieved, and gaps and costs are visible |
| Shared practice | Who can participate together, what each can attempt and what they must forgo | Each participant learns from their own participation. One carried load is not credited as two deliveries |
| Apprenticeship | What the learner wants to acquire, a willing teacher, compatible functions and opportunities for demonstration and supervised work | Separate demonstration, practice, a lesson paid for under L4 and later independent performance |

Keep request, addressees, responses, agreed scope if any, interval,
participants, actual work and distinct learning evidence. On a missed
handoff, preserve the incumbent's actual status; a creature can still
be forced to abandon its post. On an interrupted lesson keep only what
was learned. At a real opportunity after a teacher leaves, measure the
substitute's performance and the cost elsewhere. Repeated practice may
alter skill, future readiness and paid structure; it cannot award an
offspring a role or turn one effective carrier into two.

#### L6. How a group keeps a practice

**D18.** Two groups of the same subclade may draw on the same inherited policy
and live by different customs. A lineage relates parents to descendants.
A tradition relates earlier performances to later ones through what
someone learned. The two histories can cross.
Apply [Schema 7](doctrine.md#schema-7-culture-and-knowledge): read a
culture from its people. Keep a name and who used it if someone notices
the pattern (165). Neither naming the culture nor moving into a camp
changes a member's policy.

**Three different questions.** Does a particular individual usually
keep watch (L5)? How does another take over? How does someone new learn
to participate? Replacing the watcher can change the first answer and
preserve the other two. The same number of hours covered can hide
a change in both. Compare choices in situations where more than one
answer was possible. A sole accessible crossing can explain identical
routes in two groups which have never met.

##### How two arrangements can last

**Illustrative calculation, not a world rule.** There is a watch to
hand over and two people who both benefit from timely relief. Each
decides whether to initiate before seeing the other's choice.
Both can perceive and acknowledge the other's call, and
the change still requires someone to take over. Suppose each values a
timely change at four and pays one for sending the initial signal. In
this comparison only, either call is sufficient to start a successful
exchange. Score each person's outcome separately.

| Watcher | Relief | Watcher gets | Relief gets | Result |
| --- | --- | ---: | ---: | --- |
| Requests | Waits to be asked | 3 | 4 | One request |
| Waits for an offer | Offers | 4 | 3 | One offer |
| Requests | Offers | 3 | 3 | Two signals |
| Waits | Waits | 0 | 0 | Late |

Either one-call arrangement is stable against a change by just one
party. Someone who stops calling loses timely relief. Someone who
starts calling needlessly pays for it. This does not require different
temperaments or one method to be better for the group. A tired watcher
asking early or a well-fed replacement arriving early can make different
moves pay on the first occasion. Allow the difference to persist after
the original reason has passed. A missed call is ambiguous: hearing,
distance and a partner's absence all matter. Learning from silence
requires a real opportunity to hear.

Replace the watcher with an unrelated learner. In one group its partners
wait, so it benefits from asking. In the other they offer, so it can
wait. Once the new watcher has learned, replace the relief. The new
watcher now supplies the experience which teaches the second newcomer
the complementary response. Reverse the order and the same two outcomes
are possible. Staggered replacement preserves a route; it does not
guarantee learning before the next loss. A fast turnover, an injury
or a failed lesson can break it. Both parties changing their behavior
at once can even alternate between two calls and none.

**Who gets to learn which job?** A much larger difference can grow by
the same means. In one group an urgent delivery rewards taking a
familiar helper. Repeated invitations make that helper more reliable
and leave other novices little chance to improve. Partners learn whose
arrivals to count on. The helper eventually takes over and chooses a
familiar helper in turn. In another group a carrier falls ill early.
Several helpers get a turn. Partners learn to signal for relief and
trade routes. With more practised substitutes, rotating costs less.

In each case the choice of partner changes who gets practice, which
changes the best available partners next time. A temporary disruption
can leave a lasting difference in access to work. The first group
might get more food today. The second might recover faster from several
illnesses. Test both against actual stock, practice time, distance,
delay, injury and intake. Neither advantage is guaranteed. A shortage
can stop novice trips even when everyone still values them.

**D20.** Learn the training arrangement separately. A helper can
become an excellent carrier yet never learn when to invite a novice.
Coverage then looks healthy for a generation after the group has lost
its means of replacing specialists. Conversely an injured carrier might
still arrange training or explain a route. Record invitations, refusals,
teaching, foregone work, practice, later independent work and *who then
trains another*. A player can introduce the arrangement through L3.
Following a standing request is different from continuing it after
the request ends. Members can initiate it without a player.

##### What passes between members

**Reading, not ruled.** The social graph consists of actual opportunities
to influence one another, not all pairs sharing a group ID. Preserve
the distinctions below using the existing owners. These are logical
records. The member's own policy learns. A third neural net that
writes the local custom into every member would erase the difference
between exposure and adoption. Distinguish actual collective subjects
under [Mesocosm 7](doctrine.md#mesocosm-7-colonies).

| Owner | What must survive | What changes |
| --- | --- | --- |
| Cosmograph processes and history | Occasion, place and time, participants in each capacity, alternatives available, signals, actual transition, cost and effect | Resolve the work once. Keep who acted, who benefited and what went wrong distinct. |
| Perception and knowing | Observer, accessible part of the occasion, source or bearer and revision, route, what was understood, uncertainty | A witness can see the replacement arrive but miss the call. A report can be false. Knowing the result does not disclose the cause. |
| Member policy and memory | Context and partner cues, response or bundle revision, predicted contribution, confidence, valuation, practice and support | Change only what that subject can learn. Bind the response to the learner's own abilities. Forgetting, injury and later experience can change its use. |
| Transmission history | Earlier encounter, lesson or record, learner, part retained or altered and occasion of subsequent use | Trace each learned part through actual contacts. Several sources can contribute. Unknown ancestry of a practice stays unknown. |
| Mesocosm and the historical reading | Population or network, period, alternatives, opportunities, observed combinations, exceptions, successors and uncertainty | Compare practices, including disputed ones. Attribute names to observers. Hiding the reading must leave the next choice unchanged. |

**D18.** Select a response under L3 using the member's own perceived
context. Resolve the transition, then update the relevant predictions
and actions from the outcome available to each participant (L5).
One learner can associate a call with real relief. Another learns to
respond because relieving this partner matters to it. Neither must
know a rule for the pair. This is learning from consequences, distinct
from taking up a witnessed act without reward (Directing 3). Each must
still have the means to perform its part.

In the illustration, a learner that expects the other party to initiate
with probability `p` compares `4 × p` for waiting with `4 − 1` for
calling. Evidence from local partners can tip identical learners in
opposite directions. This is a way to check the example, not a required
calculation for every creature. A learned association with the call can
suffice. Separate the partner's tendency to call from ability to hear,
accept and complete the change.

A visitor can learn to ask here and wait elsewhere, or carry just the
call back to a group that changes the reply. Use detectable cues such
as a familiar partner or post, never the simulator's name for a custom.
A learner unable to tell the settings apart may apply the wrong response
or lose the distinction. Isolation limits exchange. Prestige biases
which models get attention; contact can spread an exception as well as
a common practice (169). Track traditions by the parts actually conveyed,
as for [crafts](../mesocosm/design_docs/2026-10-28_sim_plan.md#regional-building-traditions).
A member can learn the watch from kin, provision with another species
and train helpers as a travelling partner did.

**D19.** Separate “what I expect”, “what I approve of” and “what I
will spend to change it”. Hold success fixed and let temperament,
experience and ties affect valuation. A member can expect an offer,
dislike the custom and still comply.

**Reading, not ruled.** Update the forecast from observed responses.
Update preference from valued experiences of doing it this way,
including whose approval mattered and the cost of a different choice.
Mere frequency can improve a forecast without making a practice dear.
For a correction, compare the expected effect on this partner and on
a practice the actor values with time, risk and competing work. Charge
the effort even if the correction goes unheard. A recipient may disagree.
Watch for voluntary use in private, effort spent correcting, or dropping
the practice when pressure lifts. None alone proves a motive.
A group can already fill a recurring office by consent. Alignment
alone can yield a faction. A group process must establish a polity.
Even a widely valued custom binds as law only where a polity recognizes
it as a source. See [how a group acquires authority](2026-12-13_everyday_life_plan.md#how-a-group-acquires-authority)
for recognition of earlier offices, decisions under living custom
and rival claims. Learned priorities and the player's authority over
a sheet are not powers of office.

##### What survives a loss

**D21.** Ask separately whether someone can perform a part, can teach
it, can still read an account of it, or can infer it from what remains.
A group may lose one part while keeping others.

| Continuity | Evidence |
| --- | --- |
| Living transmission | Successive participants learn from predecessors or their partners. A seasonal gap is compatible with retained ability. A displaced group can continue without the old post. |
| Revival | After the last practitioner, a surviving instruction is found, interpreted and used. “Offer at dusk” can restore timing without supplying the omitted call or the skill to make it. |
| Reconstruction | A worn approach or arrangement of posts prompts someone to work out a new method. Preserve which clues informed it. A similar result need not use the old method. |
| Independent invention | A similar problem elicits a similar response without a path from the earlier practice. Do not infer descent from matching acts. |

A record belongs to a real bearer. Check access, condition, language
or other means of interpretation, capacity to learn, and practice
costs. A reader can misunderstand it. A destroyed copy, an unreadable
text, an abandoned tool, a story about a deed and an executable response
are different states. Losing the last working method leaves a real gap.
A player's saved bundle and the simulator's historical account are not
in-world teachers. Keep the origin of each part if revival also requires
reconstruction or a lesson.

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

Hold a deficit constant while varying felt relief. Let only a learner with
the connection reinforce the choice. Delay sensed harm and vary access
to later evidence independently. Track immediate preference, later credit
and the real deficit separately. Hold the carrier fixed across divergent
interpretations, change only the sender's reliability, then break the
channel. Check learned convention, inherited bias and trust separately.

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

With three ready places, combine two bundles of three sharing vigilance.
Verify five distinct responses, one vigilant response at the higher
matching priority and at most three ready. Change one cue to unknown.
Reorder from the combined view. Let a creature adjust a delegated
contribution and propose an edit to a retained one. Confirm the retained
source is unchanged, even after save and re-entry. Assign to a member
missing an ability; it cannot acquire it from the sheet.

Compare concern for a particular other with indifference at equal cost.
Vary kinship independently from learned attachment, including across
species. Block observation of relief but retain the transfer. Compare
simple response, anticipated help, missed calls and failed handoffs.
Run requested rotation, joint practice and apprenticeship against
refusal, mere presence and actual independent substitution. Check who
learned and paid, what was left uncovered and what reached the recipient.

For complementary work compare like bodies under the same choice rules.
Vary partner ability and reliability separately from headcount, then
vary urgency without changing the roster. Hide a departure from some
observers. Check that only those with evidence can immediately act on it.
Compare a second redundant delivery with a second necessary bearer.
Keep a successful delivery and its later consumption separate. Give a
helper an unrelated reward inside the learning horizon. It must not turn
a failed delivery into a successful one. Compare equal skill totals
with unequal overlap and remove the sole shared crossing. Inspect
unmet need, time to relief, wasted trips, costs to neglected activities,
individual skill and actual recipients across seeds, handoffs and replay.
A forced optimal allocation or a fixed quota of titles is not the test.

**For L6**, compare two groups within one subclade. Match abilities,
opportunities, ancestry and resources, remove standing advice and
isolate local learning from the birth share and branch absorption.
Vary early encounters. Swap unrelated recruits between groups, then
replace *every* founder. Follow changes in a recruit's own responses,
when it becomes a model for others, and which parts persist, mix or
disappear. Repeat with the same setting but the other group's partners.
Cut access to the relevant contacts before learning, and separately
afterwards. Compare with the same behavior forced by a single available
option. Similarity alone cannot establish transmission.

Hold proficiency fixed while removing invitations to practise. Check
current service separately from coverage after the next deaths. Hold
service fixed while varying approval and the cost of an objection;
check dissent and failed corrections. Remove the last living practitioners
together. Separately supply a readable instruction, a damaged one, a
physical trace and only a player history. Verify origins, missing parts,
costs, retention and later independent use through regrouping and replay.

**Parameters still to specify in world rules:** learning and retirement
criteria, sensitivity to social feedback, ability to distinguish contexts,
delay, cost, recency, tie handling and numerical bounds. The `BodyRules`
conversion from sense-reachable `conduct` and `gate` cells to `(remembered,
ready)` response limits is settled in `bodies` D3 (case 1547).

### S. Behavior across scales

The [Cosmograph architecture plan](2026-12-31_cosmograph_architecture_plan.md#give-a-choice-to-the-right-subject)
distinguishes a collective policy from a population estimate. S governs
what must survive when either acts at a different resolution.

**D24 to D45 across scales.** A common inherited bundle does not make
members interchangeable. Keep consequential variations, exposed shares,
different interpretations and conflicting interests through changes of
detail. [Daily settlement](2026-12-24_daily_settlement_plan.md#physiology-between-decisions)
checks that grouping neither fuses minds nor erases a distributed subject.

**Ruled ([1557 and 1558](2026-12-31_cosmograph_architecture_plan.md#decisions)).**
The rows below describe site tiers. Keep the followed site's protection.
Vary resolution independently by process category and refine where
dependencies require it. Estimate background capabilities statistically
by default. Keep functional differences as needed, including anatomy
where summaries fail. See [the canopy comparison](2026-12-24_daily_settlement_plan.md#structure-through-the-day).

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

**Ruled (1563, 1597, 1600).** Establish scarce competencies, ties and
consequential history early. Distinguish [sources of experience](../mesocosm/design_docs/2026-10-28_sim_plan.md#from-trial-to-play)
from particular memories. Draw unspecified traits and contents together.
Preserve the same specialist and correlated abilities under reversed
extraction order at one cut. Sampling competence cannot supply a teacher.

**S2. Conditional estimates and exact transactions.** Partition by
place and reachable opportunity, lineage and branch, form, stage,
condition, applicable knowledge, habit and outstanding claims *where
they affect an outcome*. Keep the overlap between them. Equal margins
for hunger and access do not imply the hungry can eat. A sampled
estimate carries its population, occasion, conditioning observations,
model revision and uncertainty. Unknown is different from observed zero. Under
[1602](2026-12-24_daily_settlement_plan.md#structure-through-the-day)
compare structural matches across lineages and mismatches within them.
Keep the effective correction with the estimate's basis. A player
selecting a striking exception must not select the calibration sample.

Use the actual interval's opening cut and already scheduled events.
Allocate finite stocks and time to eligible demand in native settlement
order. Split by realized outcomes before merging. Account for gains,
losses, waste, movement in transit, births, deaths and fractional carries.
Record a changed hazard or opportunity for its next dependent process.
A change to water can alter viable habitat, pressure on a food stock,
movement, exposure to predators, waste and regrowth. Check all of these
against the same material accounts, including transfers across sites.
A plausible mean can still hide a broken chain of causes.

**Ruled (1577, 1578).** A single use may reveal indispensable support;
many uses can be incidental. Assess the loss against the outstanding
requirement and joint alternatives. Report physical capacity separately
from expected replacement given willingness, reliability and relationships.
Check a shared worker on two rosters, an unwilling replacement and an
alternative arriving out of season.

**Reading, not ruled.** For [undeclared reliance](2026-12-31_cosmograph_architecture_plan.md#explain-an-outcome-without-inventing-its-causes)
(1560), pass on the shares that actually provided and received support.
Compare the same totals with different matches. Only the share left
without timely cover should show a shortfall. Inspecting hypothetical
partners must not give a population a new response or an encounter.

**Local practice (L6).** In the two watch groups there is one caller
among watchers and one among replacements. Keep the pairs and both
changes are timely. Exchange the replacements: the same totals now
produce two calls at one post and silence at the other. A background
model needs the joint distribution of *who encounters whom doing
what*, not just the popularity of each response.

For anonymous members estimate encounters by accessible partners,
practice, role, capacity and opportunity. Charge lessons against the
same time that teachers and pupils could spend on other work. Estimate
uptake only among those able and exposed. A capable worker
may be unable to teach. Carry skill, willingness to train and access
together where their overlap matters. Subtract death and departure
from the right combinations; arrivals bring what they know. Test the
last reachable teacher separately from the last worker. An estimate
may support a rate of transmission without identifying a specific
teacher. Keep particular promises, sources and paid lessons exact.

**S3. Change of detail.** At a cut identify the last interval settled,
pending claims, owner of each balance, next due times and in-flight work.
Settle each interval once. Drawing a member out subtracts its count and
accounts from the source; folding in discharges or transfers its claims.
Use the same subject for a named relation, protected history, assignment,
promise, injury, active lesson or particular journey. Keep that detail
outside a merge if the grouped record can't carry it. Preserve established
variation and associations. Reconstruct only genuinely unspecified detail
from the same conditional allocation, accounting for each removal once.
Regrouping cannot change a member's allotment, create fresh practice or
stand for a birth or death.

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

**Ruled (1582).** Compare periodic detailed samples to the estimates
they inform and correct the model under configurable limits per family.
Refine sooner when uncertainty could change a consequential result,
even if average error is small. Keep the [canopy controls](2026-12-24_daily_settlement_plan.md#structure-through-the-day)
and the four ecological measures. No tolerance is implied by an old run.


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

### Implementation decisions against main, 2027-01-02

* Four of 100 [authored parts](../shared/cosmograph/datasheets/catalog)
  pair an effect with none of its [generator's preferred traits](../shared/cosmograph/src/catalog/generate.rs):
  venom gland and nettle hair with `toxin-bite`, big frame with
  `spine-prick`, enzyme film with `scavenge-aged`. [Validation](../shared/cosmograph/src/catalog/validate.rs)
  checks references. Seven effects have both timing and gates across
  twenty authored uses. These are checks for D34 and D38, not proof of execution.
* [Founding](../shared/cosmograph/src/genome/found.rs) collects a set
  of recipe kinds and flattens each part's effects. [Draft::add](../shared/cosmograph/src/genome/sheet.rs)
  skips already emitted sources and reads rows, not `by` or `wants`.
  Of 148 catalogue keys, all are listed, 55 emit 89 rows and 93 emit
  none (82 name an owner only, 11 also name a gap). Eighteen mention
  a gap, including seven that also emit rows. These are overlapping
  classifications, not counts of unsupported features. For example
  `effect:spine-prick` referring to `trait:spine` does not install a
  spine on big frame. Judge the 635 uses, not the 148 labels.
* Across the [whole sheet](../shared/cosmograph/datasheets/genome/rows.toml)
  70 of 241 entries emit 114 rows (52 Produce, 11 React, 36 Respond,
  15 Wire). [Compilation](../shared/cosmograph/src/genome/compile.rs)
  groups outlets by destination and product. Flesh, bite and skin
  profiles do not carry a realized part binding. Host output in
  [step](../shared/cosmograph/src/genome/step.rs) has no corresponding
  delivery to hosted stock. Soil depth, fire, digging, far winds,
  transport on another body and pursuit still need world operations.
* [Newborns](../shared/cosmograph/src/genome/vitals.rs) accrue a copying
  charge. `due` removes whole units before [minute payment](../shared/cosmograph/src/genome/minute.rs)
  attempts `genome:keep-` processes without checking their receipts.
  [Day payment](../shared/cosmograph/src/population/dynamics/day/bodies.rs)
  takes at most available mass. Counting debt proves neither collection
  nor retention of a shortfall. The tests of controls and length in
  [change](../shared/cosmograph/src/genome/tests/change.rs) do not test
  an insolvent birth.
* [`Stock::take`](../shared/cosmograph/src/matter/stock.rs) rounds by largest
  remainder per withdrawal. From (9, 1), taking six leaves (4, 0);
  taking one six times leaves (3, 1). D37 needs continuity beyond one call.
* [Current credit](../shared/cosmograph/src/directing/learn.rs) keeps the
  first unresolved act, not every walk. The [default horizon](../shared/cosmograph/src/rules/learning.rs)
  is twelve ticks. The [tests](../shared/cosmograph/src/directing/learning_tests/credit.rs)
  read a move at 10 as pending at 22 and −4 at 23, or give both move
  and meal +4 if fed at 22. These expose the timing problem, not a
  measurement of population-wide travel avoidance.
* **Division, 2027-01-02.** The genome landing already kept
  [the pending act](../shared/cosmograph/src/knowing/division.rs).
  The missing paths were different: one flag covered all births in
  [a staged action](../shared/cosmograph/src/stage/continuity.rs),
  [daily injury](../shared/cosmograph/src/population/dynamics/day/harm.rs)
  inserted a fragment without its experience, and copying all of
  `Learned` offered old practice twice to [the cultural pool](../shared/cosmograph/src/lineage/drift/pool.rs).
  In the isolated repair, each birth has its own origin and cut date.
  Both successors keep the history. Only the original still offers
  prior practice (1340).
  The daily hazard is an admitted path, not a default starter hazard.
  Daily `Shed` still estimates tissue loss, not a new mind. The solver
  prices injury separately from the day's meal and response estimates;
  this fix does not reconstruct their chronological interleaving.

### The genome in founded worlds

- **2027-01-02 · By the day.** Starters 1, 3 and 1403, genome on, twenty
  days. Breeding waits for growth: on day five 15 to 42 percent of the
  living were ready. At day twenty 3, 25 and 23 percent held a memory of
  some food, mostly bad in starter 3. One, one and nine living members
  carried a changed genome. Those counts precede the controls, steadiness
  and copying cost. With them, sixty days ended at 244, 425 and 924 living,
  against 295, 433 and 847 without a genome.
- **2027-01-02 · By the minute.** Starters 1 and 3 with real lifespans
  off. At ten ticks a step bodies took longer to ripen than these worlds
  give them, and starter 1 stood at 271 after 200 ticks against 1146
  without the genome. At one tick a step it stands at 999. By then 40 and
  54 percent of the living had learned from a meal, and `Shun` was firing
  in 112 and 175 bodies at once.


### Implementation audit, 2027-01-01

* **Learning evidence across save.** In [the absorption check](../shared/cosmograph/src/directing/learning_tests/culture.rs)
  the proposed policy after six ticks differs after reload in
  `absorption.evidence` despite equal weights and remainders. The
  [reducer](../shared/cosmograph/src/lineage/drift/pool.rs) includes group
  keys and weights in its evidence and [saving](../shared/cosmograph/src/history/snapshot.rs)
  restricts the population. Check both sides of regrouping. This is a
  failed continuation check, not proof of the cause or a reason to drop
  evidence from the comparison. **Rechecked 2027-01-02:** the two
  proposals still differ only in that field. This check does not divide
  a mind. Keeping prior credit with one successor fixes duplication at
  division, not the identity of the evidence after storage regrouping.
  Require the same proposal across a pure save and reload, while a
  genuinely changed contribution must still invalidate a stale one.
* **The unit of coverage is a use.** Count [part records](../shared/cosmograph/src/catalog/types.rs)
  as declared, with each entry in a trait list and each effect at each
  site counted once per occurrence. Across 272 parts there are 296 trait
  and 339 effect references, in 326 part/site groups for the effects.
  49 parts span more than one site. 64 effect references have gates and
  58 have timing. The [mapping](#translating-the-catalogue) names all
  80 trait keys and 68 effect keys exactly once. Under the
  [lowering settings below](#catalogue-and-control-on-main), the 95
  admitted primary templates come from parts naming 126 effects by
  occurrence but only 34 distinct effect keys. That is an upper bound
  on coverage through those references, not a count of implemented effects.
* **Overlap with [Final shape W3](2026-12-28_final_shape_plan.md#w3-readable-micro-voxel-creature-anatomy-unified-body-shading-and-3d-vtt-wildlife).**
  The separate `final-shape` work at `f1e3d1b0` touches the same
  shape mapping, founding profiles and form seeding. Preserve those
  outputs when reconciling the compiler. They are not main's baseline
  here, nor a substitute for binding a sense.
* **Even the full template loses distinctions.** Including goods, grouping
  those 95 by kingdom, template and optional root gives 71 combinations,
  18 shared by multiple sources. [Keen eye and trail nose](../shared/cosmograph/datasheets/catalog/parts_fauna.toml)
  share a template and the tracking effect, but name different traits.
  [Senses](../shared/cosmograph/src/senses.rs) reads a lineage radius
  for smell; sense reach tests for a living sense cell. Neither describes
  a particular scent sample. A sensory distinction is not recoverable
  from the template alone.
* **There are three different material questions.** [Stock](../shared/cosmograph/src/matter/stock.rs)
  tracks four channels (untyped, producer, consumer, decomposer).
  [Material recipes](../shared/cosmograph/src/material/recipe.rs)
  require declared matter accounts. [Port masks](../shared/cosmograph/src/process/port.rs)
  name possible exchanges. None identifies the contents and origin of
  an evolved coating on one part. [Partner matching](../shared/cosmograph/src/ecology/mutualism/partners.rs)
  tests compatibility. The generated exchange process transfers a
  particular bargain. Neither is a general product balance.
* **Division is not starting from zero.** Both [direct injury](../shared/cosmograph/src/harm.rs)
  and [staged injury](../shared/cosmograph/src/stage/staged/harm.rs) reach
  [divide_mind](../shared/cosmograph/src/knowing/division.rs). It uses a
  lineage marker, carries skills, learning, past visits and selected notes
  to a living fragment, and the act waiting on its result. Keep both
  callers. The [division tests](../shared/cosmograph/tests/harm/division.rs)
  also pass without the society feature, while [institution commands](../shared/cosmograph/tests/society_gate.rs)
  are gated. The marker does not establish which working organization
  continues.
* **Two existing save tests need distinct controls.** In [healing](../shared/cosmograph/tests/harm/healing.rs)
  the altered save is rejected, but the assertion expects different
  wording. Check the class of refusal without weakening the check.
  [Telling](../shared/cosmograph/tests/telling.rs) compares raw state
  after [snapshot restriction](../shared/cosmograph/src/history/snapshot.rs).
  In that fixture only population representation differed at load;
  notes, witnesses and re-saved records agreed. Full replay matched the
  original state. Resumed raw state agreed again after one tick and at
  later checks. Check exact canonical state and continuation separately
  from group layout. Keep the told place and who knew it as assertions.

### Catalogue and control on main

- **2027-01-01 · Limits of the existing mechanisms.** [Generated parts](../shared/cosmograph/src/catalog/generate.rs)
  pair one trait with one effect; 54 of 100 authored parts have multiple
  effects. [Cell variation and role changes](../shared/cosmograph/src/systems/vary.rs)
  are narrower than D25. The [relief test](../shared/cosmograph/src/directing/pass_start_tests.rs)
  removes a real pressure, moving mood from −10 to 0 while holdings fall
  from 10 to 9. It checks bond credit in both execution modes, not learning
  from misleading relief. [Collective tests](../shared/cosmograph/tests/society_collective/strategy.rs)
  check existing authority, not the emergence or fusion of minds.

- **2027-01-01 · Catalogue and executable parts on main.** The
  [catalogue](../shared/cosmograph/src/catalog/tests.rs) combines 80
  traits and 68 effects into 100 authored and 172 generated parts.
  Of 272, 194 are marked expressible, 62 need a rule and 16 name a
  proposed process. Testing [`lowering_full`](../shared/cosmograph/src/repertoire/lower.rs)
  with categories, guard, mutualism, detritus and nutrients enabled
  yields 93 templates; the [sensing exception](../shared/cosmograph/src/repertoire.rs)
  adds two, including `trail-nose`. Of the other 99 expressible parts,
  85 have no supported port (including `wind-pod`), 13 require a branch
  and one a joint. These are results for that compiler, not a count of
  all usable anatomy. `declare` also rejects `Rates::WorldTime`. A
  template is not evidence that every described use runs. For example,
  [`tannin-leaf`](../shared/cosmograph/datasheets/catalog/parts_flora.toml)
  names both bite and death effects. [Guard](../shared/cosmograph/src/ecology/guard/read.rs)
  computes load from secreting cells and strength, not a history of
  transported amounts.
- **2027-01-01 · Port equality is too weak.** Including the five
  [goods](../shared/cosmograph/datasheets/catalog/goods.toml) as in
  [`trading`](../shared/cosmograph/src/repertoire/lower.rs), the 95
  primary templates have 71 distinct (kingdom, port) pairs. For example
  `grazer-lips` and `fauna-broad-mouth-graze-producer` agree on that
  pair. Only the first names a dung deposit. [Roster comparison](../shared/cosmograph/src/bodied/catalogue.rs)
  substitutes port descriptions for part references in a larger
  signature. This is a lost distinction in that field, not evidence
  of 24 identical creatures or of actual differences in deposition.
- **2027-01-01 · Boundaries of control.** [Response capacity](../shared/cosmograph/src/rules/body.rs)
  checks reachable support. [Institution policy](../shared/cosmograph/src/institutions/policy.rs)
  checks an electorate and rejects a changed one on a pending proposal.
  Those checks and M2's controllers below are distinct from a recursive
  policy that can be constituted by its members.

- **2027-01-01 · Physiology on main.** [Lineage and Part](../shared/cosmograph/src/schema.rs)
  already separate inherited definitions from part ledgers. The [composed
  need catalogue](../shared/cosmograph/datasheets/catalog/needs.toml)
  supplies hunger and wounds. Five generated starters used those two
  needs and five exchange goods. [Policy scoring](../shared/cosmograph/src/directing/policy.rs)
  has direct drive weights; its eight hidden inputs combine needs into
  one value plus mood, priority, four action flags and a constant.
  [Movement](../shared/cosmograph/src/directing/movement/roads.rs) also
  reads senses. [Pending credit](../shared/cosmograph/src/schema/learned.rs)
  identifies an act and start time, not the sensory features of a meal.
  These are distinct mechanisms, not a general contact learner. An
  isolated decision benchmark cannot establish whole-world cost.

- **2026-12-31 · Movement after D23.** [Roads](../shared/cosmograph/src/directing/movement/roads.rs)
  now consult personal movement, then scoped movement (subclade before
  lineage). This updates the fallback described on 2026-12-28 below.
  [Daily compilation](../shared/cosmograph/src/population/dynamics/compile.rs)
  still refuses biological continuity.

- **2026-12-28 · Specialization.** In [choice](../shared/cosmograph/src/directing/choice.rs)
  `wellbeing` reads the actor's pressing needs and held mass.
  [Learning](../shared/cosmograph/src/directing/learn.rs) distinguishes
  served from bettered. A transfer out with unchanged mood and lower
  holdings does not by itself improve that comparison. The
  [pending record](../shared/cosmograph/src/schema/learned.rs) is one
  act and time. The [delayed-reward test](../shared/cosmograph/src/directing/learning_tests/tasks.rs)
  concerns a move that pays its actor. It is not credit for helping a
  particular recipient or forecasting whether someone else will act.
  [Flows](../shared/cosmograph/src/flows.rs) identify actual transfers;
  their existence does not give a creature knowledge of the result.
- **2026-12-28 · Care.** The [body probe's nursing process](../shared/cosmograph/src/probe/found/body/life.rs)
  requires a fed, provisioned parent, a child relation and a hungry
  unweaned target in the same place, with transfer through digestive
  capacity. Feeding the parent, nursing the young and learning from
  either outcome need separate evidence. The
  [everyday-life plan](2026-12-13_everyday_life_plan.md#how-an-ambition-becomes-an-action)
  already distinguishes getting a result, learning to provide it and
  having someone else who can cover. L5 carries that distinction into
  delegated behavior without assuming every creature can formulate a goal.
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
- **2026-12-29 · Foreground motor circuit.** [MotorCircuit::of](../shared/isometer/src/bodies/motor/circuit.rs)
  discovers 3-link `Role::Limb` IK chains alongside 1-segment ground-reaching
  pendulum legs, counter-swinging upper arms/wings/fins, heads, tails, rigid
  shells and legless axial spine chains from `BodyDocument` and `Skeleton`,
  keying effectors by `(origin, PartId)` rather than bone index parity.
  [MotorState::step](../shared/isometer/src/bodies/motor.rs) updates coupled
  oscillators simultaneously from prior state with Cruse neighbor
  simultaneous-swing inhibition, world-space planted-sole anchoring over scene
  terrain, slip-triggered liftoff, online `learned_offset` adaptation and
  surviving-effector phase preservation across `body_revision` changes.
- **2026-12-28 · Learning.** [The founding scorer](../shared/cosmograph/src/directing/policy.rs)
  starts with eight hidden units over eight inputs. It is feed-forward.
  [Choice](../shared/cosmograph/src/directing/choice.rs) calls `aim` before
  scoring the process. [Learned](../shared/cosmograph/src/schema/learned.rs)
  holds weight and act deltas, pending and fresh credit, not a developed
  network. [Learning](../shared/cosmograph/src/rules/learning.rs) defaults
  to a third passed at birth and zero cultural absorption. The marks and
  hidden changes in [§6.4](../mesocosm/design_docs/2026-12-02_creature_lineages_foundation_brief.md#64-hidden-units-hybrids-capacity)
  are targets, not fields on those current records.
- **2026-12-28 · Customs.** [Member policy](../shared/cosmograph/src/directing/policy.rs)
  selects a branch or lineage. [Scope](../shared/cosmograph/src/schema/continuity.rs)
  contains lineage and optional subclade. [Scoped practice](../shared/cosmograph/src/directing/policy/scoped/tests.rs)
  and [birth and credit](../shared/cosmograph/src/directing/learning_tests/culture.rs)
  check those boundaries, not local social learning.
  [Telling](../shared/cosmograph/src/knowing/telling.rs) handles places,
  events and routes. [Held statements](../shared/cosmograph/src/knowing/statements.rs)
  distinguish observations from reports and keep the source revision.
  These paths do not yet transmit a way of organizing work. The handoff
  comparison in L6 is arithmetic, not a measured simulation outcome.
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

- **2027-01-02.** Mesocosm shows a creature's levels, food memories and
  working rows.

- **2027-01-02.** Recorded implementation D34 to D43 (1608 to 1617).
  Combined Q7 and Q8, applied 1411 to Q11 and aligned the handoffs and
  checks with the owning plans. Design and current gaps, not runtime changes.

- **2027-01-02.** Landed the first implementations of D34 to D36 and D38
  in [the genome](#the-genome-as-built), plus taste and pending-act
  continuity. [Coverage and limits](#where-the-implementation-rulings-stand).

- **2027-01-02.** Built [the genome](#the-genome-as-built) in Cosmograph
  and turned it on in new starter worlds (D44, D45). Recombination, host
  chemistry on hosted stock and the mechanics listed under `wants` remain.

- **2027-01-02.** Reconciled the five instructions, recursive agency
  and the twelve question numbers with the built genome. Tested a repair
  under 1411 and 1340 in isolation: separate shared experience from new
  credit, distinguish births within one action and preserve living
  divisions at a daily cut.

- **2027-01-01.** Applied 1597 to 1600, 1602, 1604, 1605 and 1607 to
  realization, bids, inquiry and learning. Recorded the existing
  absorption discrepancy. Design only.

- **2027-01-01.** Mapped D24 to D33 to code, missing state and
  retirement checks. Audited catalogue occurrences, existing division
  and save behavior. Design only.

- **2027-01-01.** Recorded D24 to D33 (1587 to 1596). Updated G and L
  and their checks. The five instructions and conditions for agency are
  ruled; catalogue conversion, controller design and deletions remain open.

- **2027-01-01.** Mapped the catalogue to five proposed instructions,
  identified removable special cases and specified how members can
  constitute a subject under 1576. Design only.

- **2027-01-01.** Connected the permissions in 1585 and 1586 to a proposed
  shared recipe for development, reactions and signals. Design only.

- **2027-01-01.** Connected cases 1563, 1572 to 1578, 1581 and 1582 to composition, learning and statistical estimates. Design only.

- **2027-01-01.** Linked L and S to bounded planning, process-specific resolution, statistical bodies and actual reliance (1557 to 1560). Design only.

- **2026-12-28.** Specified the four contracts, reconciled their owning
  plans and preserved the distinction between existing mechanisms and
  proposed integration. This records design work only.
- **2026-12-28.** Expanded L5 to distinguish competence from the value
  of helping now, including changes of company, time, access, demand
  and information. The comparison uses illustrative inputs, not
  measured behavior in Cosmograph. D12–17 settle care, coordination,
  composite priorities, requested practice and shared responses.
- **2026-12-28.** D18–21 specify local customs, approval, training
  successors and learning from records. L6 and S2 distinguish continuity
  through turnover from reconstruction and shared ancestry.
- **2026-12-28.** Linked L6 to collective founding and recognition of
  faction offices. A practice can pass on without conferring authority.
- **2026-12-29.** Landed the M2 foreground coupled-oscillator motor circuit,
  2-bone terrain-foothold IK solver and surviving-effector rebind across
  [motor.rs](../shared/isometer/src/bodies/motor.rs), `mesocosm-genet`,
  `isocosm-views` and `eponym-motion` (D2, case 1506; Final shape W4).
  Cosmograph developmental correspondence emission (M1) and native cost/injury
  settlement on `Handback` (M3) remain open.
- **2026-12-29.** Recorded and implemented D22 (case 1546, matter-neutral `Handback` pose admission with bounded native `HandbackExertion` single-tick upkeep settlement) and D23 (case 1548, subclade-scoped `MovementRule` on `ScopedPolicy` and strictly personal `M2` `MotorState` offsets reset at birth), alongside `bodies` D2–D3 (cases 1545 and 1547).
