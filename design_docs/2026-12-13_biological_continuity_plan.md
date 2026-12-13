# Biological continuity across bodies, lineages and regions

**Status:** 2026-12-13, simulator contracts implemented. Cases 1338 to 1342.
The campaign orders time. Cosmograph owns the organism, descent, nutrient
flows and learning. A played rhythm is a demonstration evaluated against
that world, not another clock advancing it.

## Decisions

- **D1, an ecological branch travels by descent (2026-12-13), refines ecology.2; promoted to case 1338.** Mark: "1a". "Carry the branch by descent. Local conditions shape expression and select among inherited variants."

  Links: area Ecology · draws on 1338 · summary Regional selection acts on inherited branches. Movement and redrawing a region do not change descent.

- **D2, nutrients have to reach the part (2026-12-13), refines bodies.5; promoted to case 1339.** Mark: "2a". "Move nutrients through connected tissue at limited rates. Shortage weakens the part, then costs tissue; fused pools share directly."

  Links: area Bodies and anatomy · draws on 1339 · summary Bound nutrient transport by the connected body. Fused reserves are local to the pool.

- **D3, practice earns fresh cultural credit (2026-12-13), refines processes.14; promoted to case 1340.** Mark: "3a". "Credit new learning once. Keep the individual’s history; further practice can earn more credit."

  Links: area Processes and rules · draws on 1340 · summary Only fresh learning can move the lineage by culture. Passing a habit at birth does not earn it again.

- **D4, progeny copy when to toggle (2026-12-13), new; promoted to case 1341.** Mark: "4a". "Copy a rhythm plus the conditions for each toggle. Only use senses and traits the offspring possess."

  Links: area Directing and play · draws on 1341 · summary A repeated phrase checks the descendant’s current senses and living functions at each toggle.

- **D5, existing anatomy sets the payment path (2026-12-13), refines bodies.5; promoted to case 1342.** Mark selected: "Keep existing anatomy. Route reserves where stores exist; bodies without stores keep paying from tissue."

  Links: area Bodies and anatomy · draws on 1339, 1342 · summary A body without stores pays directly from tissue. Local routing adds no organs.

## Phases

### B1. Descent and local selection

Maintain heritable branch identity separately from location, the regional
biomass reading and a named species. A change to where a member lives can
change what it encounters and which variants thrive. It cannot be a birth.
The lineage rounds plan D34 owns paid branches; the field brief §§9–10
owns population aggregation. A fold must retain every difference that can
affect subsequent outcomes. An ordinal used for placement cannot confer
parentage. A mode that samples detail may only sample unresolved detail.

Done when two branches can occupy one site, migrate, reproduce and pass
through grouping and replay without ancestry changing at a region boundary.
Region changes alone must earn zero offspring credit. A named split remains
a separate choice. Check the same member before and after reopening.

### B2. Part nutrition

Apply lineage rounds D52 to the proportional upkeep bill (Bodies 5).
Separate a part's own and fused reserve from supply it can reach over
attachments. Constrain competing demands by the remaining route capacity.
Charge the payer once, including when multiple destinations use one path.
Read functional weakness locally before consuming tissue for the unpaid
share. A severed route cannot supply its far side. Preserve matter through
each debit, including when the last source runs out.

Done when equal totals with different connections give different local
outcomes, fused parts share directly, reopening retains the shortfall,
refeeding restores function, and both execution modes agree. Keep unselected
worlds readable under their recorded rules. Distinguish an empty store
from a body with no store in the same world (1342).

### B3. What an epoch can learn

Keep member learning, the share passed at birth (1058), and the cultural
share admitted to a lineage (1262) separate. Only settled new changes are
eligible. Fading, inheritance, another read and a second review cannot make
an old change fresh. Preserve the individual's response. Commit the result
before forward scoring (1292); retain fractional progress (1301).
See the creature lineages brief §6 for the policy and unit marks.

Done when a repeated boundary with unchanged evidence contributes nothing
again, a later successful act contributes anew, and a rejected candidate or
read-only preview cannot spend the evidence. Compare opposite signs, an
unpractised descendant, disabled culture and replay across the boundary.

### B4. A demonstrated phrase

The November 15 rhythm brief answers 3, 9, 15, 21 and 28 describe the
source. Record the trait key, its cycle and subdivision, the position in
the phrase, the desired on/off state and the observable conditions for
that transition. Re-evaluate against the descendant's own living parts
and sensory readings. Missing evidence is not a zero reading. A repeated
request for an already active trait cannot flip it back off. The receiving
game still owns the costs and acceptance of an act. A phrase cannot grant
an organ, issue an order to another seat or earn cultural credit on its own.

Done when the recorded pattern follows the same phase after save/load,
adapts to changed circumstances, skips unavailable senses and functions,
and handles multiple simultaneous meters without floating point drift.
This is the copying rule. The brief retains the separate game, world
settings, territory conversion, audio and founder export questions.

## Findings

2026-12-13. A region is recomputed from sites. The drift reducer weighs
living cohorts plus offspring. A positive change in local biomass is not
evidence of a birth. Likewise, a proportional split of a cohort count
cannot identify an individual parent. The scheduler already separates
body-relative process periods and lineage decision intervals. Neither
is a recording of when a player turned a trait on or off.

## Progress

2026-12-13. Recorded the four answers against the existing plans.


- **B1.** Assign a born founder with `Genesis::found_branch`. Inspect
  `Entity::branch` or `lineage::branch::selection` for the distribution of
  expressed variants, living counts, offspring and current residents.
  Branches preserve existing variation through grouping. This does not
  issue a paid branch edit or automatically turn population clusters into
  species. A lineage still owns the common developmental template.
- **B2.** `Founding::local_reserve = Some(per_cell)` selects finite carriage
  for bodied WorldTime worlds with reserve-backed plant upkeep. Authored
  worlds set `Rules::local_reserve` and `Carriage`. A paired reserve/tissue
  spend draws local stock, then fused stock, then shared routes. Upkeep
  records the unmet share on each part. Transport for refeeding remains
  possible when the part's functional output has fallen to zero.
  A1, tissue-only bodies, construction and repair retain their existing
  accounting. Which part should pay to build an absent organ is open.
- **B3.** In Mesocosm, `--culture N/D` enables learning and drift and
  selects `Learning::absorb`. The ordinary learning flag leaves the new
  share off. The policy carries signed fractions in units of 2^-32 and a
  receipt for the current practice batch. A successful policy adoption
  consumes the batch. The personal weights and the birth share remain.
- **B4.** `directing::rhythm::Phrase::record` validates a demonstrated
  toggle against a living body. Copy the serialized phrase and call
  `requests` with the receiving body, absolute pulse and accepted active
  functions. The result is a list of desired changes. Nothing here
  advances a world or admits the acts on the game's behalf.
