# Mesocosm: what you do, and what must be on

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

## Done when

- A New World founded with no options has every rule in the table, on seeds
  nobody chose, and the played line survives its first round.
- A player can read in the window what their creature learned and who regards
  them, without an option or a key they must be told about.
- Every row of the unconnected table is connected, or Mark has ruled it out.
- Mark has played three rounds and said whether he wants a fourth
  (lineage-rounds LR4h).

## Findings

- 2026-12-16: the sim had readings for what a member has learned and for regard,
  and nothing in the window called either.
- 2026-12-16: learning, regard, drift, the draft and the sheet were each tested
  in a founded world, and each was off unless asked for.
- 2026-12-16: seeds 1 to 8, each named with `--seed`, all refuse to start: six
  give the played body nowhere to stand and two have no food near it. The five
  rules make no difference. An ordinary New World searches up to 128 seeds and
  found one at its first try.

## Progress

- 2026-12-16: the five rules are on in new worlds, with `--no-` options. The
  readout and the creature menu show learning and regard.
- 2026-12-16: ground and creatures cast shadows on each other, and enclosed
  ground darkens. `--no-shadows` and `--ambient-occlusion 0` turn them off. The
  volume holds only ground the view has drawn, so a shadow gives away nothing
  undisclosed.
