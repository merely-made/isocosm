# Bodies

**Status · 2026-12-28:** in progress. [Response capacity](#response-capacity)
is a new design requirement on grown bodies, not a reading supplied by
the current nervous system. BO7 owns legal articulation, BO2 strength
limits and BO17 driven joints and simultaneous uses. See
[final shape W4](../../design_docs/2026-12-28_final_shape_plan.md#w4-shared-60-hz-motor-circuit-locomotion-terrain-foothold-ik-and-places-grain-minute-foraging)
for the one foreground motor and cases 1489 and 1494 for the division of work.

**Status:** 2026-10-28: cut from `2026-10-22_body_appearance_plan.md`,
`2026-10-22_foot_placement_plan.md`, `2026-10-23_senses_foraging_plan.md` and
`2026-09-26_body_binding_plan.md`, which are archived in
`archive_docs/2026-10-28/`, plus the body-related remainders of the
presentation, place graph, sim and execution plans. Built: tissue colour through
the smooth path, native recipe proportions with role-based selection, native
chains, paid upper/lower/foot chains with weight shifting, intermediate stances,
supported turns, posed-mass balance, terrain sight rays and a complete-route
requirement for food. Open: per-connection blending, the strength phase, the
full-density calibration, richer senses, sense tissue in generated consumers
(BO18), and the body-binding module, approved to build on 2026-12-28 (D1) and
planned in Seiche's
`design_docs/seiche_docs/implementation_strategy/2026-12-28_body_bindings_plan.md`.

**For:** bodies in the world: how they look (appearance), how they stand and
step (footing), what they sense (senses) and how a sim entity's body is bound to
a physics body (binding). Design core: isometer owns the integer chain geometry
(the paid upper, lower and foot chains and their sole poses), and native
admission owns the support check that stand, route, birth and occupancy
admission must pass (doctrine Bodies 2: geometry is isometer's, physiology the
sim's). Not here: tick latency and cold route, startup and Places search cost
(`sim-execution`, its Speed bars); the detail ladder, far-rung marks and the
tenant path (`orthographic-voxel-presentation`, including the far-rung function
tint question); effects and magic (`functional-generation`); the world store's
lifts (`place-graph-engine`).

## Decisions (Mark, 2026-10-22, unnumbered)

Each was put as a card with its evidence; the option Mark chose is quoted.

- **Chains.** "Accept chains in native recipes." The jointed sheet's paid
  chains (legs with feet, stalked leaves, note dated 2026-09-04) reach play;
  admission still prices each step. Reverses no live case: the refusal was a
  phase boundary of the archived VB2 phenotype work, not a ruling.
- **Blending.** "Soft at joints, crisp at plates, shells and mouths." One
  blend radius per connection, carried by the part graph.
- **Scaling.** "Adopt both: actuation by area, mass by volume." Feet support
  what their cross-section can bear; long slender links reach but carry less.
  The constants are Mark's to number.
- **Order.** "Materials through the smooth path first." Then the generator
  uses the sheet's shapes, then chains, then proportions.

## Decisions (numbered)

- **D1, build the binding module (2026-12-28):** "I say yes." Mark, on being
  told that BO13 records which physics body belongs to which creature or
  token, that ruling 346 builds it when he says, and that BO17's jointed
  bodies come after it. This is the build word 346 waited for. Read as
  covering the module (BO13) and its adoption in the shared adapter (BO14).

  Links: area Stack and engine · draws on 346, 348, 349, 350, 351, 352 · plans bodies · summary The body binding module is approved to build in Conatus, then adopted by the shared tactile adapter.

- **D2, dimensionless bearing constants and root-localized inventory mass (2026-12-29), refines bodies.16 and applies bodies.2 and bodies.5; promoted to case 1545.** Mark: "(Recommended) 125 body-voxels per limb cross-section voxel^2 (100 mg/voxel^2 at 1 mm: 900 mg per 1x leg, 2,500 mg per 2x leg) and 180 body-voxels (144 mg) per dry foot-pad cell, weighted by living contract+support share when physiological cells exist, adding unplaced Entity.accounts mass at doc.root"

  Links: area Bodies and anatomy · draws on 1545, 1088, 1489, 1494 · plans bodies, final-shape · summary Bound per-leg bearing by 125 body-voxels per limb cross-section voxel^2 and 180 per dry pad cell (weighted by contract+support share), adding unplaced inventory mass at doc.root.

- **D3, response retention and readiness from reachable conduct and gate cells (2026-12-29), refines bodies.10; promoted to case 1547.** Mark: "(Recommended) Use existing functions on BodyRules: remembered = reachable (conduct + gate) cells / 2 (requiring at least 1 connected sense cell), and ready = min(remembered, 1 + reachable gate cells + reachable conduct cells / 4), halved (min 1) on non-neural BO21 slow-signaling paths"

  Links: area Bodies and anatomy · draws on 1547, 1079, 1484, 1485, 1509, 1510 · plans bodies, composition-and-behavior · summary Derive remembered and ready response slots on BodyRules from sense-reachable conduct and gate cells, halving readiness (min 1) on non-neural slow paths.

## Constraints
- Any fork with more than one defensible answer returns to Mark; a phase that
  shows something is verified with a picture where visible; inheritance variance
  over shape choice is kept. Capacity-scaled limb templates are only 1x and 2x
  half-extents; multi-function authored templates retain declared allocation;
  omitted bounds and fixed presets retain historical dimensions. Source:
  `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:79-83, 147-155`.
- The strength constants are Mark's to number; numbered on 2026-12-29 in D2
  (case 1545: 125 body-voxels per limb cross-section voxel^2 and 180 per dry
  foot-pad cell, weighted by living contract+support share, with unplaced
  `Entity.accounts` mass added at `doc.root`).
- No new shape name is coined (doctrine, Naming 3).
- A change to bounded body search keeps every route, posture, work and paid-stride
  budget; stance states are not pruned. Source:
  `archive_docs/2026-10-28/2026-09-11_orthographic_voxel_presentation_plan.md:81-86`.
- A refused chain step keeps the biology and withdraws the picture, as a refused
  placement does today.
- Binding (ruling 346 to 352): bodies only, on a borrowed shared `BodyWorld`;
  the module names no product type and adds no dependency to conatus; a moved
  body keeps its id and a shape revision change respawns; no `BodyId` is
  serialized. `TactileWorld` stays advisory; native integer placement admits
  saved poses.

## Phases

### Appearance

#### BO1. Blending per connection (was B4)
Each connection in the part graph carries a blend radius, soft at joints and
crisp at plates, shells and mouth openings. The renderer reads it; no part
changes its envelope. Not built. Gradient-based blending (Gourmel 2013) stays an
option "if bulges remain, as its own later phase".
- Done when: "a frame shows a mouth opening and a plate edge as crisp against a soft joint on the same body; the implicit renderer's tests cover both settings; cost measured against the current single blend on the same frame and reported, not judged."
- Needs: part-graph connection data; the implicit renderer (`isometer-render`)
- Rulings: Mark, 2026-10-22: "Soft at joints, crisp at plates, shells and mouths."
- From: `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:43-44, 126-136`

#### BO2. Strength by area, mass by volume (was B5)
A limb's actuation scales with its cross-section and a body's mass with its
volume, so a long slender link reaches but carries less and a stout one bears
more. Numbered in D2 (case 1545): 125 `BodyRules` reference body-voxels per
limb bottleneck cross-section `voxel^2` (100 mg/voxel^2 at 1 mm: 900 mg per
`1x` leg, 2,500 mg per `2x` leg) and 180 reference body-voxels (144 mg) per
dry foot-pad cell, weighted by living `contract + support` cell share when
physiological cells exist, with unplaced `Entity.accounts` mass added at
`doc.root`. Force and load dynamics stay out: muscle force, actuator capacity,
force balance, friction, momentum, per-foot reaction forces. Root transfers
are kinematic in BO2. BO17 owns those dynamics.
- Done when: "the gait refuses a stance whose feet cannot bear the body and chooses another; the same seeds still reproduce; a proposal of the constants with evidence has gone to Mark and come back numbered."
- Needs: BO3 (calibration evidence); D2 (case 1545)
- Rulings: Mark, 2026-10-22: "Adopt both: actuation by area, mass by volume." D2 (case 1545).
- From: `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:46-48, 138-140, 288-296`; `archive_docs/2026-10-28/2026-10-22_foot_placement_plan.md:166-170, 384-386`

#### BO3. Full-density calibration gate
Walking tissue fills only 0.055-0.350% of current-part capacity, unlocalized
entity inventory is not in part loads, and pad contacts are summed per foot as
quasi-static readings, not per-foot reaction forces or a strength law. Growth
beyond the founding mass in a walking pose is not established. The posed-balance
draw is short and "cannot calibrate strength constants". A per-foot force split is
not invented here.
- Done when: report the measured range of tissue fill, inventory placement,
  total mass and support loads across growth stages, including full-density
  draws. Separate unplaced inventory and report failures rather than treating
  missing mass as zero or fitting strength from an empty fixture. Return
  the ranges and suggested constants to Mark under BO2.
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:196-209, 280-286`

#### BO4. Curved leaf and shell contents, and anatomy vocabulary
The captured plates still read as panels even with better proportions: flat
shell plates read as side panels and upright fronds as signs. Wanted: curved leaf
and shell contents inside the declared volumes; species likeness and surface
markings; shells, tapering, rounded forms and coherent surface patterns; a larger
finite voxel shape bank; a broader controls inventory, arbitrary topology edits,
chain variation, per-part generation traces and surface-pattern variation. Core
does not enforce whole-body self-intersection freedom. Population rendering cost
for generated anatomy is unmeasured. Flight, swimming, climbing and root
physiology stay application capabilities.
- Done when: not stated; owed
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:298-301, 342-346`; `archive_docs/2026-10-28/2026-09-11_orthographic_voxel_presentation_plan.md:1708-1713, 1767-1773, 1838-1842`

#### BO5. Cross-site camera follow
Dev follow moves the camera while the scene still selects the played critter's
native site; one draw's final still is blank after the played critter changes
sites; another's first follow entered a journey. Cross-site following is not
qualified.
- Done when: not stated; owed
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:219-223`

#### BO6. Grown-body sampling cost
Long runs of grown-body sampling were stopped after about 24 minutes at high
working sets, so shorter cuts of the same worlds were used; shared-machine runs
do not qualify round latency or attribute the delay to one physical stage.
Startup still rejects many candidates for physical stands or nearby food
(eligibility unchanged). The latency bars themselves belong to `sim-execution`.
- Done when: not stated; owed
- Needs: `sim-execution` (Speed bars; its cold route and startup search items)
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-22_body_appearance_plan.md:172-176, 345-346`

### Footing

#### BO7. Articulation in native admission
The question here is whether a pose is legal, independent of how it was
reached. Derive joint axes, limits, connections, occupied spans and support
requirements at the current body revision. Use the same description for
birth, standing, occupancy and end-of-minute admission. The current paid
upper/lower/foot chain is one supported case. A missing chain does not
establish either a particular alternative gait or an inability to move.

At route grain publish the clearance envelope, allowed modes and speed
bound to the `Places` search. Recheck the next passage on a relevant edit.
A route is a candidate. Check the actual stand at placement and handback;
an end pose does not prove swept clearance. Swept contact and forces are
foreground work (BO17), never a limb simulation inside each search edge.

- Done when: the same legal, overlapping and out-of-range poses have the
  same verdict at every applicable admission point. Changing one joint,
  support or passage invalidates the old reading. Test a nonstandard chain,
  asymmetric injury and a body without feet. Compare against the existing
  paid chain and refuse a stale body or terrain revision without mutation.
- Needs: Bodies 2 and 16, the grown geometry and declared joint ranges.
  A native check does not require a Conatus body or an operating motor.
- Rulings: 1088, 1489, 1494
- From: `archive_docs/2026-10-28/2026-09-11_orthographic_voxel_presentation_plan.md:407-411, 569-573, 657-660`; `archive_docs/2026-10-28/2026-10-22_foot_placement_plan.md:164-167`

#### BO8. Gait: turns, stages and sampling
Mark, 2026-10-28, on quantized facing: "Except for things like maybe feet, which are automatically placed anyway, so might as well do quantized facing and then use that for the leaning and the, you know, the body weight and which weight is on the foot and, you know, to determine like if somebody has balance and whether or not they're gonna trip and all that stuff." A direction for this phase, not a ruling on its form: feet take a quantized facing, and lean, weight per foot, balance and tripping read from it.
Turning is conservative: a longer route may still lose to a short sideways step,
and slope refusals were not re-stated after supported turns landed. Only one foot
swings at a time; multi-stage footholds and richer body articulation remain
possible follow-ups, and this work does not stretch limbs or relax support.
Terrain clearance is checked only at the quantized rendered phases (at least 128
for the original gait; at least 128 or 16 per moving foot for explicit strides),
so unsampled continuous trajectories and other engines' physics are not qualified.
Continuous moving-body contact dynamics are not qualified; the sample qualifies
three ticks, not long-term ecology or force-bearing locomotion.
- Done when: the W4 motor can turn and change support on a slope, preserve
  a planted contact until release and report a lost foothold. Compare the
  same accepted stands at different render rates; include a moving limb that
  would collide between two clear endpoint poses. Distinguish conservative
  search refusal from a physically observed failure.
- Needs: BO7 for native limits and support, W4 for the common motor.
- Rulings: 1489, 1494
- From: `archive_docs/2026-10-28/2026-10-22_foot_placement_plan.md:164-174, 292-294, 454-498`

#### BO9. Controlled-intent and bench remainders
Broader controlled intents (only Idle intents and one-tick carves exist), contact
localization (per-foot contacts, impact forces, water interaction need evidenced
inputs), material reactions, transparency, sound and integrated cost. Bench D:
real generated anatomy through ecological projection with terrain and causal
effects together, transparent compositing, full memory accounting, scaled
ecological scenes, GPU timing (timestamp queries disabled), application working
limits. A three-way generated depth oracle remains open. Uptake is
organism-level, not contact trace. Natural-checkpoint and donor-removal have no
native acceptance.
- Done when: Bench D: "equivalent camera, poses and pixel scale accompany correctness, first-frame cost, median/p95/max work, mesh/instance uploads, texture/staging cost and cache activity. Carry the equivalent-pose yaw baseline and document the renderer's policy for coincident surfaces; count foreground coverage separately from background. Record the source revisions and benchmark population, including unique geometry."
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-09-11_orthographic_voxel_presentation_plan.md:1922-2226`

### Senses

#### BO10. Sensing beyond terrain rays
Other bodies do not occlude terrain sight rays. Recognition, light, field of
view, smell, remembered food and learned recognition are separate work. Range
uses the existing foraging search bound and sensory tissue area does not scale
acuity; detection is any occupied part of food, with no light sensitivity or
field of view. Ordinary generated ecology leaves world and carried organ-system
maps empty even when a recipe has sensory cells; the default nervous network is
declared only for new physical founding and realized sensory networks only on
founders and developments, so older saved worlds are not regenerated. The
top-centre sight fallback should become sensor-part positions (`Process::Sense`
exists; Ground has no derived location for a living sensor part), and oriented
collision, facing, gait and deformability should refine the turning
cross-section. Stop rule: "prefer another causal join over declaring the current
encounter finished".
- Done when: not stated; owed
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-23_senses_foraging_plan.md:7-8, 49-55, 137-147, 195-198`; `mesocosm/design_docs/archive_docs/2026-10-28/2026-08-05_place_graph_engine_plan.md:1084-1109, 1136`

#### BO11. Complete routes and bounded search
A complete native route is required before food is selected. The 256-node bound
remains, and a failed search does not establish global unreachability; some
statically supported bodies still cannot swing a foot or reach a meal on their
local terrain. Bounded search refusals are not proofs: intermediate stances
recover the retained steep sensing world, but one first-cut search still exhausts
the bound. The sample qualifies three ticks, not long-term ecology.
- Done when: not stated; owed
- Needs: BO8; `sim-execution` (cold route search cost)
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-23_senses_foraging_plan.md:200-214`; `archive_docs/2026-10-28/2026-10-22_foot_placement_plan.md:288-294, 380-386, 489-490`

#### BO12. Forager target deliberation
On the `playable-loop` branch (unpushed at 2026-10-23) the forager target comes
from a route search ahead of the prey scan; its cost is deliberation the A1
battery does not exercise, and no battery measures it. The bar, if any, is
`sim-execution`'s.
- Done when: not stated; owed
- Needs: the `playable-loop` branch landing; `sim-execution` (Speed bars)
- Rulings: -
- From: `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-19_sim_execution_plan.md:461-472`

#### BO18. Generated consumers sense
Generated consumer founders carry living sense tissue, so an ordinary played
critter can detect remote food (doctrine World 8). Today most do not
(Findings, 2026-10-31).
- Done when: the consumer founders a generator draws carry living sense tissue,
  and an ordinary played critter finds remote food in play.
- Needs: -
- Rulings: `sim-execution` D46
- From: the runtime triage's group 4 (2026-10-28)

#### BO19. A prior reading per sense
Case 1079 ("Yes, one prior reading per sense"): a member keeps one previous reading of each sense it has, so a gradient or a trend can be read, as a bacterium compares a concentration now with one a moment ago (chemotaxis). The sim's sense readings are per tick today, so this is one new value per member and sense, in the save.
- Done when: a member with a sense holds its present and its prior reading, a seeded consumer that has only that sense climbs a gradient by comparing them, saves and replays from a draw alike, and a saved founding that does not name it replays unchanged (as with `Bodies::sensing`).
- Needs: BO18 (`Bodies::sensing`, the baseline sense by form)
- Rulings: 1079; doctrine Bodies 15
- From: `design_docs/archive_docs/2026-11-02/2026-11-01_living_worlds_research.md` section B and section C, question 2.

#### BO20. Use shapes a body's conducting network
Distinguish a used pathway changing caliber from practice inducing
new support for a processing unit. The latter follows the lineage's
developmental rules: whether, under which conditions, and how much.
Compare the same practice with spare capacity, growth prohibited,
supply interrupted and growth funded in competition with repair.

Case 1079 ("Yes, use shapes growth"): a system's conducting cells grow where flow runs and idle routes shrink (Physarum's rule), a development touching Bodies 6 and 10, the matter paid for along the route and returned when a route shrinks (doctrine Processes 15).
- Done when: in a seeded draw a body's conducting cells widen where a process routes flow and an idle route narrows over the same run; every cell's matter is paid for or returned, so the account balances; a narrowed trunk shorts what lies beyond as Bodies 10 has it; and the run replays exactly.
- Needs: -
- Rulings: 1079; doctrine Bodies 6, Bodies 10
- From: `design_docs/archive_docs/2026-11-02/2026-11-01_living_worlds_research.md` section B and section C, question 3.

#### BO21. Slow signalling by form
Case 1079 ("Yes, slow signalling by form"): a body without nerves joins its systems by a slower signal of its own form, electrical or chemical in plants and fungi, by degree and with a lag. The nervous system joins systems for a process where a sense reaches both (doctrine Bodies 10); this is its non-neural variant.
- Done when: a plant or fungus body joins two systems where a sense reaches both through a signal that arrives after a lag set by its form and the distance, by degree; a nervous body's joining is unchanged; and without either, systems work alone as Bodies 10 says.
- Needs: BO18; BO19 for a sense the lag is read against
- Rulings: 1079; doctrine Bodies 10
- From: `design_docs/archive_docs/2026-11-02/2026-11-01_living_worlds_research.md` section B and section C, question 4.

#### Response capacity

Cases 1484–1485. A brain can coordinate learned responses, but a
particular organ, kingdom or level of sapience is not required. Read
sensing, memory and coordination from the parts actually grown and the
connections that work. Respect signal reach and delay, including BO21.
Sensing alone does not imply learning.

The body supplies two limits: how many responses it can **remember**
and how many can be **ready together**. Supply both through maintained
tissue. Account for the upkeep of extra tissue once, including that
supporting dormant memories. Waking a response is not another growth
payment. The [chooser](2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play)
owns which responses are kept and ready. The [systems sheet](2026-11-09_lineage_rounds_plan.md#lr4-the-systems-sheet-with-previews)
shows what the developed form can support.

**Ruled in D3 (case 1547).** Expose the two limits, contributing functions,
connections and upkeep by body revision on `BodyRules`: `remembered` is half
the living `conduct + gate` cells reachable from at least one living `sense`
cell (`0` without a connected `sense` cell), and `ready` is
`min(remembered, 1 + gate + conduct / 4)`, halved (`min 1` when nonzero) on
non-neural BO21 slow-signaling paths where `conduct == 0`. Do not count a
shared part's mass twice because it supports two functions. Test reach
separately from storage: loss of sight can make a visual condition unreadable
without establishing that the creature forgot the response.

[Personal structure and support](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l2-what-a-learner-can-change)
require a map from each memory to actual support and access paths.
Check which stored responses are reachable before considering readiness.
A lock prevents replacement; even a locked memory can be destroyed
with the tissue it requires. Test a signal cut, reconnection, destruction
and regrowth separately. Regrown capacity does not recover lost content.

**Done when** the preview and the grown form agree on both limits and
upkeep. Hold readiness at three; compare bodies funded for three and six
memories. Cross a habitat boundary and back. Recalling different responses
changes neither body mass nor the cost of keeping the underlying tissue.
Compare an animal and a non-neural form with the same relevant capacities
but different signal delays. Recheck after a body revision and on replay.

### Binding

#### BO13. The body-binding module in conatus
One table in `conatus`, generic over the consumer's key, holding which body
stands for which source. Approved to build (D1), not built. Conatus moved from
Mere to Seiche on 2026-11-07, so the module and its plan are there:
`seiche/design_docs/seiche_docs/implementation_strategy/2026-12-28_body_bindings_plan.md`,
phase B1, which restates the 2026-09-26 shape against Conatus as it is now.
- Done when: that plan's B1 done-condition holds.
- Needs: nothing. T2's terrain collider (rulings 330 to 335, 363) replaces
  `TactileWorld`'s terrain half on its own schedule and does not hold this up.
- Rulings: 346, 347, 348, 349, 350, 351, 352; 299; 330 to 335, 363; D1
- From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:222-284, 343-353, 363-364, 48-56`; `design_docs/archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:229-232`

#### BO14. The shared adapter adopts the module
`TactileWorld` is now `shared/isometer/crates/isometer-tactile`, which every
host shares, so one adoption serves Mesocosm, the VTT and `cosmograph-host`. Its
two maps, creatures by `u64` and loose pieces by `HunkId`, become one table
keyed by which of the two a body is. `pick` names a hit with one `key()` call
in place of two scans; the terrain body stays outside the table and is
recognized as now. The adapter still owns what the table does not: capsule
and mass lowering, each piece's content, pivot and admitted revision, the
count of holders per shared shape, and joints. It gives the table a new shape
revision exactly where `set_hunk` despawns and respawns a piece today, and
passes the running or parent body's velocity in the new description. A piece
already falling with the same content keeps its body, as now.
Mesocosm's old picking example and its receipt are gone, so a test replaces
them. Pointer picks on a drawn frame stay isometer's (347).
- Done when: the tactile, hunk and shown-pose tests of `isometer-tactile` and
  the hunk tests of `cosmograph-host` pass with their assertions unchanged; no
  other map from a source to a `BodyId` remains in the adapter; over a seeded
  draw of grounds with creatures and resting pieces standing clear of each
  other, every vertical pick names what a direct reading of the ground, the
  capsules and the pieces' voxels says is highest in that column, and two
  freshly built worlds give the same hits bit for bit; and `cargo check
  --workspace --all-features --all-targets` is green in every workspace that
  uses the adapter, or fails only where it did before the change.
- Needs: BO13 on Seiche's `main`
- Rulings: 346, 347, 348, D1
- From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:297-305, 354-357`

#### BO15. The VTT adopts the module
When its first conatus consumer opens: tokens as conatus bodies, tiles lowered
through `BoardWorld::stand`. That consumer is now planned: F6 of
[falling debris](../../design_docs/2026-12-28_falling_debris_plan.md) stands
characters in the solver through BO14's adapter, keyed by the sim's entity.
- Done when: "the retired profile's four tests (`lib.rs:366-469`), ported to the board's lowering, pass against the module, and a token's conatus body and its drawn body stand at the same world point for every tile and elevation of a seeded draw of maps."
- Needs: BO13; a VTT conatus consumer; the key question below
- Rulings: 243, 299, 346
- From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:307-317, 358-362`

#### BO16. Close the documentation left from Appendix A
Appendix A was written for Mere's plans, which have since been cut and moved.
The engine plan's text is now phase BB of Seiche's Conatus engine plan, and
Seiche's sources no longer carry comments, so the `Engine` passage is moot. What
is left is Graphshell's projection grammar plan
(`2026-10-28_projection_grammar_plan.md`): its gate C4, the second-consumer
comparison, and its question whether body bindings belong in that ledger.
- Done when: C4 records that the comparison was made on 2026-09-26 and names
  Seiche's body bindings plan as where the shared table lives, and that
  question is answered or withdrawn.
- Needs: BO13; a Graphshell edit
- Rulings: 346, 352
- From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:329-339, 511-722`

#### BO17. Articulated and multi-part binding
BO13–14 associate product keys with physics bodies. They do not decide
which tissues can drive a joint. [Falling debris](../../design_docs/2026-12-28_falling_debris_plan.md)
uses the admitted pose to receive impacts; its colliders can work without
muscles. Neither supplies the following two contracts.

**Uses.** Resolve the requirements of [LR7](2026-11-09_lineage_rounds_plan.md#lr7-abilities-and-their-routes)
against the living parts, items, partners, medium and available time together.
Return a complete binding or the unsatisfied requirements. Reserve the
whole use once, including exclusive parts shared by two techniques.
Knowledge, custody, available force and actual contact are different
readings. Revalidate on loss of a part, tool, partner or support.

**Coordination.** [Developmental control M](../../design_docs/2026-12-28_composition_and_behavior_plan.md#m-developmental-control)
assigns local controllers and connections during growth. Feedback and
practice can change how a use recruits its parts. They cannot supply a
missing support or increase a part's permitted load.

**Actuation.** Bind each mechanical output to its real attachments, allowed
motion, load and working tissue. Use BO2 for capacity, BO7 for geometry.
The shared foreground solver owns force balance, friction, momentum,
slip and reaction loads. Check occupied motion between stands. Preserve
the struck component through the result. Rebuild the affected joints
after a physics body is replaced; a solver handle never identifies tissue.
A handback proposes a pose, contacts and an optional bounded integer
`Exertion` witness (case 1546). Keep pose admission matter-neutral; settle
admitted exertion and harm through their native locomotion/upkeep processes or
the chosen edition resolver, once, within the single-tick metabolic cap
(Processes 1). Do not debit a pose change or animated swing as well.

- Done when: a two-part use cannot spend its first part after its second
  failed to bind. Losing one support changes the available force and can
  interrupt the use. Exercise slipping under load and regaining support,
  replacing a collider, and losing a borrowed tool. Check contact, payment,
  pose and replay against a cold reconstruction; a rejected proposal
  changes none of them. Include an edition-resolved hit and a native one.
- Needs: LR7 for the use; BO7, BO2 and BO13–14 for the driven physical
  binding. BO7 can be checked using supplied poses independently.
- Rulings: 346 to 352, 405, 804, 1233, 1234, 1471, 1489, 1494
- From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:3-24`; `mesocosm/design_docs/archive_docs/2026-10-28/2026-09-22_sim_plan.md:186-190`

## Remaining limits
One merged list; each names the phase that owns it.
1. Strength and static load limits (BO2); force, friction, momentum and reaction loads during motion (BO17).
2. Posed mass at realistic density; growth beyond founding mass in a walking pose (BO3).
3. Arbitrary anatomical joints, declared joint limits, ankle yaw (BO7).
4. One swinging foot, conservative turns, unsampled continuous trajectories (BO8).
5. Bounded search: refusals are not proofs of unreachability (BO11).
6. Sensing: occlusion by bodies, recognition, light, field of view, smell, memory, acuity by tissue (BO10).
7. Readability: plates as panels, fronds as signs, crowded silhouettes, unbuilt blending (BO1, BO4, `orthographic-voxel-presentation`).
8. Camera: cross-site follow unqualified (BO5); alternative comparison body modes (voxels etc.) keep declared rest volumes.
9. Scope of evidence: receipts qualify two or three ticks on short unchosen draws, not generations, epochs, ecological balance, dense populations, arbitrary site sizes or an interactive frame budget; Eponym headed qualification is absent (Eponym is only mechanically updated for the optional stride field, and its independent check stops before source compilation at its stale lockfile).
10. Cost: cold-start and startup viability search (`sim-execution`, BO6).
11. Physical continuation: automatic resettling, gravity, aquatic and flight support, all-individual placement, and persistent waking that accounts for pose and food-target reads as well as bodies (`sim-execution E1`).

## Deferred and parked
- **Eponym motion tests**: eighteen of thirty-one fail at baseline (no standable fixture position, missing ledges, `InvalidStart`, archive decoding), before the binding query setup is reached, so query refresh does not certify those motion and save paths. Belongs to `eponym-overlay`. Ruling 804. From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:416-420, 481-487`.

## Questions for Mark
- **Binding key for the VTT**: `(map, TokenId)`, or the site `PlaceHandle` under ruling 243. From: `archive_docs/2026-10-28/2026-09-26_body_binding_plan.md:307-317`.
- **Two bodies overlapping**: with embodiment enabled Cosmograph already rejects a handback intersecting a posed resident. The earlier question concerns motion between admitted poses and shared fixtures (case 941), not whether to accept an overlapping stand. From: `eponym/design_docs/archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:491`.

## Findings

- **2026-12-28.** [Admission](../../shared/cosmograph/src/spatial/handback.rs)
  checks source revisions, reach, final pose and contacts, not the force
  history. [Function lookup](../../shared/cosmograph/src/rules/body.rs)
  returns one living part. Separate BO7 from BO17 so neither a drawn pose
  nor that lookup certifies a multi-part use. BO2 excludes dynamics.

- **2026-12-28.** Where nearby creatures' movement lives is not open: case 1084
  (2026-11-02) split it by grain, and `sim-execution` D50 put the shared stepper
  in `cosmograph-host`. The entry here had outlived the ruling and is removed.
- **2026-12-28.** Only tests put a creature into a Conatus world
  (`set_critter` has no other caller). Loose pieces are solved against ground
  and other pieces (`cosmograph-host/src/drive/hunks/region.rs`), so a falling
  piece passes through a creature. Connecting the two is planned in
  [falling debris](../../design_docs/2026-12-28_falling_debris_plan.md).
- **2026-12-28.** [Carriage](../../shared/cosmograph/src/systems/carry.rs)
  measures tissue throughput. [Joining](../../shared/cosmograph/src/systems/nerves.rs)
  counts the share of cells reached through living connections.
  [Its controls](../../shared/cosmograph/src/systems/nerves_tests.rs)
  distinguish two of four from four of four. Neither count is the number
  of responses that can be remembered. The functional conversion is open.
- 2026-10-31: in 23 of 25 generated A1 worlds (probed 2026-10-28; founding's senses unchanged since), every consumer founder of the played lineage has no `function:sense` tissue, 25 of 28 bodies; with sight on, reach 0 and a search of 32, such a critter never detects food beyond reach. `edbb3b95` gave `foraging_play`'s control actor a sense cell, not the generator's founders (BO18).
- 2026-10-28: appearance B1 to B3 are in code: the tenant's `geometry.rs` calls `tissue_colour`, `--body-proportions varied|fixed` exists in `mesocosm-genet/src/main.rs`, and `cosmograph/src/datasheet/native.rs` takes appendage chains (the refusal is gone). Their picture and A1 evidence was not re-run; treat them as closed.
- 2026-10-28: no `blend_radius` and no area-scaled actuation in code, so BO1 and BO2 are unbuilt. `Walking.balance` (`spatial/embodiment/walking.rs`) and inherited limb sizes (`bodied.rs` `limb_scale`) exist.
- 2026-10-28 (superseded for BO13, BO14 and BO16 on 2026-12-28): no `BodyBindings` in this repository or in mere. `isometry-runtime` is gone; `TactileWorld` lives in `mesocosm-runtime/src/tactile.rs`; the query-refresh part of the old plan (Q15) is done. In mere, the conatus engine plan carries the "Body bindings" text (documented, not built) and the composition plan's C4 passage still reads "Open."; the `Engine` doc comment now says durable source bindings remain outside the runtime, so recheck A.2.1 at mere main before BO16.
- 2026-10-28: the old plans' superseded statements: the native adapter refuses chains (D2 lifted it); the rest-volume centre as the support proxy and "the presentation snaps an admitted turn" (posed-mass balance and supported turns replaced them for new worlds); "no admitted adjacent transfer" in the retained steep world (intermediate stances recover it); "richer turning and connected founding placement remain separate" (both landed; one search still exhausts 256 nodes); the Cambium supplier ambiguity of the senses plan appears resolved by later pins, not re-verified.
- 2026-10-28: the old body plan's receipt paths are Windows-style and unreachable on this machine.

## Progress

- **2026-12-29.** Recorded and implemented D2 (case 1545, BO2 dimensionless limb/pad bearing caps and root-localized `Entity.accounts` mass in `Balance::of_bearing` and `stride_load`), D3 (case 1547, `BodyRules` response-capacity derivation `rules::response_capacity` from sense-reachable `conduct` and `gate` cells, halving readiness on BO21 slow paths), and case 1546 (matter-neutral `Handback` with bounded native `HandbackExertion` settlement).
- **2026-12-28.** D1 recorded. BO13 pointed at its Seiche plan, BO14 and BO16 restated against where the code and records now are, two answered questions removed. Nothing built.
- **2026-12-28.** Recorded the body side of 1484–1485, separating
  retention, readiness and sensory access. Implementation remains open.
- 2026-11-02: case 1079's follow-through placed (the living-worlds research brief, extracted before it is archived, DOC_POLICY section 8): BO19 to BO21 here, LW1 and LW2 in the sim plan. Mark: "Extract, then archive", then "Split: sim + bodies".
- 2026-11-01: BO18 built as case 1071 (doctrine Bodies 15), behind `Bodies::sensing` (on for new foundings, off where a saved founding does not name it): animals touch at contact and smell within a radius each lineage draws in 4 to 16 cells (`bodied::embody`, `Rules::senses`), through air and water without a line of sight (`spatial/foraging/senses.rs` `Smell`); plants read light, soil and crowding at their site, and produce only while their shares cover one act (`ecology:produce-*` requires `Query::Sensed`); molds and microbes read their lineage's matter here against neighbouring sites, and a sensing territory's directed overflow goes down its gradient (`spread/direction.rs`); the world entity reads its site's births and deaths at the last tick (`senses.rs`, computed, nothing stored). No sense cell is added: of the 424 played fauna founders on `foraging_play`'s 18 seeds, all 424 smell and 60 carry sense tissue, as before. `foraging_play`'s ordinary A1 test passes; 1 of its 18 seeds walks (…882, at tick 1, food 2 cells away); 15 never place the critter and 2 have no edible food placed at its site. Still owed: a process that reads the world entity's sense; the independent spread crowd's reading of the gradient (it refuses a sensing world).
- 2026-10-31: BO18 added (`sim-execution` D46).
- 2026-10-28: cut from the body appearance, foot placement, senses and body binding plans.
