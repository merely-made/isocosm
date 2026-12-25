# One product: Mesocosm and Eponym as modules of the VTT

**Status · 2026-12-24:** case 1433 returns the tabletop to the centre: the modules stay one product and enrich a world, and ordinary play needs neither. The [tabletop application plan](2026-12-24_tabletop_application_plan.md) carries the application.

**Status:** 2026-12-02. Cases 1253–1256 set the one-product direction and
give the November answer to Q2. The December combat refinement is recorded below. Cases 1267, 1268 and 1285 add persistent module rules and answer Q1 and Q3.
Cases 1270 and 1271 answer Q5 and Q4. Section 5 records the November inspection. Current
integration findings and acceptance are in the [one-product plan](2026-11-28_one_product_plan.md).

**For:** Mark's 2026-11-28 direction to demote Mesocosm and Eponym to modules
of Isocosm, so the table has an ecology, real-time exploration and people who
form a view of you. It sets his words against the doctrine, says what a
session would be, what each product brings and what is shelved, what is
built, which records would change, and what only he can decide. No name is
coined (Naming 3): "module", "exploration", "interaction" and "combat" are his
words; "encounter" is the edition's.

Sources read: `doctrine.md` (Directing, Presentation, Host, Mesocosm, Eponym,
the VTT, Naming 1, World generation, Schema 6 and 7, Processes 1, 3, 7 to 9),
the VTT's `PROJECT_DESCRIPTION.md`, the VTT overlay plan, the sim host brief
and its answers, the denizen plan's status, the creature baseline brief's
status, case 381, and the code named in §5.

## 1. The direction, in Mark's words

> "demote mesocosm, demote eponym, demote them to modules of isocosm. So the
> VTT has ecology, and the VTT has real-time character directing. So like if
> you're not in a turn-based battle, which things aren't, there should be
> like an exploration part of the game, right? You know, so the model of like
> a Kenshi seems like a good you're out of turn-based combat, you know, you're
> just exploring, it's real time, you and your friends can all do things, you
> can follow each other and help each other, or you can not do that. But this
> would require that the voxel characters not be baked, not be just sprites
> [...] Interaction, exploration, and combat. I like the idea of using the
> neural net approach to like let people develop opinions of you, and to
> learn from you to a degree. And that's meant for animals and for ecology
> too. But I think that there's no reason why we can't expand that to like,
> you know, sentient, you know, type people, you know, NPCs and whatnot."

The same day he had weighed shelving both games for the VTT as "the most
tractable", and on 2026-11-13 had called a VTT "with optional generative
aspects that can suffice for prompting a table like a gm might" a holy grail
(creature baseline brief §1).

## 2. What a session would be

One campaign can have a conventional GM, an Eponym player and a Mesocosm
player at once. Founding chooses the persistent rules available for play.
Each seat uses its grants. Windows keep their own view and attention on the
shared world (1285, Host 4).

- **Exploration, in real time.** An Eponym player drives one body on the map. The
  party is opt-in and grants no control (VTT 2), so following a friend or
  walking off is each player's own choice. A companion is asked, never
  commanded: go, hold, fight, carry, weighed by its own mind and refusable
  (Directing 1, Eponym 1). The world around them is alive: creatures feed,
  breed, flee and hunt by their own minds, and what they do is there to
  forage, track, avoid or follow.
- **Combat.** Routine fighting can run autonomously through the edition's
  resolver. When held for tactical direction, fights at different sites
  share one initiative order in the live session (1277). Outcomes return to
  the sim and outside seats act on the same clock (Processes 1, 1267).
- **Creature and lineage play.** A granted seat nudges a creature, follows
  succession and reviews its lineage. A request to advance the world through
  review uses table consent (1268, VTT 2).
- **Interaction.** People and creatures hold a view of whoever deals with
  them, built from what was done to them and from how following that
  person's asks turned out, and it changes what they will do when asked.

