# Falling debris: loose pieces hit creatures

**Status:** 2026-12-28: plan, approved to build (D1). Nothing built and no
question open. Code read at Isocosm `6b15a6f` and Seiche `b9e6f43`; checked
against the [final-shape plan](2026-12-28_final_shape_plan.md) of `22e2e6e`
([where they meet](#beside-the-final-shape-plan)).

**For:** putting creatures into the physics world the loose pieces already
fall through, so that a chunk of wall strikes what stands under it, wounds it
by the weight and height of the fall, and comes to rest somewhere other than
inside it. It connects Mesocosm and the tabletop, the two products that step
loose pieces in play. Written for an implementer working without the
project's conversation: the implementer builds from the plan and the work is
reviewed in the project.

**Not here:**

- How a creature walks, turns or keeps its footing. That is the stepper's and
  the sim's check of it (cases 1084 and 1489). Physics moves no creature in
  this plan.
- A creature falling when its own floor goes. `lattice::fall`
  (`crates/isocosm-system/src/lattice/height.rs`) computes that damage and
  has no caller; F6's resolver is where it would be called from.
- Bodies jointed and driven by muscle (`bodies` BO17).
- Keeping a solver alive between boundaries (`hunks` H22). This plan adds
  bodies to H22's islands and changes none of its targets.
- Eponym's own client. Nothing in it steps a loose piece, so what its players
  cut free hangs where it was cut. As a seat mode of the one host
  (`final-shape` W6) it plays on the campaign F6 already steps. Collapse
  underfoot is its overlay plan's J2, which should call what is built here.

`cg/` is `shared/cosmograph/src/`, `host/` is `cosmograph-host/src/` and
`tactile/` is `shared/isometer/crates/isometer-tactile/src/`. Signatures are
the contract; bodies and private fields are illustrative, not compile-ready.

## What happens when a piece hits a creature

1. The host lists the bodies standing in the site and gives them to the
   solver, one box per living part.
2. Conatus reports the first touch of a fall: which piece, which part, how
   fast they were closing. The host turns the speed into the height of fall
   that would give it.
3. The host hands the sim the pieces' new places and the hits in one command.
   The sim checks both.
4. A creature with an edition sheet takes the edition's damage. Any other
   creature loses cells from the struck part.
5. The lighter of the two gives way. A pebble settles beside a bear. A slab
   settles where a mouse was, and the mouse is stood at the nearest clear
   place.

The solver stays advice (doctrine, Stack 15): floats decide nothing that is
kept, a replica replays the admitted integers and never simulates a hit.

## Constraints

- **Whoever is watching changes nothing** (D12 of `hunks`, case 1388).
  Bodies are found and struck the same with zero, one or several viewers.
- **Wounds come from what happened** (case 1465). No draw decides whether a
  piece hits. A draw settles only the fraction of a cell left over.
- **Geometry is isometer's, physiology the sim's** (doctrine, Bodies 2). The
  tactile adapter knows boxes and speeds. It learns nothing of cells, wounds
  or editions.
- **Integers at the boundary.** No float enters `isometer-core`,
  `isometer-space` or `cg/hunks`.
- **Readable saves stay readable.** New fields on saved types are optional and
  skipped when empty, and the new rule is optional (doctrine, Schema 9 and 10).
  A log written before this plan carries no hits, so replaying it wounds
  nobody.
- **The tabletop needs no living world** (case 1433). A table with no
  residents and no edition loaded still steps its pieces.
- **House rules.** Files under 600 lines; no comments in Rust sources, new
  ones listed in the root `SOURCE-NOTICES.md` in byte order; tests are seeded
  draws beside a hand-built control; commit to `main`, no pull request, no
  attribution. `cargo check --workspace --all-features --all-targets` in
  every workspace that uses the adapter.

## Names

Working names, which Mark has not ruled on and can rename. Build under them.

| Name | What it is |
| --- | --- |
| `Impact` | Conatus: the first touch of two bodies, with point, normal and closing speed |
| `StandingBody` | What a host gives the solver for one creature |
| `Struck` | The sim's record of one piece hitting one part |
| `drop` | A closing speed written as the height of free fall that gives it |

## Beside the final-shape plan

The two can land in either order. Where they touch:

- **W1, one workspace.** Paths and the check commands follow it. Nothing here
  depends on how many workspaces there are.
- **W4, one walking circuit.** It hands the sim end poses, which is all this
  plan reads.
- **W5, snapshots and single-pass commits.** A hit is in the command, so a
  log tail replays it and a snapshot already holds the wound. `placed`
  and `struck` need no store of their own.
- **W6, one host and one map surface.** It removes boards and moves panels, so
  some callers listed in F6 will move or go. The rule is what holds: every
  path that steps loose pieces supplies the bodies and passes the hits on.

## F1. Pieces weigh something

Today they do not. `Simulation::hunk_mass` reads a piece's matter books, and
only Eponym's material profiles give a material a density. In the starter
world and on the tabletop every material has `density: None`
(`cg/map/mod.rs`), the books are empty, and `weighed` in
`host/drive/hunks.rs` falls back to one milligram for a pebble and a wall
alike. A hit computed from that would wound nothing.

- `Material` gains `kg_per_m3: Option<u64>`, beside `density` and separate
  from it. `density` stays what it is, an amount moved through a matter
  account, and giving a world matter accounts is not a side effect of this.
- A material that declares neither falls back by key: `world:rock` 2600,
  `world:soil` 1500, `world:water` 1000, anything else 2000. The fallback is
  a function, not a value written into new worlds, so no generated genesis
  changes and old worlds gain weight too.
- `Simulation::hunk_weight(site, id) -> u128`, in milligrams: a severed
  part's own ledger, scaled as `body_weight` is below; otherwise the books for voxels whose material has a
  density, plus `count * kg_per_m3 * unit^3 / 10^12` for the rest, with
  `unit` the base unit in micrometres. Sum before dividing: a one-millimetre
  voxel of rock is 2.6 mg.
- `weighed` and `impulse` use it, and `voxel_weight` follows the same
  fallback so a piece of mixed material balances on its real centre.
- `Simulation::body_weight(entity) -> u128` reads the body's matter ledger, as
  mass does everywhere (doctrine, Bodies 2), times `(unit / 1000)^3`.
  `BodyRules` prices a body at 0.8 mg a cell, right for a millimetre cell and
  some 28 million times too light for the tabletop's one-foot cell. A body
  with no matter booked weighs its part boxes at 800 kg per cubic metre, the
  same price.

**Done when**, over drawn pieces of one and several materials at base units
of 1 000 and 304 800 micrometres, the weight equals a direct sum over voxels
to within one milligram; a cube with twice the side weighs eight times as
much; a body of the same shape weighs the same per cubic metre at both units;
a world whose materials keep books weighs a piece exactly as
`hunk_mass` does now; every existing hunk test passes, and one whose
expected motion changes because pieces now differ in weight is named in the
receipts with the reason. Control: put the one-milligram fallback back and
the doubling test fails.

## F2. Conatus reports a hit

In Seiche, `crates/conatus/conatus`. `StepUpdate::interactions` says that two
colliders began to touch, not how hard, and by the time the step returns the
solver has already spent the speed.

```rust
pub struct Impact {
    pub tick: u64,
    pub a: ColliderId,      // a < b
    pub b: ColliderId,
    pub point: [f32; 3],
    pub normal: [f32; 3],   // from a towards b
    pub closing: f32,       // along normal, before the solve; always > 0
}

pub enum PairResponse {
    Solid,
    ThroughAfterImpact,
}

// StepUpdate gains `impacts: Vec<Impact>`.
// ColliderDesc gains `reports_impacts: bool`, false by default.
impl BodyWorld {
    pub fn set_pair_response(&mut self, a: BodyId, b: BodyId, r: PairResponse)
        -> Result<(), BodyError>;
}
```

- **Measured in Rapier's `modify_solver_contacts` hook**, which sees the
  contact and both bodies before the solve. Within the hook the contact
  anchors are in world space (`contact_pair.rs`), so take each body's centre
  of mass off before crossing with its spin. Report the greatest closing
  speed over the manifold's points.
- **Once per touch.** A collider pair reports on the step it begins to touch
  and again only after it has separated. A bounce is a second touch with its
  own speed. Two bodies already touching or overlapping when the pair is
  first seen report nothing until they have separated.
- **`ThroughAfterImpact`**: the first touch is reported and its solver
  contacts cleared, so no speed is lost. From the next step
  `filter_contact_pair` refuses the pair, for as long as both bodies live. A
  pair that starts in contact goes straight to that state. The response is
  per pair of bodies, so touching three parts in one step gives three
  impacts.
- Clearing the contacts on every step instead of filtering the pair does not
  work: it reports the same fall on every step while the two overlap, at a
  growing speed (Findings).
- Order: by `(a, b)` within a step.
- Pairs with no reporting collider pay nothing and move bit for bit as now.
- **No falling body passes through ground.** A drawn piece dropped 1 000
  cells onto a site's voxel ground sometimes goes straight through it today,
  with no creature present (Findings). Find out why continuous collision
  lets it by. If the cause is Rapier's, the step subdivides while any
  continuous body would travel more than half a cell.

**Done when**, over drawn voxel pieces, orientations and heights from half a
cell to 3 000 cells:

1. `closing² / 2g` is within 3 percent, or a twentieth of a cell if that is
   more, of the height fallen to the touch.
2. A `Solid` pair reports one impact per touch and the piece ends asleep.
   A `ThroughAfterImpact` pair reports the step's touches once, and the piece
   lands where and when it does in a world without the obstacle, to within
   one step's travel.
3. A piece spawned touching or inside a reporting body reports nothing until
   it leaves and returns.
4. No piece ends below the ground in at least 256 drops.
5. A world with no reporting collider gives the same states bit for bit as
   before the change, and two runs give the same impacts.

Controls: read the velocity after the step, and 1 fails; clear contacts
without filtering, and 2 fails.

## F3. Creatures stand in the solver

Needs F2, and BO13 and BO14 on `main`, whose one table of bodies this fills.

```rust
// tactile/
pub struct PartBox { pub part: PartId, pub min: [i64; 3], pub max: [i64; 3] }

pub struct StandingBody {
    pub entity: u64,
    pub weight: u128,          // milligrams
    pub parts: Vec<PartBox>,   // site cells, half open
}

pub struct Hit { pub hunk: HunkId, pub entity: u64, pub part: PartId, pub drop: u64 }

impl TactileWorld {
    pub fn set_body(&mut self, body: &StandingBody) -> Result<(), TactileError>;
    pub fn clear_body(&mut self, entity: u64) -> Result<(), TactileError>;
    pub fn step(&mut self, dt: f32) -> Result<Vec<Hit>, TactileError>;
}
```

- **Boxes, not capsules.** They come from
  `cg/spatial/embodiment.rs::part_boxes`, the same boxes the sim checks a
  stand with, so a piece cannot touch a creature somewhere the sim says it is
  not. Each box carries its `PartId`, so the struck part is known. Loose
  pieces also come to rest on a box and were still awake on a capsule after
  2 500 steps (Findings).
- `set_body` replaces `set_critter`, `clear_critter` and `TactileCapsule`,
  whose only users are tests, and `mesocosm-runtime`'s re-export goes with
  them. It subtracts the world's frame, which `set_critter` never did and
  `set_hunk` does; port the picking tests to boxes.
- A creature is `Fixed` during a solve: it is where the sim last admitted it.
  Its table key is the entity, its shape revision a digest of its boxes and
  weight.
- For each moving piece and body, the piece heavier than or equal in weight
  to the body is `ThroughAfterImpact`, the lighter one `Solid`.
- `drop` is `closing² / 2g` in motion units (65 536 to a cell), rounded. The
  solver's gravity is 9.80665 cells per scaled second squared at every base
  unit, so a drop in cells means the same thing at every scale. A drop under
  `least_drop` is a piece settling and is not reported.

**In `host/drive/hunks/region.rs`:**

- `solve` takes the site's `StandingBody` list. An island includes every body
  whose bounds overlap its own, re-tested when the margin doubles.
- Hits come back in step order, then `(hunk, entity, part)`. An island that
  is solved again at a wider margin discards the hits of the abandoned solve.
- `BodyWorld::isolated_fall` and any later shortcut under H22 treat a body in
  the swept bounds as a reason to solve in detail.
- `peer_view` and `peer_entry` carry the same bodies, so debris a viewer sees
  bounces where the admitted debris did. Peers discard their hits.

Who supplies the list is the host's:

```rust
// host/drive/
pub trait Bodies: Clone {
    fn standing(&self, session: &Session, site: Id) -> Result<Vec<Placed>, String>;
    fn after(&mut self, session: &mut Session, site: Id, struck: &[Struck])
        -> Result<(), String>;
}
pub struct Placed { pub entity: Id, pub pose: Pose, pub harm: Harm }   // harm: F4
```

`hunk_minute`, `hunk_act` and `hunk_span` take `&mut impl Bodies` and call
`standing` before each site's solve and `after` once its command is admitted.
They lower each `Placed` to a `StandingBody` with `part_boxes`.
`Posed`, the implementation in `host/`, reads `spatial_poses`. There is no
default that supplies nobody: a caller with no creatures passes `NoBodies` by
name, so leaving them out is visible in the code.

**Done when**, over drawn sites with drawn creatures and pieces: a piece
whose straight fall crosses a creature's boxes hits it, naming the part a
direct reading of the boxes says is first in that column; one whose fall
clears every box hits nobody; every piece falls asleep inside the world's
step budget; widening the starting margin changes neither hits nor resting
places; a creature outside every island's bounds changes no result; picks
still name what stands highest. Control: leave the frame out of `set_body`
and the first condition fails on any site window away from the origin.

## F4. The sim admits the hits

```rust
// cg/hunks/struck.rs
pub struct Struck { pub hunk: HunkId, pub entity: Id, pub part: PartId,
                    pub drop: u64, pub harm: Harm }
pub enum Harm { Body, Table }

// cg/history/command.rs
AdmitHunks { site: Id, moved: Vec<Moved>,
             struck: Vec<Struck>,         // both skipped if empty
             placed: Vec<(Id, Pose)> }    // bodies near a piece the sim has no pose for
```

The outcome gains, for each hit, the cells lost, the `Wounded` it caused, or
why it was refused. One refused hit leaves the others and the pieces standing,
as one refused piece does now.

`placed` exists because the tabletop keeps its characters' positions in its own
bindings. It says where those bodies stood for this command and stores nothing.
An entry for a body the sim already poses is refused, as is one for a body that
is dead or lives elsewhere.

**Checks.** The piece is in `moved` at the revision the sim holds. The entity
is alive, lives at this site and has the part. The drop is no more than the
site's `speed_bound` in cells plus the height equivalent of any push waiting
on that piece. The part's box, from the held or given pose, lies within the
speed bound of the piece's last place. A part or creature an earlier hit in
the same command destroyed is recorded as already gone, not refused.

**How much a hit takes** (`Harm::Body`):

- Energy is `hunk_weight * g * drop`, in picojoules from milligrams and
  micrometres, in `u128`. The whole energy of the fall is spent on the
  creature: it stands on the ground with nowhere to go.
- Destroyed volume is that energy over `toughness`, the joules it takes to
  destroy a cubic centimetre of tissue. Default 1.
- Cells lost are `capacity(part) * destroyed / volume(part)`, and the
  fraction left over is settled by one draw keyed on the entity, the piece
  and the tick. Working by share of the part keeps this right where a part is
  64 cells of a millimetre creature and where it is one cell of a person a
  foot to the cell.
- Hits by one piece on several parts in the same step split its energy
  equally.
- Energy left once a part is gone passes to the part it hung from, and stops
  when it is spent or the root dies.
- Wounds go through the existing `wound`, so severing, spilled matter, the
  creature's memory of being hurt and death all follow as they do now.

`rules.struck` is an optional block holding `toughness` and `least_drop` (a
sixteenth of a cell). The founding of a new world copies the defaults in, and
a world can change them. Absent means no wounds from `Harm::Body`, as before
(doctrine, Schema 10): in an older world pieces meet creatures and one makes
way for the other, and nobody is hurt. A test that pins a new world's digest
changes with it, in the same commit.

What the defaults give, for judging them: a ten-millimetre cube of rock
falling thirty centimetres destroys about eight cubic millimetres, a scratch
on a mouse. A 64-millimetre cube from the same height destroys two cubic
centimetres, more than a mouse's head. A one-foot cube of rock falling ten feet
destroys about two litres of a person.

**`Harm::Table`** admits and records the hit and wounds nobody. F6 resolves
it.

**Making way.** The lighter gives way, after the pieces are admitted:

- `snap` and `settle` in `isometer-space` take a list of blocked boxes: the
  parts of every body heavier than the piece. A blocked cell cannot be rested
  in and does not support. Without this a piece asleep on a creature's back
  finds no support inside the snap radius and is dropped through it.
- A creature whose boxes a resting piece now fills is stood again through
  `embodiment::settle`, nearest clear stand first, in this command and not at
  the next tick's `settle_drifted`, which returns early in worlds with real
  travel times. `after` does the same for bodies the sim holds no pose for.
- With no clear stand within reach it stays, pinned under the piece, and is
  tried again at each boundary. Being pinned adds no state and no harm.
- A rooted plant is struck like anything else and never moved.

**Done when**, over drawn worlds, creatures and collapses:

1. No admitted piece rests in a cell of a heavier creature, and every lighter
   one it lands on is stood clear, or no clear stand exists by exhaustive
   search of the reach.
2. Cells lost, averaged over at least 256 draws, match the energy worked out
   by hand to within 5 percent; more weight or more height never takes fewer.
3. Matter in the site, the creature and its fragments is conserved through
   every wound.
4. A replica that replays the log without a solver reaches the same state
   hash. A log written before this plan replays to its old hash.
5. A severed part laid where it hung does not wound the creature it came
   from.
6. Each check refuses a forged hit: wrong revision, wrong site, a missing
   part, a drop over the bound.

Controls: drop the blocked boxes and 1 fails; report hits for pairs that
start in contact and 5 fails.

## F5. Mesocosm

- `mesocosm-runtime/src/continuation/round.rs` passes `Posed` to
  `hunk_minute`. That is the running game's one step of its loose pieces, so
  the page, `--play` and background passing all go through it.
- **Creatures with no pose.** Only some residents are stood at a cell; the
  rest hold a patch or nothing (`cg/spatial/tier.rs`), and a slide would miss
  them because nobody was looking. Before the solve, the host issues
  `Command::StandWithin { site, min, max }` for each moving island's bounds.
  It stands residents there by the lottery `draw_into_frames` already runs for
  a window; split that function so it takes the frame. The command is logged
  and is skipped when it would stand nobody, and `unplace_far` clears the
  stands afterwards as it does now.
- A daily world keeps places nobody follows as populations with no
  individuals (`daily-settlement`). A slide there strikes nobody. That is
  that plan's grain, recorded here as a limit.
- A severed part falls like any piece and can hit whoever is beneath.
- A round's happenings tell the player when a creature they hold is struck:
  by what, how far it fell, and what was lost.

**Done when** the retained played round, driven from a saved starter world as
the page and `--play` drive it, has a drawn overhang cut loose above drawn
creatures and wounds the ones under it, and only those; the same requests
with zero, one and three windows open give the same hits, wounds and resting
places; the pass resumes from a save taken between the cut and the landing
with the same result; and a round with nothing loose costs no more than it
does now, by the existing `round.hunks` timer.

## F6. The tabletop

**Bodies.** `Table` implements `Bodies` in `isocosm-native`: every living body
at the site with a pose or a `GameBindings` position, through
`ruleset/frame.rs::physical_point`, with its part boxes. A creature with an
edition sheet is `Harm::Table`; one without is `Harm::Body`, wildlife in a
living campaign included. If attacks come to derive a sheet for a resident that
has none stored (doctrine, VTT 5), hits follow the same test. A character handed
over to another table (`playing` refuses it) is still in the way, and the
resolver below passes over its hits.

**Every place that steps pieces takes it.** `native/hunks.rs::settle` and
`advance` take the bindings, re-stand characters through `keep_standing`
after each boundary, and return the hits with their ticks:

| Caller | When |
| --- | --- |
| `board_hunks/motion.rs`, from `ruleset.rs` | After an edition action |
| `ruleset/elapsed.rs::advance_round` | Combat rounds |
| `native/edits.rs::submit_edit`, reached from `game.rs`, `map.rs` and `map/works.rs` | Building and breaking |
| `native/game.rs`, `submit_access` and `submit_game_input` | Every other accepted input |
| `native/time.rs` | Agreed downtime |
| `native/commands.rs` | `Replay::with_commands`, which holds no bindings and takes `Posed` |

`advance` retries a span on a clone when it runs over the operation budget,
so the bindings are cloned and discarded with the session. `keep_standing`
now runs only after edits and two kinds of action; it runs after all of them.

**One resolver.** The layer that holds `sections` passes the returned hits to
`ruleset::struck(session, sections, hits)`, the only code that turns them
into damage. Each caller above reaches it or returns the hits to one that
does. The list is `#[must_use]`, with `unused_must_use` denied in the crate, so
a caller cannot quietly lose it.

**One blow per creature per settle.** A collapse is many pieces. Its hits on
one creature are resolved once, by the greatest drop, with the number of
pieces in the note. Forty lumps of one ceiling are not forty saves.
Drop in feet is `drop * unit`, rounded down.

| Edition | Damage |
| --- | --- |
| 5e | The falling dice for that height, 1d6 per 10 feet up to 20d6, bludgeoning. Dexterity save against DC 15 for half. SRD 5.1 has no rule for a dropped object; its Collapsing Roof trap is DC 15 Dexterity for half. |
| PF2e | A dropped object uses the falling-on-a-creature rule: half the feet fallen, Reflex DC 15, critical success none, success a quarter, failure half, critical failure all. |
| Ars Magica 5 | A bonus of 1 per two feet, doubled for rock, plus a stress die, against Soak plus a stress die, through `Table::hurt`. |

- 5e and PF2e use `lattice::fall`, which gives that function its first
  caller. Its Ars branch returns 5e's dice; replace it with Ars's own rule.
- Damage goes through each edition's existing `hurt`, so unconsciousness,
  concentration, dying and Ars wounds follow. The struck part is passed to
  every `Command::Wound` those paths issue, which send `part: None` today.
- Dice come from `state.rng` and are logged as `RollRecord`s in an entry of
  its own kind, which no seat can submit as an action.
- The save's difficulty and whether falling pieces hurt at all are table
  settings, defaulting to 15 and on.
- A seat learns of a hit where the edition's sight rules let it see the
  creature struck, and otherwise not.
- `Harm::Table` with no edition loaded cannot happen: with no edition there
  is no sheet, and the creature is `Harm::Body`.

This is the tabletop's first use of Conatus bodies, which `bodies` BO15 has been
waiting for. The key is the sim's entity, which every placed character has.

**Done when**, over drawn tables: every caller in the table above, driven
through its public entry with a piece cut or left loose above a character,
produces the hit and the edition's damage; nothing outside `native/hunks.rs`
calls the host's hunk functions; damage and saves match
each edition's table for drawn drops, including both sides of 10 feet, 200
feet in 5e and 5 feet in PF2e; a drawn collapse gives each creature one save;
a table without a living world, one without an edition and one with neither
all settle their pieces; a guest and a reopened campaign reach the host's
state; and a seat that cannot see the victim is told nothing.

## F7. What it looks and costs like in play

Not a gate on F1 to F6.

- `isocosm-genet`'s scripted table (`ISOCOSM_SCENARIO`) gains a scene: a
  wall brought down on a drawn group, with the characters moved clear, the
  rolls in the log and the rubble at rest. Mesocosm has no layer that draws
  loose pieces yet, so its captures wait for one and its report of the hit
  is the text from F5.
- Measure the solve with 0, 16 and 64 creatures in the island against 40
  pieces, in the receipts.

**Done when** the scene plays to the end on the real host and the figures are
in the receipts.

## Limits

- A fall cut off by the step budget starts again from rest at the next
  boundary, because velocity is not kept, so its hit is understated. H22's
  retained islands end that.
- Energy is the piece's fall, not its spin, and takes no account of how sharp
  it is.
- Pieces lighter than a creature can heap around it and wall it in. It is
  then as stuck as behind any wall.
- A load a creature carries is not in the solve now and stays out of it, so a
  piece passes through the load and hits the carrier.
- Two hits on one creature in one boundary see it where it stood when the
  boundary began.

## Questions

None open. These are picks made so that work does not wait. Each is easy to
change later and none is ruled:

- the lighter gives way, and nothing is thrown (F3, F4);
- one joule per cubic centimetre, and no wounds in worlds founded earlier (F4);
- one blow per creature per settle, by the greatest fall (F6);
- 5e's save, DC 15 for half (F6).

A question raised during the work takes the next `falling-debris D<n>`.

## Decisions

- **D1, plan creatures into the physics world (2026-12-28):** "Yes." Mark,
  asked "I'd plan putting creatures into the physics world next, so debris
  can hit them. Want me to?", after being told that only tests put creatures
  there and that a falling chunk of wall passes straight through them.

  Links: area Bodies and anatomy · draws on 1388, 1465, 1084, 1489, bodies D1 · summary Creatures stand in the physics world loose pieces fall through, so debris strikes them.

## Findings

- 2026-12-28: no shipped world outside Eponym gives a ground material a
  density, so `hunk_mass` is zero for every piece of ground and the solver
  gives each the same one milligram.
- 2026-12-28, scratch trials, not kept. Rapier 0.36.1, voxel cubes of 1, 4
  and 12 cells dropped on a fixed box:
  - The hook's closing speed gave drops of 0.49, 3.01, 30.24, 300.87 and
    2 999.73 cells for falls of 0.5, 3, 30, 300 and 3 000.
  - A cube dropped from 0.5, 3 or 30 cells came to rest on top of the box,
    which is why making way is part of the plan.
  - Clearing contacts each step reported a fall of half a cell 48 to 144
    times, at up to 5.93 cells. Filtering the pair after the first step
    reported it once, at 0.49.
- 2026-12-28, scratch trial through `TactileWorld` on six drawn sites, one
  drawn piece each, no creature. From 1 000 cells one piece went straight
  through the ground beneath it, and from 3 000 at least one did. At the
  starter's scale 1 000 cells is a metre.
- 2026-12-28, same sites with a creature under the drop: beside a capsule,
  none of six pieces dropped 30 cells was asleep after 2 500 steps. On a box,
  all eighteen dropped 10, 30 and 100 cells slept within 566.
- 2026-12-28: a severed part is laid as a loose piece exactly where it hung
  (`cg/hunks/parts.rs`), so it starts in contact with its former owner.
- 2026-12-28: falling-object rules read from
  [Pathfinder 2e's falling rules](https://2e.aonprd.com/Rules.aspx?ID=2353)
  and [their compendium copy](https://roll20.net/compendium/pf2/Falling),
  [SRD 5.1's Collapsing Roof](https://dnd-srd-sphinx.readthedocs.io/en/latest/trap/collapsing-roof.html)
  and [Ars Magica's Obstacles chapter](https://redcap.org/page/Ars_Magica_Definitive_Edition,_Chapter_Eleven:_Obstacles).

## Progress

- 2026-12-28: plan written. Nothing built.
