# Simplifying Cosmograph

**Status · 2026-12-20:** D12 fixes the unit of independent life. Population questions 12–15 below are earlier question numbers, not decision keys. The execution target is [E4–E6a](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e4-the-population-model).

**Status · 2026-12-14:** plan. Configuration boundaries, joint variation and role allocation remain open. D1–D11 govern the changed targets. No implementation yet. Paths relative to the Isocosm repository.

## Objective

Keep the promises of the living world while removing detail that nobody needs to establish, maintain or recover. For each proposed removal, name the last reader, the smaller fact that can answer it, and any outcome we explicitly give up. Record a change to a promised outcome as a design decision, not an optimization.

The governing distinction is between an established fact, a consequence still due and a detail we can regenerate. A historical reference, simulation of an individual and a visible body are three different needs. Time away from the camera does not annul a debt or restore a missing limb.

## Decisions

- **D1, populations exist before individual bodies (2026-12-14), refines processes.6.** Mark: "1a, but you have only described state not behavior in ecosystem". Store counts, material and joint distributions of characteristics. Give particular members identities as needed. The population itself acts; a census or a projection of a fine run is insufficient.

  Links: area Processes and rules · draws on 113, 207, 1163 · summary A population has behavior and can exist without representative bodies.

- **D2, pick a subject at its own scale (2026-12-14), refines directing.5.** Mark: "you might pick a creature out of a roster and see several sites highlighted in the chosen world, which you would then examine by, like selecting the site and entering it." And: "you just pick, for cosmograph". A particular creature picked or involved in a distinguishing act becomes identified. Picking a kind, a site or a group does not identify all its members. A consequential event can single one out offscreen. How a player influences the environment belongs to Mesocosm or another VTT module.

  Links: area Directing and play · draws on 71, 742 · summary Picking a subject establishes it at the chosen scale, independently of the module's controls.

- **D3, let minor interactions fade (2026-12-14), refines record.2.** Mark: "3a but like, stuff should forget minor, transient interactions and be absorbed back into the general population (with perhaps cheaply updated records instead of a cached individual). the point of a bond is that it is resilient to forgetting, no?" Keep individual facts where consequential; resolve the rest with the population. A bond can outlast its constituent interactions without pinning a full body. This does not settle bond decay or inheritance.

  Links: area Record and history · draws on 69, 70, 71, 688, 1214 · summary An enduring bond can survive forgetting and population return.

- **D4, retire the all-individual campaign setting (2026-12-14), refines processes.6.** Mark: "4a, what's the point of it? there is likely no point, and it can be found in git history." Keep bounded fine execution as a test comparison, deterministic replay and existing save readers. Do not maintain a second promise of arbitrary campaign scale at individual resolution.

  Links: area Processes and rules · amends 113 · summary Fine comparison is a test instrument rather than a campaign setting.

- **D5, encounters resolve actual exchanges (2026-12-14), refines processes.6.** Mark: "6 a i guess, but there might be a bit of b in that". Use habitat overlap, activity, detectability and abundance for encounters, then interacting traits for outcomes. Reading, not ruled: cache trait compatibility by relevant characteristics, not by pairs of named species. Availability, actual transfers and harm depend on the current site and its competing demands.

  Links: area Processes and rules · draws on 1163 · summary Resolve encounters from local opportunities and interacting traits.

- **D6, mobile populations flow through habitats (2026-12-14), refines ecology.4.** Mark: "7a". Fractions leave according to mobility, behavior, pressure, suitability and perceived opportunities. Account for travel time. Substrate overflow and passive dispersal remain distinct.

  Links: area Ecology · draws on 498, 1089 · summary Movement transfers population through reachable habitats over time.

- **D7, selection and the round belong to different owners (2026-12-14), refines ecology.1.** Mark: "8c applies to mesocosm in particular as a game convention to split play into rounds (so you can have a say in the adaptation of your lineage between lives... like a roguelike), 8a for cosmograph." Cosmograph carries actual survival, reproduction and variation. Mesocosm offers deliberate adaptation from observed history between lives. End automatic future comparisons in natural selection. Shared and subclade edit scope, inheritance, culture and isolation remain meaningful without scoring hypothetical futures. Explicit forecasts and par are separate questions.

  Links: area Ecology · amends 684, 1359, 1377 · summary Natural selection runs in Cosmograph; Mesocosm owns deliberate between-life adaptation.

- **D8, rates and sampled decisions (2026-12-14), refines processes.6.** Mark: "5 d (mimicking? Roles that individualize when filled by the availability of population?)". Trait-modified rates govern ordinary activity. Where learned or complex choices matter, sample eligible decision-makers and estimate shares by their represented numbers. A sample alone establishes no lasting identity. Roles and mimicry remain questions.

  Links: area Processes and rules · amends 1052 · summary Ordinary activity uses rates; decision-sensitive activity uses sampled choices.