Between sessions, downtime advances the world with every player's yes
(VTT 2): factions act, lineages drift toward what bred (Ecology 1), and the
arcs the sim ran reach the DM as hooks to take, drop or reshape (VTT 4).

## 3. What each product brings, and what is shelved

| | Comes into the VTT | Shelved as a product goal |
| --- | --- | --- |
| Eponym | The driven body and its motion (`eponym-motion` over conatus), the over-the-shoulder and first-person views, orders as asks, taking another life at a death | The second-person action RPG as its own game; real-time strikes are an optional mod (1254) |
| Mesocosm | Generated ecologies, minds, drift, worldsets, creature play and lineage review for a granted seat (1268) | Separate product release and an independently advancing clock |
| The VTT | Editions, seats and consent, the board, the session layer, packs | "A substrate, not a game with rules of its own" (its project description) |

Nothing in `shared/` is shelved: the sim, the contract, isometer and the host
library serve the one product as they served three.

## 4. What the doctrine already rules

Most of the direction is standing doctrine, ruled per product. The demotion
mostly removes the product boundaries between statements that already agree.

| Mark, 2026-11-28 | Already ruled |
| --- | --- |
| Out of battle, play is real time | Host 4: a window switches mode in place. Host 1: the minute tick runs off the frame thread, "the foreground walking on toward the last targets". Processes 7: anything finer than the tick is the foreground's |
| You and your friends each do things | Eponym 1: "co-op is lives side by side, not a shared one". VTT 2: any number of seats, several bodies a seat |
| Follow and help each other, or not | VTT 2: a party is opt-in and grants no control. Directing 1: an order is an in-world ask the companion weighs |
| Voxel characters not baked | Presentation 2: live parts nearest, baked sprites the next rung, "Stand-ins Sprite, posed Live" (case 1171). VTT 7: every product draws bodies through one look |
| People form opinions of you | Directing 3: a sophont's directives are "weighed by opinion". Mesocosm 2: bond, and trust per kind of direction, learned from how following turned out |
| They learn from you | Directing 3: "a driven creature learns from its player by imitation wherever driving is, and passes it on as culture" |
| For animals and for people alike | Directing 4: "every lineage whose members choose carries a small integer recurrent policy" |
| The VTT has ecology | VTT 1: the table runs over the sim. VTT 4: the sim offers, the DM decides |

## 5. November 28 implementation survey

Read in code on 2026-11-28; a subagent read the VTT and Eponym crates, and
the lines marked * were checked here.

- **Turns.** Built: `TurnList` with rounds (`crates/isocosm-core/src/turn.rs`),
  and a Pathfinder encounter played across peers (2026-11-23). A token
  outside the list already "moves freely".
- **Real time.** The host library paces by wall clock
  (`cosmograph-host/src/drive.rs:35`*, `Pacing::Clock`), and Mesocosm runs it
  at 10 ticks a second. The VTT has no clock loop: travel and downtime are
  asks the host resolves. Eponym takes a minute of motion as one intent.
- **Bodies.** The board bakes each look to a four-facing sprite; a live mesh
  path exists behind `ISOCOSM_SCENE_BOARD` and is static, facing its only
  pose (`crates/isocosm-views/src/scene/tokens.rs`*). No skeleton, limb pose
  or gait was found in any product's voxel path; Eponym draws each part as a
  box. Isometer's hybrid of live bodies and sprites is shared and built.
- **Ecology at the table.** Not there: the VTT reads the sim for its party,
  overmap, journeys and hooks, and no sim creature is drawn on a map. Board
  creatures are statted tokens from the bestiary.
- **Minds.** The policy, the bond and learning run only for
  `Method::Deliberative` members (`directing/choice.rs:261`*,
  `experience.rs:19`*); a sapient member is `Normative` and chooses by none
  of it. A person's view of another exists as `Standing {trust, affinity}`,
  folded from deeds and not learned (`social/answer.rs:13`*). The VTT has no
  disposition model at all. Imitation and teaching are unbuilt.
