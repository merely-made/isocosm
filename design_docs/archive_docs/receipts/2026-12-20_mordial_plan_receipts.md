# Mordial checks

## 2026-12-24 · movement rule trial

A Python and numpy model outside the repository. It used none of
Cosmograph. The script is not kept here.

- Board: 72 by 72 squares, wrapping, with food patches, a light slope and
  four standing rival blobs. One step a beat, four directions or stay.
- Players: six scripts (mat, runner, forager, raider, ambusher, always turn
  left), 12 percent of steps random. Fits at 16, 64 and 256 steps, 12 boards
  each, 216 fits a model.
- Rules: eight inputs a step and two a member; weights fitted by gradient
  descent in floating point and rounded to eight-bit whole numbers, with and
  without eight hidden units. Each ran alone on two new boards until it held
  350 squares or 400 beats passed.
- Matching: nearest script by six measures of the ground held (size,
  closeness, straightness, food, squares taken from rivals, rival contact),
  against the means of the true scripts. Chance is 17 percent.

| Matched to its player, percent | 16 steps | 64 steps | 256 steps |
| --- | --- | --- | --- |
| Bodies act, true script | 86 | 86 | 86 |
| Bodies act, direct weights | 50 | 54 | 71 |
| Bodies act, hidden layer | 46 | 57 | 75 |
| Every square acts, true script | 64 | 64 | 64 |
| Every square acts, direct weights | 44 | 44 | 42 |
| Every square acts, hidden layer | 36 | 46 | 38 |

With the hidden layer the raider matched in 8 percent of runs at 64 steps
and 58 at 256: early play seldom met a rival. Situations seen before, by
exact neighbourhood regardless of rotation: 17, 28 and 43 percent. The
turn-left player's choices were predicted 78 percent of the time at 256
steps, against 87 to 100 for four of the others and 76 for the mat.
