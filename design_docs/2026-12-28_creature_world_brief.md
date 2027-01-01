# Guiding a lineage in a living world

**Status, 2026-12-28:** Design brief across the four games. The
[vision](vision.md) sets the aim. The [living world plan](2026-12-26_living_world_plan.md)
owns W1–W10 and their checks. This brief describes the game those systems
serve, including work outside that plan. The order stands. Decisions
D11–D12 change the requirements for the optional campaign; they are
not evidence that the host meets them.

> "I think that yeah, just like letting your creatures exist as like another
> party on the world map and doing their own thing and just watching them.
> I think would be the biggest win of the thing."

**The promise.** Guide a lineage through a world you don't understand yet.
Learn what its members can do, help them survive and change what their
descendants might become. Stop directing them. Recognize something you
taught them in what they do next, perhaps when you meet them in another game.

**What you control.** The lineage is your faction. You set priorities for
the whole line and make local requests. The expedition is what you can
lose. An individual is who you might miss.

**How to read this.** See [the response editor](#what-a-response-remembers),
[32 capabilities](#capability-inventory), [scale and limits](#how-large-a-world)
and [W1–W10](#how-this-fits-the-living-world-plan).
"Existing" identifies a mechanism or ruling, not an integrated feature.
Proposals are **Reading, not ruled**. A quoted idea is evidence of intent,
not permission to replace a different ruling. Numbers in design examples
are illustrative. Runs belong to the linked plans and their receipts.

## What the player does

A flock of gopher bats leaves a patch it has stripped of fruit. Some stay
behind; the others fly into a rich canopy. A hanging vine drops across a
flight path. To the player the first loss can be a mystery. To the world
it must have a cause: a cue reached the vine, the vine could afford to
move, its reach intersected a bat, and the contact held. A convincing
imitation of a harmless plant may have fooled the bat. The event record
and the bat's account need not agree.

The player points out a lower approach. One bat tries it, another ignores
it, another never saw it. A survivor might learn to approach from below.
A later generation might have a slippery coat. Those are different changes.
The coat has to grow and cost something. Seeing a maneuver cannot grow it.
If every witness dies, the player may remember what happened while the
next party knows nothing about the vine.

Now play the vine. The interesting decisions are where to grow, which
vibrations to respond to, how long to hold a catch and whether to invest
in another shoot. A quiet stretch can pass quickly. A contact can interrupt
it. Neither intelligence nor locomotion decides which life deserves play.

| Scale of play | What is at stake | What can outlast it |
| --- | --- | --- |
| An encounter | Notice a cue, suggest an act, feed, fight, withdraw or help | A wound, a changed reserve, a lesson, a sighting |
| An expedition | Recruit, divide, migrate, explore, reunite or lose a party | A known route, depleted patch, dispersed survivors or abandoned territory |
| A round and lineage review | See what reproduced, what was learned and what options were earned | Inherited variation, a maintained subclade, a change to the template |
| A world's history | Watch, return as another life, run a table or revisit a branch | Named lives, changed habitat, traditions, settlements and the consequences of play |

### Who is playing, who is traveling, who is remembered?

Mark: "you are the squirreldog manager. you guide the legendary ulyips."
The player cares for **the entire lineage**. A party is drawn from it;
a deployment is part of that party; a camera may be following one member.
Losing the animal under the camera is a death, not a transfer of the
player's allegiance. Let the player see what the line is doing elsewhere
and what an individual contributed, subject to the seat's knowledge.

Set priorities for the entire lineage, a subclade or an individual.
Where you're playing, point out a place, thing or act to one member or
a group. Each weighs the suggestion independently. A priority to seek
cover does not tell a distant party which tree hides a vine. Co-location
does not establish coordination.

At round start choose somewhere the lineage lives. Living-world D14–D22
(cases 1497–1504 and 1516) distinguish the home census, a selected roster and
one camera. A member needs a physical stand to deploy, not a meal.
A known unplaced resident still counts. Quick Play chooses one member;
an explicitly chosen home without a stand opens for watching. Travel
advice lasts through a decision and can be declined. Following a newborn
adds it without replacing the parent.

Recruit five of twenty
residents and fifteen remain outside the party. Growing five instead
requires local support and a single debit to the starting site's real
lineage stocks. Distant supplies must arrive first. Credits for an edit
cannot buy tissue. Check eligibility and funding against the same revision.
In co-op both players spend from one local pool (1483). Suppose both
ask for five of the same form, and stocks will grow six. The first
accepted request gets five. Refuse the second whole request, show the
remaining capacity of one and let the player revise. Nobody gets a
smaller party without choosing it. A retry of an accepted request
cannot pay or grow the same lives again.

[Mesocosm's decisions](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md#decisions)
separate an expedition from the epoch. If five deployed foragers die,
two scouts away from the site keep the run alive. Lose those two and
the expedition ends even if forty other relatives survive. Extinction,
an agreed round boundary and the end of a world remain different events.
Keep watching and guiding the lineage. Recruit a new expedition from survivors
in the same epoch; a wipe does not reopen spawning. A scout can be
irreplaceable because it knows the way back.

**Proposed records and checks.** These are logical records, not a request
for separate stores.

| Record | Fields that must survive | Invariant |
| --- | --- | --- |
| Lineage grant | Seat, world, lineage, allowed operations and effective interval | Separate rights to guide, observe, edit and advance time. A lineage is a faction for play, not a collective nervous system. |
| Expedition | Stable ID, lineage, epoch, roster, status, start and end events | Membership outlasts the loaded site. Count living members in transit, on detached assignments and waiting at home if on the roster. Never count an entire population as spare lives. |
| Deployment | Expedition, selected members, place or journey, outstanding tasks | Sending five does not copy them. A split, reunion or change of view cannot change the death count. |
| Direction | Issuer, scope, target as known, time, priority or request, expiry | A request is not evidence of performance. Record each response and realized effect independently. |
| Contribution | Actor, deed, beneficiaries, witnesses, date, enduring effects and links to learned responses | A dead member can still explain a living practice. Remembering a name does not entail knowing how to repeat the act. |

[Party membership](../shared/cosmograph/src/party.rs) now relates a
participant to a member. It is useful for shared sightings; it neither
defines an expedition nor grants control at the table. [A nudge](../shared/cosmograph/src/directing/mod.rs)
addresses one critter. The current [heirs query](../shared/cosmograph/src/directing/readings/heirs.rs)
can find relatives anywhere. Restrict any offer to continue an expedition
to its own survivors, including after [restoring a checkpoint](../mesocosm/crates/mesocosm-runtime/src/continuation/restore.rs).
Keep the wider query useful for finding living kin. Test the last two
deaths in the same tick and across a save: close the run exactly once.

**Editorial conflict.** The maintainer's [project description](../mesocosm/design_docs/PROJECT_DESCRIPTION.md)
says "You are this body" and limits growth to incorporation. First-person
experience can be a view into the lineage. As an exclusive control rule
it conflicts with managing a lineage. Incorporation is one route under
Ecology 7. The description hasn't been rewritten here.

## Three distinctions that keep the game tractable

### Ordinary life and unusual life share an ecology

**Origin** is where a design came from: a familiar species pack, a
procedural draw, an edition's bestiary or a player. **Capability** is what
this organism can actually sense, grow, do and learn. **Resolution** is
how much must be represented here, now. None implies the other two.
An ordinary plant can become the focus of play. A strange, elaborately
designed animal can live in a distant population.

Cases 1422–1425 already allow a seeded food web, ordinary life omitted
from a bestiary, required kinds with explicit conflicts, and established
ranges without a fictitious chronicle. The new proposal is to make the
editable ecology pack the way to author such a web.

1. **World and site.** A seed and versioned rules produce terrain, water,
   climate, substrate, season, flows and connections. Derive opportunities
   for feeding, resting, reproduction and dispersal. A biome is a useful
   description of a combination, not an exclusive species list.
2. **Regional pool.** A pack supplies resource cycles, starting ranges,
   candidate organisms, traits, rates and relationships. A water world can
   reuse marine communities; depth, salinity, light and connected habitat
   still discriminate between sites. Weight founding by suitable area,
   dispersal and accessible inputs. A required kind that cannot live here
   needs an explanation, never a different seed in secret.
3. **Life changes the site.** Use the same processes for resident,
   generated and introduced lives. A fruit crop can be a stock attached to
   a patch. Picking transfers actual matter. A particular fruit needs
   identity when carried, claimed or otherwise distinguished. Pollination,
   shade, consumption, decomposition and migration change later options.
   A migrant meets the site as it is; it does not redraw the starter roster.

"Stable" means we can explain renewal and loss under stated conditions.
Do not reserve vacancies for particular jobs, refill a depleted population
or guarantee an invader a niche. Stress the starting web by removing an
input, changing a passage and introducing a competitor. Check changes
upstream and downstream, including cases where nothing should change.
Keep reporting extinctions (living-world D7 and D10, case 1465).

### The body makes actions possible; experience changes the choice

Mark: "Traits make the body. The body can have abilities." The paper doll
shows the actual parts. The player equips biological abilities on the
lineage template at review (case 1471). Individuals express what develops,
choose uses and change equipment. Binding flight to two wings on the
template cannot restore a wing this bat lost. A two-wing action binds
both parts together, much as a two-handed weapon does. A poison gland
can supply several delivery mechanisms. A bite and a
shed feather have different paths to the victim and draw from a real
reserve. A missing part can invalidate one use without erasing the rest.

| Record or query (proposed interface) | What it answers |
| --- | --- |
| Lineage template, subclade, inherited variant, body revision | What can grow? Which parts and functions are present in this life? |
| Ability requirements and binding | Which compatible parts, items, partner, medium, reach, resources and free time are required together? What blocks this use? |
| Intent and commitment | Who suggested what, based on which sighting? What did the creature choose? What is reserved, interruptible or recoverable? |
| Resolution and effect | What actually made contact? Who paid, who changed, and which cues or traces did that leave? |
| Technique, memory and preference | What has this member learned to do, when might it try it and whose advice does it trust? |

These answer different questions from item custody. A raven can use a
stick without a humanoid wardrobe. An item can be taken away; an acquired
technique can remain unusable until the right tool returns. A symbiont can
supply a function while the partner remains present. Preserve the distinctions
between grown, borrowed, imitated and merely apparent abilities in
[Ecology 7](doctrine.md#ecology-7-routes-to-an-ability).

**Reading, not ruled:** treat **stamina** as immediate exertion capacity,
**fatigue** as a slower burden on recovery or capacity, and **metabolic
reserves** as what pays for upkeep, growth and replenishment. A short burst
can exhaust stamina while the animal is well fed. A tired animal may be
unable to repeat the burst after feeding. Account for the transfer once.
Charge maintained tissue and actual use. More named abilities do not by
themselves require more tissue. A higher mutation rate for a more complex
body would be a separate change to Bodies 11, which draws variation by
recipe. Biomass, number of techniques, load on attention and genetic
variation are different possible constraints.

### What a life knows is smaller than what the world knows

A **goal** is to feed. A **strategy** might be approaching fruit under
cover. **Actions** include hopping, flying and biting. The body and the
current situation decide feasibility. The creature ranks feasible actions
using needs, remembered outcomes, priorities and trust. A route and steering
translate a choice into motion. An attempt is still subject to contact,
opposition and cost. The same test of feasibility serves inspection, a
player request, independent behavior and GM-less play.

- **Sensing:** distinguish "absent" from "not perceived". Record the cue,
  observer, place, time and uncertainty separately from the actual cause.
  A witness might have seen paralysis without identifying a spell.
- **Imitation and consequences:** W7 learns preferences from admitted
  movement demonstrations. A separate chooser already compares wellbeing
  and holdings after actions. To learn a delayed consequence, associate a
  bounded trail of choices with later costs and benefits. Compare a
  demonstrated approach with an untaught one in unfamiliar conditions.
  Following advice and benefiting from it are different observations.
- **Memory and culture:** a personal memory can fade. A learned bias can
  survive many lost details. A warning needs a witness and a route of
  transmission. Compare an escaped bandit who tells the camp with the
  same encounter in which nobody returns. A shared goal requires actual
  coordination (1421). An unfollowed population does not invent a teacher
  (daily-settlement D5).
- **Inheritance:** keep a starting rule, personal changes, short-term
  context and what a culture can transmit distinct. Recurrent context
  remembers recent inputs. Plasticity changes the rule during a life.
  These can coexist. The movement scorer has 17 base readings and explicit
  missingness. It is not a general recurrent mind. Neither a fixed number
  of neurons nor four strategy slots was decided by the conversation.

### What a response remembers

A learned response is a **preference under explicit conditions**, not a
script. The learner can suggest which cues predicted success. Show the
suggestion separately from the rule the creature actually uses. Let the
player examine and edit those conditions (1482).

| Example: approaching fruit | What the player can inspect |
| --- | --- |
| When | The bat is at the river bend, recognizes this tree and senses a branch shaking. |
| Prefer | Approach below the branch. The bat can still refuse or find another route. |
| Proposed change | Drop the tree restriction but keep the place and motion tests. Show which previously observed approaches would now match, including false alarms. |
| Result | A different tree at the bend can now match. The same motion upstream still fails the place test. Check clearance, wings and reserves before weighing descent against retreat. |

A specific place, a particular target and a sensed property of a target
are different conditions. A disguise can satisfy an appearance test.
A hidden species ID cannot. If a required cue is unknown, the creature
cannot count it as satisfied. Separate “couldn't tell”, “didn't match”,
“couldn't do it” and “chose otherwise”. Matching a condition never
causes a wound or guarantees an action.

A member's deed and earned review options can outlive the only creature
that knew the response (1476). Preserve the actual route of transmission.
An inherited predisposition, imitation and independent rediscovery may
look alike in play; they have different histories.

**Who gets an edit (1487).** Change the condition for members who know
that response. A bat that never learned the low approach does not acquire
it by being nearby, related or on the same expedition. At review, an
earned option can put a heritable version on the lineage template for
future development. It does not rewrite living adults. Other members
still need transmission. Keep the original lesson and the later edit
distinct in history.

### Remembered, ready and locked

**The body sets two limits (1484–1485).** Read them from sensing,
memory and coordination in the grown body. A brain is one way to
supply those functions. A vine might sustain a useful local response
without an animal brain. A larger repertoire requires capacity even
when most of it lies dormant. The tissue that supplies it costs upkeep.

| Illustrative body | Can remember | Can keep ready at once | On entering the jungle |
| --- | ---: | ---: | --- |
| Plains specialist | 3 | 3 | Can improvise. Learning a new response when full needs space. |
| Migrant | 6 | 3 | Can recall three jungle responses as familiar cues return, leaving the plains responses dormant. |

**Ready** means a response can influence a choice. A dormant response
still occupies memory. The creature's perception can bring it back.
Moving the camera or changing the biome label cannot. Being ready does
not mean the trigger matched or the action is feasible.

**Locked** means protected against replacement (1486). A locked response
can go dormant. It does not demand a ready slot or compel an action. With
three memories and all three locked, a creature can improvise a fourth
maneuver but cannot retain it until there is room. The event can still
be remembered in the world's history.

**Access and loss.** A cut connection can isolate a stored response;
repairing that path can restore access. Destruction of its support can
erase even a locked memory. Practice can create and retire processing
units at bodily cost. Whether it induces more supporting tissue, when
and how much depends on the lineage. New capacity does not recreate the
contents lost in an injury.

**Who sets readiness?** [The priority sheet](2026-12-28_composition_and_behavior_plan.md#l3-priorities-delegation-and-choice)
shows abilities, environmental cues and recall priorities. Open a row as
nodes to edit compound conditions. Both views edit the same rule. Keep
some rows or bundles explicit while delegating others. Save and combine
bundles; inspect and edit the combined order. The highest applicable
priority for a shared response counts once. Start from blank to see this
individual's own priorities or let it revise a copy of existing ones.
Clearing priorities preserves learning. Moving the camera does not
change who controls a priority.

A grazer can also defend; a breeder can brood and another animal can
bring food. Show actual contributions alongside changes of preference.
Show an offered delivery, a blocked one and food received separately.
[Specialization](2026-12-28_composition_and_behavior_plan.md#l5-learning-a-role)
depends on what the member cares about, what it can do and how much
it expects others to cover. That can include caring for another species.
A reliable arrival can release a carrier to defend. More hungry young
can make both carriers necessary again. The player may ask for rotation,
shared practice or apprenticeship. Check that someone actually took over.

A compatible teacher from another lineage can pass on a
pattern for a learner to grow at its own expense, not the teacher's
weights. Otherwise the learner can imitate an act.

The [body plan](../mesocosm/design_docs/2026-10-28_bodies_plan.md#response-capacity)
owns the cost and limits. The [chooser](../mesocosm/design_docs/2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play)
owns recall and use. Compare a return to the jungle after two seasons
with the same journey by an animal that never learned the response.

For a learned scorer, compare a small feedforward function of current cues
with the same inputs plus recurrent state. Hold the menu, history and
action costs fixed. Test short-term recall by clearing only the recurrent
state, learned preferences by masking personal adjustments and structural
learning by separately masking personal units and connections on a test
copy. None of these controls may erase a witness or repair an injury. That makes the cost of
forgetting testable without requiring the player to read weights.

A useful test of the terrarium is to withdraw direction, then compare the
same circumstances with the learned rule retained, removed and taught
from shuffled examples. Distinguish recognition of the player's approach
from following a standing priority or discovering a good route independently.

## The runtime

The [Cosmograph architecture plan](2026-12-31_cosmograph_architecture_plan.md)
connects this account of play to generation, process scheduling,
settlement and the histories a participant can recover.

In runtime terms this is a **persistent simulation with indirect control**.
The player changes priorities, attention and conditions. Local choices
and contested actions produce the outcome. What the player can observe,
learn and carry into the next round closes the loop.

| Runtime responsibility | Owner | What crosses the boundary |
| --- | --- | --- |
| Authoring and founding | World generator, packs and the campaign author | Versioned rules, required facts, admitted starting state |
| Simulation | Cosmograph | Accepted commands, due events, charges, results and readings |
| Session | Cosmograph host and the campaign authority | Grants, ordered changes, views allowed per seat, clock agreements |
| Play | Each game's controls and rules, including the edition at the table | Intent, capability checks, physical or edition results submitted for acceptance |
| Presentation | Isometer and each game's host | Disclosed poses, terrain, effects and input translated back to requests |

**One session owns the facts.** The headless simulation accepts commands,
resolves conflicts and publishes one outcome. The host decides which seat
can ask and what it can see. Each game owns its controls and any physical
work it brings back to the session. A combat edition owns its own ruling.
Rendering, audio, inspection, saving and replication read accepted state.
None gets to charge for the last berry a second time.

```text
world seed + pack versions + settings + authored facts
    -> terrain and resources -> resident populations -> active lives
senses + memory + requests -> feasible choices -> attempts
    -> resolve shared claims -> apply costs, transfers and effects once
    -> changed site, changed population, changed life, evidence
    -> what each seat may see and what the next decision can know
```

Read each common starting state before applying contested claims. Use the
world's ordering and keyed draws, independent of worker order. Record a
rejection without crediting a lesson, injury or payment. Keep the intent
and what succeeded separate. Combat has windup, opportunity, contact,
interruption and recovery; an edition can instead resolve a turn. Both
must return consequences to the same body, without a second hit from the
other resolver.

**Four ways in.** Mordial can supply early traits and a founding habit
from paid play. In Mesocosm you manage the lineage and guide expeditions.
In Eponym you drive a particular life and negotiate with others. Isocosm
lets a table author, disclose and adjudicate. The games have no mandatory
sequence. A character in a town and a colony in its foundations can share
the same date.

Within one campaign, hand off authority over existing IDs. Importing a
lineage into another world is different: keep its origin, remap local
references explicitly and report incompatible abilities. Do not import
a right to control another seat or its private reports. At a table,
translate the vine's trigger, reach, restraint, escape and cost through
the edition. Preserve the chosen catalogue at founding and derive later
changes from expressed capabilities (World 11). A GM-less controller gets
a view, goals and legal options; ignorance is still possible. Where rules
leave a judgment to the table, the controller needs a grant to make it.

### Sharing the world

**Reading, not ruled:** four people guiding one lineage on a shared clock
is a co-op arrangement, not a cap or an exclusion of other lineages.
The existing [seat rules](doctrine.md#directing-2-seats-foreground-different-subjects-in-one-campaign)
allow mixed play. Two views of the same place must see the same underlying
encounter, filtered by their grants. A request from one seat cannot expose
a hidden target to another. Competing advice can reach a chooser; conflicting
claims on a particular resident or the same reserve need one accepted
ordering. Repeat the conflict with a reconnect and a stale revision.

Separate the pace setting a player wants from the advance the session can
accept. A vine's quiet months cannot skip a bat's next contested contact.
For automatic passage the played deployment and explicitly pinned
members set the scope (1477). Pinning a scout adds that life to the check.
An unpinned scout elsewhere can keep a run alive without ever slowing time.
A member who is both pinned and deployed counts once. Apply W9's detection
and targeting test to that member, not the player's union of sightings.

A table can advance by consent while wildlife is stopped (1480). Keep
biological time distinct from the dates in the record. If a bat was two
days short of maturity, it is still two days short after a calendar month
on pause. Resuming does not fabricate a month of meals or offspring.

### Load places like tabs; keep their consequences

Mark: "you don't load every tab". A site can release its models without
its population going back to founding. Most of the world can run as
populations. Quiet sites can skip work until a consequential change is due.

| What persists | What may be discarded | What must happen at a boundary |
| --- | --- | --- |
| Site recipe, deviations, stocks, fields, obligations and deadlines | Decoded terrain, local queries and display caches | Restore changed ground before checking routes and stands. Settle due work before using the result. |
| Population counts, mass, habitat, subclade, stage and joint differences that affect outcomes | Names and poses nobody distinguished | Withdraw exactly the share brought into individual play. Return changes once. A taught minority must not become a weak preference in every member if that changes who survives. |
| Noted lives, commitments, kin and significant events | Ambient detail no reachable fact depends on | Reconnect the same identity and injuries. Keep referenced facts even if a full body need not stay resident. |
| A journey's participants, route, remaining time, supplies and pending effects | The departure scene | Leave one owner of the travelers in transit. Refusing a stand at arrival cannot duplicate them or undo an accepted journey. |

These are requirements on the boundary, not claims about today's save.
[Keeping §3–4](2026-12-25_keeping_and_entity_storage_brief.md#3-four-kinds-of-state)
separates the record, populations, ambient and environment. Selection by
the player is one reason to keep a fact. Other reasons include commitments,
pending effects and legend (Record 2). A seed alone cannot recover these.
A population total is not a sighting available to any of its members.

**Attention, memory and drawing.** Following a life calls for individual
resolution of its site; neighboring sites form bands; elsewhere populations
settle by the day (daily-settlement D2–D5). The number of active sites
depends on distinct attention, not seat count alone. Managed or noted lives
keep their standing. A retained ID need not draw a model. A camera may
show a far site without knowing every resident. A sleeping site must
still account for incoming migrations, depleted food and due effects.
Merely being loaded does not make a place an observed site.

**One clock per world.** A long trip, a growing vine and a short contact
have different deadlines. Advance only as far as the earliest relevant
change. A coarse step cannot pass over an arrival that could change the
next decision. W9 stops on actual need or input. A detected hunter must
be targeting the member being checked. Personal camera speed is independent
of a shared session's agreed time. Table rounds and downtime follow VTT 2;
talking at a table does not advance a colony.

### Which graph does a creature use?

A **chunk** is a unit of loading and editing. A **run** compresses repeated
values. A **connected place** answers a question about access. They need
not share boundaries. Keep physical cells authoritative (147, 1466–1468);
near-camera micro-voxels do not introduce new footholds or holes in cover.

Consider a shallow channel between two basins. A small swimmer may use it
while a larger one cannot. A rise in water can admit the larger animal.
A current can make passage one-way. Odor can cross a gap that admits
neither animal. Share the geometry and test the relevant relation.

| Question | Representation and work |
| --- | --- |
| What touches or is reachable locally? | Generate neighbors from coordinates. Use flood fill or breadth-first search for uniform steps, costed search for effort. Include posture or mode in a search state when it changes the next legal move. |
| How do I cross the site? | Connected places and passages with clearance, medium, direction and cost. Plan coarsely and verify actual local traversal. Revalidate the next crossing after an edit. |
| Can the flock share the search? | For a common goal, traverse reversed edges with their original costs once. Share the resulting cost field by footprint, movement abilities, known terrain and revision. Each member still weighs its own danger and priorities. |
| How do populations migrate? | Exchange across site routes using departure stocks, travel time, remembered opportunities and arrival conditions. Distinguish knowing a route from the route actually being open. |
| What diffuses, grows or is detected? | Update active field cells and exchange across chunk edges. A spatial index finds candidates; a ray, cue or shape query decides what was sensed or contacted. A shortest path does not compute diffusion. |

A local edit can close the only bridge between regions. Invalidate the
affected local data, shared boundaries and all dependent routes, even if
the connectivity change propagates far. Test reopening, a second body
size and a stale route. [Isometer](../shared/isometer/crates/isometer-space/src/places/mod.rs)
already has [six-neighbor flood fill](../shared/isometer/crates/isometer-space/src/places/flood.rs),
[compressed labels](../shared/isometer/crates/isometer-space/src/places/labels.rs)
and [least-cost passage search](../shared/isometer/crates/isometer-space/src/places/route.rs).
The latter builds adjacency per call. Compare reuse against rebuilding
under actual edit rates. Its width, height, climb and wading checks do not
yet describe the bat's flight or the vine's growth.

## Capability inventory

Each line names an existing owner, the work to connect or extend it, and
an observable check. The six groups account for the 32 entries from the
whole-game inventory. They are not an implementation order.

### World and ecology

| Existing foothold | Work to connect it | Check |
| --- | --- | --- |
| [World generation](../shared/cosmograph/src/map/grid.rs) | Use the same seed, pack versions and conditions at every entrance. | The page and CLI agree, including a flooded start. |
| [Ecology packs](../shared/cosmograph/src/repertoire.rs) | Weigh local candidates by habitat, range and inputs. | The same pack supports different marine communities at different depths. |
| [Resource flows](../shared/cosmograph/src/ecology/nutrients.rs) | Connect renewal to consumption, storage and return. | A picked patch stays depleted across a visit and regrows only from inputs. |
| [Habitat change](../shared/cosmograph/src/generate/habitats.rs) | Let organisms change fields, cover and routes. | Removing a vine ends its threat. Changes persist after unloading. |
| [Spatial queries](../shared/isometer/crates/isometer-space/src/places/mod.rs) | Share material and terrain revisions, vary the movement test. | Ground, air and water users disagree where they should after an edit. |

### Bodies and abilities

| Existing foothold | Work to connect it | Check |
| --- | --- | --- |
| [Development](../shared/cosmograph/src/lineage/form.rs) | Bind inherited variation and both response limits to the grown body. | An injury changes this life; it cannot rewrite a parent. |
| [Physiology](../shared/cosmograph/src/bodied.rs) | Relate growth, exertion, fatigue, poison and recovery to accounts. | A short sprint and a long fast have distinguishable effects. |
| [Paper doll](../eponym/crates/eponym-play/src/technique.rs) | Generalize the one named technique, ArrestFall, to multi-part uses. | A wing can be occupied once. The UI and chooser agree why flight failed. |
| [Tools](../eponym/crates/eponym-play/src/equipment.rs) | Bind custody, attachment, technique and borrowing separately. | Dropping a tool removes the use without erasing knowledge. |
| [Locomotion](../eponym/crates/eponym-play/src/movement.rs) | Join route, motion solver, contact and physical handback. | A map transition cannot bypass a gap too narrow to cross. |
| [Combat and magic](../eponym/crates/eponym-play/src/combat.rs) | Apply one authoritative result from the chosen resolver. | A miss, poison, interruption and recovery replay with one charge each. |

### Minds and society

| Existing foothold | Work to connect it | Check |
| --- | --- | --- |
| [Senses and beliefs](../shared/cosmograph/src/senses.rs) | Keep perception, testimony and hidden truth separate. | A mimic can deceive; an unseen attacker does not warn the player. |
| [Autonomy](../shared/cosmograph/src/directing/choice.rs) | Combine needs, trust and priorities with feasible choices. | The creature can decline an order and go on acting. |
| [Strategies](../shared/cosmograph/src/directing/movement/written.rs) | Separate remembered, ready and locked responses. Inspect triggers and who knows them. | A locked lesson can return after migration. Editing it cannot teach an unexposed sibling. |
| [Learning](../shared/cosmograph/src/directing/movement/fit.rs) | Compare admitted demonstrations with later consequences. | Retained behavior differs from shuffled lessons on unfamiliar ground. |
| [Communication](../shared/cosmograph/src/party.rs) | Require a witness, a channel and a receiver. | A warning changes only those able to receive it. |
| [Collectives](../shared/cosmograph/src/social/settlement.rs) | Give shared bodies, settlements and institutions real stocks and commitments. | A road can affect migration after its builders die. |

### Party, world map and campaigns

| Existing foothold | Work to connect it | Check |
| --- | --- | --- |
| [Expedition](../shared/cosmograph/src/party.rs) | Track expedition membership independently of deployment, site and seat. | Watch the same party after releasing control; check loss with scouts away. |
| [Travel](../shared/cosmograph/src/journey.rs) | Carry members and supplies through departure, passage and arrival. | Save mid-journey and account for each life exactly once. |
| [Discovery](../mesocosm/crates/mesocosm-runtime/src/readings.rs) | Offer goals from current circumstances; tell histories through traces. | A later player can investigate an abandoned range without learning a secret. |
| [Cross-game continuity](../shared/cosmograph/src/directing/rhythm.rs) | Carry identities and outcomes; distinguish a transfer from an import. | Change games without cloning a person or inheriting access rights. |
| [Edition rules](../crates/isocosm-system/src/bestiary.rs) | Translate trigger, effect, counterplay and limitations per system. | A GM-less seat obeys disclosure. Unsupported abilities are visible to the host. |

### Simulation runtime and continuity

| Existing foothold | Work to connect it | Check |
| --- | --- | --- |
| [Time](../shared/cosmograph/src/schedule/mod.rs) | Schedule by due work, bound passes and wake on interruption. | Equal inputs and cuts agree within the same rules and resolution. |
| [Resolution](../shared/cosmograph/src/population/dynamics/rings.rs) | Move between individuals, bands and populations. | Counts and stocks survive a round trip. Compare behavior distributions across scales. |
| [Contested claims](../shared/cosmograph/src/history.rs) | Resolve from common input and commit in a defined order. | Worker order cannot allocate the last berry twice. |
| [Saves](../shared/cosmograph/src/history.rs) | Separate an integrity witness from recoverable state. Evaluate resumable snapshots plus a bounded log tail. | Compare full replay with restored state including deferred effects and pending lessons. |
| [Co-op](../crates/isonetry/src/family.rs) | Adapt family sessions to party grants, one local stock pool, pace and reconnection. | Two requests for five against six grow five, then refuse. Reconnecting cannot spend twice. |

### Presentation, content and production

| Existing foothold | Work to connect it | Check |
| --- | --- | --- |
| [Rendering](../shared/isometer/crates/isometer-render/src/hybrid.rs) | Share depth, poses and terrain; vary detail with projected size. | Camera, shadow and body budgets leave simulation results unchanged. |
| [Controls](../mesocosm/crates/mesocosm-runtime/src/runtime/keymap.rs) | Expose intentions, outcomes and reasons via remappable actions. | Refusal and interruption are legible without color or sound alone. |
| [Sound](2026-12-20_mordial_plan.md) | Map disclosed events to calls, rhythm, captions and physical feedback. | Muting the mixer cannot deafen a creature or expose an unseen attacker. |
| [Content tools](../mesocosm/crates/mesocosm-genet/src/app/editor.rs) | Use runtime checks in editors; version assets, content and migrations. | Share a pack and diagnose a missing dependency or incompatible part. |
| [Testing and delivery](../mesocosm/crates/mesocosm-runtime/src/profile.rs) | Keep repeatable seeds, profiling, save migration and recovery checks. | Measure cold start, input lag, memory, long saves and recovery on supported hosts. |

### What to reuse and what to build

The three workspaces resolved [wgpu](https://crates.io/crates/wgpu)
30.0.2 locally on 28 December. Matching versions makes embedding easier.
A renderer must also accept the host's device, queue, render targets and
frame ordering. A CPU library can stay independent of the graphics API.
A pathfinder can find the cheapest route through a graph. The game
decides which edges a bat knows, can traverse and dares cross.

| Already owned here | Where a library could save work | What stays ours |
| --- | --- | --- |
| Isometer places, routes and fields | [pathfinding](https://crates.io/crates/pathfinding) on implicit successors; [petgraph](https://crates.io/crates/petgraph) for smaller explicit networks; [fixedbitset](https://crates.io/crates/fixedbitset) for dense visited sets | Legal steps, directional costs, invalidation and ignorance. Use a capacity cut for a bottleneck, not as a diet model. |
| Terrain generators and fields | [noise inputs](https://crates.io/crates/fastnoise-lite), [array operations](https://crates.io/crates/ndarray) | Water, transport, conservation and a site’s history. Compare the existing fields first. |
| [Eponym motion](../eponym/crates/eponym-motion/src/solver.rs) through Conatus | [rstar](https://crates.io/crates/rstar) to shortlist; check existing [Parry](https://crates.io/crates/parry3d) and [Rapier](https://crates.io/crates/rapier3d) paths for contact and response | Costs, who sensed the contact and who resolves damage |
| Realized actors and schedules | [Shipyard](https://crates.io/crates/shipyard) was chosen for active individuals (1463); [Rayon](https://crates.io/crates/rayon) only where independent CPU work is missing a scheduler | Stable identity, population rows, ownership of time and deterministic resolution. A benchmark does not put an entity store in the game. |
| Isometer rendering and the shared device | [wgpu](https://crates.io/crates/wgpu); compare [surface nets](https://crates.io/crates/fast-surface-nets) or [merged faces](https://crates.io/crates/block-mesh) only for the geometry they address | Host device, queue, targets, common depth, ordering, recovery and physical picks. A shared version alone is insufficient. Keep cases 1466–1468. |
| Host input, sound, session and saves | [gilrs](https://crates.io/crates/gilrs), [Kira](https://crates.io/crates/kira), existing [iroh](https://crates.io/crates/iroh) transport, [redb](https://crates.io/crates/redb) if the existing store cannot serve new state | Semantic commands, disclosure, timing, custody and compatibility |
| Profiling and replay witnesses | [tracing](https://crates.io/crates/tracing), [Criterion](https://crates.io/crates/criterion), [proptest](https://crates.io/crates/proptest) | Representative worlds, adverse controls and whole-session comparisons |

These are integration options, not dependencies approved by this brief.
Check build requirements, targets, licenses and the cost of crossing each
interface. Avoid a second scene, clock or set of saved bodies to get one
algorithm. The design vocabulary follows [mechanics, dynamics and aesthetics](https://users.cs.northwestern.edu/~hunicke/MDA.pdf),
[engine systems](https://www.gameenginebook.com/toc.html), [utility scoring](https://www.gameaipro.com/GameAIPro/GameAIPro_Chapter09_An_Introduction_to_Utility_Theory.pdf)
and [steering versus locomotion](https://www.red3d.com/cwr/papers/1999/gdc99steer.pdf).

## How large a world?

Ask four separate questions. The existing measurements are not simultaneous.

1. **Where can I go?** The [rectangular grid](../shared/cosmograph/src/map/grid.rs)
   addresses 16,384 by 16,384 sites, each up to 65,536 base cells across.
   The resulting billion-cell span is an address range. [The landscape plan](2026-12-20_isometer_landscape_plan.md#progress)
   distinguishes visiting remote ground from continuously simulating it.
2. **What can I count?** The [release test](../shared/cosmograph/src/generate/density.rs)
   founded over a million lives with fewer than 1,024 sites held. A separate
   [full-span founding](2026-12-14_cosmograph_simplification_plan.md#progress)
   represented about 2.5 trillion lives across 513 held sites. Treating
   those representative sites as physical contact locations for every
   member would manufacture encounters.
3. **What can I advance?** An older [geography trial](../mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#inhabited-geography)
   advanced 1,048,576 population rows in 65,536 regions with a raised
   work limit (424 ms median, 768 ms at the 95th percentile). In a
   separate 65,536-row test, dividing headcount by 1,024 barely changed
   CPU cost. Concentrating forms together increased possible feeding
   pairs. Track rows and encounters. These were aggregate workloads.
4. **What can I play?** The practical ceiling on simultaneous active
   lives is unknown. Measure the union of seats' attention, actor decisions,
   contact candidates, distinct movement profiles, changed chunks, history
   length and visible instances independently. Compare four seats sharing
   a site with four in separate sites. Four is a workload, not a player cap.

At 60 frames per second, a frame gets about 16.7 ms. At ten played ticks
per second a simulation tick gets 100 ms. To advance a quiet day in one
second by running all 1,440 minutes would allow about 0.69 ms per minute.
Rendering faster cannot close that gap. Identify the earliest wakeup
and measure work actually skipped. Inspect continuation validation and
publishing separately from spatial search and drawing. A summary of
experience does not by itself shorten a replay log. [The local timings](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--scale-and-replay)
separate unattended ecology, a native trace and a replayed campaign candidate.

For each workload, keep seed, profile, machine, clock, game build and
inputs fixed. Change one source of cost. Report median and tail latency,
missed deadlines, peak memory, work, save growth and replay agreement.
Include a crowded contact, a quiet dormant site, a split party, a changed
passage and a long-running save. A small active bubble is a cost control;
measure how far it can expand before it misses an interaction.

## How this fits the living world plan

Read the [order and checks](2026-12-26_living_world_plan.md#order) as
the implementation record. The right column is additional scope, **not**
a silent expansion of a W acceptance test.

| Work | What it supplies or still owes | What this game additionally needs |
| --- | --- | --- |
| W1 | Bodied starters and a played lineage with members; a census is not proof of renewal | Ecology packs, established native ranges and introductions that can displace residents |
| W8 | One founding path, play and watch, bounded geometry and compressed labels; shared lineage entry and separate deployment roster | Releasing and resuming the same party, with valid starts for different modes of life |
| W2 | Placed starters admitted by daily settlement; random wounds only in explicit fixtures and existing declarations | Daily forms for new interactions, or an explicit refusal. Preserve eligibility and costs when resolving a vine encounter coarsely. |
| W5 | Daily populations and real lifespans on; travel advice reaches a decision; the ten-day crossing reopened and replayed | Split, reunion, rooted spread and several independent attention areas |
| W9 | Deployment and pin checks; publish completed stretches, then continue to the day cap (D8–D9, D23–D24). Days above target before drawing, year open. | Keep deployment and pins separate from a split expedition (1477). Preserve table consent and handle a slow-growing life in a fast encounter. |
| W3 | Material return from microbial death, measurable with the same seed and stocks | Comparable transfers for fruit, poison, decay and other site resources |
| W4 | D7 removed random wounds. D10 keeps survival as a measurement. Matter must still balance. | Test a web under disturbance and substitution; let losses be real. Do not tune to a predetermined story. |
| W6 | Address disclosure, bands and wake placement; a crossing distinguishes known, placed and unplaced residents (1516) | Track a known group through travel without revealing unknown members |
| W10 | Opt-in campaign with its own joint check (D11) and biological pause (D12). Exact admission, local guest replay and desktop pause and resume passed. See W10 for slow votes. | Edition-specific abilities, GM-less authority, cooperation and custody are separate work. Ordinary play remains independent. |
| W7 | Paid movement demonstrations and scoring on both clocks. D13 enables new played starters and Mordial. Keep [Mordial F](2026-12-20_mordial_plan.md#f-a-lineages-movement-rule) as the test specification. | Learning when advice pays, wider strategies, credible transmission and recognizable independent parties. Human identification and pricing remain separate. |

The [Mesocosm game plan](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md)
owns ordinary play. The [daily plan](2026-12-24_daily_settlement_plan.md)
owns population accounting. The [execution plan](../mesocosm/design_docs/2026-10-28_sim_execution_plan.md)
owns work and scheduling. The [session plan](2026-10-28_session_network_plan.md)
and [tabletop plan](2026-12-24_tabletop_application_plan.md) own the host
and seats. None of those plans needs a second simulation to support another view.

## What the rulings settle

The [game decisions](../mesocosm/design_docs/2026-12-16_mesocosm_game_plan.md#decisions)
cover who acts, what can be learned, how expeditions end and what they
cost. The [living-world decisions](2026-12-26_living_world_plan.md#decisions)
govern passage and the optional campaign. A campaign needs a joint
witness of exact founding, settlement, advance and replay. Other ecology
offers keep the four-event test. Replaying a candidate is evidence for
part of the check, not an admitted table.

Cases 1481–1487 separate editing a trigger, keeping a memory, having it
ready, acting on it and passing it on. The examples illustrate limits,
not fixed slot counts or biome lists. [Composition and behavior](2026-12-28_composition_and_behavior_plan.md)
settles the ownership of ranking and teaching, with distinct checks for
the motor, chooser and unattended decisions. Case 1547 settles the
[body's conversion to remembered and ready capacity](../shared/cosmograph/src/rules/body.rs).
Numerical learning rules remain open. The existing movement scorer
is not a response bank.

**Completion test for the whole design.** Found a world from the chosen
rules; trace a changed habitat into a changed opportunity; account for
the cost, victims and witnesses of an encounter; and recognize learned
behavior after releasing direction. Divide the expedition across attention
boundaries, save, resume, lose it and inspect the surviving lineage.
Revisit through another authorized seat or game. Check that a depleted
resource, a remembered individual and a learned practice can each endure
for different reasons. Repeat with an unwitnessed loss, a failed migration,
a denied grant and an incompatible edition. The world may surprise the
player. It must still account for what changed.