- **Worlds.** One worldset is written (case 1252).

## 6. Integration work

**In the records.** Naming 1 (peers) and Directing 2 (each game foregrounds
one rung) are replaced. Host 1's three product hosts become one. Case 381
chose "One host, modes" over "One game, one product", and the sim host plan's
D1 (2026-11-12) kept the games separate; this reverses both. The founding
record's "facts cross; verbs never do" no longer has games to keep apart.
The VTT's project description is Mark's to rewrite: it says the VTT is not a
game, tracks geometry and turns only, and draws chunky sprites.

**In the design, new work the direction needs:**

1. Exploration as a mode of the table: a wall-clock pace, each seat driving
   its body between ticks, moves reaching the sim as one batch a tick (VTT 1
   already rules the batch).
2. Bind the site's live bodies and actions to Isometer's existing pose and
   contact paths on the board (one-product P5 and P8).
3. The sim's creatures drawn on the map the party stands in.
4. The chooser opened to sapient members, with standing as a term the policy
   weighs as it weighs the bond, and trust per kind of ask learned from
   outcomes. Standing stays a reading of deeds, so an opinion can always be
   explained by what was done.
5. Worldsets drawn at founding.

**A reading on the network.** Real time among friends need not mean rollback
(the session plan forbids it speculatively). The sim's authority is the
tick; between ticks each peer walks its own body and shows the others as
their positions arrive. What is hard is two players acting on one thing
inside a tick (carrying together, a catch), which is not designed.

## 7. Questions and rulings

**Q1. While some players are in an encounter, what happens to the rest?** A
round of combat is seconds of world time and many minutes at the table.
- A. The table's clock follows the encounter; players outside it act in the
  same rounds, freely, or wait (recommended: one clock, since world time is
  a domain where order matters, VTT 2).
- B. The fight is a bubble that falls behind and rejoins; the world holds two
  clocks for a while.
- C. An encounter pauses everyone else.

Answered 2026-12-02 by case 1267. Outside seats keep acting in encounter-time increments.

**Q2. Does anything fight in real time?**
- A. No: every fight opens the edition's encounter (recommended; one combat
  to build and balance).
- B. Small fights resolve in real time by the sim, and the table opens an
  encounter when it wants one.
- C. Eponym's strike system stays as a mode a campaign may pick.

The published December refinement in commit `640da215` lets routine fights
run in real time and lets the table call for tactical turns. Case 1277
settles the order when more than one fight is in initiative.

**Q3. May a seat still play a creature or a lineage?**
- A. Yes: a seat's subject is any body, and a creature is nudged where a
  person is driven (Directing 3 already says so) (recommended).
- B. Only as the DM's tool between sessions: the boundary review shapes the
  world's wildlife.
- C. No: people only; lineage play is shelved whole.

Answered 2026-12-02 by case 1268. A campaign may grant a seat creature play and lineage review. A world advance requires table consent.

**Q4. Whom does a person's opinion attach to?**
- A. The character, with the player's persona carried as a fainter second
  key across characters and worlds (case 1227) (recommended).
- B. The character only.
- C. The persona only, as a creature's bond is today (Mesocosm 2).

Answered 2026-12-02 by case 1271. A person's opinion follows the character and the evidence that reached the observer (B). A lineage's regard for the persona still contributes to the creature bond.

**Q5. What does exploration resolve its acts with?** Sneaking, climbing,
foraging, persuading.
- A. The edition's own procedures, adapted to real time as a named profile
  (Processes 3; case 1014 already makes the ruleset lead) (recommended).
- B. The sim's processes, with the edition only in encounters.

Cases 1014 and 1259 already put the choice of lead at campaign founding.
Answered 2026-12-02 by case 1270. An edition-led campaign runs the printed
activity, with its decisions, costs and duration on the shared clock. Other
seats may act during it. Option A's named adaptation is available by choice.
