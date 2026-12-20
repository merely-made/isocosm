# Mesocosm: what you do, and what must be on

**Status · 2026-12-20:** The living-world checks below are part of ordinary New World, including offscreen consequences. They are planned, not a report that all settings now work.

**Status:** 2026-12-16: in progress. The main loop is on by default in new
worlds and the window shows what it does. Ground and creatures cast shadows.
The remaining loose ends are listed under [What is still unconnected](#what-is-still-unconnected).

**For:** the one place that says what the game is to play and what an ordinary
New World must therefore have running. It outranks the task plans (D1). If a
plan is finished and the game below does not have what it made, the plan is not
finished. `PROJECT_DESCRIPTION.md` and the doctrine outrank this.

It draws on the [spine brief](2026-11-25_game_spine_brief.md), which holds the
reasoning.

## Decisions

- **D1. One document per game (Mark, 2026-12-16).** New.
  Asked whether to write, for Mesocosm, a document saying what you do in the
  game and what must be on at the start, outranking the task plans, with
  learning, regard and rounds on by default: "yep."

  Links: area Mesocosm · draws on 1251 · summary A game document says what you do and what must be on, and outranks the task plans

- **D2. Connect what is built (Mark, 2026-12-16).** New.
  "close the dang loops". A part that nothing uses is unfinished. Being unused
  is never evidence that it is unwanted, and a test of the part alone does not
  finish it.

  Links: area Mesocosm · draws on method.11 · summary A built part nothing uses is unfinished, and being unused is no reason to drop it

## What you do

You carry a family line through a living world. You never drive an animal. You
draw its attention to things and it decides, by its own needs, what it has
learned, and how far it trusts you.

1. **Live as one creature.** Click something to point it out. Right-click to ask
   it toward, away from or near a thing, or to suggest an act. It eats, moves,
   fights and breeds by its own choice.
2. **It learns.** Meals and injuries change what it wants. Some of that passes
   to its young.
3. **Others come to know you.** A line your creatures feed or help regards you
   better, one they harm regards you worse, and its young start out trusting you
   to that degree.
4. **It dies and you go on** as its offspring, its nearest kin, or the nearest
   living member of the line.
5. **The round ends.** Every line drifts toward what bred. You see what your
   line has become, choose one change from what it ate this round, and see what
   the grown body would need and be able to do before you commit.
6. **The next round starts in the world you changed.**

## What must be on

An ordinary New World, with no options given:

| Part of the game | Rule | On since | Where you see it |
|---|---|---|---|
| Members learn, and pass some on | `learning` | 2026-12-16 | "learned" in the readout and on any creature you right-click |
| Lines regard you | `regard` | 2026-12-16 | "regard" in the readout and on any creature you right-click |
| Every line drifts at a round's end | `drift` | 2026-12-16 | The review |
| You pick from what your line ate | `draft` | 2026-12-16 | The review's offers |
| You see the body before you commit | `sheet` | 2026-12-16 | The review, beside each offer |
| Young grow from the line's current recipe | `inherit` | 2026-11-13 | The young |
| The food web holds | `dormancy`, `limits`, `rot` | 2026-11-11 to 11-12 | The readout's births, deaths and seeds |

- Each has a `--no-` option. A saved world keeps the rules it was made with.
- A part of the game is never behind an option that a player must know to ask
  for. Options are for leaving parts out.
- **Not on, by ruling:** culture is each world's own choice (case 1262).
- `WorldRules::generated()` is this table in code. Changing one changes the
  other in the same commit.

## What is still unconnected

| Built | What is missing |
|---|---|
| Starting a world from a seed you name | Seeds 1 to 8 all refuse, so a seed passed between people will usually not start |
| Shadows on far terrain and on sprite images | The coarse outer ground and the images `--bodies hybrid` draws far away take no shadow |
| Time that runs at play speed only when something needs you (case 1249) | `foreground_walks` is off, and there is no coarse step for the rest (it waits on case 1166). Reviews no longer stall: scoring an offer replayed the world's whole history first, 11 s at tick 120 and 23 s near tick 240 on one seed; it now grows a copy of the world in hand, with the same world at tick 241 (35 s for the run, from 94 s). What is left on that seed: a pass takes 37 ms at the median, 115 ms at the 90th percentile and 1.2 s at worst, about 8 ticks a second overall |
| Climate, hosting, exertion, the mass law, and the food and defence rules | Each works alone. Whether the web holds with them together on ordinary seeds is not known |
| The sim's regard for world-scale lines | Holding one needs climate on to change anything |

Not built at all: trust for each kind of request, and goals offered for a
round.

## What a life changes

**Replace the implicit equation of survival, a visible biography and
inheritance.** Three views answer different questions. Do not give them the
same success score. An animal may have eaten well and left no descendants;
a dead parent may have founded the successful line; a sterile worker may
have saved the nest; a lesson can outlive a teacher.

| Question in play | Read from | What must change for the player |
|---|---|---|
| Why did it ignore me? | Perceived offer, current impediment, competing need, remembered outcome and regard at decision time | Show a reason the player could know. A hidden predator or private memory does not become public because the player asked. |
| What changed here? | Living occupancy, resources and access, recent cause, departures and arrivals | A canopy gap alters capture, colonisation and later cover. Inspect a nearby patch and the range of the wider lineage separately. |
| What survived this life? | Actual births and deaths, parent contributions, movements and transmissions by habitat and subclade | At review, distinguish inherited structure, an acquired habit, a teaching chain and an offered edit. A lost practice is not a mutation. |
| What can I change? | Affordable operators, their dependencies, shared or local scope, next development and material cost | Preview the change against the branch that will receive it. Recheck on acceptance. Keep credit spent on an edit separate from matter paid during growth. |

Use [biological continuity](../../design_docs/2026-12-13_biological_continuity_plan.md)
for descent, copying, bills and branch scope. Stop using a snapshot of
living groups plus offspring as evidence of which configurations actually
reproduced. Compare survival, reproduction, aid and learned transmission
independently. In a colony show the member, decision owner and reproductive
line distinctly. Riding a worker cannot move the queen's inheritance to it.

**Done when** the main window, lineage review and ordinary reopened world
show these distinctions on the same admitted history. Test a founder dying
before review, surviving specialists with an inviable average, a failed
migration, an unrelated teacher, a worker sacrifice and a forked spreading
organism. Change a rival canopy, not the seed, and follow light, recruitment,
movement, contact and the next generation. Change only which site is watched:
a biography may be retained differently but the mere act of drawing cannot
give a lineage food or descendants. Test an offer refused after the underlying
facts change. The old lineage, credits and common campaign must remain intact.
Keep the seeded founding, review and ordinary settings obligations below.

### Who the player keeps

Apply [the population rules](../../design_docs/2026-12-14_cosmograph_simplification_plan.md#what-to-preserve-and-who-acts)
to an ordinary round. Carry the actual played animal into the record, not
an interchangeable specimen drawn to look the same afterwards. At review
show what those lives did, what the lineage retained, who learned it, and
what the player can now deliberately change. An actual memory may survive
even without a genetic contribution. A displayed animation is not evidence
of either. The player should recognize a rival or helper who stood out in
another lineage without forcing a biography on every member of that line.

Distinguish a colony's shared strategy from the individuals the player is
actively managing. A named member remains responsible for its current task
even while the player looks elsewhere. A change of focus must not quietly
transfer progress, injury, learning or obligations to someone more convenient.
The colony's own calls, caste differences and relationships still matter.
Never populate a jobs panel with every organism in the world.

**Done when** a managed individual remains recognizable across an interrupted
task and the end of a round. Contrast a dead parent, a sterile helper,
an unplayed specialist and a distinguished rival. Show their different
effects on later play, with the same material and population totals as
the accounts. Confirm that an autonomous body can still decline a request.

## Done when

- A New World founded with no options has every rule in the table, on seeds
  nobody chose, and the played line survives its first round.
- A player can read in the window what their creature learned and who regards
  them, without an option or a key they must be told about.
- Every row of the unconnected table is connected, or Mark has ruled it out.
- Mark has played three rounds and said whether he wants a fourth
  (lineage-rounds LR4h).

## Findings

- **2026-12-20.** `shared/cosmograph/src/lineage/drift.rs::weights` starts from living groups and their offspring. That statistic cannot by itself recover every parent who died before review. `lineage/continuity.rs` and `directing/choice.rs` are distinct sources for descent and choice. A visible learning panel alone cannot show the effect of a particular transmission.

- 2026-12-16: the sim had readings for what a member has learned and for regard,
  and nothing in the window called either.
- 2026-12-16: learning, regard, drift, the draft and the sheet were each tested
  in a founded world, and each was off unless asked for.
- 2026-12-16: seeds 1 to 8, each named with `--seed`, all refuse to start: six
  give the played body nowhere to stand and two have no food near it. The five
  rules make no difference. An ordinary New World searches up to 128 seeds and
  found one at its first try.

## Progress

- 2026-12-20: Added played retention and managed-member checks for cases 1397–1398.

- 2026-12-16: the five rules are on in new worlds, with `--no-` options. The
  readout and the creature menu show learning and regard.
- 2026-12-16: ground and creatures cast shadows on each other, and enclosed
  ground darkens. `--no-shadows` and `--ambient-occlusion 0` turn them off. The
  volume holds only ground the view has drawn, so a shadow gives away nothing
  undisclosed.

- **2026-12-20.** Added player-facing continuity and comparison obligations. Natural selection and the review remain separate under cosmograph-simplification D7.
