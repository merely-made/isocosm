# Functional generation: magic as world operations

**Status · 2026-12-24:** F6 proposes how to fit, measure and pay for constructed forms. The specification is open; the magic work retains its status below.

**Status:** 2026-10-30: F10 to F12, the VTT's edition procedures, moved to `vtt-overlay`. Cut from `2026-09-09_functional_generation_plan.md` and its effects-remainders item from `2026-09-11_orthographic_voxel_presentation_plan.md`, which are archived in
`archive_docs/2026-10-28/`. The first slice is built: `shared/wing-functions` (network, operators, generation, carriage) is shared and used by `shared/cosmograph` (`effects/functions.rs`, `systems/carry.rs`) and by Eponym. The composition design (rulings 404 to 407, case 1009) is written; no cost formula, script runtime or ruleset adapter is selected. F1 to F9 are not a priority (parked; `wing-organs` D1).

**For:** magic and construction as world operations: the six axes a generated magic system is drawn on (case 1009, the nucleus), fundamental effects with equivalent-exchange cost, effect scripts connected to the world, persistent-effect lifecycle, rulesets and ways of casting, nested construction composition, the inspection a player or developer needs, the first slice's open work, and the effects system's remainders.

Not here: glyph canon, journey, ascension, chains and standing, the impresa (`wing-organs`); the body contract and conditions (`wing-phenotype-contract`); capability, repertoire and proficiency (`sim`); any speed or tick-cost bar, including the cost of bounding script work (`sim-execution`); licenses of rulesets that may ship (`content-packs`); the VTT's effect catalogue and edition procedures, F10 to F12 (`vtt-overlay`).

## Constraints

- **Parked**, with magic: not a priority now, and open to design and code, which are what unpark it (`wing-organs` D1).
- **Equivalent exchange (ruling 404, Mark):** "Equivalent exchange. Any effect (burn, freeze, shock, buff, debuff, heal…) should be available as a cantrip and combinable. But each level of combining takes a magnitude more energy." Cantrip names a small expression, not universal access, zero cost or a ruleset's casting category. Equivalent exchange is a world rule, not a claim of thermodynamic realism.
- **Construction declares function; geometry supplies measurements (405).** Reach, clearance, contact and coverage come from geometry, so a body change can invalidate a reading. Constructible, executable in these circumstances, and advantageous here are different questions. The current single-part bindings and three-operator evaluator are foundations, not the complete system.
- **Reads never silently regenerate an inhabited world's rules.** Reads use accepted state and admitted definitions; mod-authored and generated definitions share one admission and inspection path. The sim's rule stands: lower to process definitions where possible; hooks without a supported lowering stay foreground-only.
- **Ordinary magic suspends no invariant** of the world (case 1009, cost and breach axis); any breach is priced and leaves residue.
- **Fairness means understandable exchange**, not equal builds and not removing every interaction players exploit. Self-amplifying interactions are not rejected for being strong; their accounting, feedback and cost must be inspectable.
- **Developer explanations stay distinct from what an inhabitant knows.** An execution trace alone does not establish an actor's motives or beliefs. Cosmograph's staged, checked effects remain the authority boundary.
- **Charge units are authored and abstract** and do not replace Mesocosm's conserved matter ledger. `wing-functions` owns neither a second body nor product world state. Game adjudication stays with each product.
- **No new ECS, skeletal library or physics-learning system follows from the composition model.**
- **Ars Magica's open text informs; nothing is copied into the sim** (ruling 522, doctrine Licensing 1). What ships from it is share-alike and is `content-packs`' to clear.

## Phases