- **D9, unequal access under scarcity (2026-12-14), refines processes.8.** Mark: "9a; that sounds like site conditions, then cohort dynamics, then individual stores?" Resolve competition by opportunity, condition and competitive traits. Preserve the distribution of full, partial and failed access; apply individual outcomes where needed.

  Links: area Processes and rules · draws on 240, 454 · summary Competition changes the distribution of reserves even when total supply is conserved.

- **D10, inherit configurations with variation (2026-12-14), refines ecology.1.** Mark: "ok!" to 10D and 11D. The configurations that actually reproduce contribute their offspring, with variation within and between configurations. Resolve births in batches where parent identities do not matter. Do not also pull a common template toward the winners and draw the next generation from that mean. Subclade descent and deliberate edits retain their scope.

  Links: area Ecology · amends 1208 · summary Offspring inherit from reproducing configurations rather than a moving subclade average.

- **D11, counts for forms and distributions within them (2026-12-14), refines processes.6.** Mark: "ok!" to 10D and 11D. Within a site, lineage and subclade, count occupied configurations distinguished by consequential discrete traits and developmental recipe. Represent continuous traits and condition statistically within each, retaining consequential associations. Keep material stocks explicit. A configuration needs neither a separate genealogy nor a representative body. Derive roles across configurations as opportunities arise.

  Links: area Processes and rules · draws on 207, 1163 · summary Count inherited configurations and represent continuous differences within them.

- **D12, independently viable growth (2026-12-20), refines bodies.1 and applies record.2; promoted to case 1389.** Mark: "Each viable, independently sustained part gets its own life. Preserve common descent and allow a collective self where the lineage actually supports one."

  Links: area Bodies and anatomy · draws on 1389 · summary Viable separated growth has distinct lives, common descent and only biologically supported collective agency.

## Ecosystem behavior

**Reading, not ruled.** One set of process definitions. Each active site reads its environment, accessible food, competing demand, routes and the joint distribution of living traits and conditions. Resolve eligible activity, debit finite shared stocks once, transfer actual gains and waste, change condition and survival, and carry births and emigrants into their appropriate population or transit. The changed stocks, descendants and arrivals become inputs to subsequent decisions. Preserve actual process ordering and binding commitments. This describes dependencies, not a new clock.

For each stock the closing amount equals opening plus actual inflows less actual outflows, including matter in transit, held by singled-out members or transferred to remains. For a population the count changes through births, deaths and transfers; identifying a member changes representation, never the total population. Unique promises, kinship and an outstanding journey can require individual outcomes without a permanently realized anatomy. A site's roster, its occupants and a chosen subject are separate queries over that same world.

**Reading, not ruled: roles are queries.** Site opportunities meet eligibility from trait combinations, condition and learned capabilities. Read eligible counts from the same source population. Weight activity by availability and behavior, capping simultaneous commitments at the eligible count and shared resource budget. A member eligible for multiple roles is not multiple members. Keep origin, subclade and condition through the allocation. For decision-sensitive roles use conditional samples from those eligible, run the chooser, and weight its outcomes by represented counts. Sampled actions replace, never add to, the rate for the same opportunity. Identify an actual participant only if the result distinguishes one. A sample estimating what others do is not an organism imitating a witnessed act.

**Reading, not ruled: one exchange.** Read site conditions and opening reserves, resolve competing demand against that stock, post gains, costs and waste to the appropriate condition classes and identified individuals, then let the resulting distribution affect the next opportunity. A full meal, two half meals and one failed attempt can leave different numbers above a survival threshold despite equal total withdrawals. A control with a member eligible for two exclusive actions must reject double assignment.

### Open: configuration boundaries, joint variation and roles

Questions 12–15 concern which inherited changes split a configuration, how to keep traits correlated with condition, how a process finds eligible participants, and when filling a role requires a particular member. These are distinct decisions. A difference in reserves can change who feeds without founding a new inherited form.

**Reading, not ruled.** Transfer offspring counts from actual birth outcomes into the appropriate descendant configurations. Retain variation conditional on the parents that reproduced. Recompute the population mix from those counts. A form that contributed zero offspring must not reappear among newborns just because it was common in the previous generation. New variation can independently produce that form. A child's opening stores come from actual transfers, not an inheritance of its parent's condition.

**Alternatives for 12–13 (not ruled).** Split on inherited differences
that change feasible outcomes, keep exact counts for rare viable combinations
and approximate continuous variation within them (recommended). Exact latent
combinations preserve more future options but can approach one state per
member. A bounded sample per form limits work but can erase an unobserved
minority. Test a rare immunity before and after a new toxin arrives, not only
the marginal resistance histogram. Keep established members exact either way.

