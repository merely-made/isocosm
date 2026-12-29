# Lineage rounds: the loop, kingdoms and their play

**Status · 2026-12-28:** in progress. [Mesocosm's game decisions](2026-12-16_mesocosm_game_plan.md#decisions)
replace worldwide succession for expeditions (LR1) and distinguish
biological bindings from equipment (LR7). The old heirs list alone
does not meet LR1. The original [brief](2026-11-09_lineage_rounds_brief.md)
and November decisions are historical where superseded. LR2, LR3 and LR9
now follow [what a lineage keeps](2026-12-16_mesocosm_game_plan.md#what-a-lineage-keeps)
and [population decisions D7, D10 and D13](../../design_docs/2026-12-14_cosmograph_simplification_plan.md#decisions).
The existing round, drift and draft are not evidence of these new semantics.

**For:** building what the brief ruled, in ten phases: the round's own rules,
the boundary's drift, the player's draft, the systems sheet, discovery and
regard, the growth grammar and kingdom weights, abilities and their routes,
microbe and world-class play, shared lineages, and scale crossings with the
candidate kingdoms. Code paths are under `shared/cosmograph/` unless a
product is named.

Not here: the interim and full played loop, directing and the epoch
boundary's certification (`mesocosm-overlay`, whose EB3, EB6 and EB7 this plan
extends and cites); the sim's ecology phases and tuning (`sim`); speed bars
and the coarse step (`sim-execution`); the tagmata recipe's footing, senses
and binding (`bodies`); sessions between players (`session-network`, root).

## Decisions

Mark's answers, keyed `lineage-rounds D1` onward in the order he gave them.

- **D1, the first slice (2026-11-09), applies Mesocosm 6:** "The loop: rounds,
  drift, draft, sheet (Recommended)". LR1 to LR4 are built first, solo, on
  today's bodies and the interim loop, so a round is played, lost, drifted,
  drafted against a sheet and played again before the growth grammar exists.
  Offered against the growth grammar first and a second kingdom first.

  Links: area Mesocosm · draws on 1200, 1215, mesocosm.6 · summary The first slice is the solo loop on today's bodies: rounds, drift, the draft and the sheet, before the growth grammar.

- **D2, drift and draft together (2026-11-09), applies Ecology 1:** "Picks
  compete in the copy (Recommended)". The player's drafted remaps are
  candidates beside the averaged template; the forward copy scores each, and
  the player chooses with those scores in view, so selection can still say a
  pick is bad. Offered against picks applied after the drift, unscored, and
  against choosing per round.

  Links: area Ecology · draws on 684, 1200, 1208, ecology.1 · summary The player's drafted remaps are scored by the forward copy beside the averaged template, and the player chooses with the scores in view.

- **D3, the sheet's tolerance axes (2026-11-09), applies Mesocosm 6:** "Add
  temperature now". LR4 grows a temperature field in the sim, beside the
  light, water, soil, air and weather the world already has, since it is the
  axis players expect most. Offered against today's fields first and against
  light, water and soil only.

  Links: area Mesocosm · draws on 1215, mesocosm.6 · plans sim · summary The sheet's tolerance axes are today's fields plus a temperature field the sim grows for it.

- **D4, the order of heirs (2026-11-09), refines Mesocosm 1:** "You choose
  from the list". Heirs are listed descendants first, nearer generations
  first, then lineage-mates by fewest route steps from where the critter
  died, closer relatives breaking ties; the player may take any of them, and
  the first is the default. Offered against that order with no choice, and
  against relatedness before distance.

  Links: area Mesocosm · draws on 1204, 1217, mesocosm.1 · summary Heirs are listed descendants first, then lineage-mates by route distance with relatedness breaking ties; the player may take any, the first by default.

- **D5, the body a round starts in (2026-11-09), applies Mesocosm 3:** "1 or
  2", of a member already there with a journey to the fringe, or a critter
  planted from the lineage's budget; a member there only was the third. Left
  to the plan: LR1 takes the first, since the sim has no lineage budget yet.
  In range the player takes a living member at the place; one step past it
  they take the nearest member, which sets out on a journey there, paying
  upkeep on the way. Planting follows with the shared budget (LR9, 1221).

  Links: area Mesocosm · draws on 1211, 1221, mesocosm.3 · summary A round starts in a living member at the place, or in the nearest member journeying to a place one step past the range; planting waits for the lineage budget.

- **D6, the fringe start (2026-11-09), refines Mesocosm 3:** "some stuff
  probably can't move and you gotta take it where it is. Otherwise, 1, but
  then maybe nudge several, like a cohort of related critters". Asked because
  the sim has no command that sends a critter anywhere, only the nudge. A
  fringe start is offered only where a member can walk to the site; a body
  that cannot move starts where it is. The start nudges toward the site,
  the critter's going its own choice, and nudges a cohort of related
  critters with it. Offered against a guaranteed journey by a new command,
  and against no fringe until planting.

  Links: area Mesocosm · draws on 1211, mesocosm.2, mesocosm.3 · summary A fringe start exists only where a member can walk there; it nudges the taken body and a cohort of its kin toward the site, their going their own choice.

- **D7, three ways a round runs past its span (2026-11-09), refines Record
  7:** "I'd say 1 is default for co-op, 2 is a continuous play mode (if you
  want to keep playing for multiple spans), and 3 is a capped mode." Waiting:
  no lineage adapts until the players call the round, the default in
  company. Continuous: unplayed lineages take a boundary turn every span and
  only the player's own edit waits for their call. Capped: the round ends at
  the span unless everyone agrees to extend it by another.

  Links: area Record and history · draws on 1199, record.7 · summary A round runs past its span in one of three modes: waiting for the call (the default in company), continuous with others adapting each span, or capped at the span unless extended.

- **D8, the first condition (2026-11-09), applies Mesocosm 3:** "Beat your
  own forward copy (Recommended)". The condition is to hold more matter than
  the played lineage peaks at in a forward copy left to itself over the
  span. It is verified because the copy reached that mark; the round ends the
  moment the lineage passes it. Offered against growing by a set share and
  spreading to a new site.

  Links: area Mesocosm · draws on 1199, 1212, mesocosm.3 · summary The first round-ending condition is holding more matter than the lineage's own unsteered forward copy peaks at over the span.

- **D9, the drift's weights (2026-11-09), applies Ecology 1:** "Everyone
  once, plus offspring (Recommended)". Each living member counts once, and
  once more per offspring born in the round, so a line with few births barely
  moves and a strong breeder pulls noticeably. Offered against breeders only,
  by offspring, and against a fixed step toward the breeders' average.

  Links: area Ecology · draws on 1208, ecology.1 · summary In the drift each living member weighs one plus its offspring born in the round.

- **D10, what a meal yields (2026-11-09), applies Ecology 1:** "Meals needed
  before it's offered (Recommended)". A kind joins a line's lexicon once the
  line has eaten it whole enough times: one meal from close kin of its own
  kingdom, more for distant or other-kingdom prey, fewer as the kind is
  familiar to its recipe. No draw decides it, so the game can show progress.
  Offered against a price on each pick and against odds at each meal.

  Links: area Ecology · draws on 1203, ecology.1 · summary A kind joins a line's lexicon after enough whole meals of it: one from close kin of its kingdom, more for distant or other-kingdom prey, fewer when familiar.

- **D11, the draft's budget (2026-11-09), applies Mesocosm 6:** "Mass now,
  upkeep later (Recommended)". A pick costs the adult mass it adds to a grown
  body, and the budget is a share of what the line's average member holds;
  it becomes upkeep when rates follow body size (LR4). Asked because upkeep
  is flat per lineage today. Offered against the forward copy as the only
  judge and against fixed points a round.

  Links: area Mesocosm · draws on 1200, mesocosm.6 · summary A draft pick costs the adult mass it adds to a grown body, against a budget that is a share of the average member's holdings, until upkeep follows body size.

- **D12, picks a round (2026-11-09), applies Mesocosm 6:** "One per round
  (Recommended)". The review commits one offer, each scored by the forward
  copy, as it does today. Offered against several within the budget and
  against one with passed offers banked.

  Links: area Mesocosm · draws on 1200, mesocosm.6 · summary The player takes one draft pick a round.

- **D13, what a tolerance does (2026-11-09), refines Mesocosm 6:** "Upkeep
  rises (Recommended)". The further a body is from its comfort band for a
  condition, the more it pays to live there, so a marginal site is survivable
  and dear. Asked because the sim has no tolerance: only a process's
  one-sided threshold. Offered against processes refusing outside the band,
  and against both.

  Links: area Ecology · draws on 1215, mesocosm.6 · summary Outside its comfort band for a condition a body's upkeep rises with the distance; nothing is refused.

- **D14, where a comfort band comes from (2026-11-09), refines Mesocosm 6:**
  "Build, shifted by traits". The body sets the band (a bigger body holds
  heat, store cells buffer drought, fixing cells set the light it needs) and
  a heritable offset per condition nudges it. Offered against the build
  alone and against heritable numbers alone.

  Links: area Bodies and anatomy · draws on 1215, bodies.3 · summary A lineage's comfort band for a condition is set by its body's build and nudged by a heritable offset.

- **D15, what drives temperature (2026-11-09), refines D3:** "Those, plus
  weather", those being latitude, height and season. Temperature is cooler
  at altitude and toward the poles, swings with the year, and is moved by
  weather, so there are cold snaps and heat waves. Offered against latitude,
  height and season alone, and against a fixed value per site.

  Links: area World generation · draws on 1215 · plans sim · summary Temperature follows latitude, height and season, and is moved by weather.

- **D16, fundaments before LR9 and LR10 (2026-11-10):**
  "1, 2, 3, 4, parallelize as needed", of hosts, a playable handle,
  body-size rates with propagules, and members' learning; and of LR9 and
  LR10: "Park them (Recommended)". Asked: "proceed, or should we build some
  of the fundaments we've noted here? lookin' at the stack...?" The four are
  built in that order, since the phases from LR5 on kept naming the same few
  things the sim lacks; shared lineages, crossings and the candidate kingdoms
  wait for them.

  Links: area Mesocosm · draws on 1220, 1221 · plans sim, mesocosm-overlay · summary Hosts, a playable handle, body-size rates with propagules, and members' learning are built before LR9 and LR10, which are parked.

- **D17, being eaten feeds regard (2026-11-12):** "Keep as built (Recommended)". Matter another lineage's bodies take from the played line's bodies raises that lineage's regard for the player, so a predator comes to regard its prey's player. Offered against willing gifts only and against eating lowering regard.

  Links: area Mesocosm · draws on 1214 · plans lineage-rounds · summary Matter taken from the played line's bodies counts as feeding and raises the eater lineage's regard for the player.

- **D18, holding is regard-gated (2026-11-12):** "Regard-gated (Recommended)". A participant may hold a surface or world-class lineage only once it regards them above a threshold. Holding as built is open and is to change. Offered against open holding and against a matter cost per lever.

  Links: area Mesocosm · draws on 1214, 1216 · plans lineage-rounds · summary A participant holds a surface or world-class lineage only once it regards them above a threshold.

- **D19, the world-class levers (2026-11-12):** "Would 3 use 2? If so, 2 is fine. Otherwise, wanna do conditions?", of waiting for conditions (3) against adding water and light offsets (2). Read: conditions (floods, droughts, blooms) will be cast through bounded offsets on water and light as they are through temperature, so the two offsets are added now and conditions compose them later.

  Links: area Mesocosm · draws on 1216 · plans lineage-rounds · summary A world-class holder gets bounded offsets on water and light beside temperature; conditions will be cast through them.

- **D20, micro lineages are surfaces (2026-11-12):** "Yes, micro lineages are surfaces (Recommended)". Every `kingdom:micro` lineage of a generated world can enter and live in other bodies; the seeded microbe is the fallback where a world has none.

  Links: area Mesocosm · draws on 1223, 1225 · plans lineage-rounds · summary A generated world's micro lineages are surfaces; the seeded microbe is only a fallback.

- **D21, a seed ages by its mass while dormant (2026-11-12):** "3, but it draws on mass, so light, cheap seeds (still should live a pretty long time!) last less time than more substantial seeds with more mass (which could, in theory, last thousands-millions of years undisturbed. Like, seed half life ranges from years to millions of years, properly preserved." Of dormant time ageing a seed slowly. A dormant seed ages at a fraction of the active rate set by its mass: a bank has a half-life, from years for light seeds to millions of years for heavy ones. Supersedes both the kept laid age and the flat worlds' renewal on waking.

  Links: area Ecology · draws on 1148 · plans lineage-rounds · summary A dormant seed ages slowly by its mass: a bank's half-life runs from years for light seeds to millions of years for heavy ones.

- **D22, a rule edit carries drift over (2026-11-12):** "Keep, but carry drift over (Recommended)". Tagmata stay the stored truth; a grammar rule edit regenerates them and re-applies drifted offsets where the parts still match. Offered against overwriting drift and against the grammar as the stored truth. Built as the design of 2026-11-11 (LR6, "Grammar and drift") has it: drift moves the grammar's own parameters, so a later edit keeps them and no offsets need matching to parts that `Branch` and `Differentiate` have cut and renumbered. The tagmata stay stored and are what every reader reads.

  Links: area Bodies and anatomy · draws on 1202, 1206 · plans lineage-rounds · summary Tagmata stay the truth; a grammar rule edit regenerates them and re-applies drift where parts still match.

- **D23, the persona does not wait (2026-11-12), applies 1227:** "What? Look in dramatis lol. That custodian exists, no? I think only the m4 and the intel imac aren't branched off O-PC's root". The choice to hold the persona back was wrong: dramatis has its custodian (`djinn-custodian`) and `personae`, which `isocosm-genet`, `isonetry` and `wing-integration` already take (corrected 2026-11-12: `cosmograph-host` does not). Regard and bonds key to the player's dramatis persona, minted if absent (1227); Mesocosm does not yet link it.

  Links: area Directing and play · draws on 1227, 1214 · plans lineage-rounds · summary The persona is built on dramatis now: regard and bonds key to the player's dramatis identity.

- **D24, upkeep earns nothing; being kept well earns trust (2026-11-12):** "Well like, the stuff you need to do to make the upkeep possible should still earn ya stuff, right? But being well fed and cared for over time should breed trust. So i favor 1 on the credit and 3 on the interest." Asked first: "When we say upkeep, do you mean, like, the basic needs life requires?" (yes). Paying upkeep earns no credit and is hidden; the chosen acts that make it possible earn as they do; a body whose needs stay met over time gains trust (bond and regard).

  Links: area Mesocosm · draws on 1214 · plans lineage-rounds · summary Upkeep itself earns nothing; chosen acts earn as before, and needs kept met over time build trust.

- **D25, a creature weighs eating against moving (2026-11-12):** "Let the creature weigh it". No fixed order of meal and move at one decision: the choice scores eating here against moving, with hunger and food in view. Replaces the decomposers' meal-first priority once built. Offered against meals before moves for every body and against leaving grazers.

  Links: area Directing and play · draws on 454 · plans lineage-rounds · summary At a decision a creature scores eating where it stands against moving; no fixed meal-first order.

- **D26, the climate is tuned to a survival target (2026-11-12):** "Tune to a survival target (Recommended)". The strain scale is searched so about nine seeds in ten found and keep the played line 600 ticks with the crowding brake on.

  Links: area Mesocosm · draws on lineage-rounds D13 · plans lineage-rounds · summary The climate's strain is tuned so about nine seeds in ten found and keep the played line 600 ticks.

- **D27, consumers' limits are the default, for all consumers (2026-11-12):** "On by default, all consumers (Recommended)". Fullness and the breeding ceiling become Mesocosm defaults like the crowding brake, decomposers included.

  Links: area Mesocosm · draws on lineage-rounds D16 · plans lineage-rounds · summary Fullness and the breeding ceiling are on by default for every consumer, decomposers included.

- **D28, regard halves at a fork (2026-11-12):** "Half per fork (Recommended)". As built. Answers the Questions' regard item.

  Links: area Mesocosm · draws on 1214 · plans lineage-rounds · summary A forked lineage starts with half its parent's regard for each player.

- **D29, eight operators before crossings (2026-11-12):** "Build to eight first". The brief's set is built out before crossings: fuse, switch and accrete join repeat, branch, differentiate, symmetry and allocate, and symmetry gains radial and none. How a crossing unlocks another kingdom's operators stays open.

  Links: area Bodies and anatomy · draws on 1202, 1206 · plans lineage-rounds · summary The grammar is built to the brief's eight operators (adding fuse, switch, accrete) before crossings.

- **D30, a microbe's switches cost while on (2026-11-12):** "3, plasmids reset after a set number of generations per switch". The five ruled behaviours (decompose, infect, aid, join, disperse; 1225) are the switches; a switch costs upkeep only while it is on; a plasmid resets after a set number of generations, counted per switch. The numbers are owed.

  Links: area Mesocosm · draws on 1223, 1224, 1225 · plans lineage-rounds · summary Five switches, each costing upkeep only while on; a plasmid resets after a set number of generations per switch.

- **D31, duration and event conditions next (2026-11-12):** "Duration and event next (Recommended)". A duration condition and an event condition (an extinction, a first crossing, a climate shift) follow the threshold; the generator draws at most two a round, one always a duration, so every round ends.

  Links: area Mesocosm · draws on 1215 · plans lineage-rounds · summary Duration and event conditions follow the threshold; at most two a round, one always a duration.

- **D32, growth cell by cell and breeding as the body's act, after the eight operators (2026-11-12):** "We could definitely do growth on a granular basis. And breeding can also be something the body does." and "Yes, both, after the eight operators". A body builds over time, each cell paid for as it is laid down, where today the grammar unfolds whole; bearing young becomes something a body does with a part that builds, where today it is a rule the sim provides. Both wait for D29, so the grammar is complete first. Raised by comparison with ALIEN (chrxh/alien), whose bodies are built this way.

  Links: area Mesocosm · draws on 1215 · plans lineage-rounds · summary Bodies grow cell by cell at a cost and breeding is an act of the body, both after the eight operators.

- **D33, rot is the baseline and decomposers do it faster; decomposers are prey (2026-11-12), applies 718:** "on by default and make decomposers faster, not rot slower. rot's the baseline, decomposers basically do that process more efficiently to obtain the nutrients that would otherwise go to the soil. but decomposers are thus, like scavengers, great prey; some may evolve defensive strategies, but their way of life means they're gonna be full of nutrients from the dead, making it available to other forms of life. it's like rats and cats, no?" Rot is on in Mesocosm's worlds. A decomposer takes the dead faster than rot does, so it wins the matter that would otherwise reach the soil. Something eats decomposers, which carries the matter of the dead back to the living. Today no role eats a decomposer (`ecology/web.rs`: a predator eats grazers and omnivores, an omnivore eats producers and grazers), so that part is to build. Rot itself was ruled on 2026-10-08 (case 718, Ecology 4: "a dead body rots back to its site"; carrion later) and its effect built then; the generated ecology never declared a process that used it, which is what `ecology/rot.rs` adds.

  Links: area Mesocosm · draws on 718, 1215 · plans lineage-rounds · summary Rot is on by default, decomposers outpace it, and decomposers are prey that return the dead's matter to the living.

- **D34, the round's checkpoint links to separate screens; the editor is one of them (2026-11-12):** asked how a creature editor sits beside the recorded rule that the checkpoint panel is "four facts, two answers" and never an editor, Mark: "four facts and two answers? that sounds like some prescriptive nonsense. what is that for? i imagine an editor would be a separate screen linked from the checkpoint screen (idk, with options like roster (adaptation order and world time to next creature's adaptation, most biomass -> least?), history/stats, lineage resources/traits, and editor (spend resources/acquisitions, adjust genotype, generate new creature template that adaptation/individuation happens from (and the extent of the aggregate adaptations, like subclades/ecological branches paid down to help the lineage survive across multiple environments)), and i guess a play/birth screen where you can spend resources to make a new individual or pick an existing, generated one; all of those aren't supposed to, like, be partitions of the checkpoint screen, but just screens linked to from it along with, like, a round overview or whatever), but i don't agree with why as written in the suggestions." So the checkpoint is a hub with a round overview, and it links to a roster (lineages in adaptation order, most biomass first, with the world time to each one's next adaptation), history and statistics, the lineage's resources and traits, the editor (spend resources and acquisitions, adjust the genotype, generate the template that adaptation and individuation start from, and pay for sub-lines suited to several environments), and a play or birth screen (spend resources on a new individual or pick a generated one). The "four facts, two answers" wording is the implementer's, from the archived playable ecology plan's PE1 (2026-08-31), where it covered the prompt at a birth or death of the critter in hand ("siblings persist without becoming menu inventory"); Mark does not accept its reasoning as a rule on the review. He added afterwards: "world probably will need an entry or two. settings? idk." So the hub also links to one or two world screens (not yet specified) and perhaps settings. The earlier suggestion in his words, same day: "picking traits, adjusting a body map, generating a template, seeing variations/mutations in accordance with regional ecological pressures (e.g. desert/arctic/jungle/temperate adaptations arising through a branching lineage adopting traits that let them compete in the local ecologies)".

  Links: area Mesocosm · draws on 1200, 1202, 1215 · plans lineage-rounds · summary The round's checkpoint is a hub linking to separate screens: overview, roster, history, lineage resources, the editor, and play or birth.