### F1. The six axes of a magic system
A generated magic system is one trait of the world's genotype, drawn at founding or grown at a boundary, on six axes (case 1009, D30, accepted 2026-09-22): *source* (the world's fields, the caster's anatomy, a bearer, a god, the record's frequency); *gate* (unconditional, anatomical, acquired on a journey, skill-gated, social, placed); *orientation* (bending how a process runs, or yielding an effect outright); *cost and breach* (which account pays, which of the world's invariants the system may suspend, at what price, leaving what residue); *rhythm* (cyclical, continuous, once); *manifestation* (how it shows and is sensed). Divinity reads such a system through its effects, acquisition and frequency, so the ladder of sacrificed forms follows the gate axis. Mod authors and the generator should both be able to create such magic. Placed here at Mark's word, 2026-10-22: "Axes to the plan".
Case 1295 gives manifestation an observer-specific result. Resolve the
appearance under the originating rules and supply that impression to the
observer's view and senses. Its prior evidence and judgment can support
doubt, memory or testimony. A rule that expressly imposes a belief can
change it directly. The substrate and other observers keep their own state.
- Done when a creature's own actions and its seat's view use the same sensory evidence, with reports and explicit belief changes attributable to their sources.
- Needs: F2, F3, F4
- Rulings: 1009, 101, 102, 49, 1295
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:118-132`; design record case 1009 (`design_docs/2026-09-18_wing_design_plan.md:10933`)

### F2. Cost curve for combining
Strongly escalating cost with deeper or stronger combinations; the exact curve is open. No tenfold growth, no numerical definition of composition level and no D&D or Pathfinder spell rank is selected; ten sequential low-power casts are not one tenth-level combination. Reading, not ruled: costs should expose their contributing effects, strengths, composition relationships and contextual modifiers; composition depth, repeated effects, duration, area, range, simultaneous versus sequential use and persistent propagation need explicit treatment before a formula is chosen. Explainable, surprising and powerful combinations are wanted.
- Done when: not stated; owed
- Needs: F3
- Rulings: 404, 279
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:45-70`

### F3. Effect scripts connected to the world
A script has a fundamental character plus characteristics that vary with the sim (nearby fire makes fire hotter and cheaper; ice spreads until sunlight stops it; world size influences gravity). These are admitted alternatives a world may generate, not defaults. Mark: "basically hook other generators of the sim into the effect's script calculation." Proposed execution contract, not a selected runtime: an effect definition names its revision, parameters, world inputs, targets, operations, costs, ongoing behaviour and explanation, and the facts it reads and may change. Open: "How to bound script work without silently changing world outcomes remains an execution-design question, not a balancing rule."
- Done when: not stated; owed
- Needs: `sim` process definitions (lowering); `sim-execution` for any cost bar on script work
- Rulings: 404
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:72-98`

### F4. Persistent-effect lifecycle
"an explicit lifecycle: activation, due updates, interruption and termination, including the event or condition that can stop them. Reevaluate a dependency when it changes, and schedule ongoing work at the mechanic's required grain. Self-amplifying interactions are not rejected merely for being strong; their resource accounting, feedback and execution cost must be inspectable." An atomic batch is not a timed action: sustained charging needs a product-owned action lifecycle and reevaluation on mutation.
- Give each active instance a stable reference that resolves to its owner after save and reopen. The observing seat or creature must qualify to detect it. The receiving module asks the owner to apply an operation such as suppression or removal. The owner's lifecycle records the outcome once.
- Done when a second module can address a discovered instance and observe a change accepted by the originating rules. The owner can refuse a request, and undiscovered effects stay outside the observer's view.
- Needs: F3; a product-owned action lifecycle (Eponym's `timed_action.rs` is one, see Findings)
- Rulings: 404, 1290
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:92-98`, `:192-203`

### F5. Rulesets and ways of casting
Schools and aspects are interpretations of effects and their relationships. Mark's references (Homestuck, Elder Scrolls, D&D, Pathfinder, PbtA) are influences to compare, not interchangeable schemas. A ruleset's supplied spells are exemplars whose defining behaviour is preserved in the mapping; generated spells fill out the catalogue; no mechanical equivalence is inferred from a school label. CoreRPG and the individual system adapters are unresolved. The same canonical effect need not acquire the same spell level, damage or casting procedure under every ruleset, but the overlay calibration requirements still apply to shared world outcomes. Casting methods are open; no universal mana pool, gesture, preparation or progression model is selected. Ball x Pit is Mark's analogy for combinations, not an algorithm. Ruling 522 (2026-10-03) gave Ars Magica's Hermetic magic (Techniques composed with Forms at guideline levels) as a reference. Whether its structure becomes native vocabulary is a question below.
- Done when: not stated; owed
- Needs: ruleset adapters (`vtt-overlay` rulesets, `mesocosm-overlay` calibration); F1
- Rulings: 404, 522
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:100-116`; design record ruling 522 (`design_docs/2026-09-18_wing_design_plan.md:3722`)

### F6. Construction composition
Nested assemblies with addressable internals, shared by critters, plants, props, equipment and buildings. Compatibility describes relationships and conditions, not a list of permitted finished designs. The same accepted construction and revision support functional readings, generated form, colliders, animation bindings and descriptions; structural attachment, resource transport and control relationships need not be one graph. Motion can use reusable stylized procedures that respect the construction. Mark (407): "capability, repertoire, proficiency. agreed"; perception and self-perception sit with belief and tenets, including believing oneself unable to do something actually possible.
- Needs: `wing-phenotype-contract` (identity and contextual embodiment); `sim` (capability, repertoire, proficiency); `bodies`
- Rulings: 405, 407, 462, 492
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:22-43`

#### From a design to occupied space

**Reading, not ruled.** This is the proposed construction contract for 405, 407
and 462. The names describe data, not new crates. A design can be shared. Two
things made to that design have different histories and can break differently.

| Record | Contents and owner |
| --- | --- |
| Design | A versioned pack definition: named parameters with units and bounds, root role, allowed alternatives, repeat counts, attachment frames, required clearances, material substitutes, functions and their required measurements. Declare bounds on nesting, occupied extent and work before expansion. |
| Choice | Cosmograph records the source (authored, drawn, grown or altered), design version, accepted parameters and branch choices. Draw by seed, stable parent, rule, occurrence and purpose. Changing a handle must not reroll the blade or the surrounding district. |
| Component | A stable occurrence within this construction, parent, role, local frame, shape expression, stock or tissue references, and condition. Repeated occurrences have identities independent of list order. A group may organize children without itself occupying space or costing matter. |
| Connection | Two component ports, relation, permitted movement, fit, capacity and applicable conditions. Keep containment acyclic. Support, articulation, access, fluid or power supply and control can cross that tree. A hinge can carry a door without supplying power to a lock. |
| Realization | Isometer returns occupied spans or body parts, attachment frames, boundaries, clear and swept space, named measurements and the correspondence in [P1–P3](2026-10-28_wing_phenotype_contract_plan.md#component-correspondence). Cosmograph accepts the change and accounts for its matter and effects. |

Case 1439 requires the [editor](../../design_docs/2026-12-24_tabletop_application_plan.md#generated-pieces-and-places)
to preserve the placed recipe and manual edits. Return the chosen occurrences
and parameters with the occupied result. For case 1440 expose facilities,
working faces, required clearances and failure reasons to [room use](2026-10-28_sim_plan.md#rooms-and-facilities).
An installation declares what it provides. A room qualifies by what is
actually there, even if nobody generated it as a workshop.

**A rule has to describe shape.** A label such as “workshop” cannot do it.
A production matches a role and conditions, binds dimensions, emits children
and ports, and returns demands it could not satisfy. For example, an enclosed
run of wall can be specified as follows, in the pack's length unit:

```text
inputs     endpoints, floor, head height, thickness, span limit, opening intervals
choose     feasible bay counts n with length / n <= span limit
fit        stations along the run; keep each opening clear of posts
emit       posts at shared stations; panels between them minus through cuts
return     sill and head frames, roof seats, clear intervals, material quantities
```

Solve thickness, clear width and clear height independently. Compare remaining
clear width *after* fitting the frame with the required passage. A change to
the span limit can alter the number of bays. Preserve surviving named openings
and fit the adjoining roof and floors again. Other productions can assemble
a vault, tent or dug chamber around the same access requirement. The
[body grammar](../../shared/cosmograph/src/rules/grammar.rs) remains the source
of developmental choices for living parts; a wall rule does not replace it.

**Solve in the object's own frame.** Fit anchors to the actual support, neighbouring
work and intended users. Expand a bounded grammar by compatible ports. Solve
shared dimensions once: a bay spacing constrains posts, openings, floor beams
and roof seats. Preserve locked choices. Reject impossible ranges early. Backtrack
over alternatives in reproducible order, reporting the unmet relation and conflicting
parts; exhausting a search budget is different from proving an impossibility.

Use CPU geometry in `isometer-core` for parts and `isometer-space` for occupied
ground. A proposed shape vocabulary is section along a path (vary radius and
orientation), filled footprint between levels, repeated bay, branch at a frame,
union, cut and intersection. Give each operation a local origin, unit, bounds
and boundary ownership. Resolve joins and voids before counting occupied material.
At shared edges use the same world coordinates and half-open spans. An opening
reserves negative space through every relevant layer. Test the **realized**
threshold and swing after snapping to the destination grid. If rounding closes
the doorway, refit or report the failure. A convincing image cannot repair it.

| Design family | What controls the shape | What must be checked |
| --- | --- | --- |
| Bodies and plants | Existing lineage recipes, growth and expressed parts supply the branching and attachment decisions. | Preserve tissue, range of motion and attachment through growth, pruning and grafting. A visual spray of leaves cannot create edible stock. |
| Buildings and works | Site envelopes and access from [S5](2026-10-28_sim_plan.md#settlement-and-manufactured-form), foundations, spans, floors, partitions, openings, roof and drainage. Paths, conduits and crossings use a profile along a graded route. | Trace support, headroom, routes between levels, inlets, outlets and the working envelope of each moving part. A bridge must land at both approaches. |
| Furnishings, machines and tools | Fit work surfaces, storage, shafts, drive members, handles and edges around users, loads and connections. | Test reach, approach, grip, contact, transmission and service access in operating poses. A mill with a disconnected drive can stand but cannot grind by that drive. |
| Clothes, armour and carried assemblies | Fit panels, joints, fastenings and layers to particular body frames. | Measure coverage, reach and overlap through the permitted poses. A change of wearer can require a refit without changing the design. |

A declared function names the exact query, frames, units, pose or interval and
conditions it needs. Return the value with its sources, or a reason it cannot
be read. Check ability and available supply separately from the geometry.
A hand-cut hole can pass someone through it. That alone neither fits a gate
nor assigns a keeper.

**Cost the accepted difference.** Distinguish stock needed, stock already in
place, recoverable offcuts, waste and displaced matter by material and owner.
For each material balance inputs plus removed matter against installed matter,
returns, waste and explicit transfers or transformations. Shared joints count
once. Geometry measures quantities; Cosmograph's ledger supplies actual mass.
In play, authorize and reserve through the existing project and stock paths.
Each completed operation publishes its occupied change, matter transfers,
connections, revision and cause together. On a stale support or competing claim,
refuse that operation and reconcile reservations. An interrupted job leaves
the work already done. Founding and authorized table assertions record their
source without fabricating labour. A preview spends nothing.

**Done when** the same design and inputs yield the same choices, quantities and
measurements in a headless query and the editor; every family above exercises
fit, change and refusal. Test a valid movable gate against a blocked arc, a
connected machine against a severed link, and a funded repair against the same
repair short of stock. Replay must preserve partial work and failed attempts
must leave balances, occupancy and identities intact.

### F7. Design completion and inspection
Before any implementation slice is selected, complete the description of effect composition, context reads, resource exchange, ongoing actions and revision changes across the construction, sim and overlay contracts, and record which parts are authored, generated, derived once, invalidated by change, scheduled or continuously resolved. An examiner traces an action's support to parts, equipment, procedures and conditions, shows cost contributions and refusal reasons, and connects accepted outcomes to causes. Moirai (scheduled transitions, property-gated reactions, execution ancestry) was reviewed as comparison only: no benchmark, no dependency choice.
- Done when: not stated; owed
- Needs: F2, F3, F4, F6
- Rulings: 404, 407
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:134-151`

### F8. Open work after the first slice
Consumer work: directional gesture timing, physical strike adjudication, live Eponym session integration, construction UI, authored material and process admission, dynamic graft network reconciliation, gameplay save ownership. Behind cost and interruption semantics (F2, F4): second-order operators, vows, Raise, generated world laws. Storing an executable operator chain as an enchantment (Store only transfers charge today). A timed-action allocation policy for simultaneous multi-arm swings. The v1 evaluator routes first-fit breadth-first and is not max-flow, so some graphs have reachable supply it never reroutes. Generated forms are blueprints over caller-admitted sites and do not construct geometry or allocate magical tissue. The full ecology suite and native timed charging were left open. See Findings: part of this list may already be closed in Eponym.
- Done when: not stated; owed
- Needs: F2, F4
- Rulings: 404 to 407
- From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:168-203`, `:239-263`

### F9. Effects system remainders
The effects receiver is a demonstration plane with scripted contact age. Open: surface and item identities, organ emission sites, scene interaction, CSS effect styling, sound, mixed fixed and generated rule packs, effect-to-effect composition, world collision and material or item responses, gameplay rule packs and guarantees, transparent haze and overlap policy, surface editing and picking, soundscape event consumption, richer glyph assets, population cost measurement. Each needs owner-specific acceptance, and game adjudication stays with each product. A later local audio consumer owns sound mappings, aggregation, audio-clock scheduling and voice budgets; Hocket (under woodshed/ports/hocket) is prior art, and its looper engine is not the event model.
- Done when: not stated; owed (each item needs owner-specific acceptance)
- Needs: `wing-organs` G3 (the default effect pack) and G8 (the catalogue); `orthographic-voxel-presentation` for the renderer
- Rulings: -
- From: `archive_docs/2026-10-28/2026-09-11_orthographic_voxel_presentation_plan.md:1915-1920`, `:2207-2214`, `:2305-2310`

### F13. Typologies and traditions
A typology sorts a world's magic into *roots* and relations between them (Mark's "4 root classical, 5 root qi, 12 root homestuck systems"). Root is the records' and the code's word; each tradition names its own roots as data (elements, phases, aspects, humours), so "element" is only ever one tradition's word and nis stays nis (D3). A typology declares what its roots sort (D5): materials (lineages and what things are made of, Ecology 6), processes (effects and how one turns into another), domains (time, place, mind, life, fate), divinity, planes, or another supernatural criterion; a world may hold several typologies of different kinds. It exists on both sides (D2): as the world's law and as a people's reading of it.

The world's side has three sources, all data (D4): an authored typology shipped as a mod pack or example world, its roots and relations stored (the well-known traditional and tabletop systems); a template, from which the generator derives a flavoured variant (a D&D-flavoured or Ars Magica-flavoured system); and step-by-step random generation, the template's limit case, whose laws the world's peoples then interpret. In every source the relations act as effects through the world's data, so a familiar effect may act differently in an unfamiliar context; the six axes (F1) say how it is channelled (source and gate) and paid for.

A people's side is a tradition: notes on which effects combine and what they cost, held and passed as culture is (Schema 7, Processes 14), with working transmission paths and local variants and not only school names (founding record). What a tradition's typology does depends on its kind (D6): for a materialist typology, or a novel harnessing of nature's forces, it is what its holders can predict, and a wrong note wastes power or backfires while the laws stand; for a religious one, practice makes it truer, a divinity mattering more in a world of believers. Belief is counted in believers and their acts, not opinion (D7); which acts count for a god follows from its path to divinity and its domain (Organs 1). Faith and domain are distinct: a domain has its strength from the frequency of its process (Organs 2) and can exist with no god or avatar, while faith is acts directed at a god.

Typologies of different kinds meet only through effects, never through a table across typologies, and a material typology's roots are bounded by the field budget (four to eight dense fields, elements memo §4), so a twelve-root system sorts processes or domains (D8). A plane is a world-class entity (World 4, case 62) reached as a crossing is (D9).

A domain is a defined cut of effects that mutually influence each other, "like a faction of effects" (D10). A domain is authored as a cut, read off the world's laws as a cluster, or both, and domains may overlap (D11). Reading, mine: influence is what F3's scripts already declare (one effect's script reading a characteristic another sets); its strength is its members' frequency (Organs 2); effects may sit in more than one domain, as members sit in more than one faction, while a typology of domains picks a partition from them; and as a faction with a methodology is a polity (Schema 2), a domain with an agent is a god, which is why a domain stands without one (D7).
- Done when: an authored pack (a four-root material typology and a five-root process one) and one generated typology found in the same world format; a tradition holds notes on a subset of the world's relations and a cast outside them fails as D6 says; a religious typology's strength follows its practice's frequency; each replays.
- Needs: F1, F2 (the cost curve), F3; notes, teaching and imitation (`sim`, owed); cultures read up the ladder (World 10); a steady ecology under it
- Rulings: 404, 1009, 101, 102, 49; D2 to D11
- From: Mark, 2026-11-11 and 2026-11-12; `2026-08-29_elements_and_traits_memo.md` §7 items 6 to 8 (the naming of "element", answered by D3)

## Decisions

- **D1, effect catalogue (2026-10-28), applies Processes 3 and VTT 5:** Mark: "Ok! Agreed!" In response to the proposal: "I'd build the catalogue broadly, then make a small set work completely across the three rulesets. Body transformation, senses and persistent enchantment would expose useful differences immediately while giving world generation something substantial to grow around."

  Outcome: applies to doctrine Processes 3 and VTT 5. F10a and F10b delivered catalogue and native controls only; Mark's follow-up requires the agreed executable examples, implemented in F11. The VTT lifecycle addresses F10c's temporary lasting effects; complete edition ports, native magic and permanent device creation stay explicit open work. Speculative metamorphoses remain optional candidates, not selected world laws.

  Links: area Processes and rules · draws on 539, 540, 541, 543 · plans functional-generation · summary Start a broad effect catalogue with explicit edition correspondences and a bounded executable tranche.

- **D2, typologies are world law and peoples' readings (2026-11-12), refines Processes 17:** Mark: "Both, and i'm alright with elements, fundaments, primordial forces, etc. whatever works and doesn't cause cross scope contradictory confusion to adopt." Asked whether a typology is the world's own law, a people's reading of it, or both. He opened it: "Is it worth it to think about how to represent various magical typologies (elemental (choice of element sets, like 4 root classical, 5 root qi, 12 root homestuck systems, etc.), how it's channeled, dimensions, idk. ... Should we think about civilization, the eponym angle of it too?"

  Links: area Processes and rules · draws on 404, 1009, processes.17 · plans functional-generation · summary A magical typology exists both as the world's law and as a people's reading of it.

- **D3, root is the word (2026-11-12), refines Naming 3:** Mark: "'Root' inside, peoples name their own (Recommended)". Records and code say root; each generated tradition carries its own word for its roots as data. Offered against fundament and against lifting the bar on element.

  Links: area Naming · draws on naming.3 · plans functional-generation · summary One member of a typology is a root in records and code; each tradition names its own roots as data.

- **D4, the world's side is data, from three sources (2026-11-12), refines Ecology 6 and Processes 17:** Mark, pressed that a stored relation graph contradicts "never a table of pairs": "we'd just make the various explicitly defined typologies mod packs/example worlds, defined by data. indeed the point of the interactions as effects doctrine was to have effects and entities interact on a data defined basis such that even a familiar effect with familiar rules may act differently in an unfamiliar context. 3 seems the most straightforward way to define well known example magic typologies, including traditional and/or ttrpg typologies. 2 sounds like true randomness that the world then interprets, which appeals too. 1 sounds like 2 but randomly generated from templates, which is cool, since it allows for 2 (randomly choose each step and you have 2, basically) and derivations on 3 (e.g. a dnd magic-flavored system, or an ars magic flavored system)." Here 1 is a scaffold the generator turns into laws, 2 laws only with roots emerging, 3 a stored relation graph. All three stand: authored packs store their graph, templates derive variants, and stepwise generation is the template's limit.

  Links: area Processes and rules · draws on 404, 1009, ecology.6, processes.17 · plans functional-generation · summary A typology's world side is data from an authored pack, a template or stepwise generation; its relations act as effects.

- **D5, a typology declares what its roots sort (2026-11-12):** Mark: "good pushback! i guess i was hoping the effects, the interactions between the effects, and the external conditions, would suffice to make each more interesting than damage types. 1 is better, for delineating how these systems interact with the world. is it material, processes, domains, divinity, planes, or other supernatural criteria... typologies of different kinds, sounds good". Of the generator picking the kind, against effects only and materials only.

  Links: area Processes and rules · draws on 404, 1009 · plans functional-generation · summary A typology declares what its roots sort (materials, processes, domains, divinity, planes or another criterion); a world may hold several kinds.

- **D6, what a tradition's typology does depends on its kind (2026-11-12):** Mark: "seems like that depends on the kind of typology. i can imagine that divinity would be more important in a world of believers than nonbelievers; 2 holds true for religious typologies, 1 for materialist ones (but also novel harnessings of the supernatural forces of nature)." Here 1 is a tradition as what its holders can predict, 2 belief bending the world.

  Links: area Processes and rules · draws on 49, 1009 · plans functional-generation · summary A materialist tradition is what its holders can predict; a religious typology grows truer with its believers.

- **D7, belief is believers and acts; faith is not domain (2026-11-12), refines D6:** Mark, of "Belief needs a bound": "yeah, believers, and acts, not opinion. what acts depends on the god, which depends on their path to divinity and their relevant domain. i distinguish faith from domains because a domain can exist without a god, avatar, etc." A religious typology is moved by counted believers performing acts; the acts that count for a god are set by its path to divinity and its domain. A domain stands without a god or avatar; faith needs one.

  Links: area Organs: glyphs, impresa, hagiograph · draws on 44, 46, 47, 49, 107 · plans functional-generation · summary Belief is counted in believers and their acts, set by the god's path and domain; a domain can exist without a god, faith cannot.

- **D8, typologies meet through effects; twelve roots are not materials (2026-11-12):** Mark: "absolutely. 100%", of "typology has to sort processes or domains" (a twelve-root one, the field budget being four to eight dense fields) and "Several typologies in one world should meet only through effects, or the cross-table problem comes back."

  Links: area Processes and rules · draws on 404, ecology.6 · plans functional-generation · summary Typologies in one world meet only through effects; a material typology is bounded by the field budget, so twelve roots sort processes or domains.

- **D9, order, planes and the cost curve (2026-11-12):** Mark: "order, planes, and the cost curve... yeah, sounds good." Of three points put to him: typologies wait behind teaching, imitation and travelling notes in the sim and a steady ecology; a plane is a world-class entity reached as a crossing is; the cost curve for combining (F2) stays open and gates any build. Asked first of teaching and imitation: "in the eponym or mesocosm or cosmograph sense? like, the sim, or the games?" (the sim: a member learns from its own acts and a third passes to a child, 1058; nothing passes between other creatures).

  Links: area World generation · draws on 62, 1008, 1053, 1058, 404 · plans functional-generation · summary Typologies wait on teaching and imitation in the sim; a plane is a world-class entity reached as a crossing is; the cost curve gates a build.

- **D10, a domain is a cut of effects (2026-11-12), refines D7:** Mark: "a domain could be a defined cut of effects who mutually influence each other, like a faction of effects?" Taken as the design; the details in F13 are a reading.

  Links: area Organs: glyphs, impresa, hagiograph · draws on 49, 404 · plans functional-generation · summary A domain is a defined cut of mutually influencing effects, like a faction of effects.

- **D11, domains overlap and are authored or clustered; three accepted priorities (2026-11-12):** Mark: "both. and yeah, teaching, planes as entities reached by a crossing, and the cost of combining effects... all seem reasonable things to note as accepted priorities if you haven't". "Both" answers the two readings put to him: an effect may sit in several domains, and a domain is authored as a cut, clustered from the laws, or both. The priorities: teaching between creatures (`mesocosm-overlay` M3.7), planes as world-class entities reached by a crossing (`lineage-rounds` LR10), and the cost curve for combining effects (F2). F2 and F13 are unparked for design by this.

  Links: area Processes and rules · draws on 404, 1053, 1058, 62 · plans functional-generation, mesocosm-overlay, lineage-rounds · summary Domains overlap and are authored or clustered; teaching, planes reached by a crossing and the combining cost curve are accepted priorities.

- **D12, ongoing effects can be addressed across modules (2026-12-03, promoted to 1290).**
  Mark chose "1a". An observer with the relevant senses or abilities can
  discover an instance. A module can then name it in an operation request.
  The originating rules resolve that request.

  Links: area The VTT · draws on 404, 1290, vtt.5 · plans functional-generation, vtt-overlay · summary Each ongoing effect has a shared identity for discovery and operations under its originating rules.

- **D13, an appearance supplies sensory evidence (2026-12-03, promoted to 1295).**
  Mark chose "3a". The effect specifies what appears to an observer. The
  observer interprets it. An effect may explicitly change belief.

  Links: area Processes and rules · draws on 1290, 1295, processes.11 · plans functional-generation, one-product · summary An appearance supplies evidence for the observer to interpret. Effects on belief must be explicit.

## Deferred and parked

- **F1 and F3 to F9** remain parked with magic (`wing-organs` D1); F2, the cost curve, and F13 are accepted priorities for design (D11). F10 to F12, the catalogue and edition procedures D1 approved, are `vtt-overlay`'s since 2026-10-30. The first slice's lanes (evaluator, generation, consumer wiring) need no further work except as F8 records.

## Questions for Mark

- **Exact cost curve (404)**: "the exact curve is open." The old plan rules out tenfold growth and any D&D or Pathfinder rank as selections and names the quantities to treat explicitly (F2). It offered no candidate curve. From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:45-70`.
- **Casting methods and ruleset adapters**: no universal mana pool, gesture, preparation or progression model is selected; CoreRPG and the individual system adapters are unresolved. From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:100-116`.
- **Bounding script work**: how to bound script work without silently changing world outcomes. From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:72-98`.
- **Ars Magica 5e as the native vocabulary (raised 2026-10-27)**: adopt its structural vocabulary (Technique x Form composition, level guidelines, casting methods formulaic, spontaneous and ritual, Arts and Realms) as the native grammar of the sim's magic, with the Hermetic tradition expressed as one preset over the six axes and not the baseline? This reverses or refines 522's "nothing copied", so it needs a ruling on what is structure (adoptable) versus content. It also sets the additive level arithmetic against 404's "a magnitude more energy" per level of combining (F2). From: `archive_docs/2026-10-28/2026-09-09_functional_generation_plan.md:100-132`; design record ruling 522.
- **Structurally different worlds**: the founding charter's question (`eponym-overlay` charter questions) whether worlds differ structurally touches world-dependent scripts (F3) and the axes (F1); recorded there, not restated here.
- **What influence between effects is (raised 2026-11-12)**: D10 makes a domain a cut of mutually influencing effects; F13 reads influence off effect scripts, which is unruled.
- **How fast belief moves the world (raised 2026-11-12)**: D7 bounds belief by believers and their acts; the rate at which a religious typology grows truer, and its ceiling, are open.

## Findings

- **2026-12-24.** [generation.rs](../../shared/wing-functions/src/generation.rs) draws functional networks for two forms, Creature and Staff. [Quick-start ground](../../shared/cosmograph/src/quickstart/ground.rs) cuts a box and doorway from a solid and uses the same dimension for wall thickness and door width. It supplies neither a roof nor a general fit solver. [Projects](../../shared/cosmograph/src/projects/mod.rs) have reserve and work phases. Binding these paths to the same construction remains open.

- 2026-10-28: `shared/wing-functions/src` holds carriage, generation, network and operators with tests. It is consumed by `shared/cosmograph/src/effects/functions.rs`, `shared/cosmograph/src/systems/carry.rs`, `eponym/crates/eponym-play` and `eponym-client`, and by `crates/isocosm-campaign`. The "first slice implemented" header and "no implementation lane open" describe two different things: the evaluator exists; the composition design is unbuilt.
- 2026-10-28: Eponym owns deterministic limb actions over the shared router (`eponym/crates/eponym-play/src/timed_action.rs`: elapsed ticks, anatomical bindings, interruption, strike receipts). So F8's "directional gesture timing", "physical strike adjudication", "live Eponym session integration" and "native timed charging" are at least partly built there; which F8 items they close is not verified. The strike-quality policy choice is `eponym-overlay`'s (ep.12 there).
- 2026-10-28: the first slice's consumer wiring named `mesocosm-core`'s body membership adapter, which no longer exists; the native equivalent is `shared/cosmograph/src/effects/functions.rs`. First-slice test counts and the batch receipts are not gates.
- 2026-10-28: the registry carries fifteen functions in `rules::default_functions`, five bound to native processes; effects key on `function:<name>` (773). That is the existing hook between F3 scripts and the sim.

## Progress

- **2026-12-24.** Specified the proposed F6 records, shape operations, measurement and accounting checks. Design only.

- 2026-11-12: F13, typologies and traditions, written from Mark's rulings D2 to D6; design only, parked with F1 to F9.
- 2026-10-30: F10 to F12 moved to `vtt-overlay`.
- 2026-10-28: cut from the functional generation plan and the presentation plan's effects remainders (pres.32); all phases parked.