**Alternatives for 14–15 (not ruled).** Allocate from current eligibility and
identify a member for a distinguishing consequence (recommended). Assigning
each job to a named member retains every interruption but costs one active
identity per assignment. Stable specialist pools preserve collective practice
but slow the shift between duties. Test five eligible members across two
overlapping tasks, a sudden injury and a time-limited commitment.

The answers must specify what is lost as well as what is retained. See [the sim plan](../mesocosm/design_docs/2026-10-28_sim_plan.md#s4-keeping-collection-and-memory) and [execution E4–E6](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e4-the-population-model). The representative-body assumption in E4 and mapping every rendered subject to detailed simulation in E5 are superseded as targets. The bounded comparison remains useful in E6.

## Work by target

The targets are not a build order. Proposed removals are **reading, not ruled**. Reuse existing owners rather than introducing a second simulator.

### Population, identification and collection

Owners: `shared/cosmograph/src/{population.rs,band.rs,simulation.rs,attention/,schedule/}`. Make the representation of ambient membership explicit. Distinguish a temporary spatial pose, an identity a later event can name and a subject that must make an individual decision. Determine which conditions have to remain correlated when grouped. Account for travel, kin, care, learned changes, births, remains, pending claims and active obligations.

**Done when:** changing view cannot duplicate a body, reroll established attributes or move material; a named relation survives a return visit; a forgotten subject releases all detail the selected policy allows. Compare actual evaluations as well as row counts. A control with equal marginal counts but different overlap of hunger and food tolerance must retain different feeding outcomes.

### Anatomy, material and ecology

Owners: `schema.rs`, `bodied.rs`, `mosaic/`, `systems/`, `pooling/`, `ecology/`, `spread/`. Separate which anatomy can be generated from a recipe from which paid changes, injuries, cell arrangements or donor properties have independent consequences. Honor the [biological continuity B6](2026-12-13_biological_continuity_plan.md) decisions on shortages, payment and finite internal transport. Keep distinct environmental nutrients separate from that question.

**Done when:** the chosen body model preserves inherited variation, injury effects, provenance, growth costs and competition. A carcass or material stock accounts for each unit exactly once. Changing a lineage recipe cannot silently rebuild a previously established body.

### Living terrain and separate lives

Retire two shortcuts: treating a patch as a colour or a free resource,
and treating every occupied cell as an individual with a decision loop.
A patch can be alive without thinking. A life can be a member of a collective
without being the whole collective. Separation is a biological event, not a
consequence of storage.

**Proposed records.** The names here describe fields, not new public types.

- A living extent associates a substrate (site, finer place or host), occupied
  runs or cover by vertical layer, lineage, form, stage, tissue and shares
  of actual stocks. Key shares back to the existing territory or surface
  accounts in `spread/`. A root, trunk, fruiting body and crown can occupy
  different places on one account. Occupied space never mints material.
- A supply connection carries the medium, direction, effective capacity,
  condition and time of exchange. Distinguish living attachment, shared
  access to soil and a host relationship. Adjacent crowns are not fused.
  The above-ground halves of a plant can be connected below ground.
- A life is an independently sustained unit with origin, inherited
  configuration, current obligations and condition. Its count is real
  even if it has no full personal record. Preserve a distinguishable
  individual's established history according to Record 2. Keep descent,
  resource access, ownership, coordination and the identity that chooses
  separately addressable. A coordinator cannot draw on isolated stores
  just because a signal reached both patches.
- A decision owner, where present, reads senses, learned state, goals and
  obligations. Distinguish one shared self from delegated action, a
  negotiated group and many similar individuals. Keep local responses
  working between decisions. Changing the player's focus between a colony
  and a member does not duplicate choices, upkeep or eligibility.

**Growth.** Intersect actual roots, uptake capacity and reachable stock.
Apportion incoming light among competing surfaces, including ground and
neighbouring crowns. Use the within-body sampler for its own contribution,
not as a substitute for the competition. Apply capture once and carry shade,
shelter, permeability, exposed fuel, soil change and physical clearance to
their readers. Propagate from living margins as far as traits, support and
cost allow. Integrate passive rates to the next environmental change or
threshold. A stable stand may have a due season but no per-leaf work.
Arrival of a spore, fire, harvest, host loss or new shade wakes only
affected exchanges. Do not fast-forward through an earlier intervention.

**Separation.** For a severed connection, determine remaining supply paths
through all layers and across borders. Check autonomous maintenance,
dormancy or viable propagation under that lineage's rules. A viable detached
life counts independently. Assign stores, viable reproductive tissue,
outstanding payments, wounds and any carried resources exactly once.
Retain descent links to the common origin. Treat a fragment that can neither
persist nor propagate as dead material or a detached resource. Distinguish
uncertainty about survival from a proven death. A physical graft may reopen
transport. It does not erase descent, commitments or establish a shared
mind by itself. An unresolved claim must not be copied into two rights.

**Done when** splitting one physical extent across many storage pages changes
neither totals nor identities. Cut the root connection instead: count viable
successors, isolate unreachable resources, preserve history and handle a
dormant survivor. Cover reunion, harvest, carried seed, host death, fire,
windfall, symbiosis, parasitism and a colony spanning the cut. Show an
overgrown area suppressing a neighbour, its removal changing access and
recruitment, and a viable root growing back. Alter only the displayed foliage
or evict everything and reopen. The same wood, shelter, light and feasible
actions must remain. [Isometer E](2026-12-20_isometer_landscape_plan.md#e-give-the-world-detail-without-creating-another-ecology)
owns the visible reading. [Mordial](2026-12-20_mordial_plan.md) counts the
resulting lives, not the pieces of terrain.

### Adaptation and deep time

Owners: `lineage/`, `directing/interim/deep/`, Mesocosm continuation and review. Distinguish actual descent and reproductive success, an unplayed lineage evaluating alternative futures and a player's forecast. Identify which processes can span time and which interruptions have to be resolved on their own dates. The regional outlook is a forecast, not a writable world.

**Done when:** unplayed populations can diverge, migrate, decline and go extinct under the selected rule. A chosen lineage action and an unchosen forecast have distinct effects. Spanning an interval cannot skip a due commitment, breeding exchange, resource exhaustion or required checkpoint.

### Space, movement and terrain

Owners: `spatial/`, `journey.rs`, `cells/`, `hunks/`, host drive. Separate reachability, travel time and capacity from exact stance, contacts and displayed gait. Bound geometry invalidation by the sites and borders that affect a query. Keep admission checks separate from cache reuse.

**Done when:** a blocked route or changed boundary affects passage, a distant unrelated edit does not force local geometry reconstruction, and a foreground obstruction cannot be bypassed by switching resolution. Terrain, resting objects, fluids and edits retain their actual consequences.

### Memory, direction, society and history

Owners: `knowing/`, `reach.rs`, `directing/`, `social/`, `projects/`, `institutions/` and `goals.rs`. Replace unbounded itinerary and command scans only when surviving facts answer each reader. Separate remembered places, short return paths, exposure, claims, physical notes, live requests, historical answers and current authority. Decide when a personal record can shrink to an event.

**Done when:** past exposure is not lost when news fades, observers with different evidence can disagree, expired requests cannot act as fresh commands, and permissions still respond to valid changes of authority. A reference cannot silently point to a newly generated stranger.

### Execution, saves, host and proof machinery

Owners: `execute.rs`, `stage/`, `journal.rs`, `history.rs`, `simulation/witness.rs`, `flows.rs`, host and module adapters. Remove unread success explanations, repeated result copies and unused helpers. Check remaining public consumers before retiring the disconnected diffusion and typed reconciliation machinery. Distinguish undo, old-save replay and actual proof obligations from optional diagnostics. Separate the qualification of a generated offer from ordinary play.

**Done when:** behavior-preserving removals leave accepted results, save replay, branch comparisons, undo, rejection and visibility unchanged. A rejected or stale candidate cannot alter the published world. Each retained diagnostic has a reader and runs only where needed.

## Findings

- **2026-12-20.** `schema/spread.rs::Identity` distinguishes territory from lineage surface, and `spread/stock.rs` reads site, host and place ledgers. `trophic/canopy_light.rs::capture` takes one entity. Neither the account key nor the within-body light query answers the separate-life or neighbouring-canopy questions.

- **2026-12-14.** At `31742cb0`, `population.rs::Cohort` requires a complete entity. `band.rs::fold_bands` can require complete equality. `Simulation::collect` merges compatible intervals rather than retiring a biography. These are separate from the population form already described in case 1163.
- **2026-12-14.** `attention/care.rs::attention_roots` includes posed members within frames. `directing/mod.rs::live_nudges` limits active directions, while `band.rs::band_identities` protects every historical nudge target. Neither implementation by itself answers how long the world owes a personal history.
- **2026-12-14.** The audit found fewer stored groups without fewer ecology evaluations in the paired scale workload. This is a reason to measure both, not a speed estimate for the proposed design.

## Progress

- **2026-12-14.** Round 1 recorded as D1–D4. Implementation has not begun.
- **2026-12-14.** D5–D7 record answers 6–8. Pending: question 5, allocation of activity.
- **2026-12-14.** D8–D9 settle activity and scarcity. Questions 10–11 remained open.
- **2026-12-14.** D10–D11 settle inheritance and population representation. Questions 12–15 remain open.

- **2026-12-20.** D12 distinguishes viable successors, shared descent and optional coordination. The linked plans specify consumers; the spatial exchanges remain to build.