- **D35, in Mesocosm you direct, and you drive the sapient (2026-11-12), applies 59, 60, 175, 671:** "You direct; you drive the sapient". Mesocosm's project description still says "You are this body ... experienced directly"; that file is Mark's to change and is not edited here.

  Links: area Directing and play · draws on 59, 60, 175, 671 · plans lineage-rounds · summary In Mesocosm the player directs critters and drives only a sapient one; the project description's first-person line is out of date.

- **D36, decomposer flesh is toxic to ordinary mouths; a specialist can eat it (2026-11-13), refines D33:** "idk, their flesh might be toxic or something, thus allowing a specific ecological role for processing their toxic matter"; asked whether that is the ruling, "sure. probably we need to consider some categorical rules along those lines". The sim already has the category: an intake port admits living matter by kind (producer, consumer, decomposer, by kingdom) and the dead separately (`process::IntakePort`, `mosaic/ports/admission.rs`), and no founded mouth carries the decomposer kind (bulk mouth: producer; jaw: consumer; root: the dead). Owed: a part whose port admits living decomposer matter, a line that bears it in the played world, and the wider categorical rules, which are not yet ruled.

  Links: area Ecology · draws on 718, 832 · plans lineage-rounds · summary Living decomposer matter is refused by ordinary mouths and admitted only by a specialist intake port; the wider categorical food rules are open.

- **D37, food categories harm rather than refuse; dead flesh degrades into toxin; the game is the catalog of parts (2026-11-13), refines D36:** three answers. On an ordinary mouth meeting toxic decomposer flesh: "Eaten, and it harms". On dead flesh as its own category: "plenty of scavengers and predators like cats eat newly dead to slightly old dead flesh. i would guess the quality of the dead flesh would degrade with time into toxins?"; tough plant matter is a category too. On who the specialist is, the part is available to lines through editing and drift, and no line is founded to exhibit it: "i feel like we're lacking a real catalog of parts ... i don't think founding one line to exhibit this capability is correct. indeed, creating one type of each of these is a bit like putting a cat, a pine tree, syphilis, and pink oyster mushrooms on a hillside and calling that a game. the game part is the variety of the catalog of parts. let's try trait x kingdom x effect and generate a catalog of at least the data part of the diversity necessary for an ecology. nothing prevents that. nothing prevents making catalogs of effects, traits, generating body plans from our growth grammar, changing scale, and using what we edit/template out as a model to statistically vary a lineage's population by." Owed: a harm rule for a bite of a category the mouth does not tolerate; a corpse's flesh ageing from fresh to toxic; tough plant matter and the mouth for it; the catalog (trait by kingdom by effect, as data), body plans generated from the growth grammar across scales, and an edited template as the model a lineage's population varies around.

  Links: area Ecology · draws on 718, 832 · plans lineage-rounds · summary A mouth that eats a category it does not tolerate is harmed, dead flesh ages into toxin, tough plant matter needs its own mouth, and variety comes from a generated catalog of parts (trait by kingdom by effect), not from founding one line per role.

- **D38, the catalog stop rule is lifted: catalogs of traits, of effects and of the parts that result (2026-11-13), refines D37:** told that the process code's header forbids "a broad process catalog before one path is played" as "the Spore failure at a smaller scale", and that the August traits memo keeps verbs few and generates only nouns: "i think we can do a catalog of traits, a catalog of effects, a catalog of resultant parts w/rt kingdoms, traits, and effects, and i wouldn't mind it. so what's the problem? call it a prototype, i don't care. talk about a counterproductive rule; explain how an ecology is intended to function with a deliberately restricted set of things you can do. talk about a circular economy. we're not doing what spore did. we have ecological models to implement requiring diversity of entities. did spore even prioritize a functioning ecology at any of its stages?" The stop rule no longer binds: new processes (verbs) may be added for the catalog, and the ecology is their consumer. What stays from the memo is its check that variety is real (§2: a property with fewer than three readers, or two entries with one fingerprint, is one thing with two names), as a measurement and not a limit on count.

  Links: area Ecology · draws on 718, 832 · plans lineage-rounds · summary Three catalogs are wanted (traits, effects, and the parts that result by kingdom); the rule against a process catalog ahead of a played path is lifted, and the memo's distinctness check stays as a measurement.

- **D39, the ecological models the catalogs serve (2026-11-13), refines D38:** on "circular economy": "i meant that derisively, to refer to the current situation, not as a goal ... a circular economy is a consumer eating a producer who eats the soil from dead consumers". Asked "what ecological models would you suggest", and of the list offered: "sure, go for it". The target is five: competition for limiting resources; defence and counter-defence; predator and prey with refuges; the detritus web; mutualism. Then parasites and disease (after D20), keystone predation (expected to emerge), and succession with disturbance. Later, once regions differ: niche partitioning along gradients, and bodies that change their site for all. The list is mine, accepted by Mark; the catalogs' rows are owed against it.

  Links: area Ecology · draws on 718, 832 · plans lineage-rounds · summary The catalogs target five ecological models (resource competition, defence and counter-defence, predation with refuges, the detritus web, mutualism), then parasites, keystone predation and succession; a closed loop is not the goal.

