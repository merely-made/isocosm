# Simplifying Cosmograph

**Status · 2026-12-14:** plan. Activity allocation remains open. D1–D7 govern the changed targets. No implementation yet. Paths relative to the Isocosm repository.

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

## Ecosystem behavior

**Reading, not ruled.** One set of process definitions. Each active site reads its environment, accessible food, competing demand, routes and the joint distribution of living traits and conditions. Resolve eligible activity, debit finite shared stocks once, transfer actual gains and waste, change condition and survival, and carry births and emigrants into their appropriate population or transit. The changed stocks, descendants and arrivals become inputs to subsequent decisions. Preserve actual process ordering and binding commitments. This describes dependencies, not a new clock.

For each stock the closing amount equals opening plus actual inflows less actual outflows, including matter in transit, held by singled-out members or transferred to remains. For a population the count changes through births, deaths and transfers; identifying a member changes representation, never the total population. Unique promises, kinship and an outstanding journey can require individual outcomes without a permanently realized anatomy. A site's roster, its occupants and a chosen subject are separate queries over that same world.

**Question 5 remains open.** Mark: "is there anything in the box for a?" The current chooser picks a winner, not shares. Option A sums the weights of occupied classes for which an action wins. Group by the effective inherited policy, eligibility and decision inputs; reuse a result across subclades only where those inputs agree, and credit each source separately. No independent copy of the population distribution. With R occupied rows, K distinct decision keys and A eligible actions, grouping plus scoring costs roughly R + K × A, excluding target discovery. This saves nothing if keys are effectively individual. Splitting equally scored individuals by invented percentages would be a new behavior rule. Option B uses rates directly. Option C draws weighted samples within relevant strata and estimates shares from decisions. Samples do not become persistent lives.

 The answers must specify what is lost as well as what is retained. See [the sim plan](../mesocosm/design_docs/2026-10-28_sim_plan.md#s4-keeping-collection-and-memory) and [execution E4–E6](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e4-the-population-model). The representative-body assumption in E4 and mapping every rendered subject to detailed simulation in E5 are superseded as targets. The bounded comparison remains useful in E6.

## Work by target

The targets are not a build order. Proposed removals are **reading, not ruled**. Reuse existing owners rather than introducing a second simulator.

### Population, identification and collection

Owners: `shared/cosmograph/src/{population.rs,band.rs,simulation.rs,attention/,schedule/}`. Make the representation of ambient membership explicit. Distinguish a temporary spatial pose, an identity a later event can name and a subject that must make an individual decision. Determine which conditions have to remain correlated when grouped. Account for travel, kin, care, learned changes, births, remains, pending claims and active obligations.

**Done when:** changing view cannot duplicate a body, reroll established attributes or move material; a named relation survives a return visit; a forgotten subject releases all detail the selected policy allows. Compare actual evaluations as well as row counts. A control with equal marginal counts but different overlap of hunger and food tolerance must retain different feeding outcomes.

### Anatomy, material and ecology

Owners: `schema.rs`, `bodied.rs`, `mosaic/`, `systems/`, `pooling/`, `ecology/`, `spread/`. Separate which anatomy can be generated from a recipe from which paid changes, injuries, cell arrangements or donor properties have independent consequences. Decide whether connected-tissue shortages and competition for internal transport are wanted outcomes. Keep distinct environmental nutrients separate from that question.

**Done when:** the chosen body model preserves inherited variation, injury effects, provenance, growth costs and competition. A carcass or material stock accounts for each unit exactly once. Changing a lineage recipe cannot silently rebuild a previously established body.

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

- **2026-12-14.** At `31742cb0`, `population.rs::Cohort` requires a complete entity. `band.rs::fold_bands` can require complete equality. `Simulation::collect` merges compatible intervals rather than retiring a biography. These are separate from the population form already described in case 1163.
- **2026-12-14.** `attention/care.rs::attention_roots` includes posed members within frames. `directing/mod.rs::live_nudges` limits active directions, while `band.rs::band_identities` protects every historical nudge target. Neither implementation by itself answers how long the world owes a personal history.
- **2026-12-14.** The audit found fewer stored groups without fewer ecology evaluations in the paired scale workload. This is a reason to measure both, not a speed estimate for the proposed design.

## Progress

- **2026-12-14.** Round 1 recorded as D1–D4. Implementation has not begun.
- **2026-12-14.** D5–D7 record answers 6–8. Pending: question 5, allocation of activity.