- **D40, young grow the line's recipe in new generated worlds (2026-11-13):** asked, after the repertoire build found that an A1 birth copies its parent's body (the generic birth in `stage/staged/births.rs`; 821 has the copy keep the parent's journey), so no revision taken at a boundary had ever reached a line's young: "Young grow the recipe (Recommended)". In every new generated world, young grow from the line's current recipe, so revisions and drift pass down; an existing save keeps copying. Offered against keeping it only under the repertoire rule and against keeping the copy everywhere.

  Links: area Processes and rules · draws on 447, 518, 821 · plans lineage-rounds · summary In new generated worlds a newborn grows from its line's current recipe, so revisions pass down; existing saves keep copying the parent.

- **D41, symmetry is a grammar rule and the body's geometry is reopened (2026-11-15):** asked what radial and none should be, given boxes on a lattice with six facings: "I suppose 1… but wait, wait wait wait is that what bodies should be or is that just what bodies ended up as? cause if there's a wiser way to do this, you know, a more visually interesting way to do this, a more efficient way to do this, then I'm certainly willing to check them out. You know alternate conceptions of what a body could be that would make more sense, taking a holistic perspective of the wing and stack and the options for developing both to replace existing less efficient/cool attempts? again, we're dealing with a prototype." Then, on sequencing: "Build all four now; body shape gets its own brief (Recommended)". Symmetry leaves the placement policy's switch and becomes a rule: bilateral mirrors left and right as now, radial repeats a run round the vertical and stores an arm count, none places each thing once; a run may be radial on a bilateral body. Today's lattice shows what it can of the count (four). What a body is geometrically is a separate research brief, owed.

  Links: area Bodies and anatomy · draws on 1202, 1206 · plans lineage-rounds · summary Symmetry is a grammar rule (bilateral, radial with an arm count, none); the body's geometry gets its own brief.

- **D42, accrete lays down dead matter in three places (2026-11-15):** "In the sense of this rhythm game, i would think of it as creating a substance that you can then place on the board (e.g. slime, a wall, spikes). 1", then "Build it now (Recommended)". Accreted cells hold matter, do nothing and pay no upkeep; they can be eaten or rot. The rule says where: the oldest segments of a run harden (wood, coral, a stalk), each segment bears a covering (shell, bark, plate), or the matter is deposited at the body's place and held by the place (slime, a wall, a nest, a reef).

  Links: area Bodies and anatomy · draws on 1202, 1206 · plans lineage-rounds · summary Accrete lays down dead, upkeep-free matter by hardening old segments, covering segments, or depositing at the body's place.

- **D43, switch holds conditional rules and lost parts are resorbed (2026-11-15):** "Conditional rules; lost parts are resorbed (Recommended)". A switch holds rules that apply only while its condition holds, read from the body (age, full reserves) or its place (season, crowding). When it flips, the body grows toward the new unfolding, and parts the new stage lacks are taken back into reserve, matter conserved. Not the microbe's gene switches (D30), which share only the word.

  Links: area Bodies and anatomy · draws on 1202, 1206 · plans lineage-rounds · summary A grammar switch applies rules while a body or place condition holds; on a flip the body regrows and resorbs what the new stage lacks.

- **D44, fuse has two forms (2026-11-15):** "Both, as two forms of one rule (Recommended)". Self: two of the body's runs that meet are joined, and joined parts share their stores (a mycelium, a net of veins). Partner: a place on the body where an incorporated part stays its own kind and keeps working (lichen, the kept chloroplast), inherited by descendants.

  Links: area Bodies and anatomy · draws on 1202, 1206 · plans lineage-rounds · summary Fuse joins a body's own runs into a store-sharing network, or keeps an incorporated partner's part working as its own kind.

- **D45, radial has two forms (2026-11-15), refines D41:** "Keep it, and add whole-run copies (Recommended)". What a run bears is repeated round it, as built; a second form copies a whole run round the vertical (arms round a centre, petals). The lane found that on a horizontal run only 2 of the 4 directions are free.

  Links: area Bodies and anatomy · draws on lineage-rounds D41 · plans lineage-rounds · summary Radial repeats what a run bears round it, and a second form copies a whole run round the vertical.

- **D46, a part with no cells is dead matter (2026-11-15), refines D42:** "If parts per 1 can still be made of materials, sure. If we need to express materials in terms of cells, 2". They can: a part's matter is its own ledger keyed by material (`schema.rs`, `Part.matter`), apart from its cells, which only say what it does. So a part whose kind gives no cell a function is left out of upkeep and of the living-size reading, with no flag. No pinned value may move for it.

  Links: area Bodies and anatomy · draws on lineage-rounds D42 · plans lineage-rounds · summary A part with no functional cells is dead matter: it holds materials in its ledger and is left out of upkeep and living size.

- **D47, a deposit is its own account at the place, paid from reserve (2026-11-15), refines D42:** "Its own account at the place, paid from reserve (Recommended)". Each kind of deposit is an account the place holds, so slime and a wall are different things; the body pays from its reserve at a rate the rule names. The rate is a rule parameter, not yet a ruled number.

  Links: area Bodies and anatomy · draws on lineage-rounds D42 · plans lineage-rounds · summary A deposit is a per-kind account held by the place, paid from the body's reserve at the rule's rate.

- **D48, accreted matter rots with its owner; deposits rot on their own (2026-11-15), refines D42:** "Rots only when the body dies; deposits rot on their own (Recommended)". A shell or hardened stalk lasts as long as its body and rots with the corpse; a deposit decays at its place at a rate set per kind. The rates are owed.

  Links: area Bodies and anatomy · draws on 718, lineage-rounds D42 · plans lineage-rounds · summary Accreted body matter rots only with the corpse; deposits decay at their place at a per-kind rate.

- **D49, switches are read at growth steps and season is a phase of the year (2026-11-15), refines D43:** "At growth steps; season as a phase of the year (Recommended)". A body re-reads its conditions when it would next grow. Season is a fraction of the world's year, read from the wave climate uses.

  Links: area Bodies and anatomy · draws on lineage-rounds D43 · plans lineage-rounds · summary A body re-reads its switches at growth steps; a season condition is a phase range of the world's year.

- **D50, self-fusion is named in the grammar and pools one reserve (2026-11-15), refines D44:** "Two parts joined with a symmetry? 1". Option 1 was: the rule names the runs it joins, with no geometry search, and joined parts draw on and fill a single shared reserve. His question is read (the implementer's reading, to confirm) as: a fuse may also name one run and join its symmetric copies, the mirrored pair or the radial arms.

  Links: area Bodies and anatomy · draws on lineage-rounds D44, lineage-rounds D45 · plans lineage-rounds · summary Self-fusion joins runs the grammar names, or a run's symmetric copies, into one pooled reserve.

- **D51, a partner is taken by incorporation into a fuse slot (2026-11-15), refines D44:** "By incorporation into a fuse slot (Recommended)". The grammar reserves a slot on a run; a whole part taken in while the slot is free lands there keeping all its functions and its own kind, and the lineage's recipe records it, so young grow it.

  Links: area Bodies and anatomy · draws on lineage-rounds D44 · plans lineage-rounds · summary A fuse slot on a run takes an incorporated whole part that keeps its functions and kind; the recipe records it for descendants.

- **D52, reserve becomes local and pools share it (2026-11-16), refines D50:** "Reserve becomes local; pools share (Recommended)". A part can spend only reserve it holds or that its pool holds, so unjoined parts can starve while others are full and fusing is what makes a network worth growing. As built a body pays from its whole reserve and a pool only levels where reserve sits. This changes how every body pays; the pinned values it moves are re-recorded under this decision when it is built. Owed.

  Links: area Bodies and anatomy · draws on lineage-rounds D50 · plans lineage-rounds · summary A part spends only its own or its pool's reserve; fusing is what shares it. Not yet built.

- **D53, a fuse joins named runs or a run's symmetric copies (2026-11-16), applies D50:** asked whether "Two parts joined with a symmetry?" meant that a fuse may name one run and join its mirrored pair or radial arms as well as naming two runs: "Yes, both ways (Recommended)". As built.

  Links: area Bodies and anatomy · draws on lineage-rounds D50 · plans lineage-rounds · summary Confirmed: a fuse names runs explicitly, or one run and its symmetric copies.

- **D54, the partner slot names where it sits (2026-11-16), refines D51:** "The rule says where (Recommended)". The slot carries its own facing, above by default, and a collision is refused when the grammar is checked. As built it is always above the run's first segment. Owed.

  Links: area Bodies and anatomy · draws on lineage-rounds D51 · plans lineage-rounds · summary A partner slot names its facing, above by default; a colliding slot is refused at validation. Not yet built.

- **D55, a newborn is born with every switch off (2026-11-16), refines D49:** "Born with every switch off (Recommended)". A newborn starts in the base form and reaches stages by its own conditions. As built it copies its parent's active stage. Owed.

  Links: area Bodies and anatomy · draws on lineage-rounds D49 · plans lineage-rounds · summary A newborn starts with no switch on and reaches stages by its own conditions. Not yet built.

- **D56, deposits are installed from the grammar and their rates are per kind in the catalog (2026-11-16), refines D47 and D48:** "Installed from the grammar; rates per kind in the catalog (Recommended)". Founding reads each lineage's grammar and installs its deposits; each kind of deposit is a catalog entry carrying its lay rate and decay, authored data. As built the rule carries the numbers and nothing installs it at founding. Owed; the numbers are not ruled.

  Links: area Bodies and anatomy · draws on lineage-rounds D47, lineage-rounds D48, lineage-rounds D38 · plans lineage-rounds · summary Founding installs a lineage's deposits from its grammar; each deposit kind's lay rate and decay are catalog data. Not yet built.

- **D57, drift acts on the rules' own numbers (2026-11-16), refines D22:** "Drift the rules' own numbers (Recommended)". Drift changes each rule's parameters directly within bounds (a repeat's length, a branch's spacing, an arm count) and the body is re-unfolded; nothing is mapped back from measured bodies. As built a grammar holding any rule but repeat is never drifted or revised. A lane of its own. Owed.

  Links: area Bodies and anatomy · draws on lineage-rounds D22 · plans lineage-rounds · summary Drift edits grammar rule parameters within bounds and re-unfolds; mixed grammars drift. Not yet built.

- **D58, the first part in order takes a partner slot (2026-11-16), refines D51:** "First in order takes it (Recommended)". The slot is claimed when the first part lands, in the simulator's fixed order; a second in the same tick is an ordinary incorporation. Owed.

  Links: area Bodies and anatomy · draws on lineage-rounds D51 · plans lineage-rounds · summary A partner slot is claimed by the first part to land in the tick's fixed order. Not yet built.

- **D59, each resorbed part is logged (2026-11-16), refines D43:** "Log each part taken back (Recommended)". The history records every part a body takes back at a switch and where its matter went. As built only the spill is logged. Owed.

  Links: area Bodies and anatomy · draws on lineage-rounds D43 · plans lineage-rounds · summary A switch's resorption records each part taken back and where its matter went. Not yet built.

Cases 1338–1339 refine D34 and D52. Ecological branch follows descent even
when the region changes. Local reserves reach attached tissue through
limited routes; a fused pool is shared directly. A body without storage
keeps paying from tissue, even where neighbours have stores (1342).
Cases 1353–1357 add a natural route to branching alongside D34's paid
specialization. Branches drift the parameters of D57 independently and
keep their own behavioral and cultural baselines. Construction and repair
share transport with upkeep and may draw tissue only at the work site.
The [biological continuity plan](../../design_docs/2026-12-13_biological_continuity_plan.md#b5-a-shared-recipe-with-independent-branches)
owns the contracts and checks. Cases 1358–1365 specify isolation by
breeding, scoped reviews inside a lineage turn, ordered transport and the
life of a partially paid job. See the [implementation briefs](../../design_docs/2026-12-13_biological_continuity_plan.md#implementation-plan-and-agent-briefs).
B5–B6 implementation status lives there. D57 uses the inherited variation
chance to move a newborn one step from its parent's rule value, only
where a field has authored bounds (1384). LR9's persistent credit balance
is distinct from the per-offer price and budget in D11.

## Constraints

- Verified by draws, on seeds nobody chose (ruling 15); every phase replays a
  seeded run to the same hash.
- New rules are optional (Schema 10): a world without a phase's rule hashes
  as it did before the phase, each phase's negative control.
- No stage grows its own engine (founding record §2). Rounds, drift and
  regard live in the sim; Mesocosm lowers envelopes and shows readings.
- A reading is a pure function of state and log, the same from a replayed
  run as from the live one.
- The slice's acceptance is the standing caveat: the game must make somebody
  want another run. LR4h puts it to Mark, headed.

## Phases

### LR1. Rounds: start, succession, end
A round can contain more than one expedition. Guide the lineage and
choose a place where it lives. The older one-step fringe (1211) is a
journey paid from the occupied range, not free placement. Choose existing
residents or grow supported new members at round start, debiting the
lineage reserve once from actual stocks there (1478). Distant supplies
must arrive first. LR9's edit credits cannot supply tissue. Growth
uses one local pool in accepted order (1483), not a pool for each seat.
A death removes one expedition member. D4's heir
order can help find surviving kin; a living relative outside this
expedition cannot extend it. After the last expedition death keep
watching and directing; another run in this epoch recruits residents.
A round ends when the players call it after a span of world time
agreed beforehand, or when a condition is met (1199); a player
whose line has no living member waits, and may offer to forfeit or end it
(1217). The edit lands on what survives (1213). The first cut offers one
condition: to hold more matter than the lineage's own forward copy, left to
itself, peaks at over the span (D8; 1212, EB3's stop rule). A round runs past
its span in one of three modes: waiting for the call, continuous, or capped
(D7). Solo, the agreement is the player's own call.
It is built in four steps:
- **LR1.1, expedition membership.** Keep one roster across deployment,
  travel, separation and reunion. Filter the candidates in both the
  interim loop and saved checkpoint by this expedition. End a run once
  after all its deaths at a tick. Offer new recruitment separately.
- **LR1.2, the start.** Validate the lineage, occupancy, available
  members and local support. A recruitment transfers existing members
  once. A round-start spawn funds their growth once. Refuse a stale or
  unaffordable application without changing either account. Recheck
  the entire requested roster against the remaining stocks. A smaller
  roster needs a revised request, never an automatic substitution.
- **LR1.3, the round's end.** The call after an agreed span, the first
  condition, waiting out with a forfeit, and D7's three modes. Today the
  boundary fires on the epoch's tick count and nothing else ends one, which is
  the capped mode without its extension. The sim's loop carries the epoch's
  ending first; Mesocosm's saved loop follows, with a save and replay path.
- **LR1.4, the edit on survivors.** Controls only: a revision already changes
  the lineage's recipe, not its members, and is refused when no body of the
  line is left.
- Done when, headless, by draws: refuse free placement outside the range;
  keep a detached scout in the expedition after the deployment dies;
  close it on the scout's death even with distant relatives; resume
  management and recruit a new roster without a spawn or a free review.
  Compare replay across a split, the last death and a duplicate request.
  A round ends at the call after the span or at a met condition. With
  none of the line left, wait and test forfeiture. After a local loss
  apply a supported edit to surviving kin or a dormant propagule. Reject
  an edit with nothing to carry it.
- Needs: `mesocosm-overlay` M4i.1; `sim` S10.2 propagules (1197) for the
  dormant control; the known-lineage reading comes with LR5, so until then
  every lineage is known.
- Rulings: 1199, 1204, 1211, 1212, 1213, 1217, D4 to D8 as refined by 1469–1470 and 1473–1475; Mesocosm 1–3

### LR2. Inheritance by actual reproduction

Replace the success-weighted template average as the mechanism of descent.
D9 and case 1208 describe the older reducer, not a second step after birth.
Respect the legacy save reader. At each birth the actual parentage and
applicable template supply inherited form and traits, with variation.
Preserve the combinations that reproduced and account for survival, movement
and mortality separately. A template describes development, not the mean
of the current inhabitants. Keep actual inherited frequencies distinct
from the template the player can edit. At review read what happened. Do
not recompute the generation from whichever parents remain alive.

For a cross between two subclades in one lineage, apply
[Mesocosm D7](2026-12-16_mesocosm_game_plan.md#what-a-lineage-keeps).
Resolve the shared template independently of the two parents' genetic
contributions. An edit to either parent's specialization after the birth
must not redirect the child's development or its priorities.

**Done when** a parent that died after breeding still contributed; one
that helped without breeding leaves a different record; two specialists
on opposite shores need never produce an imaginary average form. Keep
the actual contribution of a played parent, with neither a player bonus
nor another draw for having been watched. Check a mixed population after
a natural split, a paid split, exchange and reload. Measure boundary work
by active groups, exceptions and affected subclades.

### LR3. The player's draft

At review present the outcomes of LR2 separately from options earned
through playing the round (1399). For each offer show the deed or
acquisition, the reachable scope, requirements, preview and cost. Keep
the option to stay. Meals remain one route. Kingdom, kinship, familiarity
and enough whole meals still govern their yield (1203, D10). A tactic
may earn a relevant choice without being a meal. It cannot fabricate a
missing organ. Keep budget rules, creative mode and the ordinary pick
limit within the shared and local review process (1359, 1372, 1382).
A forecast or delegated comparison cannot rewrite the played history.

**Done when** a round with no new food can still offer an adaptation
earned by conduct. Withhold the deed while preserving the diet and show
why that option is absent. Reverse the control for food-specific choices.
Check an unplayed line receiving no player draft, a forbidden acquisition,
an over-budget pick with a named shortfall, creative-only options, and
an unchosen offer leaving every inherited count unchanged. Resolve shared
choices, preview local differences, commit atomically and reopen.

**Learned responses (1487).** Editing the trigger for a response held by
members is distinct from offering a heritable version to their lineage.
Show the source deed, affected template, proposed trigger and what can
develop under it. Check a refused, declined and accepted offer. Only
acceptance changes the template. Existing members who lack the response
do not acquire it from a review. Keep separate evidence for transmission.

### LR4. The systems sheet, with previews

Built in two steps. **LR4.1, the sheet:** what a grown body of the recipe is
and can do, read without running the sim, on the review and each offer.
**LR4.2, tolerances:** temperature (D15), the comfort band (D14) and the
upkeep that rises outside it (D13), which is the temperature field's
consumer.
A lineage's sheet is read off a grown body, never summed from the recipe
(1215): needs (upkeep by body size, particular matter), abilities (speed,
reach, force, senses, fecundity, dispersal) and tolerance curves. The
tolerance axes are the fields the world has (light, water, soil, air and
weather) and a temperature field this phase grows (D3). A field names its
consumer, dimension, cadence, sources and sinks, conservation rule and scale
reduction before it is admitted (this index's working principles). At the review each offer shows a diff, upkeep and mass as caps, and
each ingredient previews its contribution by growing the candidate body, not
by a forward copy.

**Response capacity (1484–1485, design).** Show the limits for
**remembered** and **ready** beside the upkeep difference, drawn from
[the developed body](2026-10-28_bodies_plan.md#response-capacity).
On an individual, show use against each limit. A migrant might remember
six and have three ready. A specialist might support three of each.
The template preview gives limits, not six invented memories. Check
that recalling a dormant response changes readiness, not the preview's
mass or cost, and that a locked dormant response still occupies memory.

Show whether practice can induce growth in this lineage, its present
limit, and what else needs the same material. Trace a selected response
to working support. Distinguish dormant, cut off, and lost even when
all three leave the same empty place in the ready list. A new personal
unit changes the individual display, not the inherited design.
- Done when: a sheet reads the same from a replayed run; it changes when the
  body's revision does and not otherwise (405); over draws, a preview's
  upkeep and mass equal the grown body's after commit; an offer past a cap
  shows which cap; a temperature field is admitted with its six facts named,
  a world without it hashes as before, and a body's performance follows its
  temperature curve in a planted warm and cold site; Mesocosm's host shows
  sheet and diff at the review.
- Needs: LR3; `sim` rates from body size (ecology brief 3.1) for upkeep;
  `place-graph-engine` field admission for temperature
- Rulings: 1215, D3, D13, D14, D15; Mesocosm 6

### LR4h. The loop, played
At a mixed table (1267, 1268 and 1285), run the same nudge, succession, draft and
review through a granted seat. Compare the world cut before and after a
review preview. A held advance leaves every seat at the original time.
After consent the campaign advances once, and all seats read the result.
The existing solo check exercises the lineage mechanics separately.

Three rounds in the headed host, solo, on a seed nobody chose: pick, play
under the nudge, lose critters and continue, end a round, read the drift,
draft against the sheet, start again.
- Done when: the three rounds run end to end with receipts replaying, and
  Mark has played them and said whether he wants a fourth. His answer is
  recorded as a case. Case 1268 establishes lineage play within the VTT.
- Needs: LR1 to LR4; `mesocosm-overlay` M4i.2 (the headed switch)
- Rulings: D1; the README's standing caveat

### LR5. Discovery, regard and the persona
A reading of the lineages a participant knows: outpaced in biomass,
incorporated, forked from their own, or met (1210). Any known lineage may be
watched. A lineage's regard for a participant rises with the benefit their
lineages give it and falls with harm; it sets each new critter's starting
bond, which served nudges then grow (1214). Regard is heritable within a
world-rule bound. The participant is keyed to the player's dramatis
identity, minted where absent (1227).
- Done when: the known-lineage reading is the same from a replayed run and
  each of its four routes has a control; benefit raises regard and harm
  lowers it, over draws; a new critter's bond starts from its lineage's
  regard, and with no regard and no bond a nudge moves nothing (the negative
  control); regard passes to descendants within the bound; a participant
  carries the same identity into a second world.
- Needs: `mesocosm-overlay` M3.1 (the bond); the dramatis facade; the
  Questions' regard item
- Rulings: 1210, 1214, 1227; Mesocosm 2, Directing 4

### LR6. The growth grammar and kingdom weights
[Developmental control M](../../design_docs/2026-12-28_composition_and_behavior_plan.md#m-developmental-control)
requires an occurrence map from the unfolding, including repetitions,
branch points, stage changes, fusion and losses. Test that neighbors and
phase relations follow those operations, including an injured asymmetric
body. LR4 previews prospective reach, load and upkeep before admission.

The recipe becomes a growth grammar over one set of operators (repeat,
branch, differentiate, symmetry, fuse, switch, accrete, allocate), weighted
and bounded by kingdom (1202, 1206); a kingdom makes a function cheap or
dear and gates none (1232). The tagmata recipe is the segmented animal
preset. An ingredient adds or tunes a rule at a step of growth. This phase is
the largest; when it starts it may be cut into the bodies plan.
- Done when: the tagmata recipe, expressed as a preset, grows the eight
  authored bodies and a founding draw's bodies as it does today (hashes
  equal); a second preset, a plant grown from its tips, grows by repeat,
  branch and allocate; a function dear to a kingdom costs more and is never
  refused; a planted ingredient adds a rule at a step and a shift in when a
  rule fires changes the grown body.
- Needs: `bodies` and World 8's founding draws. D29 names the eight operators. The remaining operator work and its open numeric bounds are listed below under Questions for Mark.
- Rulings: 1202, 1206, 1232; Bodies 1, Bodies 3, Bodies 6

**Grammar and drift (2026-11-11, proposed design).** For a lineage with a
grammar, the grammar owns heritable changes to body structure. Unfold it into
`recipe.tagmata` whenever the lineage takes a new structural revision, then
draw each child's `Soma` from that recipe as today. Direct tagma drift and
direct bearing variants remain the path for recipes without a grammar. A
grammar-backed draft offers structural changes through the grammar. Absence
odds and policy weights retain their own drift outside the unfolding.

- First automatic adjustment: use a fixture with one eligible `Repeat.by`
  on an unsplit run where a one-step edit changes only that run's length in
  the unfolded recipe. Use LR2's offspring-weighted segment reading from
  members drawn under the current developmental revision. Record the source
  revision of each draw. Compare the current value with the admitted one-step edits
  and take a change only if it brings the unfolded count closer to the
  observed mean. Keep the current value on a tie. Changes to branch spacing,
  topology and run correspondence remain explicit review offers. With no
  comparable draws or effective edit, keep the grammar as it stands.
- Done when a grammar-backed revision from drift or review unfolds to its
  stored tagmata, and a later edit to a different rule retains the drifted
  parameter. A controlled draw with more offspring pulls the parameter in
  the expected direction. A cap that absorbs the edit, a split run, or draws
  from another revision leave it alone. Save/reopen and replay reproduce the
  accepted revision and ensuing bodies. Keep old histories replayable under
  their recorded semantics. Apply the coherence check to new structural revisions
  with the new behavior enabled. The existing golden bodies stay the control.
- Two additions (2026-11-12, mine, unruled). A run no `Repeat` names
  drifts through its seed tagma's `segments`, which is as much a grammar
  parameter as `Repeat.by`; otherwise such a line cannot drift at all. A
  live grammar line whose tagmata already differ from its unfolding (direct
  drift taken before this) has the difference folded into the seed or a
  `Repeat` once, at its next structural revision, where one step per run
  expresses it; what cannot be expressed is dropped and recorded as a
  finding.

**Body-map founding and variation (2026-11-14, first slice in D34 and
D37).** Found an editable lineage template from a body map,
growth rules and traits bound to sites on that map. The map names the
anatomy, its attachments and the regions that can express a trait. Shared
catalog definitions give those traits costs and processes. A clade inherits
its parent template and records the parameters that moved. The lineage's
population varies within the template, using the same rules for authored
templates and drawn ones.

- Cosmograph accepts named maps in `Founding.body_maps`. The selected
  lineage gets its map through ordinary founding, including native
  reproduction and feeding setup. Seeded variation uses the compiled
  recipe's per-run bounds. Use
  [the editable example](../../shared/cosmograph/examples/body-map.toml)
  with `cosmograph-bench --founding <file>`. The example has one producer
  lineage with a repeatable region that binds to either a native frond or
  a catalogue defence. It uses D40 to inherit the parent's variation.
  The [native receipt](archive_docs/receipts/2026-11-09_lineage_rounds_plan_receipts.md#ordinary-body-map-founding-2026-11-14)
  records the change in grazing, wounds, upkeep, births and survival,
  plus the save and reopen check.
- The [optional-gland map](../../shared/cosmograph/examples/optional-gland.toml)
  uses the recipe's absence draw to found two forms of the same lineage.
  Fixing fronds always grow. The optional gland has its own attachment and
  the founder records the draw so generic births inherit the parent's form.
  Both forms share soil and meet the same grazers. The
  [competition receipt](archive_docs/receipts/2026-11-09_lineage_rounds_plan_receipts.md#gland-competition-within-a-lineage-2026-11-15)
  records four seeded worlds across nine combinations of grazing and
  gland upkeep. The [graphical founding editor](../README.md#found-a-plant-lineage)
  opens that map, links developed parts to their growth rules, and saves the
  selected native tick. New World now opens the native founding bench. The
  [native editor](../README.md#found-a-world-in-mesocosm) edits or imports a
  lineage map, projects it under selected world conditions, and enters at the
  watched site and tick. A founder can keep the original projection, edit the
  same seed, and inspect both worlds as the clock advances or rewinds. The
  catalogue and body grammar determine which edits a lineage can express.
  S10.4 owns allocation by ecological role. Case 1166 governs advancing
  regions with coarse rates. The original plant comparison can also start
  Mesocosm watching at that tick, recording Join as the first new command.
  A fresh watcher starts at the first founding site and may take an available
  deliberative grazer there. The mapped world and its directing rules are
  selected before projecting history. The one-site unmapped fixture remains
  available for the original competition.
  Its defensive slot draws choices from the existing catalogue and native
  lowering. The side stem can attach at its parent's base, middle or tip,
  on either side. Stem variance and founder cohort size control native draws.
  The quarter-turn view, frond flex and sway show placement and articulation
  in the editor. Only founding edits change the saved world.
- Put founding, inheritance and the readings in Cosmograph. Compile the
  grammar to tagmata once per developmental revision where they suffice.
  Make admitted catalog traits and their native processes available to
  the same founding pass that draws the body map.
  Give heritable edits stable anatomical addresses across expansions and
  keep the source revision with each expressed variant. Keep paid growth,
  wounds and other lived changes with the member. Isometer derives the
  visible form for each view.
- Keep variation shared where its consequences are shared. Count the
  distribution of stage and functionally relevant body traits in cohorts as
  the execution plan's cohort form permits. Keep correlations that an
  interaction reads, such as size and defence together. When a member is
  observed, its materialized anatomy must agree with the traits that
  already affected its life. Carry a pinned member's realized variation
  through handback and reopen.
- Done when a native founding draws related but distinct lineages from
  the same template. A mapped trait and one structural parameter each
  change a named ecological interaction. The same edit and seed replay
  from a save, the systems sheet names the reason for the change, and a
  batched or shared body representation is compared with individually
  developed bodies on the same draws. Read functional diversity,
  persistence and refusals across held-out seeds as well as construction
  time, retained bytes and simulation time. Native incidence of the
  interacting traits belongs in that reading.

### LR7. Abilities and their routes
Hand the full use to [BO17](2026-10-28_bodies_plan.md#bo17-articulated-and-multi-part-binding).
An actor can know what to do while lacking a working connection,
a free attachment or the partner needed to do it. Distinguish those
failures from a refusal or an attempt that failed after payment.

Equip biological abilities on the template at review (1471). Check
compatibility with the grown parts, separately from an individual's
equipment. A joint binding uses all required parts or none. An injury
can block one adult's use without editing its lineage. An active move
exists where the body's functions and systems can perform it
(1233). Ordinary activity is paid inside upkeep, and exertion past a
threshold the body sets spends matter or energy (1234). The ten routes to an
ability keep in three tiers: grown, borrowed and learned (1240 to 1243).
- Done when: a body with the parts performs a move and one without is
  refused with the lack named; activity below the threshold moves no account
  beyond upkeep and above it spends, the threshold rising with efficiency; a
  borrowed ability ends when its part or partner is lost; a watched act is
  imitated and an organ never is. A teacher can pass a construction
  pattern even across lines where the learner can supply its functions
  and connections. Charge the learner's own growth and keep the result
  acquired. The third in 1058 is the birth share, not the price of teaching.
- Needs: LR6 for grown routes; `mesocosm-overlay` M3.6–7 for learning; LR5 for
  symbiosis held by regard
- Rulings: 1233, 1234, 1240, 1241, 1242, 1243, 1471, 1476; Bodies 3, Ecology 7, Mesocosm 6

### LR8. Microbe and world-class play
A microbe lineage is played by gene switches its population carries out and a
draft of one-shot plasmids from contact; its choices fall due at host and
patch events and its spread is watchable live (1223, 1224). Any strain may
decompose, infect, aid, join or disperse (1225), and inside another player's
critter either may help or harm (1226). A world-class lineage is played from
the aggregate view between rounds: time flow, cycles and events the sim's
conditions raise (1216).
- Done when: a switch changes what a strain expresses at every place and
  host it holds, at crowd grain; choices are raised at the named events and
  nowhere else; a plasmid is gained by contact and lost without selection; a
  mutualist strain raises its host lineage's regard and a pathogen lowers
  it; a world-class change to a cycle is a logged native command and its
  events are a reading of sim conditions; both replay.
- Needs: surfaces and strains (built at site grain); `sim-execution` E4 (the
  crowd); LR5; the Questions' microbe item
- Rulings: 1216, 1223, 1224, 1225, 1226; Bodies 1, Mesocosm 1

### LR9. Shared lineages and adopt or branch

Case 1402 makes branching a choice even with one player, in the absence of
a disagreement or geographical split. Start from one template. Let the player
maintain several kinds, each with its own subclade template. Show what is
shared, what a branch specializes and which existing descent it affects.
Repeated mutation is not a request for a new template. Shared advice,
individual advice and editing a heritable template are different actions.
Check one player maintaining three forms on the same ground, two players
reviewing the same line, and a natural split before any trait difference.
A branch is not a duplicate population or a grant of extra material.

For paid specialization (1385) debit explicitly funded, persistent shared
lineage credits by added weighted adult mass, with a configurable minimum
of one credit by default. Natural isolation never incurs this charge.
Players may share a lineage or play their own (1221). Sharing one, they
draw on the same local stocks for growth (LR1, 1483) and contribute
edits and credits to the gene pool. Individuation spends credits.
Conflicting growth requests do not fork the line. Each edit proposes a
child revision: matching edits merge and conflicting ones fork the line, the
drift carrying a branch nobody claims (1205). Extends the overlay plan's EB6.
- Done when: let two seats each ask for five of the same form at a site
  that supports six. The first accepted request creates five. The second
  creates none, spends nothing and shows that one is affordable. Only a
  revised request can use the remainder. Repeat in reverse order, with a
  duplicate delivery and after reconnect. Keep edit credits unchanged.
  Separately, two participants' matching edits commit one revision and
  conflicting ones leave two lines, each with its proposer; an unclaimed
  branch drifts; a shared budget is spent by individuation and refuses past
  empty; a player waiting out a round may offer to forfeit and the others'
  agreement ends it; all of it replays between two hosts.
- Needs: LR1, LR3; `session-network`; `mesocosm-overlay` EB6
- Rulings: 1205, 1217, 1221, 1478, 1483; Ecology 1, Mesocosm 3 and 6

### LR10. Crossings and the candidate kingdoms
A lineage changes scale by a major transition at a boundary (1209). The
colony (1228 to 1231) and the parasite or symbiont (1236 to 1239) are
designed; composite, replicator, idea, spirit and construct are candidates
only (1220). Each kingdom is cut into its own phases when it starts.
- Done when: not stated; owed, per kingdom
- Needs: LR6, LR7; LR8 for crossings from microbe
- Rulings: 1209, 1220, 1228 to 1231, 1236 to 1239; Bodies 17, Mesocosm 7
- Planes (2026-11-12, `functional-generation` D9, D11): a plane is a
  world-class entity reached as a crossing is; an accepted priority, to be
  designed with crossings.

## Choices awaiting Mark's ruling

Made to keep building at his word ("no need to wait on me! let's build what
we can and sort on wednesday", 2026-11-10); none is a decision of his.
Ruled 2026-11-12 and moved to Decisions: D17 to D31. What stays below is
numbers and readings he has not ruled; within them, the grammar's drift
(D22), upkeep's credit (D24), meals and moves (D25) and the limits' scope
(D27) are ruled.

- **Efficiency is the share of cells that contract** (LR7), and exertion's
  numbers: four chosen acts at ease in 24 ticks, up to twelve for a body all
  muscle, one matter an act beyond. Feeding and fixing count as chosen acts.
- **The grammar unfolds into tagmata** (LR6) rather than replacing them: the
  tagmata stay the truth, and a rule edit regenerates them, overwriting what
  drift had moved. Five operators are in (repeat, branch, differentiate,
  allocate, and the existing bilateral symmetry); the plant preset's leaf is
  the broad plate, since fronds collide on side runs.
- **Kingdom weights' numbers** (LR6): halves and doubles on a few functions.
- **Regard's numbers** (LR5): the bond's scale; one point gained per ten of
  matter given and two lost per ten taken; a fork starts with half its
  parent's regard.
- **Absence odds need a record in the world** (LR2): the odds move only where
  some group has a recorded absence, so a world where nobody drew one never
  reaches zero.
- **The climate's numbers** (LR4.2), the draft's half share and the terms of
  meals needed (LR3): first cuts.
- **Water and light strain outside a band is one-sided** (LR4.2): too little
  water or light strains; too much does not.
- **Hosting's numbers** (hosts): a turn every six ticks; a tenth of its own
  matter taken, a twentieth given, a tenth sent into each body. Dead matter
  is detritus, then soil. A surface enters every living body at its site
  that is not its own lineage's, a participant's or world-class.
- **Dormancy's numbers** (propagules): upkeep a tenth of the active rate, a
  quarter of a bank waking each season, a season of ninety days, seed
  shares drawn from 5 to 20. Dormant upkeep goes to soil, not detritus.
- **The learning rule** (members' learning): the overlay plan leaves it
  proposed. As built, a served act raises and a failed act lowers the
  member's weight on the needs that pressed, by 4 of 64, doubled in youth,
  bounded at 32, a quarter fading each day.
- **The mass law's reference and bounds** (mass law): the median adult mass
  keeps today's rates; factors run from a quarter to four times. A
  producer's growth and the death hazard's rate scale too, which 1148
  does not name: without them heavy plants starve and long ceilings do
  not lengthen lives.
- **Delayed credit** (members' learning): one pending act per member, the
  first unpaid one, credited by the next act that betters the member
  within 12 ticks and marked down if none does.
- **Flat dormancy's numbers and gate** (propagules): a season of 40 ticks;
  a seed wakes where producers at its site number fewer than twelve
  tenths of its share; waking renews its age in flat worlds, superseding
  the earlier choice for them; dormant upkeep is a transition, not a
  chosen act, so every seed pays it.
- **Upkeep and growth are transitions** (done on Mark's word, 2026-11-11):
  mine within it: world-time worlds changed with the flat ones, since
  they share the configure; upkeep no longer earns bond, regard or
  learning credit and no longer shows as an ability or an order; the
  probe foundings' `probe:upkeep-*` are still choices and still paced.
- **A1's decomposer** (retune, on Mark's word 2026-11-11): upkeep every
  10 ticks, as a grazer's, was 5; a meal due at every decision, was
  every 3 ticks; the meal runs before the moves (priority -1, was 10).
  Decomposers only. Grazers' meals can lose to a move at the same
  decision too and were left as they are; ordering meals before moves
  for every body is an engine change not made.
- **Consumers' limits** (`--limits`, built on Mark's word 2026-11-11):
  mine: fullness 12; the ceiling as a ratio of the lineage's founding
  share per site, three times it (18 grazers a site in the played
  world), since twice drops the played battery to 18 of 20; it covers
  grazer, predator and omnivore, not decomposers; off by default.
- **Producers take turns** (built on Mark's word 2026-11-11): mine:
  rotation of first place by occasion, not a proportional split of the
  tick's soil, which would need a planner over several processes; set
  only where a founding has more than one producer; world-time's
  soil-taking clones join the rotation. A grouped pass in second place
  also runs after ungrouped passes of its tick and priority. Consumer
  lineages of one role have the same id-order bias at their prey and
  were left.
- **The crowding brake is Mesocosm's default** (built on Mark's word
  2026-11-11): mine: made the default in the product's starting
  configuration (`WorldRules::generated`, `--no-dormancy` turns it
  off), not in the sim's A1 rate set, because changing what an absent
  `Founding.dormancy` means would make every saved A1 world fail
  admission. A saved setup without the field stays without it.
- **`stocked` stays unset** (finding, mine): the edible-matter gate is
  kept as an option and a diagnostic, with no default and no Mesocosm
  flag, because in A1 it only lowers peaks and costs battery seeds. A
  feed with no feeding contract is weighed by what its plain `Eat` can
  take of the prey's matter accounts; that reading of "edible" for the
  flat world is mine.
- **The decomposers' ceiling is ten times their share** (D27, mine): at
  the grazers' three times, two more seeds in twenty lose a producer; at
  ten, none more than with decomposers spared, and their median peak
  falls from 227 to 200. A weak brake, chosen to do no harm.

- **The policy is already one system, and already a net** (mine,
  correcting my own entry of 2026-11-12, which said there was no net):
  a lineage's policy is a small integer net (`directing/policy.rs`,
  case 1051, built as M3.5, after B1 of 2026-08-21): a direct path
  that carries the hand-written score, plus a hidden layer of eight
  units over the same terms and the process's shape. A founding policy
  has the hidden layer at nought and so chooses as the hand-written
  score does; each member draws a variation, and the boundary weighs
  what prospered. So Mark's "Why can't those compose into one system"
  is answered by what is built. What is open: recurrent state (M3.5
  left it for M3.6), a member's delta reaching the hidden weights
  (`directing/learn.rs` moves drives and acts only), the fold of
  deltas back into the lineage, imitation, teaching and learning from
  play (M3.7, cases 1053 and 1056), and the offline Burn proposer the
  creature minds brief lists (§10; "Burn proposes, the record
  disposes").

- **The climate is a thirtieth of the first cut, by one number** (D26,
  mine): the three strain rates move together. A fifteenth and a
  twentieth passed on seeds 0 to 39 and fell short on 40 to 59; a
  twenty-fifth is untested. Water strain is still nothing on every seed,
  since no site is drier than the thirst of 40, so the climate is in
  effect heat alone until D19's offsets or drier worlds.
- **`world_rules::with_climate` is a measurement hook** (mine): a
  thread-local that swaps the default climate inside a closure, used
  only by the survival test to sweep scales through real founding.

- **The total is named `Budget`, under `ecology/`** (mine):
  `schema::Ledger` already means an account map. The accounting is
  general to the simulator and could sit beside `Simulation::matter`.

- **Rot takes one body per lineage per site a tick, with a floor of one
  unit** (mine): dead bodies cannot act, so a process picks one; the
  ratio hardly matters in this world. A rate per body would need the
  engine to let the dead act.
- **Rotted matter lands in `world:soil`** (mine): producers draw only
  that account; the existing effect credited the lineage's own account
  at the site, which nothing draws.

- **Faster decomposers are more feedings, not a bigger meal** (mine):
  a bite takes one part of a corpse and parts are small, so a bigger
  meal moved nothing; 12 feedings was the measured knee. The tick cost
  of 12 feed processes per decomposer is not measured.
- **The faster feeding rides on `Rot`** (mine): `decomposer_bites` is a
  field of the rot rule, so it exists only where rot does.

- **Catalog choices** (the implementer's and mine, for ruling): a
  fourth kingdom, `kingdom:micro`, carries the parasite and disease
  rows; five effect sites (contact, eaten, death, soil, eating), one per
  effect; the 21 missing-rule names, six proposed process names and the
  dead-matter words (fresh, aged, toxic, litter, dung, wood) are
  working words, not names; a generated part has one trait and one
  effect, and some odd pairings remain; costs and strengths are
  placeholder numbers; copyleft sources are used for shape only.

- **Spoilage choices** (the implementer's and mine): a flesh mouth
  under the rule also eats the newly dead of animal lines; one wound
  per bite whatever it took; dead plant matter does not age; a body
  dead before the rule, or with no death tick, reads fresh; the harm
  record sits on `Simulation::harms()`, outside state and hash.

- **Repertoire choices** (the implementer's and mine): a line reaches
  only its own kingdom's parts unless `across_kingdoms`; a new mouth
  replaces the founding one and is offered only on the function the
  line's feed binds; any other organ is added as a tail; four offers at
  a time from a window the seed rotates; young of a line that took a
  part grow the recipe's own segments, with no draw; kind keys
  `kind:catalog-<part>` are working words. An unexplained 182 units of
  decomposer matter eaten in the four-line world with no carrier is
  not chased.

- **Category choices** (the implementer's and mine): tough is read
  from cells, not from a catalog flag; founded grazers have no grinding
  and pay for stalk bites (2 cells, a placeholder); any dead non-plant
  is carrion, decomposer flesh included; a lowered scavenger mouth
  under the rule eats carrion only; four authored mouths (grinding
  molars, carnassial jaw, carrion mouth, litter mouth) stay waiting
  only because their rows also deposit dung; Mesocosm's flag uses the
  default wood rot, so no slow wood.

- **Inheritance choices** (mine): young keep the parent's variation
  where it fits (not recipe alone, which ended drift); "fits" is the
  recipe's draw range, since a line's earlier recipe is not recorded;
  the rule covers every generic birth, world-time and stock worlds
  included; `inherit` is a working word.

- **Defence choices** (the implementer's and mine): `Guard` and `Ward`
  are working words (`defence` is already the pack-authored
  protected-part law); armour acts only on a bite of the part it is on,
  resisting in tenths (the part's armour of the mouth's stronger attack
  kind, less that attack, at most nine, so nothing is proof), rounded
  by the bite's own draw; a mouth beats spines with pierce at least the
  spine's; a gland's toxin harms an eater of any part of the body,
  scaled by all its secreting cells; the strengths ride on the port,
  not a new part field; rent is charged on all support and secrete
  cells, so every wooded plant pays it too, not only armoured parts
  (categories already reads support as tough tissue, itself a
  defence); numbers are placeholders (bite 2, gland 2, spine harm 2,
  dose 16, cap 4, one matter of rent per 8 cells); no lowered part
  grants spine tolerance; venom injection, an attack, waits as its own
  mechanic.

- **Mutualism choices** (the implementer's and mine): the two goods are
  the producer's tissue (sugar, which only a fixer makes) and soil the
  decomposer carries from the pool (nutrient), so no new matter key;
  which side gives which is read from the trophic role, not the kingdom
  or the part's rows; partners need only share a site and each hold a
  living exchange organ; the exchange is kept as two counts per line
  pair per site (a cheating line takes one gift per site it reaches,
  not one in all); sugar arrives as the plant's matter on the fungus
  and is digested on the fungus's next turn, since a direct move into
  its own tissue would be mineralization; an exchange organ under the
  guard rule is not a toxin gland; numbers are placeholders (a turn
  every 4 minutes, 4 soil for 3 tissue, a fee of 1, credit 1);
  `Mutualism`, `trust` and `owed` are working words.

- **Detritus choices** (the implementer's and mine): dung is a site
  account (`world:dung`), not a body, and a fourth dead class no body's
  matter can be; only animals deposit it, at every meal of a body,
  living or dead (a whole-body meal deposits none); a third of each
  meal is left (a placeholder, and the likely cause of the grazer's
  fall), rounded by a draw of seed, tick, site and bite so both
  executions agree; a dung meal deposits no further dung; a fungus body
  with no port at all is read as having the founding root, so the
  founded decomposer already eats dung; the rule requires categories
  and Mesocosm refuses `--detritus` without `--categories` rather than
  implying it; numbers are placeholders (a third left, a bite of 3
  keeping 2, a turn every 3 minutes, rot of 1 a site a tick);
  `Detritus` is a working word.
- **Nutrient choices** (the implementer's and mine): the other
  nutrients are site accounts `world:soil-1` to `-3`, working keys that
  name nothing of the Earth's; a line leads on nutrient `line % axes`;
  an act makes as much tissue as it takes, so the default (two of one,
  one of the other) makes three where the base act made fewer, which
  confounds the measurement; tissue holds no nutrient shares, and
  return is in the proportion drawn, by a count on the site
  (`nutrients:owed-<a>`) sorted from soil in chunks of 64, 8 and 1;
  consumers and decomposers draw none; the scarce-uptake organ is a
  third trade bit (`Trade::Draws`) on a port, read like a trade though
  it needs no partner; `lowering_full` takes the detritus and nutrient
  flags as a pair; numbers are placeholders (two axes, base 1, tilt 1,
  spread 30 to 170 percent of soil, uptake 1 every 4 minutes);
  `Nutrients` is a working word.

## Questions for Mark

Regard's bound (D28), the operator set (D29), the microbe's switches (D30)
and the next conditions (D31) are answered. Left:

- **Crossings** (LR10): how a crossing unlocks another kingdom's operators.
- **The eight operators as built** (LR6; D41 to D51): what the lane left
  open was answered on 2026-11-16 as D52 to D59. Owed to build from them,
  none started: local reserve and pools (D52), the slot's facing (D54),
  newborns with switches off (D55), deposits at founding from the catalog
  (D56), drift over rule parameters (D57), the slot's order (D58), the
  resorption log (D59). Still unruled: every number (a deposit kind's lay
  rate and decay, drift's bounds).
- **The microbe's numbers** (LR8): a switch's upkeep while on, and the
  generations a plasmid lasts.

## Findings

- **2026-12-28.** The [heirs reading](../../shared/cosmograph/src/directing/readings/heirs.rs)
  and [checkpoint check](../crates/mesocosm-runtime/src/continuation/restore.rs)
  use lineage-wide succession. Neither identifies an expedition roster.

- **2026-12-20.** `shared/cosmograph/src/lineage/branch.rs::inherit_birth`
  carries descent. `lineage/continuity.rs::EffectiveDevelopment` already
  distinguishes a source and local overrides. In contrast,
  `lineage/drift.rs::weights` starts with living groups and counts plus
  offspring. This is not the proposed record of who reproduced.

- 2026-11-15, read from the code for the operators still unbuilt: (1) a
  living part's upkeep is the body's, not the part's: `upkeep_of`
  (`probe/found/body/physiology.rs`) prices the body's held tissue to the
  three-quarter power and its ceiling by `Expr::Parts` over every living part,
  so an accreted part that holds matter and has a box raises a body's upkeep
  today; excluding it is an engine change to those readings (and
  `Reading::Voxels`), not a kind's data. (2) Rot (`ecology/rot.rs`) is an
  agentless process whose target is a dead entity (`alive: Some(false)`),
  giving a share of its matter to `world:soil`; a living body's part does
  not rot. (3) A bite lands on one part drawn by holdings (Bodies 5), so an
  accreted part that holds matter is already eaten. (4) Growth
  (`growth.rs::lacking`) develops the recipe at the counts the body grows
  toward and grows the first missing situs whose parent lives; it never takes
  a part off. `Entity::take_part` hands the part and its ledger back with the
  situs cleared, which is what a resorption would start from. (5) Whole-part
  incorporation (`growth.rs::whole`, `take_whole`) lands a part with its
  donor's matter, an adapter's functions cleared; a partner that keeps working
  is the opposite of that landing. (6) Tagmata edits (drift, repertoire) and
  `Rule` matches elsewhere read `Rule::Repeat` only (`lineage/drift.rs`,
  `revise.rs`, `speciate.rs`), so a grammar holding any new rule is not
  drifted.
- 2026-11-14, before body-map founding (D34, D37, LR6). Ordinary
  `bodied::embody_within` assigns `grammar: None` and develops one body
  per founder group. The tip-grown plant is a preset outside that path.
  Repertoire lowers catalog parts to kinds and offers them during review.
  D40 inherits a soma against the current recipe. Sampling a trait-bearing
  body map at founding is still open. A matched release probe found
  a small unfolding cost relative to constructing the native frames and
  tracts. Distinct seeded draws often shared the same body in that probe.
  See the [body-generation receipt](archive_docs/receipts/2026-11-09_lineage_rounds_plan_receipts.md#matched-body-development-2026-11-14).

- 2026-11-12, from ALIEN (chrxh/alien), read from general knowledge and
  not from its source: its bodies are connected cells with a function
  each, built by a genome, as ours are. It keeps several kinds alive
  with an authored who-eats-whom matrix and with zones of differing
  parameters, and counters drift toward the smallest replicator with a
  bonus for genome complexity. Both are predictions for this sim: two
  producers on one soil account need to differ in what or where they
  draw, and grammar-backed drift (D22) will want something that pays for
  elaboration.
- 2026-11-12, regional adaptation has no phase: a line has one template
  for the whole world (`lineage/drift.rs` averages over all its
  members), and a line splits only by command (`lineage/speciate.rs`).
  D34's sub-lines for several environments need drift taken per region
  and a split when a regional template has moved far enough; regions
  differ only by heat and light until D19's offsets (water charges
  nothing in the played world).
- 2026-11-12, what the earlier records already say that this plan's
  entries of the same day missed: the lineage policy is a net (case
  1051, M3.5); rot was ruled (718); the trait board on Mere's graph
  canvas is a "plausible substrate" not yet proven (engine ecology
  review §2.7); "Flora should not be forced through the same
  controller", a developmental grammar being the source of form (§2.6);
  and matter balance and energy budgets have named prior art (Ecopath,
  Kooijman's Dynamic Energy Budget; sim prior art brief §1).
- 2026-11-11, LR6 source review: `lineage/drift.rs::development` writes
  segment counts directly into `recipe.tagmata`, and `lineage/revise.rs::borne`
  offers direct attachment edits even for a line with a grammar.
  `rules/grammar.rs::regrown` replaces those tagmata when the grammar is edited.
  `validation/recipe.rs::development` validates both forms independently.
  A subsequent grammar edit can therefore discard an accepted direct edit.

- 2026-11-09: the interim boundary skips the played line, whose turn is the
  review (`lineage/boundary.rs`, `lineage/review.rs`); other lines commit at
  once, from the most metabolically complex down. LR2's average therefore
  applies to both paths before either scores.
- 2026-11-09: `lineage/revise.rs` already offers a variant bearing a learned
  kind the recipe does not name, on one tagma. LR3's draft narrows that to
  kinds learned in the round and adds yield.
- 2026-11-09: members of a lineage share one `Development` recipe; what
  varies per member is the soma drawn by its seed and the policy's one drawn
  number (`directing/policy.rs`). LR2 averages those.
- 2026-11-09: journeys start only as a process's `Effect::Move` or
  `MovePaced`, through `journey::depart`; no `Command` moves a critter. A
  player's way to send one is `Command::Nudge` toward a site
  (`directing/mod.rs`).
- 2026-11-09: the world's fields in code are soil, ground, weather,
  habitable, food, water and air, with light as `sim:energy`. None is
  temperature.

- 2026-11-09, the interim loop as LR1 finds it: succession is
  `BorrowedInterim::next_life` (`directing/interim/borrowed.rs`) and,
  separately, Mesocosm's `succession::heirs`; `sim:parent` and `sim:child`
  are recorded at births and read by neither. The played lineage is fixed by
  `Founding.played`, and `first_life` takes a member at a habitable site or
  the first anywhere. There is no round type: `Pace` counts ticks and the
  boundary fires on the epoch's tick count. `Command::Revise` replaces the
  lineage's development, and `review::offers_using` refuses with "no body of
  the line is left". No dormant or propagule state exists in code.

## Progress

- **2026-12-28.** LR4 distinguishes the capacity of the grown form from
  the actual responses carried by a member. The readings are owed.

- **2026-12-28.** LR1 and LR9 now distinguish contention over growth
  stocks from conflicting edits (1483). The shared-pool check remains open.

- **2026-12-28.** Revised LR1 and LR7 for the lineage, expedition and
  ability rulings. Implementation and new checks are open.

- 2026-12-20: Replaced LR2 and LR3 acceptance and widened LR9 to deliberate single-player branching. Implementation remains open.

- Generated A1 worlds can set `--inherited-variation PERCENT`. The body
  map is generated from the lineage's growth grammar and checked together
  with its declared kinds and functions. Birth retains bounded parental
  variation and can vary each eligible region by one segment using the
  child's identity. Founders and births reuse immutable anatomy for the
  same resolved form. A deliberate split can centre the new branch's
  repeat-based template on its founder. Legacy saves keep their birth rule.
  `--population-band TICKS` enables far grouping and keeps distinct anatomy
  and traits in separate counted rows when inherited variation is enabled.
  Members with different birth clocks also stay separate.
  This uses the existing exact birth, provision and recorded identity paths.
  The coarse demographic step remains in the coarse-step brief.

- 2026-11-15: fuse, partner (D44, D51). `Rule::Partner { tagma, kept }`
  reserves a slot on a run (`Tagma.slot`, `Slot { kept }`, skipped when
  absent): the third place `PARTNER_SLOT` (255) of the run's first segment,
  seated above it (`PARTNER_FACING`, the implementer's choice: the flank is
  where borne kinds sit and collides). `growth::whole` seats a part taken in
  whole at the first free slot of the eater's recipe, whatever the crossing,
  and `take_whole` then keeps every function (an adapter's are cleared only
  where there is no slot); both executions share those two functions.
  `lineage::draft::learn` then fills the first free slot of the line's recipe
  with the kind, its grammar's `Partner` rule and its lexicon, and
  `develop` places a kept partner on a body, so young grow it and a lineage
  mate lacking it grows it as any missing part. `Tagma::kind_at` names the
  kind at a situs, the partner's too, for the donor reading in `whole` and
  graft. Controls: `tests/incorporation/partner.rs` (an adapter-crossing
  frond lands at situs `[0,0,255]` keeping `fix: 3`, the total of every
  ledger unchanged, recipe, grammar and lexicon recording it,
  `regrown(&line) == line`, a young body develops it; without a slot the
  adapter lands expressing nothing as before) and `rules/grammar/tests.rs`.
  Limits: a second part taken in the same tick before the line's record is
  written would also seat in the slot; a part is a slot's only when it is
  free in the recipe, not the body.
- 2026-11-15: fuse, self (D44, D50). `Tagma.pool` (skipped when absent) names
  the pool a run's parts share; `Rule::Fuse { runs }` gives the named runs
  one pool (refused for none, a repeat or a run not there), and
  `Rule::Radiate { fused: true }` pools the run with its arms. Naming one run
  pools its own parts and what they bear, which is how a mirrored pair or a
  ring of what a run bears shares: that, and the arms, are the implementer's
  reading of "a symmetry" and join nothing else. What a pool does
  (`pooling::share`, called where a body would next grow): the reserve its
  parts hold is redistributed over them by what each can store (held plus
  room), total untouched, so the pool is one store and a part lost takes
  only its share. A draw already reaches the whole body's reserve, so
  sharing changes where it sits, not what can be paid. Controls:
  `rules/grammar/tests.rs`; `tests/growth.rs` (two lumps, 12 of reserve all
  in the first: fused it divides over both, unfused it stays 12 and 0, and
  `sim.matter()` is unchanged).
- 2026-11-15: switch in the running simulation (D43, D49). `Condition` gains
  `Season { from, to }`, thousandths of the year, wrapping, read from
  `climate::year_phase` (the wave's own year, nought where tidally locked).
  `Entity.switched` (indices of the switches that held, skipped when empty,
  in the preimage the same way) is the active stage. `meaning/grow.rs::grow`,
  where a body would next grow, reads its `Situation` (`switching::situation`:
  age from `born`, full reserve as held and no room, the crowd of its lineage
  at its place by the new `Parties::crowd`, the year), and where a switch
  flipped takes off the parts the new unfolding lacks (`switching::resorb`,
  leaves first, root kept), giving their matter to the reserve up to its room
  and the rest to the place's `into` account as rent goes, with a flow leg for
  the spill. `growth::lacking` and `lacking_mass` unfold the stage
  (`switching::staged`); a body in a stage grows toward the stage's counts, not
  those it drew, and drawn counts return when the stage ends. Controls in
  `tests/growth.rs`: a held switch grows the next lump and `sim.matter()` is
  unchanged; a switch off takes a 6-part body back to 3 with the matter
  unchanged and `switched` empty. Not done: a birth copies its parent's
  `switched` with the rest of the entity, and the flow record's per-part
  routing does not log the resorbed parts.
- 2026-11-15: dead matter (D46), whole-run radial (D45) and deposit (D47,
  D48). `Entity::sized` (`geometry.rs`) is the parts a sum over parts reads:
  the living ones less a boxed part with no function and no cell, which holds
  materials in `Part.matter` and is no part of the body's size; the three
  providers of `Expr::Parts` (`stage/staged/mod.rs`, `meaning/mod.rs`,
  `probe/aggregate/doing.rs`) read it, so `ceiling_of`, and so upkeep, leave
  it out. An unboxed or cell-bearing part reads as before, and no pin moved
  (`exact_memo`, `golden_bodies`, `growth`, `incorporation`, `anatomy`,
  `births`, `recipes` unchanged). `Rule::Radiate { tagma, arms }` copies a
  run that joins a parent and runs level round the vertical, the socket
  turned with it: two arms opposite, three the next two quarters, four and
  more fill the ring, and the count is stored in the rule while the lattice
  shows four. `Rule::Deposit { account, rate, decay }` unfolds to nothing and
  is lowered by `ecology/deposit.rs::install` to two processes, as rot and
  detritus are: the body pays `rate` a tick from the account named into the
  place's `account` (`Effect::Spend`), and the place turns `decay` a tick of it
  to soil (an agentless `Transform`); validation holds the account to a
  matter account of the world, a switch may not hold one. Controls:
  `rules/grammar/tests.rs`, `tests/grammar.rs`, and
  `ecology/deposit_tests.rs`, which runs 30 ticks of the A1 world with
  lineage 3 paying: the budget total never moves and what is paid equals what
  the places hold plus what decayed. Owed: reading a lineage's grammar to
  found its deposit processes (the test installs them by hand), no default
  rate for any world, and a reserve account for the A1 world (its lineages
  hold `matter:i-0` and `matter:i-1`, neither a reserve).
- 2026-11-15: symmetry as a grammar rule (D29, D41). `Rule::Symmetry`
  sets `Tagma.symmetry` (`Option<Symmetry>`: `Bilateral`, `Radial { arms }`,
  `None`), which `development::develop` reads through
  `Symmetry::sockets`. A run that names none still follows
  `Policy.bilateral`, so no recipe without the field moves: it serializes
  and hashes as before (`skip_serializing_if`), and the golden digest, the
  `development`, `grammar` and `exact_memo` tests and `pre958` pass
  unchanged. Radial repeats what a segment bears round the vertical from its
  socket, up to the lattice's four horizontal facings, leaving out those
  along the run's own axis, and stores the arm count whole; fewer than two
  arms is refused (`rules/recipe.rs`, `rules/grammar.rs`,
  `validation/recipe.rs`). Controls: `rules/grammar/tests.rs` and
  `tests/grammar.rs` (two stem segments bearing a plate: 4 parts with none
  and no mirror, 6 mirrored, 8 with three arms, 10 with five; no boxes cross).
- 2026-11-15: accrete, harden and cover (D42), built static. `Rule::Accrete`
  takes `Accretion::Harden { oldest, kind }`, which sets `Tagma.harden`
  (the run's oldest segments are of `kind`; `Tagma::segment_kind` reads it,
  as the grammar's cuts and splits carry it on and a side run starts
  young), or `Accretion::Cover { kind, socket }`, which is the run's one
  borne kind a segment at `socket` (refused where the run bears already,
  and a radial run's cover is a ring). Validation holds an accreted kind to
  one that gives no cell to a function, so the part does nothing
  (`validation/recipe.rs::inert`, in a switch's rules too). Controls in
  `rules/grammar/tests.rs` and `tests/grammar.rs` (a developed stem: four
  segments and a bark each, the oldest two and every bark with no cells or
  functions, no boxes crossing). Not built: that such a part pays no upkeep,
  that it can be eaten or rot while its body lives (see Findings), and the
  third place, matter deposited at the body's place; each waits on a ruling.
- 2026-11-15: switch (D43), the grammar side only. `Rule::Switch { when,
  rules }` holds rules that apply where it stands in the order only while
  `when` holds; `unfold` is the stage with every switch off, as stored, and
  `unfold_on(grammar, &on)` the stage with the switches at `on` (by index
  among the rules). `Condition` is `Age { ticks }`, `FullReserves` or
  `Crowding { bodies }`, read from a `Situation { age, reserves_full, crowd }`
  by `holds`, `switches` and `switched_on`. A switch may not hold a switch;
  validation unfolds each switch alone and all together, and checks each
  against the lexicon and the tagmata checks. Not built: a body reading its
  own situation, growing toward the stage that holds and taking back the parts
  it lacks, and season. Controls in
  `rules/grammar/tests.rs`.
- 2026-11-14: nutrient axes (D39 model 1, competition for limiting
  resources; case 38), as an optional rule, off by default
  (`Founding.nutrients`, `ecology/nutrients.rs`; Mesocosm
  `--nutrients`). A site holds two to four nutrients, `world:soil` the
  first; a producer's act takes them in a proportion fixed by its line
  and needs every one, so the scarcest limits it; a producer that
  cannot fix declines by the existing upkeep and death; what returns to
  soil is sorted back in the proportion drawn; under mutualism the
  decomposer carries its partner's nutrients. Catalog: 194 of 272
  expressible by the catalog's own count; three parts that make a
  nutrient (`proposed:fix-nutrient`) still wait, since the rule moves
  nutrients and makes none. The implementing agent stopped on an expired
  token before measuring; I reviewed the diff, ran the suites and the
  measurement. Measured over seeds 0-19 (`tests/nutrient_share.rs`):
  D39's test tells nothing, since both producer lines are alive in 18
  or 19 of 20 seeds whether their needs are the same, different, or the
  rule is off. Scarcity never bites: no site ends short of the second
  nutrient, which ends at 1.4 to 5 times the soil, and only about half
  of what is drawn is sorted back (519056 of 1091140), so soil stays
  the limit. The rule itself moves the plants (line 3's median 572.5 to
  918), because an act now makes three tissue. Mutualism's plant side
  still gains nothing: the plant with a working partner 253.5 against
  261 unplanted, and 260 against 262 under the scarcer ground; the
  fungus gains (125.5 to 156.5 under scarcity) and the grazer with it
  (76 to 97.5). No arm plants the tuned organ, so it drew nothing.
  Suites: sim 1323, Mesocosm 310, Eponym and the root workspace
  compile.
- 2026-11-13: dung (D39 model 4, the detritus web), as an optional
  rule, off by default and requiring categories (`Founding.detritus`,
  `ecology/detritus.rs`; Mesocosm `--detritus`). An animal's meal
  leaves a share at its site as dung; mouths that take dung (the
  decomposer's root, or a lowered dung mouth) eat it, and rot returns
  the rest to soil. Catalog: 190 of 272 expressible (from 176); the
  four authored mouths held back by categories now lower. Measured over
  seeds 0–19 (`tests/detritus_share.rs`), against the rule-set noise
  floor of about 80: the grazer falls from 77 to 7, since it keeps a
  third less of each meal, and the plants roughly double (269.5 to
  538); dung is deposited at 0.70 a site a tick, eaten at 0.27 and
  rotted at 0.38, so it stands on the ground and soil falls (6624 to
  4977). D39's test is not informative yet: the founded decomposer
  already eats dung, so a planted feeder changes nothing, and the
  diets world's omnivore, the one fauna line a dung mouth could be
  planted on, dies out even without the rule. No pin moved. Suites:
  sim 1306, Mesocosm 310, Eponym and root checks pass.

- 2026-11-13: mutualism (D39 model 5), as an optional rule, off by
  default (`Founding.mutualism`, `ecology/mutualism.rs`; Mesocosm
  `--mutualism`). A decomposer carries soil to a plant partner at its
  site and the plant pays it tissue; each gives only while the other
  settled the last exchange, so a cheater gets one gift and no more.
  Catalog: 176 of 272 expressible (from 164); nothing waits on the
  trade now (three of its rows wait on other mechanics as well).
  Measured over seeds 0–19, organs planted at tick 0
  (`tests/mutualism_share.rs`): the fungus gains (median 140 with a
  working partner, 98 to 110 without one or against a cheater), but
  the plant loses (231.5 with its partner against 349.5 with the rule
  and no organs), because the played world's plants are not short of
  soil, so the soil they are given does not repay the tissue they pay.
  D39's test fails for the plant side, untuned. Findings: a decomposer
  line has no recipe, so it cannot take a part at a boundary or by
  drift, and the fungus organ was planted by editing bodies; a rule
  set with nothing using it still moves a line's median by up to 80
  (base 269.5, guard 325.5, mutualism unplanted 349.5), a shifted draw
  stream, which is the measurements' noise floor. No pin moved.
  Suites: sim 1296, Mesocosm 310, Eponym and root checks pass.

- 2026-11-13: defence and counter-defence (D39 model 2), as an optional
  rule, off by default (`Founding.guard`, `ecology/guard.rs`; Mesocosm
  `--guard`). Armour withholds part of a bite against a mouth's attack
  and the withheld matter stays in the prey; spines wound the biter
  unless it tolerates them or pierces as hard; a secreting body
  wounds whatever eats it unless the eater clears toxin; every guard
  cell pays rent beside upkeep. With the repertoire, armour, spine and
  gland parts and attack mouths lower into kinds; a detox organ grants
  toxin tolerance. Catalog: 164 of 272 expressible (from 150); contact
  harm waits on nothing. Measured over seeds 0–19, defences planted at
  tick 0 (`tests/defence_share.rs`): a toxic plant alone takes its
  grazer's median from 79 to 0; with a detox organ on the grazer it
  persists at 46 (D39's test passes for toxin); a spined plant barely
  matters (the spine holds little matter, so it is rarely bitten); a
  shelled grazer falls to 7.5, paying rent with no predator to resist.
  Unplanted, no line takes a defence at a boundary (0 of 154 turns): a
  boundary weighs a short span over which a defence only costs rent.
  No pin moved. Suites: sim 1284, Mesocosm 310, Eponym and root checks
  pass.

- 2026-11-13: D40 built, on in a new generated world (`Founding.inherit`,
  `inherit.rs`; Mesocosm `--no-inherit`). An A1 birth is the generic
  birth (`Effect::Birth`), which copies the parent; under the rule the
  child grows from the line's current recipe and keeps its parent's
  segment counts and absences wherever they still fit the recipe's
  range, matched by tagma position; a count outside the range takes
  the recipe's own. No draw, so both executions agree; the child's
  matter is still only the parent's provision. Repertoire's narrower
  regrowth now goes through the same function. A first build grew
  young from the recipe alone: every child identical, and drift, which
  averages members' bodies, stopped (recipes moved in 0 of 80 lines
  against 38). With the parent's variation kept, recipes move in 37 of
  80 and the spread of segment counts matches copying. A revision
  within a line's range is not inherited at once; drift moves it. No
  pin moved. Suites: sim 1262, Mesocosm 310, Eponym and root checks
  pass.

- 2026-11-13: food categories (D37), as an optional rule, off by
  default (`Founding.categories`, `ecology/categories.rs`; Mesocosm
  `--categories`). A plant part with no fixing cell (stalk, trunk,
  root) is tough; a mouth without grinding that bites it still eats and
  takes a wound (harm, not a smaller yield, so no matter is left
  without a stock). Dead matter is classed from what it came from:
  litter (soft plant), wood (tough plant), carrion (any other body,
  with spoilage's ages where both rules are set); a dead-matter mouth
  with no class limit eats all, and wood can rot every k-th tick. No
  class is stored. Dung is not built: A1 and stock meals keep the whole
  bite, so there is no remainder to class; 14 parts wait on a new
  `dung-stock` row. Port types moved to `process/port.rs`. Catalog:
  150 of 272 parts run (was 116). Measured, seeds 0 to 19, with rot,
  12 decomposer bites, spoilage and repertoire: tough tissue is about 3
  percent of plant matter eaten; bites on it harm 0.08 times per site
  per tick in the played world, which keeps 78 of 80 lines (79
  without); in the five-lineage web 5 lines end carrying a part,
  among them a grinding jaw. Suites: sim 1257, Mesocosm 310, Eponym
  and root checks pass.

- 2026-11-13: catalog parts reach lines by editing and drift (D37), as
  an optional rule, off by default (`Founding.repertoire`,
  `repertoire.rs`, `lineage/repertoire.rs`; Mesocosm `--repertoire`).
  The world lowers runnable catalog parts that act at the meal (about
  18: jaws, broad mouths, dead-stock mouths, a digestive enzyme, grip
  and contract limbs, a detox gut) into kinds with a box, cells and a
  port; a line of the same kingdom is offered them at the review and
  takes them at a boundary, scored by the same forked copy as every
  other candidate. No line is founded with one. Three changes beyond
  the brief make it work, all only under the rule: founded feeds
  admit whatever their mouth admits; a tolerance organ elsewhere on the
  body spares the mouth; and young grow from the line's recipe, because
  **an A1 birth clones its parent (821), so no revision, the existing
  ones included, has ever reached A1 young**. Measured, seeds 0 to 19,
  four boundaries 100 ticks apart, rot, 12 decomposer bites and
  spoilage: in the five-lineage web, 7 lines end carrying a part (11 of
  69 boundary turns took one), bites harm 223 times, and other lines
  eat 0.171 units of decomposer matter per site per tick (nought
  without the rule). In the played four-line world nothing changes:
  no unplayed animal line drifts. Armour, glands, parasites and roots
  are not lowered (no defence law, gland process or infect rule yet).
  Suites: sim 1233, Mesocosm 310, Eponym and root checks pass.

- 2026-11-13: D36 and D37's bite, as an optional rule, off by default
  (`Founding.spoilage`, `ecology/spoilage.rs`; Mesocosm `--spoilage`).
  A body records the tick it died; its flesh reads fresh, aged (30
  ticks) or toxic (100). A mouth that bites flesh it does not tolerate
  still eats, so matter moves and the budget stays closed, and takes a
  wound of 2 cells through the existing `harm::hurt`; living
  decomposer flesh is toxic to mouths without the tolerance. A jaw
  tolerates aged flesh (Mark's cats and scavengers), the dead-matter
  root tolerates everything; tolerance is read from the mouth's kind at
  the bite, so a mouth gained later by an edit or drift has it too.
  Unset, a mouth refuses as before. Numbers are placeholders. Catalog:
  15 more parts run (116 of 272). **It never fires in a founded
  world:** every founded consumer, the five-lineage web's predator and
  omnivore included, has a plant-matter mouth only, and the decomposer
  a dead-matter root (`mosaic::ports::seed` gives a jaw only to a long
  part under the head); seeds 0 to 19, harm events nought in every arm.
  So decomposers as prey waits on parts reaching lines by editing and
  drift (D37), next. Suites: sim 1222, Mesocosm 310, Eponym and root
  checks pass.

- 2026-11-13: the three catalogs as data (D37, D38), a prototype. In
  `shared/cosmograph/src/catalog/` with TOML datasheets under
  `datasheets/catalog/`: 80 traits, 68 effects, 272 parts (100 written,
  172 generated from trait by kingdom by effect and filtered), over
  the plant, animal, fungus and micro kingdoms. Nothing reads it in
  founding, generation or the tick, so no world changes. A part's
  status is derived: 101 run on rules the sim has, 155 wait on a named
  missing rule, 16 on a process the registry lacks. Parts waiting, by
  rule (overlapping): dead matter in classes 32, a mouth for tough
  matter 31, nutrient-for-sugar trade 15, harm on contact 13, harm on a
  bite (D36, D37) 12, reading a signal 11, poisoning the soil 10, bite
  mode 8, long-range dispersal 8, refuge 8, host immunity 7, host
  transmission 7, a scarce nutrient 7, soil depth 7, flesh ageing 6,
  disturbance 5, seed carrying 4, concealment 2, gut symbiont 2,
  pollination 2, flight 1. Proposed processes: dig, fix-nutrient,
  infect, lure, conceal, display. Data shapes follow
  `2026-11-13_effects_prior_art_brief.md` (gates with an inverted
  tolerance condition, integer timing, unlocks, attack and defence
  strengths); no row or value is copied. All values are placeholders.
  Sim suite 1210 passing; Mesocosm, Eponym and root checks pass.

- 2026-11-13: D33, two parts of three. Rot is on for a new generated
  world (`WorldRules::generated`, `--no-rot`; an older save without the
  field reads as off). Decomposers are faster: `Rot.decomposer_bites`
  copies a decomposer's feeding, and Mesocosm founds with 12
  (`DECOMPOSER_BITES`). Seeds 0 to 7, 600 ticks: the decomposers' share
  of dead matter goes from 50 to 64 percent, their median from 72 to
  112, no line lost. **Decomposers as prey is not delivered.**
  `Role::eats` now lets predators and omnivores eat decomposers, but a
  bodied founding clears that list (`bodied/feeding.rs`): a mouth eats
  what its intake port admits, and no port admits decomposer matter.
  Measured decomposer matter eaten is nought in every arm
  (`tests/corpse_share.rs`); the played world has no predator, and in
  the five-lineage web the predator and omnivore die out in all 8
  seeds. Mark's direction (2026-11-13): their flesh may be toxic, with
  a specific role that can process it; not yet ruled. Also fixed a
  test helper's digest formatting broken by a dependency update.
  Suites: sim 1201, Mesocosm 310, Eponym and root checks pass.

- 2026-11-12: rot built as an optional rule, unset by default.
  `Founding.rot` (`ecology/rot.rs`, default rate 1/50 with a floor of
  one unit) adds a process per lineage that moves a dead body's matter
  to the site's `world:soil`, after the meals, so a decomposer eats
  first; `Effect::Rot` gained an optional `into`. Mesocosm has `--rot`,
  off by default. No pin moved; the budget stays closed. Measured on
  the played A1 world with the brake and limits. To tick 600, seeds 0
  to 19: three seeds lose a line with or without rot (14 saved, 15
  lost); dead matter falls from 41% to 19% of the total and soil rises
  from 24% to 33%; the decomposers' median count falls from 101 to 72.
  To tick 2000, seeds 0 to 9: without rot 17 of 40 lines live, the
  median counts are 1.5, 0, 3.5 and 6.5, and 75% of matter is dead;
  with rot 30 of 40 live, at 21, 43, 37.5 and 121, with 31% dead. Rates
  of 1/200, 1/50 and 1/20 are the same rule here, since a body holds
  about ten units and the floor decides. Sim 1200 and Mesocosm 310 pass.
- 2026-11-12: the matter budget read. `Simulation::budget()`
  (`ecology/budget.rs`) totals matter by reservoir without changing
  state; the ignored `tests/ledger_budget.rs` samples it every 50 ticks
  and attributes each change from the existing flow record. On the
  played A1 world, seeds 0 to 9 to tick 600, with the brake and limits:
  the grand total is the same at every sample on every seed (about
  20,100 to 20,300), nothing issued and nothing lost. Matter is closed,
  as Mark said; light credits energy, not matter. What moves is where it
  sits: soil falls from 82% to between 1% and 47%, and dead bodies hold
  28% to 68% by tick 600. A dead body keeps its matter until a
  decomposer eats it; no law declares rot. The climate's strain was not
  in this founding, so whether it destroys matter is unmeasured. Sim
  1193 and Mesocosm 310 pass; no pin moved.
- 2026-11-12: D26 built. The climate's three strain rates are a
  thirtieth of the first cut (`strain` 1/300, `drought` 1/600, `dim`
  1/150,000); the climate stays off by default and no pin moved. At the
  first cut, seeds 0 to 39 with Mesocosm's defaults plus `--climate`:
  18 founded and 2 kept the played line to tick 600; heat was 97% of
  the matter charged and water charged nothing. At a thirtieth: 39
  founded, 38 kept the played line (climate off: 39 and 37), and 19 of
  20 on seeds 40 to 59 (off: 20). The played line runs lower with the
  climate on (mean 61 against 70 at tick 600). Measured by the ignored
  `climate_survival` test in `mesocosm-genet`, through the real
  founding path. Sim 1192 and Mesocosm 310 pass.
- 2026-11-12: D27 built. `limits::apply` gates decomposers too;
  `Limits.decomposer_ceiling` (default ten times the founding share) and
  `spare_decomposers` are new and absent from the wire when unset;
  `WorldRules::generated` turns limits on and `--no-limits` turns them
  off. No pin moved. Measured on the played A1 world with the crowding
  brake, seeds 0 to 19 to tick 600, seeds losing a line: no limits 2 (12,
  14); limits with decomposers spared 3 (10, 12, 14); decomposers at ten
  times 3 (the same); at three times 4 (3, 10, 12, 19, and 14 lives).
  Median peaks without and with limits: grazers 299 and 145, decomposers
  300 and 200, producers 292 and 378. Finding: limits halve the grazers'
  peaks and cost one seed a producer (10); every line lost but seed 14's
  grazers is a producer. Played battery 20 of 20 in every arm.
- 2026-11-12: Mark ruled the choices and questions (D17 to D31). Owed to
  build from them, none started: regard-gated holding (D18); water and
  light offsets for the world-class holder (D19); micro lineages as
  surfaces (D20); dormant ageing by mass (D21); drift carried over a rule
  edit (D22); the dramatis persona (D23); trust from needs kept met
  (D24); eating weighed against moving (D25); the climate's survival
  target (D26); limits on by default with decomposers (D27); fuse,
  switch, accrete and radial symmetry (D29); switch costs and plasmid
  resets (D30); duration and event conditions (D31).
- 2026-11-11: edible matter per head, read and tried (Mark's
  direction). `Simulation::edible_matter` sums what a feed's admitted
  resident holders hold at the eater's site (`src/targets/edible.rs`),
  once a site a pass (`EdibleCache`); `Query::EdiblePerHead` sets it
  against the lineage's heads; `Limits.stocked` (unset by default)
  makes a consumer's birth require `k` feeding periods of demand. No
  pin moved. Trial, `tests/limits_stocked.rs`, played A1 without
  dormancy, seeds 3, 5, 9, 11, 17 to tick 600. Finding: in A1 matter
  and headcount fall together (about 8 matter a plant), so the reading
  gives no warning the headcount lacks; on seed 9 matter per grazer
  falls below 4 periods of demand at tick 180, after the producers'
  crash at 156. Gated grazers do stop breeding, mostly before producer
  tissue bottoms, but deaths go on: lower peaks, earlier and deeper
  collapses, no better than the ceiling alone at 600. Under dormancy
  `k` of 2 or 4 leaves seed 9 healthy and 8 starves it. Battery:
  ceiling 20/20; with `k` 1 or 2, 19/20 (seed 12); 4, 18/20; 8, 19/20;
  `stocked` alone at 2 or 4, 20/20. Owed: a world where holders outlast
  their tissue (grazed-down reserves), the case the reading is for.
- 2026-11-11: plant readings once a site a pass, the sun once a tick
  (Mark's direction). `Frame` keeps a pass-local memo of a site's
  light, soil and plant count (`PlantCache`, after `BooksCache`), and
  `Simulation` keeps the tick's sun intensity keyed by the tick and the
  sun's rules. Exact: `tests/exact_memo.rs` pins state and history
  hashes taken with the memo off, for the seed-9 A1 world under flat
  dormancy to tick 300 and a world-time sensing world to tick 5000, in
  both executions. Gain: the producers' passes about halve (seed 9 to
  300: produce-3 655 to 313 ms), 6 of 100 off the run's wall time;
  nothing measurable in the world-time web or for sunlight, whose span
  is its acts. Finding: the feeding plans (`feed-1`, `feed-2`, about
  400 and 220 ms) are now the larger cost.
- 2026-11-11: the crowding brake is the default. A new generated A1
  world in Mesocosm founds with `Dormancy::flat()`; `--no-dormancy`
  founds without it, to the digest the old default gave; `--dormancy`
  is kept as an alias. `WorldRules::default()` still means nothing
  chosen, so saved setups load as they were saved. No pin moved. The
  founding witness passes on 120 of seeds 0 to 119 either way. Through
  the binary's startup path, default flags, all four lines live at
  tick 600 on seeds 3, 5, 9, 11 and 17. A1 battery under flat
  dormancy: played 20/20; bodied 19/20 (seed 12 dies out at tick 140;
  20/20 without); bare cannot found it. `startup.rs`'s tests moved to
  `startup_tests.rs`. Owed: bodied seed 12.
- 2026-11-11: Mark's direction, shared resource readings in the sim.
  To build: the plant count and light and soil shares computed once a
  site a pass, and the sun's intensity once a tick, with no state or
  history hash moving; an edible-matter reading beside `FoodPerHead`,
  set against demand over a feeding period, tried on a seeded run
  where tissue runs down while plant counts stay high. Later
  candidates, not started: light competition within a site; a scent
  strength field, a shared CPU field compared with Burn.
- 2026-11-11: producers that share ground take turns. `Process.turn`
  names a turn group (unset, hash-neutral); the schedule orders passes
  by due tick, priority, turn rank, identity, and a group's rank turns
  by the occasion it falls due (`schedule/turn.rs`). The ecology sets
  it on every `ecology:produce-{i}` where a founding has more than one
  producer. Pins: the seed-9 genesis digest moved (`1b1f7de7…`);
  `golden_bodies` and Mesocosm's did not. `tests/upkeep_rate.rs`'s
  growth floor went from 98 to 96 of 100: with both producers drawing,
  soil runs short at some sites from about tick 8. Finding: taking
  turns ends the privilege but not the exclusion. Without dormancy the
  second producer now lives on four of five seeds and the first dies
  instead by about tick 450 (seed 9 at 600: 0, 3, 222, 167; was 0, 0,
  2, 0), with or without `--limits`; whoever is ahead when the soil
  runs out keeps it. With flat dormancy both live at 600 on all five
  seeds. Battery unchanged: played and bodied 20/20, bare 10/20.
  Controls: `tests/turns.rs`, `tests/producer_turns.rs`. Next: the
  crowding brake as A1's default.
- 2026-11-11: why the second producer dies (diagnosis only,
  `tests/producer_pair_diagnosis.rs`). Finding: it starves of soil, and
  it is the second because of its process id. Both producers boom and
  lock the soil in bodies; their growth passes share a period and a
  priority, the scheduler breaks the tie by id, and each pass reads the
  tick as it began, so `ecology:produce-0` takes the soil that returns
  and L3 gets what is left. Nearly all L3 deaths are starvation; light
  is never short. Arms on seeds 3, 9 and 11: L3's growth at priority -1
  and nothing else flips it (L0 dies, L3 lives); swapping lifespans,
  removing grazers, hazard or age changes nothing; either producer
  alone survives its own boom and crash. Flat dormancy rescues both
  because seeds wake only under a crowding limit, so no boom locks the
  soil. Owed: a ruling on the fix (share the soil between producers of
  a role, or make the crowding brake part of A1).
- 2026-11-11: limits on consumers of the living, opt-in
  (`Founding.limits`, `ecology/limits.rs`, Mesocosm `--limits`). A
  consumer feeds only while it holds less than 12 and bears young only
  where fewer than three times its founding share per site stand.
  Unset, nothing founds or hashes differently; no pin moved. Measured
  on the played A1 world, seeds 3, 5, 9, 11 and 17 to tick 600
  (`tests/limits_measure.rs`). The ceiling does the work: grazer peaks
  fall by half or more (seed 9: 553 to 101) and, without dormancy, the
  first producer, the grazer and the decomposer live at 600 on all
  five seeds, where seed 9 was down to two decomposers. The fullness
  gate is nearly inert: alone it changes almost nothing. Finding: the
  second producer (L3) dies by about tick 200 on every seed without
  dormancy, under all 16 settings and with no limits, so it is not the
  grazers; it looks like one producer crowding out the other. With
  dormancy all four lines live at 600 on every seed and setting.
  Played battery with the default: 20/20. Owed: why L3 loses; bodied
  and bare batteries under the limits.
- 2026-11-11: A1's decomposers live. Finding: they never ate in a played
  world. A played founding gives every lineage hunger-driven moves at
  priority 0, some of a tick, so a hungry body moved at every decision
  and its meal, at priority 10, found it in transit: no target on every
  attempt. Before upkeep became a rate most never paid, which hid it.
  Also no dead matter exists before the first hazard deaths at tick 60,
  and a reserve of 10 paid every 5 ticks ends at 50. Changed, A1 and
  decomposers only (`Rates::{upkeep_period, feed_period,
  feed_priority}` by role): upkeep every 10, a meal due at every
  decision, the meal before the moves. Raising the moves' priority
  instead was tried and reverted: a played choice scores by priority.
  Pins: the seed-9 genesis digest moved (`ba2e4013…`); the climate
  test's seed moved 76 to 3, and many more seeds now found under the
  climate; `golden_bodies` did not move. Control:
  `tests/decomposer_start.rs`. Seed 9 with flat dormancy at tick 600:
  102, 170, 135, 135 (L0 to L3); all four lines live at 600 on seeds 3,
  5, 9, 11 and 17. Without dormancy the world lasts to 600 with two
  decomposers left, was extinct at 356. A1 battery: played and bodied
  20/20, bare 8 to 10. Finding: the decomposer line swings (39 at tick
  200, 259 at 450 on seed 9).
- 2026-11-11: upkeep and a producer's growth are rates. Both were chosen
  acts, so in a played world they ran only for members due by
  `(tick + id) % decides` on top of the body's clock: about a fifth of
  producers paid, and they grew at a tenth of the design rate. Both are
  now `Causation::Transition` (D16), and the mass-law copies, dormant
  upkeep and world-time clones inherit it. A played member's upkeep is
  free of its choice, so a fed member due to choose eats instead of
  paying, and upkeep is no longer scored, credited or offered as an act.
  Pins: the seed-9 genesis digest in `reproduction.rs` moved
  (`7587614a…`); `golden_bodies` and Mesocosm's did not. Tests that
  needed upkeep as a competing act author it as a choice
  (`chosen_upkeep`). Control: `tests/upkeep_rate.rs`, every due body
  pays and every due producer grows. A1 battery, seeds 0 to 19 to tick
  180: played 20/20 as before, bodied 13 to 20, bare 1 to 8. Seed 9
  played: all extinct at 356, was 246; producers now boom (L0 peaks
  1,598 at tick 91) and crash, grazers follow. With `Dormancy::flat()`
  both producers and the grazer live at 600. Finding: decomposers die
  to the last body at tick 50 in both, where they lasted to about 200;
  all 128 now pay and the litter does not keep them. Owed: the
  decomposer's numbers; the matrix and the sensing and proportions
  gates were not rerun.
- 2026-11-11: the rule flags work in the real binary, and a held microbe
  shows. Finding: `--regard`, `--exertion`, `--drift`, `--draft`,
  `--sheet`, `--rounds-rules`, `--learning`, `--hosting` and `--climate`
  had never founded through the binary. The native admission diffs the
  offered genesis against one regenerated from the founding and wants
  evidence for each changed definition; these flags edited rules after
  generation, and their tests went through the bench path, which has no
  admission. Only `--mass-law` and `--dormancy`, being founding fields,
  passed. Fixed without loosening the check: `GeneratedBasis::declared`
  lays the product's declared rules over the regenerated basis, the
  rules (`WorldRules`, now in `mesocosm-runtime`) travel in the `Setup`,
  and an undeclared rule still fails. Tests in `founding_tests.rs` go
  through `startup::configured`, the binary's own path, one per flag.
  Also fixed: `--rounds-rules` dropped flags given before it; a loss
  answered with an heir out of sight stalled the loop; a holder who lost
  its body could be asked a question with no answer; `--unchosen-seed`
  now tries the next candidate when a witness is incomplete; `--curve`
  stops with a reason at a question the demo cannot answer. Every flag
  but climate founds on seed 9 (exertion on seed 3) and runs to tick 180.
  Finding: `--climate` founds on 3 seeds of 120 and the played line dies
  before 120 steps on each; the default climate's temperature strain
  kills most A1 lineages inside the 60-tick witness. Views: the minimap
  rings a site where a held surface lies and marks one where bodies
  carry it, with a legend row; carrying bodies are tinted in the scene;
  "N seeds banked" shows in vitals and the continuation pane. Owed: the
  climate's numbers; a look at the marks and tint in a window.
- 2026-11-11: propagules under the flat rate sets, and why the played world
  dies. `Founding.dormancy` now works for bodied Stock and A1 worlds
  (`ecology/dormant.rs`, shared with world time): a producer's birth lays
  a seed of the lineage's drawn share on its parts, the parent's gate
  moving with it; dormant upkeep is a transition at a tenth of the active
  rate; a seed wakes by a keyed draw each season of 40 ticks where its
  site is habitable and holds fewer producers than `12 * share / 10`,
  and waking renews its age, since a flat body dies of age counted from
  birth. Mesocosm takes `--dormancy`. Thirteen controls. Diagnosis, kept
  as ignored tests in `tests/played_world_decay.rs`: the played A1 world
  (two producers, the played grazer, a decomposer, no predator) dies of
  grazer overshoot. Grazers go from 32 to about 190 in a hundred ticks
  and eat producers faster than they grow; producers fall under their
  birth gate and age out by tick 157 to 177, grazers by 246, on four
  seeds of five, in both executions and in the piloted bench. Soil is
  not short: 81% of matter ends as unused soil. A grazer fed a third as
  often lasts to 431, a world without the grazer to 557; the mass law,
  doubled upkeep periods and four times the soil change nothing. With
  dormancy on, producers return from the bank and one lineage still
  lives at tick 600, but the grazer and decomposer still die: dormancy
  alone does not carry the world. A1 was qualified for 180 ticks only.
  Findings: in a played world a body pays a chosen process only when
  its own clock meets its lineage's decision clock, so about one
  producer in five and one grazer in two ever pay upkeep; and
  `--hosting` fails the A1 witness check in the real binary. Owed: a
  limit on the grazer (1192's second step); the upkeep alignment; the
  hosting fix; "seeds banked" in a view.
- 2026-11-10: members' learning credits a delayed reward, and `--learning`
  runs on a generated world. A member's delta gains a weight per kind of
  act (by process), added to that act's score in the need terms' units, so
  an act with no need term, a move, can be learned. An act that did not
  better the member at once stays pending; an act that betters it within
  `horizon` (12 ticks) credits the pending one, and a pending act whose
  horizon passes is marked down. The first unpaid act holds the pending
  place until it is credited or lapses: letting a later one replace it
  gave the credit to the upkeep paid on arrival, never the move. In the
  delayed-reward task over twelve seeds a learner left home for the
  paying site 120 times and elsewhere 23, where a twin without learning,
  and one with no horizon, went 69 and 34; the test asserts the gain. So
  M3.6's two named tasks both pass. Rows do not grow with the rule on.
  Mesocosm's `--learning` founds the unvaried policy for every lineage
  that decides; a founded policy alone leaves a 200-tick run as it was,
  and learning then changes it. Twenty-four controls. Owed: a route that
  reaches food by luck inside the horizon is credited; a move's weight is
  per route, not per kind of move; the boundary with one candidate
  policy, untested; and what the first cut already owed.
- 2026-11-10: the mass law built, first cut (D16's third fundament, second
  half; case 1148; the sim plan's S10.2 scaling slice). `Founding.mass_law`,
  unset by default, layers on the flat Stock and A1 rates at founding. A
  lineage's adult mass is its sheet's mass (1215); the reference is the
  world's median, recorded in the rule. Upkeep, meals and a producer's
  growth scale by mass to the three-quarter power; birth spacing, the age
  gates of maturity and lifespan, and the hazard's rate by the
  one-quarter power; each factor is kept between a quarter and four
  times; walking speed is untouched. A lineage at the reference has the
  flat world's processes byte for byte. `readings::mass_law` reports each
  line's mass and factors; Mesocosm takes `--mass-law`. Eight controls;
  no pinned hash moved. Finding: the seed-9 played A1 world, run
  unpiloted for 300 ticks, is extinct in every lineage with the law off
  and on alike; the law changes who lasts longest, not the outcome.
  Owed: a temperature term (S10.2); the aligned-diet meal partition and
  bodiless lineages, which stay flat; the two-year bar rerun under the
  law (1166); the reading on the sheet.
- 2026-11-10: the fundaments wired into Mesocosm. `--hosting` sets the
  hosting rule and seeds a microbe to hold: `lineage:micro`, with the rot
  and enter genes, 24 of matter taken from the soil at the played region's
  first site, declared in the genesis and made a surface's stock by two
  logged commands, world matter unchanged. `--turn N` bounds the climate
  shift (with `--climate`); `--learning` sets members' learning. The loop
  answers `Hold`, `Unhold`, `Steer` and `Turn`; its reading carries the
  held lines and what may be held; a holder with no body is admitted and
  takes the watcher's round, which runs the clock, the ending and the
  boundary for every line, with the held lineage's happenings appended. A
  held surface's end no longer ends the played line. Keys 1 to 4 switch
  rot, feed, leak and enter; 9 and 0 lower and raise the shift; the
  lineage-ended choice offers "hold" rows. `mesocosm-views::held` gives the
  words. Sixteen controls, among them reload and replay for a body-less
  holder. Owed: `--learning` has no world to run in, since no generated
  Mesocosm world founds a lineage policy; nothing draws a surface in the
  scene; the keys are tested as functions, not in the window; dormancy,
  which needs world-time rates.
- 2026-11-10: members' learning built, first cut (D16's fourth fundament;
  cases 1051, 1058; overlay plan M3.6). `Directing.learning`, unset by
  default and needing a founded policy, gives each member a delta on its
  lineage's drives (`Entity.learned`, by need). After any act its policy
  chose, nudged or not, the member reads whether the act served it as a
  nudged act is read, and moves the delta on the needs that pressed: up
  if served, down if not, twice as far while young, within a bound. The
  delta is added to the drives its policy is expressed with, fades by
  whole spans worked out when read, and a third passes to a child from
  the one parent a birth shows. A member is lifted to its own row only
  when its delta changes; equal histories merge back. Fifteen controls.
  The player-demonstration task passes: a critter nudged to feed six
  times goes on feeding un-nudged, where a never-nudged twin and a
  nudged twin without learning do not. The delayed-reward task does not:
  a move that pays on arrival is not credited, since the reading is
  taken as the act ends and a move's score has no need term; the test
  asserts that limit. So M3.6's done-condition is half met. Owed: a
  pending credit settled when wellbeing next improves, with a score term
  for acts that feed nothing directly (the plan's sensed target features
  and persistent intention); imitation of kin and teaching (1053); trust
  per kind of direction; folding deltas into the lineage at the
  boundary; a maturity the lineage states, where today it is read from
  the age gate on a birth process and the default ecology has none, so
  nobody there is young.
- 2026-11-10: the handle built in the sim (D16's second fundament; cases
  1216, 1221, 1223, 1224). A participant holds a lineage that has no critter
  to take: `Command::Hold` and `Unhold` keep `Lineage.held`, for a surface
  lineage or a world-class one, several holders allowed; a critter lineage
  is refused, being taken. `Command::Steer` is a gene switch that checks
  the holder, then does what `spread::Switch` does. `Command::Turn` sets a
  shift on the climate kept in world state (`State.turn`), within the bound
  `Climate.turn` states, for the holder of a world-class lineage;
  temperature and the strain bodies owe read it. A round runs for a holder
  with no body: the clock advances a round's pace and the round returns
  `Happening::Surfaced` for a held surface's events (reached, left,
  brimmed, host died, met), `LineageEnded` when it first holds no matter
  anywhere, and `Happening::Raised` for a world-class holder; a player
  with a critter and a hold gets both. `Interim::ahead` works for a holder.
  `readings::held` and `holdable` report a held surface and what may be
  held; a held lineage is known. `history.rs`'s dispatch moved to
  `history/dispatch.rs`. Twenty controls; no pinned hash moved. Owed: the
  boundary for a body-less round (no adaptation, span or condition there
  yet, only through `ahead`); the crowd's strain reading, which has no
  state and sees no shift; colony play, which has no castes, trails or
  calls to stand on; and all of it in Mesocosm's loop, keys and views.
- 2026-11-10: dormant propagules built (D16's third fundament, first half;
  cases 1192 to 1197; the sim plan's S10.2 first slice). `Founding.dormancy`,
  unset by default and for world-time worlds with sensing bodies only, makes
  a producer's young a propagule: a body carrying `stage:dormant` whose
  matter is banked whole in its root store. Every other process skips it at
  the filed gates; it is left out of crowding, member counts, feed targets,
  diet counts, standing, heirs and starts, and counts as a member so its
  lineage is not extinct; `readings::propagules` reports the bank apart.
  Three processes run for it alone: upkeep to the soil at a tenth of the
  active rate, death when its matter is spent, and waking by a keyed draw
  each season where the light share covers `3000 * 10 / share`. The seed
  share is drawn per lineage within the rule's range and kept in the rule
  by birth process, which a fork inherits with its cycle trait; a root's
  store of 20 seeds four at share 5 and one at share 20. Nine controls in
  `dormancy_tests.rs`, among them the lean interval beside a no-dormancy
  control with matter conserved, and the same seeds waking under both
  executions and a replay. No pinned hash moved. Owed: the flat rate sets
  Mesocosm's worlds use, which have no season to wake on; a woken seed's
  age, which still counts from when it was laid; the two-year bar rerun
  with dormancy on (1192); and the mass law itself (1148), the second half.
- 2026-11-10: hosts built (D16's first fundament; cases 1223, 1225, 1226).
  `Rules.hosting`, unset by default, gives a surface a turn every `period`
  ticks: with `gene:rot` it takes a site's detritus then soil, with
  `gene:feed` a living host's reserve then tissue, with `gene:leak` it gives
  to a host's reserve as far as there is room, with `gene:enter` it sends
  matter into the bodies residing at its site, and whatever its genes it is
  released to the site when its host is dead. Surface stock already counts
  in world matter, so each move is one unit for one and the turn is checked
  for conservation. Each move is a flow made by `hosting:*` naming the
  lineage of each side, so feeding and leaking reach regard through
  `dealings`. Hosting never kills: an emptied host starves by the existing
  process. Fourteen controls in `spread/hosting_tests.rs`, replay the same
  under both executions; no pinned hash moved. Owed: the crowd model, which
  refuses a world with the rule; a host with matter-bearing parts under
  test; a Mesocosm flag and a world that founds surfaces with these genes.
- 2026-11-10: LR8's first cut, what the sim can carry. A microbe here is a
  surface: matter under its lineage's key on sites, places and in hosts, no
  entity of its own, its traits gating its capacity. **A gene switch:**
  `spread::Command::Switch { lineage, on, off }` changes a surface lineage's
  traits in place, journalled as a strain fork is, re-running overflow where
  capacity falls (case 1223). **Surface events:** `spread::happened` reads,
  between two states, a surface reaching or leaving a substrate, brimming at
  its capacity, its host dying, and meeting another surface (1224). **World
  events:** `readings::world::raised` reads a lineage going extinct, a region
  falling, a site's soil running out, a lineage's matter doubling, and the
  year turning (1216). **Time flow:** `Interim::ahead(epochs)` runs the world
  to the Nth next boundary unwatched, every lineage adapting, on the
  deep-time path unchanged, logged so a save replays, and returns what was
  raised. The crowd model gained a matching switch. No existing test or pin
  moved. Owed, for want of anything in the sim to stand on: growth of a
  surface (nothing credits its matter); any effect between a surface and its
  host (infection, harm, aid, immunity, release at death); plasmids; playing
  a surface through the loop, which plays a critter and has nothing to take;
  a world-class player changing a cycle, the cycles being rules fixed at
  founding; and all of it in Mesocosm's saved loop and host, which neither
  draws nor asks about surfaces.
- 2026-11-10: LR7 built for what the sim can carry. **Why not:**
  `readings::unable` lists each Choice process a critter is not offered now
  with the reason the act path gives when it is tried; the chooser's
  `feasible` is now `infeasible(..).is_none()`, so the two cannot disagree
  (case 1233). **Abilities:** `readings::abilities` lists each function a
  body's living parts express, borrowed where only parts made mostly of
  another lineage's matter carry it, with the donors; a control shows a
  borrowed ability gone, and its act unable, once its part is lost (1243).
  **Exertion**, behind the world rule `rules.exertion` (unset by default; the
  host's `--exertion`): a body makes `ease` chosen acts a span at no cost,
  more by its share of contracting cells, and each act past that spends
  matter from its upkeep's accounts into the same soil, staged with the act;
  a body short of it still acts (1234). The count is `Entity.spent`, kept
  only under the rule. A lineage's own upkeep process never counts. No
  existing test or pin moved. Owed: six routes with nothing under them in the
  sim (hybridizing, since reproduction has one parent; horizontal transfer,
  since no genes move between strains; guise; symbiosis alongside and riding,
  since no body attaches to another; tools and farming; imitation and
  teaching, which wait on members' learning); exertion in the probe's crowd
  path, which keeps no count per member; the host showing why-not and
  abilities.
- 2026-11-10: LR6's third step, the grammar. A development may carry a
  `Grammar` (`rules/grammar.rs`): a seed of tagmata and rules applied in
  order, which `unfold` into the ordinary `recipe.tagmata` every reader
  already uses; a development with none is exactly as it was, and the golden
  digest is unmoved (the test gained one `grammar: None`). Rules: `Repeat`
  lengthens a run; `Branch` cuts its bearer into pieces of `every` segments
  chained tip to base, each whole piece bearing a side run `taper` shorter,
  to two levels, the second turned to the third axis so the lattice cannot
  collide; `Differentiate` splits a run and gives its far part a kind;
  `Allocate` caps the body's segments, shortening the longest runs first.
  `develop` is unchanged. Rule edits are review offers (`lineage/grammar.rs`):
  each parameter up or down, and a `Differentiate` for a learned kind the
  body lacks, costed and budgeted in a draft review, the add filtered by this
  round's meals. `bodied::tips` is a plant preset grown from its tips: a stem
  of 8 in pieces of 2, four side runs of 6 and twelve of 4 or 3, 72 segments
  and 152 parts, no boxes overlapping; it is wired into no founding. Controls
  in `rules/grammar/tests.rs`, `lineage/grammar_tests.rs` and
  `tests/grammar.rs`. Limits: branching past two levels and a facing along
  the bearer's axis are refused; non-overlap is guaranteed for bare segments
  and checked for the preset, not for an arbitrary grammar's borne parts; a
  tune that leaves the unfolded tagmata unchanged is still offered. Owed:
  radial symmetry (the geometry layer's), fuse, switch and accrete; a kingdom's
  bounds on the operators; drift over a grammar's parameters; a founding
  that uses the preset.
- 2026-11-10: LR6's first two steps. **A golden test**
  (`tests/golden_bodies.rs`), pinned on unchanged source before anything
  else: one digest over the bodies developed from the eight authored recipes
  and the lineages of five generated worlds, each at its recipe's counts and
  at three drawn somas. These bodies must not change. **Kingdom weights**,
  behind the world rule `rules.kingdoms` (unset by default): each kingdom
  pays a share of the ordinary price for a function's cells and none is
  refused (case 1232). `kingdoms::weighed` scales a part's price by the
  cell-weighted mean of its functions' weights; growth charges it (the price
  is spent to the soil and the part filled from the hand, so matter is
  conserved as before) and the draft's cost weighs each part's adult mass.
  What a body is and holds is untouched, and the golden digest holds with the
  rule set. First-cut weights: plants half for fixing and storing, double
  for contracting; animals half for contracting and sensing, double for
  fixing; fungi half for secreting and conducting.
- 2026-11-10: LR5 built without the persona, behind the world rule
  `directing.regard` (unset by default; the host's `--regard` sets it). A
  participant comes to know a lineage by playing it, by a fork, by their
  played line eating a part of it whole (`Lineage.ate`), by their played
  critter sharing a site with a living member, and by out-holding it at a
  boundary; the last two are `directing:knows` relations
  (`readings::known`). A lineage's regard for a participant
  (`Lineage.regard`, on the bond's scale, from `fresh` at a first dealing)
  rises with matter the played line's bodies give its bodies and falls with
  matter taken, read from the step's flows; a critter taken up starts its
  bond from it; a fork starts with a share of its parent's. Recording is one
  logged `Command::Regard` a step, so a run replays to the same hash.
  Mesocosm offers bodies of known lineages as well as visible ones. Controls
  in `directing/known_tests.rs`. No existing test or pin moved. In the worlds
  tested the only matter move between two lineages' bodies is a meal, so
  regard today falls for a lineage the player's line eats and rises for one
  that eats it; giving by any other route had to be planted. World-kingdom
  lineages are left out of meeting and outpacing. Owed: the persona (1227);
  benefit the sim cannot see (through the soil, pollinating, dispersing,
  cleaning); D6's kin cohort, which regard now makes possible.
- 2026-11-10: the host offers starts. The lineage-ended and watching choice
  gains a row per start after the other bodies and before Watch and New
  World, reading "<lineage> at site N" or "<lineage> toward site N (a
  journey)"; Enter sends `LoopAnswer::Start`. The panel shows only the
  selected row, so a fuller picker that draws every row is owed, as are start
  rows in the runtime's own offered list (`endpoint.rs`). The window was not
  run, and no test drives Enter to an admitted start through the runtime.
- 2026-11-10: three follow-ons. **The drift moves absence odds:** under the
  drift rule a member records what it drew absent (`Entity.absent`, empty and
  unserialized otherwise), and `drift::development` moves `recipe.absence` to
  the weighted frequency of absences drawn over tagmata that could have
  lacked one (`development::may_lack`), as a reduced fraction. It moves only
  where some group in the world has a recorded absence: a world whose rule
  was set after its members were drawn carries no records, and would
  otherwise read as nobody lacking anything. So a world where truly nobody
  drew one never falls to zero odds; owed. **Starts when changing lineage:**
  `LoopReading.starts` lists each offered lineage's starts, range then
  walkable fringe, and `LoopAnswer::Start` takes one, nudging the body toward
  a fringe site; the host has no picker for them yet. **A met condition, end
  to end** (`tests/round_endings.rs`): under waiting with no call, a real
  forward-copy par, then a dev arrival of a body of the played line holding
  matter, then `ConditionMet`, the boundary and the Epoch hold with its
  review, validated after a save and restore; the par clears and a fresh one
  is set next epoch. Nudges could not beat the copy in that fixture, whose
  standing is static. No existing test or pin moved.
- 2026-11-10: LR4.2 completed for water and light (D14), and the crowd path
  fixed. `climate::thirst` is the least water a body is comfortable with,
  falling with its share of store cells; `climate::light` the light it
  needs, rising with its share of fixing cells, on the ecology's sunlight
  credit as it is staged for a site. The one `climate:strain` process now
  spends the sum of three parts (temperature, drought, dim light), each at
  its own rate and accumulating exactly, so the parts add. At the first-cut
  rates a fully fixing body pays about 37 matter through one night. The
  crowd's acts carry the genesis seed, so a bin pays what its members pay one
  by one (`probe/climate_tests.rs`); a whole-run crowd against exact
  comparison is not possible in the body world, where the two already differ
  by breeding draws. The sheet carries `water` and `light`. The knowing and
  notes methods moved to `simulation/knowing.rs`, leaving `simulation.rs` at
  476 lines. The host takes `--climate`. No existing assertion or pin moved.
- 2026-11-09: LR4.2 built for temperature, behind the world rule
  `rules.climate` (unset by default; unserialized when unset, so genesis and
  hashes are as before). `climate.rs`: `temperature` is a pure function of
  the rules, the seed, a site and the tick: a base, less a poleward term from
  the site's latitude, less a lapse for its height (its elevation less its
  water), plus an integer seasonal wave over the sun's year, opposite across
  the equator, plus a seeded weather draw per site and spell (D15). `band`
  centres a comfort band that falls a set number of degrees for each doubling
  of adult mass, shifted by the recipe's heritable `Development.comfort`
  (D14); `strain` is the degrees outside it. A world with the rule gains one
  `climate:strain-{i}` process beside each lineage's upkeep, spending
  `Reading::Strain` at the rule's rate into the same soil, the fraction
  accumulating exactly; a body short of it pays what it has and nothing is
  refused (D13). The sheet carries the band, and the board shows it moving.
  Controls in `climate_tests.rs`: the rule unset leaving genesis as it was;
  purity; each driver alone; the band by mass and offset; strain paid by the
  stated amount, arriving in the soil with world matter conserved; nothing
  paid inside the band; a run replaying to the same hash. No existing test or
  pin moved. The rule's numbers are a first cut to tune.
- 2026-11-09: the host is wired (`mesocosm-genet`), checked by build, tests
  and the help text only: the window was not run. Flags: `--rounds
  capped|waiting|continuous`, `--condition`, `--drift`, `--draft`, `--sheet`
  and `--rounds-rules` for all three rules, refused where `--start` is. Keys:
  D calls the round, A extends a capped one, H forfeits; a refusal shows as a
  notice. At a loss Tab moves among the heirs and Enter takes the chosen one,
  where only the first was offered. The vitals panel shows the round's state
  and the par; the board row shows an offer's cost against the budget beside
  the sheet's difference. `Runtime::set_rounds` sets the loop's settings,
  which a configured run otherwise refuses. A waiting span counts from
  startup. Owed for LR4h: the played check itself, and the keys' path through
  the window.
- 2026-11-09: LR4.1 built, behind the world rule `directing.sheet` (off by
  default). `lineage/sheet.rs`: `sheet::of` develops the full recipe's body,
  builds an adult of the lineage from it as a birth does but unvaried, and
  reads its adult mass, speed (where the world has speed rules), reach,
  clutch, trophic reading, feeding mode, cells by function, the systems it
  realises, and its upkeep where the world prices upkeep by the body (the
  `body:upkeep` process's amount evaluated on the filled adult; none under
  the flat rate). It runs no simulation. The review and each offer that
  revises the recipe carry a sheet; Mesocosm's loop reading carries them, and
  the board's preview shows the difference as signed changes
  (`mesocosm_views::sheet_words`). Controls: seven in
  `lineage/sheet_tests.rs` (the rule unset; purity; the mass agreeing with the
  draft's cost; a preview equalling the sheet after commit; hand checks; the
  upkeep equalling what the real process charges a grown member), two in
  `mesocosm-views`, one in `tests/round_endings.rs`. No existing test or pin
  moved. Not body-derived in the sim, so not on the sheet: smell range (a
  per-lineage rule number), dispersal (processes and site conditions) and
  force (no function). Owed: LR4.2, tolerances.
- 2026-11-09: LR3 built, behind the world rule `directing.draft` (unset by
  default; set, its `share` is the budget's, a half). `lineage/draft.rs`:
  `needed` is one meal, plus one for another kingdom, plus none, one or two
  as the donor is kin, a distant relation or unrelated, less one where the
  kind carries only functions the eater's recipe already has kinds for,
  never below one (D10); `learn` counts whole meals per kind on the lineage
  (`Lineage.meals`: count, the least needed, the last tick) and adds the kind
  to the lexicon at the needed count; every lesson path, the staged meal, the
  graft and the coarse ones, now carries the donor's lineage and goes through
  it. `Review::of_draft_using` given the tick the round began offers a
  variant only for kinds eaten whole since, each with its `cost`, the adult
  mass it adds to a grown body, against `Review.budget`, the share of the
  average member's holdings (D11); an offer over it is refused with the
  cost, the budget and the shortfall. One offer is committed, as before
  (D12). Mesocosm passes the round's first tick in survival mode and none in
  creative, which offers the whole lexicon unbudgeted; a saved review is
  re-read the same way. Unplayed lines' candidates are as they were.
  Controls: eight in `lineage/draft_tests.rs`, three in
  `tests/incorporation/draft.rs` (a real staged meal counted against its
  donor; a run with a meal replaying to the same hash), one in
  `tests/round_endings.rs`. No existing test or pin moved. Owed: a product
  switch for the rule, with LR4h; yields beyond part kinds (minerals,
  compounds, genes), which the sim has no stock of yet.
- 2026-11-09: LR2 built. `lineage/drift.rs`: `weights` gives each living
  group its count plus the offspring its first member bore since the epoch
  began; `development` moves each tagma's segments to the members' weighted
  mean of what they drew, and `policy` each weight to the mean of what they
  express; `commands` yields a `Revise` and a `Policy` where they moved, and
  nothing unless the world's `directing.drift` rule is set (off by default).
  `boundary::adapt_since_using` commits a line's drift before its candidates
  are gathered and scored, and the interim loop commits the played line's at
  the boundary, so its review reads the moved template. Ten controls in
  `lineage/drift_tests.rs`: the rule off; no variation, hashing as the rule
  off does; the weights; a planted variant moving the template by the exact
  weighted mean, further with more offspring; equal pulls cancelling; an exact
  half rounding toward the value held; the policy's weights; the drift
  committed before scoring; the played line drifting; a run with the rule on
  replaying to the same hash. Measured: one lineage of 600 members takes
  about half a millisecond a boundary (`drift_cost`, development only). No
  existing test or pin moved. Owed: a product switch for the rule, with LR4h;
  the recipe's absence odds, which no member records a draw of.
- 2026-11-09: LR1.4's controls, in `lineage/tests.rs`: with the played
  member's site lost and one group of the line alive at another site, the
  review still offers an edit and committing it revises the line; with no
  body of the line left every offer but the status quo is refused, "no body
  of the line is left". Owed: the dormant-propagule control, on `sim` S10.2.
- 2026-11-09: LR1.3 built, in the sim and Mesocosm's saved loop. The sim's
  loop carries `interim::Ending` (wait, since, call, extend, forfeit, par):
  left at its default the boundary fires on the epoch's tick count as
  before; waiting holds it for a call once the span has passed; an extension
  skips one timed boundary; a forfeit or a met condition fires it at once
  (`SpanPassed`, `ConditionMet`). `boundary::par` grows a copy a span, left to
  itself, and returns the most matter the lineage holds in it (D8);
  `par_using` does so through a product's clock. Mesocosm's `LoopSettings`
  gain `rounds` (capped by default, waiting, continuous; D7) and `condition`,
  unserialized at their defaults so old saves read and write as before; the
  loop answers gain `Call`, `Extend` and `Forfeit`; the ending is saved with
  the loop and each round's source, and a saved boundary is validated by the
  rule that fired it (`Ending::due`) where it was by the tick count alone. In
  continuous mode the played line's review opens at the first boundary after
  a call. Controls: eight in `directing/interim/ending_tests.rs`, four in
  `tests/round_endings.rs` with every question revalidated after a save and
  restore, and the forfeit end to end in `continuation/ending_tests.rs`.
  Owed: the host's keys for the three answers (LR4h), and further kinds of
  condition (Questions).
- 2026-11-09: LR1.2 built, sim side and the host's flag.
  `directing::readings::starts` lists a lineage's valid starts (range sites
  with their lowest playable member, then fringe sites with the nearest) and
  `start_at` refuses any other site by name. `Start` carries an optional
  `pick`, absent in old saves and unserialized when absent; with none the
  first life is chosen as before. A fringe site is one a playable member can
  walk to in one route step, read from `readings::sources`' walk means, so a
  body that cannot move starts where it is (D6). A fringe start takes that
  body and nudges it to attend the site: the sim has no command that sends a
  critter anywhere, and the nudge is the only directive (Mesocosm 2).
  Mesocosm's host takes `--start W:E:SITE`. Eight controls in
  `directing/interim/start_tests.rs`. Owed: D6's cohort, since a nudge needs
  a bond and only the taken body has one until regard gives its kin theirs
  (LR5); and the pick in Mesocosm's saved loop, where a change of lineage
  already offers every living playable body, so a range start, and no
  fringe.
- 2026-11-09: LR1.1 built. `directing::readings::heirs` orders a lost
  critter's heirs (descendants by generation, then route steps from its
  site, then relatedness, then id), and `readings::route_steps` counts routes
  both ways; the sim's `next_life` takes the first and Mesocosm's
  `succession::heirs` lists the same order, any of which the player may take
  (D4). Five controls in `directing/interim/tests.rs`: a child before a
  same-site stranger; the nearer site first; a far member is an heir and the
  lineage is not ended; unreachable sites and unknown kin last; the reading
  the same from a replayed run. No existing test or pinned hash moved, and a
  replay re-applies the logged `Take`, so old saves replay as before.
- 2026-11-09: plan cut from the brief. The trophic rename (1222) landed the
  same day and is logged in the sim plan.
