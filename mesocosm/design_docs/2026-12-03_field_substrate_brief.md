# Field substrate: GPU fields, lift and fold

**Status:** 2026-12-03: design brief, asked for by Mark, cross-examined
against prior art and primary sources the same day. It changes no code
except the probe's certification (case 1266, §2). Read at `640da21`. Type
names marked *(placeholder)* wait for a naming round (doctrine, Naming 3).
Drafted in a Claude Doc
(https://claude.ai/artifact/EhaxcwjpXsMGEpoz3KCVxH); this file is the
record. 2026-12-06: case 1311 adds a fourth class and a cell grain (§4 to
§6, §10), the guarded helpers' home is `isometer-core` (§7), and §11's
device owner is corrected to the host (case 1313). 2026-12-07: case 1315
names the fourth class `Stored`.

**For:** regional aggregates, forces and trends held as GPU-resident fields,
with individual NPCs and creatures lifted out of them when observed and
folded back when not, inside Cosmograph's accepted history. It cites the
[doctrine](../../design_docs/doctrine.md) by statement; where they disagree,
the doctrine wins and this brief is corrected.

## 1. The ask, in Mark's words

Mark, 2026-12-03, after the Phasis assessment: "yes, it needs semantic
layering to be useful. but i thought of burn, with the regional forecast. is
there a way to represent the aggregates and regional forces/effects/trends
as like, gpu-calculated fields from which individual npcs and creatures are
derived/rendered/recycled". Then: "perhaps a research cross-examination would
refine the concept technically? i would love to hear some elaboration", and,
on the result: "yeah, fix, and yeah, a brief".

Yes. Regional aggregates, forces and trends can live as GPU-resident fields,
and individual NPCs and creatures can be lifted out of them when observed and
folded back when not. The repo already holds both halves of the shape: the
band fold/lift pair in Cosmograph, and a candidate/accept pattern for GPU
proposals in isometer-lens. This brief joins them. Type names below marked
*(placeholder)* wait for a naming round (doctrine, Naming 3).

## 2. Cross-examination: what held, what changed

The overall split held up: integer state, advisory Burn, lift and fold. Four
mechanisms changed: integer safety on the GPU, placement, the gate's
statistics, and how the regional model measures rates. Sources were opened and
read: specs, crate sources at the pinned versions, papers and developer
write-ups. They are listed in Sources at the end. The sections below are
revised in place.

| Claim in the first draft | Verdict | What the research showed | Revision |
| --- | --- | --- | --- |
| WGSL integer math is identical everywhere, so CubeCL integer kernels are bit-exact | Wrong as stated | The WGSL spec defines `x/0 = x`, `MIN/-1 = MIN`, and shifts mod 32. But CubeCL creates its modules with `ShaderRuntimeChecks::unchecked()`. Its SPIR-V and MSL paths skip naga and emit raw `OpSDiv` and `/`, where these cases are undefined, and naga never masks shift amounts. A real bug: `-1 % 3` gave 0 on NVIDIA Vulkan (wgpu #8191). | Guarded division, remainder and shift helpers shared by kernel and CPU reference. Signed math done in u32. The compiler path is a test-matrix axis. |
| 64-bit values as `(lo, hi)` u32 pairs | Holds | `SHADER_INT64` is native-only. WebGPU's only 64-bit feature is `atomic-vec2u-min-max`, with lo in component 0. | Use that layout, so the WebGPU extension can be adopted later. |
| Integer atomics are order-independent | Holds for the final value only | The `old` value an atomic returns depends on order, and overflow wraps silently. | Never allocate slots by `atomicAdd`. 64-bit sums carry into hi on wrap. |
| SHA-256 `draw` ports exactly | Holds | Every SHA-256 op is wrapping u32 math with fixed rotations. Existing WGSL ports pad on the CPU and fix byte order once. | Check against NIST vectors on every backend. Never call `rotr` with n = 0. |
| Burn is advisory only | Holds, and the reason is stronger | Autotune keeps whichever kernel benchmarks fastest, float scatter rounding varies run to run, and there is no deterministic mode. | The log records the quantised integers, never a model to re-run. |
| One device shared through `init_device` | Needs care | CubeCL submits every 32 tasks and waits on the whole device every 64 writes. It reads the *adapter's* features to decide what to emit. | The device is created with the features CubeCL reads. Renderer reads of CubeCL buffers only after an explicit flush. Field passes batched at the tick boundary. |
| Placement by largest remainder, ids in apportion order | Wrong | A change of one in an early column shifts every later id: mass teleporting. Hamilton's method also has the Alabama and population paradoxes. | Integer weighted rendezvous hashing keyed on a stable per-band ordinal. Webster is a setting for exact quotas. |
| Lift draws expression by `(seed, "lift", id, tick)` | Wrong | Keying on tick makes a re-lifted member look different: Sunshine-Hill's "fundamental discontinuity". | Identity-bearing traits key on `(seed, id)`. The tick keys only transient pose. |
| Tick hold stops LOD churn | Weak | Prior art pairs a spatial band (S.T.A.L.K.E.R.: ±10%) with a time hold, and stretches the hold by accumulated observation (LOD Trader). | Spatial ring plus tick hold, plus an observation memory per member. |
| Bands are a new aggregate form | Holds; it is a named method | This is Scheffer et al.'s super-individual. Parry & Evans found dynamics shifted once one super-individual stood for more than about 10 under density dependence. Deterministic coarse models cannot go extinct. | Count floor with stochastic integer draws below it. Representation count is a tested setting. |
| Gate: difference tests, Holm-corrected | Wrong logic | Admission needs every reading to pass, which is an intersection-union test, valid at level α with no correction. A non-significant difference does not show equivalence. | Per-reading TOST joined as an IUT, a conformal error band, and an e-process monitor for mid-span refusal. |
| A learned term may predict stocks | Weak | Conservative-by-construction surrogates predict fluxes. | Terms output per-process rates; the rule's fixed stoichiometry keeps conservation structural. |
| A Burn net is the coarse term | Improved | Constrained SINDy fits sparse, interpretable coefficients under linear constraints, and the fine sim records transaction counts, so its noisy-derivative weakness goes away. | Constrained SINDy is the default term; the neural term is the fallback. |
| `observe` measures rates from the start of the sample | Wrong | Equation-free and HMM methods measure only after a healing window, because a freshly lifted state carries arbitrary fine detail. Projective error grows with the projected span. | Heal window plus measure window, a plateau test, a seed ensemble, and a capped project span. |

One finding reached past this design. The `probe` module Holm-corrected its
equivalence family, though a comparison is equivalent only if every reading is
certified: the same intersection-union test. Fixed on 2026-12-03 (case 1266):
each reading's equivalence is now certified at α uncorrected. The difference
family keeps Holm, because a comparison is different if *any* reading is
detected, a union test, which is where Holm belongs.

## 3. What the code already holds

| Piece | Where | What it gives the field substrate |
| --- | --- | --- |
| Bands: one representative body, a count, a signed pool | `cosmograph/src/band.rs` (`fold_bands`, `fold`) | The far aggregate form. Folding conserves every account (its tests assert matter, totals and count). |
| Lift | `Population::lift_shared` in `population.rs` | Splits one id out of a band, the pool shared by counts, the remainder to the lifted member. |
| Pointed identities | `Simulation::band_identities` | Roots, relations, released, nudged, record holders, legend and authored events never fold. |
| Tier line | `spatial/tier.rs` (`near`, `foreground`) | Near = attention roots plus members posed in a camera frame, cut at the world's cap. |
| Regional outlook | `coarse.rs` (`RegionalModel::observe`, `project`) | Integer rates measured on a fine sample, applied to regional stocks with u128 fixed point. No verification step yet. |
| Diffusion | `diffusion/mod.rs` (`percolate`) | Pure integer kernel over a square column grid, a scalar reference for tests, atomic refusal on overflow. |
| Climate, light | `climate.rs`, `light` | Pure functions of rules, site and tick: nothing stored, nothing hashed. |
| Drift | `lineage/drift.rs` | Integer weighted mean over groups at an epoch boundary, committed as commands. |
| Draws | `lib.rs` `draw` | SHA-256 keyed by seed, domain and values, independent of visit order. |
| History | `history.rs` (`Entry`, `Command`, `Witness`) | Replay re-runs commands; checkpoints carry a witness. |
| GPU proposal receipt | `isometer-lens/examples/resident_ground.rs` | Burn proposes from a `PlaneClass::Temporary` plane; Ground accepts the integer consequence against a read epoch; the accepted delta replays without Burn. |

Doctrine already sets the frame: Processes 6 (the crowd, lifting by seed,
restriction conserves), Directing 5 (far inside the rendered area is
presentation; the aggregate outside never depends on the view), Processes 5
("nondeterministic water is fine where a field directs it"), Stack 8 (compute
is CubeCL).

## 4. Three field classes, by authority

Every field channel belongs to exactly one class, and the class decides who
may read it and how its values reach state.

| Class | Holds | Arithmetic | Stored and hashed | Who reads it |
| --- | --- | --- | --- | --- |
| Conserved | Matter by account, member counts by band slot, biomass | Integer only | The ledgers and bands are the state; the field is their struct-of-arrays projection | The sim, through kernels whose output is a state transition |
| Pure | Climate, light, route travel time, habitat suitability readings | Integer only | Neither: a function of rules, place and tick | The sim (CPU function) and the GPU (cache that must equal it) |
| Advisory | Forecasts, pressures, trends, learned suitability, fitted terms | f32, Burn tensors | Never | Nothing in the sim. Its output reaches state only as an accepted command with an integer payload |

The rule that makes this safe: a Conserved or Pure kernel has one definition,
the CPU reference, and every backend must equal it bit for bit. An Advisory
value never enters state directly; replay reads the command it produced and
never runs the model again. This is the resident_ground receipt's split
(`PlaneClass::Exact` versus `PlaneClass::Temporary`), widened from one carve
to the whole substrate.

**A fourth class (case 1311, 2026-12-06).** Fire's heat has memory, is not
matter, and is read by the sim, so it fits none of the three. Mark chose "A
fourth class for stored conditions", and on 2026-12-07 named it "Stored"
(case 1315).

| Class | Holds | Arithmetic | Stored and hashed | Who reads it |
| --- | --- | --- | --- | --- |
| Stored | A condition kept on the environment at a grain (Processes 4): heat and the burning flag per cell | Integer only | Yes: it is sim state, sparse, inside the witness; the plane is its cache | The sim, through kernels whose output is a state transition |

It has one definition, the CPU reference, and every backend must equal it
bit for bit, as for Conserved and Pure. The destructible volumes brief
(`design_docs/2026-12-06_destructible_volumes_brief.md`, §11.5) holds its
first channels.

## 5. Grains and the coarsening pyramid

Fields live at three grains, matching what the sim already keys by.

- **Columns.** Per site, a dense square grid over isometer's columns (Stack 5:
  soil, its diffusion and the reach field stay the sim's, keyed by isometer's
  columns). Planes are `side × side × channels`, row by row, the layout
  `percolate` already uses.
- **Sites.** The place graph between sites, held as CSR by destination
  (in-edges per site, sorted by source id). Spread along routes (Ecology 4)
  runs here.
- **Regions.** A label per site, re-derived each round from biomass by trophic
  slot (Ecology 2). A region is a reduction over sites, never a separate
  store.
- **Cells** (case 1311). Per site, the voxel cells of active bricks only,
  sparse. Fire and fluids run here. `conatus::resident::ChunkBounds` is
  already three-dimensional, and the kernels read the material plane
  resident_ground keeps on the device. G1 at this grain: per site and fluid
  account, the sum over cells equals the site's account, the pyramid being
  brick sums over the sparse set.

Conserved channels at column grain carry an exact pyramid, the Phasis idea
taken by name: each parent cell stores the sum of its 2×2 children, and the
children are read as offsets against the parent. Integer addition is
associative, so any parallel reduction order gives the same sum; this is the
property float fields lack and the reason Conserved channels are integer. A
region read is then one lookup per site at the pyramid's top, exact.

Invariant G1: for every Conserved channel, the pyramid root of each site
equals that site's ledger total in `coarse::census`. A mismatch refuses the
pass and leaves state as it was.

## 6. The semantic layer

A raw plane is anonymous `u32` cells. The semantic layer binds each channel to
a native key the sim already admits, so a field never invents a quantity
(Method 8). Channels are declared in world rules as data (Stack 14's data
rung), carried in the ruleset's content digest, and validated at admission.

```rust
/// The world's declared fields (placeholder names throughout).
pub struct FieldSchema {
    pub channels: Vec<Channel>,      // admission order is plane order
}

pub struct Channel {
    pub key: Key,                    // "field:...", unique in the world
    pub meaning: Meaning,
    pub grain: Grain,
    pub class: Class,
}

pub enum Meaning {
    /// Matter in place ledgers and spread stock (coarse::Reservoir::Ground/Surface).
    Account { account: Key },
    /// Far members of a lineage in one band slot.
    Members { lineage: Key, slot: SlotRef },
    /// Matter in living bodies of a lineage (Reservoir::Living).
    Biomass { lineage: Key },
    /// A rules Reading evaluated with no actor, per cell (must be pure).
    Reading { reading: Key },
    /// Supply and demand of one declared process at this grain.
    Pressure { process: Key },
    /// A model's estimate of another channel `horizon` ticks ahead.
    Forecast { of: Key, horizon: Tick, model: Digest },
    /// A stored condition of the environment at this grain (case 1311).
    Condition { condition: Key },
}

pub enum Grain { Columns, Sites, Regions, Cells }
/// `Stored` is case 1311's fourth class, named by case 1315.
pub enum Class { Conserved, Pure, Advisory, Stored }

/// A band slot is band.rs's Band key less its site and lineage:
/// age band, felt needs, and the form digest in varied worlds.
pub struct Slot { pub age: Tick, pub felt: Vec<bool>, pub form: Option<Digest> }
pub struct SlotRef(u32);             // index into a per-lineage slot table
```

Admission rules, each a refusal when broken:

1. `Conserved` admits only `Account`, `Members` and `Biomass`. Its unit is the
   ledger's own unit; no scale factor.
2. `Pure` admits only `Reading` whose query binds no actor and no draw, and
   route travel time. The CPU function is the definition.
3. `Advisory` admits anything, including `Forecast` and `Pressure`, and has no
   reader inside the sim.
4. A `Members` channel's slot table is rebuilt each fold from the live bands;
   slots past the world's slot limit stay as separate groups, never merged
   into an approximate slot.
5. Every key must resolve in the world's rules or lineages at admission; an
   unknown key refuses the schema.
6. `Stored` (cases 1311, 1315) admits only `Condition`, whose key
   resolves to a condition the rules declare. Its cells are sim state.

Rule 1 at cell grain: a fluid cell holds its amount in the ledger's unit,
from zero to its material's density, full at density, so no scale factor
enters. Such a channel declares a width of one `u32`.

On the device each channel group is one resident plane through
`conatus::resident` (`insert_plane`, `PlaneId`, `ChunkStamp`, `ReadEpoch`), as
resident_ground does. Conserved channels are `(lo, hi)` u32 pairs, so a cell
holds what a `u64` ledger holds: WGSL has no core 64-bit integer and
`SHADER_INT64` is absent on WebGPU, so the kernels do not depend on it. Site
and region totals stay `u128` on the CPU, as `census` keeps them.

## 7. Authoritative kernels: integer, gather, bit-exact

Conserved and Pure kernels run in CubeCL, integer only, with no float anywhere
in their path. Each is written as a gather: a thread owns one output cell and
reads its inputs, so no output depends on thread order.

**Percolate as a gather.** The CPU `percolate` scatters, giving each neighbour
`out / count` and the remainder one each to the first neighbours in W, E, N, S
order. The gather form computes, for cell `c`:

```text
next[c] = held[c] - held[c] / d
        + Σ over neighbours n of c:
            out_n / count_n + (rank_n(c) < out_n % count_n)
where out_n = held[n] / d, count_n = n's neighbour count,
      rank_n(c) = c's position among n's neighbours in W, E, N, S order
```

That equals the scatter bit for bit; the existing `scalar_reference` is the
oracle. Route spread on the site graph uses the same rule over CSR in-edges,
ranked by source order.

**Determinism invariant K1.** For every Conserved and Pure kernel `k`, every
backend `b` and every admitted input `x`: `k_b(x) == k_cpu(x)`, compared as
bytes. The backend is a host setting (CPU reference, CubeCL on wgpu); the
state hash never depends on it.

What keeps K1 true:

- No float, including in index math. Fixed-point rates are integers with a
  power-of-two scale stated in the rules.
- **No raw division, remainder or variable shift.** CubeCL builds WGSL modules
  with runtime checks off, and its SPIR-V and MSL paths bypass naga, so the
  spec's defined results for `x/0`, `MIN/-1` and shifts of 32 or more are not
  guaranteed. Every kernel and the CPU reference call the same helpers:

```rust
// Shared by the #[cube] kernels and the CPU reference; one definition, in
// isometer-core, which cosmograph and the hunk arithmetic both reach.
fn div_u(n: u32, d: u32) -> u32 { n / select(d, 1, d == 0) }      // x/0 = x, as WGSL
fn rem_u(n: u32, d: u32) -> u32 { select(n % select(d, 1, d == 0), 0, d == 0) }
fn shl(x: u32, s: u32) -> u32 { x << (s & 31) }                   // spec: mod bit width
fn shr(x: u32, s: u32) -> u32 { x >> (s & 31) }
// Signed values are stored as u32 and bitcast: add and mul wrap in u32,
// so MSL's undefined signed overflow never arises.
```

- **Wide values.** A `u64` is `vec2<u32>` with lo in component 0, the layout
  WebGPU's `atomic-vec2u-min-max` uses. Add carries by comparison (`lo' = lo +
  v; hi += lo' < lo`), multiply by 16-bit partial products.
- **Atomics.** Only commutative integer ops (add, min, max, or) and only for
  the final value; the `old` value an atomic returns depends on order, so no
  kernel allocates slots or ranks with it. A 64-bit atomic sum adds into lo
  and adds one to hi when the returned old plus the value wraps. Allocation
  uses a prefix sum.
- **Overflow** is detected per cell into a flag plane; any flag refuses the
  whole pass, matching `Refusal::Overflow`.
- **One compiler path, or a test axis.** Authoritative kernels run on the
  WGSL-through-naga path by default. Where the SPIR-V or MSL passthrough is
  enabled for speed, each path is its own column in the conformance matrix,
  and a kernel ships on a path only after it passes there.

**Keyed draws on the GPU.** `draw` is SHA-256 over seed, domain length, domain
and values. SHA-256 is wrapping u32 additions, bitwise ops and fixed rotations
of 2 to 25 bits, all defined on every path. The CPU builds the padded message
prefix (seed, length, domain bytes) once per domain and fixes byte order at
upload; the kernel appends the values and compresses. `rotr` is never called
with n = 0, since `x << 32` is undefined outside naga's WGSL. `Rng::below`'s
rejection sampling runs on `vec2<u32>`. The kernel is checked against the NIST
SHA-256 vectors and against `draw` on every backend. This lets placement and
lifts draw on the device with the keys the CPU uses (Processes 7).

**What stays on the CPU.** `RegionalModel` rates are few per region and use
`u128` with `SCALE = 1e9`; they gain nothing from the device. The drift's
weighted mean is one pass over groups in `i128`. Both stay CPU.

## 8. The advisory side: Burn, candidates and acceptance

Burn runs everything learned: forecasts of regional channels, pressure and
trend estimates, and fitting the coarse term Processes 6 allows "per web shape
only where the checks fail". Its inputs are census windows (`Region::read` per
sample tick) and the fine sample `RegionalModel::observe` already measures.
Its outputs are f32 and never touch state.

An advisory output reaches the world in three steps, the resident_ground
pattern generalised:

```rust
pub struct Candidate {
    pub schema: Digest,          // FieldSchema digest it was computed under
    pub source: Stamp,           // state revision and tick it read
    pub read_epoch: u64,         // conatus ReadEpoch of the planes it read
    pub proposal: Proposal,
}

pub enum Proposal {
    /// A fitted coarse term for one web shape, quantised.
    Term(Term),                  // see Fitted terms below
    /// Learned suitability weights for one lineage's placement.
    Placement { site: Id, lineage: Key, weights: Vec<u32> },  // one per column
    /// A directing offer for the DM (VTT 4: the sim offers, the DM decides).
    Offer { region: Vec<Id>, reading: Key, value: i64, horizon: Tick },
}
```

1. **Quantise.** Burn's f32 output becomes integers on the device before
   readback; the candidate carries no float.
2. **Accept.** The sim checks the candidate against current state: stale
   `source` or `read_epoch` is refused (the receipt's epoch mismatch refusal);
   a `Placement` must give one weight per column of that site, at least one
   non-zero; a `Term`'s projected transactions must close over matter
   (`Rate::new`'s "unrepresented matter" check); every value must sit inside
   its channel's bounds.
3. **Record.** An accepted candidate becomes a history `Command` carrying the
   integer payload (new variants, names pending). A refused one is recorded as
   an outcome, as a refused handback is. Replay applies the payload and never
   runs Burn, so a replaying machine or a client needs no Burn and no GPU.

### Fitted terms: rates, not stocks

A term never predicts a stock. It predicts, per process in the region's web, a
non-negative count of transactions per span; the transaction's legs are the
rule's own fixed stoichiometry, which `Rate::new` already requires to close
over matter. Conservation is then structural, as in
conservative-by-construction surrogates, and the gate tests accuracy only.

```rust
pub struct Term {
    pub web_shape: Digest,           // lineages, processes and routes of the region
    pub library: Vec<Feature>,       // candidate terms, in admission order
    pub coefficients: Vec<Fixed>,    // one per (process, feature); most are zero
    pub fit: FitKind,
}
pub enum Feature {
    Count { lineage: Key, slot: Option<SlotRef> },           // n_i
    MassAction { a: Key, b: Key },                            // n_a * n_b
    Holling2 { eater: Key, prey: Key, half: Fixed },          // n_e * n_p / (half + n_p)
    Stock { account: Key },                                   // ground or surface stock
}
pub enum FitKind { SparseConstrained { threshold: Fixed }, Neural { model: Digest } }
pub struct Fixed { pub q: i32, pub scale_log2: u8 }          // value = q * 2^-scale_log2
```

**Default fit: constrained SINDy.** Sequential thresholded least squares over
the library, with linear constraints `Cξ = d` solved through the KKT system,
so non-negativity of rates and any authored relation between coefficients hold
exactly. The fine sim records transaction counts directly, which removes
SINDy's usual weakness, estimating derivatives from noisy data. The
coefficients are sparse, read as rule data, and quantise straight to `Fixed`.
A Burn network (`FitKind::Neural`) is the fallback for webs the library cannot
fit within the gate. Its weights are quantised by the integer-inference
recipe: int32 accumulators, the rescale as `M₀·2⁻ⁿ` with `M₀` in int32 fixed
point, saturating casts.

**Quantisation rules.**

- The gate runs the integer term that will execute, never the f32 model it
  came from.
- One rounding rule, round-half-even, stated in the rules and shared by kernel
  and CPU. A tie-up rounding shift was the cause of the systematic bias in the
  integer-inference literature, and a bias here compounds every tick.
- Saturations are counted per pass; inputs outside the range the term was
  fitted on mark it for re-gating.
- Where a regional rate is split across bands or cells, the split preserves
  the sum: floor every share, then give one unit each to the largest
  remainders, ties by a keyed draw (the optimal sum-preserving rounding).

### The verification gate

Admission requires every reading to agree, so the gate is an
intersection-union test: each reading passes its own equivalence test at level
α, and the term is admitted only if all pass. That keeps the false-admission
rate at α with no Holm correction, which belongs to union tests where any one
rejection counts.

1. **Starts.** `n` calibration starts are drawn from the distribution of real
   deployment starts (regions as the game actually reaches them), never from a
   convenient fixed state.
2. **Runs.** From each start, the fine runner and the term-driven coarse step
   run the sample span. Each reading's error is `coarse − fine`.
3. **Equivalence.** Per reading, two one-sided tests (TOST): the `(1 − 2α)`
   interval of the error must lie inside `±bound` (0.2 by default, Processes
   6). The positive and negative controls stay as the probe uses them.
4. **Error band.** A conformal band per reading, the `⌈(n+1)(1−α)⌉`-th
   smallest absolute error, is stored with the term and shown to the DM beside
   any offer that used it.
5. **Monitoring.** While a term runs, the sim spends a configurable budget on
   fine spot-checks from the current state. Their errors feed an e-process;
   when it crosses `1/α` the term is refused mid-span and the region drops to
   the grain below. The e-process stays valid however often it is checked.
6. **Re-gating** on a web-shape change (Ecology 2 re-derives regions each
   round), on saturation past its limit, and on a configurable span.

In a world set to exact agreement (Processes 6: exact is a world setting),
`Term` and `Placement` proposals are refused outright, placement using only
the Pure suitability field. `Offer` remains, since it changes nothing until
the DM acts on it.

## 9. Lift and fold: deriving and recycling individuals

The derive and recycle transforms already have names: **lift** (Processes 6,
`lift_shared`) and **fold** (band.rs, Processes 6's restriction). The field
substrate adds the step between a band at site grain and a body at a column:
where in the site each far member stands.

### Placement: integer weighted rendezvous hashing

Placement says which column each far member stands in. It must move as few
members as possible when the count changes (a birth, a death, a lift) and when
the suitability field changes. Largest-remainder apportion with ids in order
fails both: one seat moving in an early column shifts every later id, and
Hamilton's method can take a seat from a column as the band grows. Weighted
rendezvous hashing (HRW) meets both. Each member scores every candidate column
independently, so a count change moves only the member that came or went, and
a weight change moves only members into or out of the changed column. The cost
is that column counts are a sample proportional to weight, not exact quotas;
worlds that need exact quotas set Webster's divisor method instead, which is
house-monotone (a count change moves at most one member) but reshuffles more
on field changes.

**The key is an ordinal, not an id.** Ids are regenerated at every fold, and
band keys change as members age. So placement keys on a per-herd ordinal,
where a herd is `(site, lineage)`; age and felt needs are left out so that
crossing an age band moves no one.

```rust
/// Per (site, lineage): which ordinals are held, and by which group.
pub struct Herd {
    pub next: u64,                       // first never-used ordinal
    pub vacant: BTreeSet<u64>,           // freed by death, lift or departure
}
/// On each far Cohort: its members' ordinals, ascending; member k of the
/// group holds the k-th. lift_shared splits it with the group; fold unions.
pub ordinals: RangeSet<u64>,
```

A member joining a herd (birth, arrival, fold-in of a lifted member) takes the
lowest vacant ordinal, else `next`. A leaving member vacates its own. Every
operation is integer and keyed, so the table is state and is hashed.

**The score, integer only.** For member ordinal `o` and candidate cell `c`
with weight `w_c > 0`:

```text
h_c  = draw(seed, "place", [site, lineage_hash, o, level, c]) | 1        // u64, never 0
L_c  = 64·2^32 − log2_q32(h_c)                                           // −log2(h/2^64), Q6.32
winner = argmin_c  L_c / w_c,   compared as  L_a·w_b < L_b·w_a  (u128; ties to lower c)
```

`log2_q32` takes the integer part from the leading-zero count and 32 fraction
bits by repeated squaring of the normalised mantissa, so it is exact integer
arithmetic, equal on every machine. On the device the 71-bit products are
three-word integers.

**Hierarchical, through the pyramid.** Scoring all 4,096 columns of a 64×64
site per member is wasted work. The member descends the suitability pyramid
instead: at each level it picks among four children by HRW with each child's
subtree sum as its weight. The leaf probability is still proportional to leaf
weight, and a weight change only moves mass along the changed leaf's ancestor
path. Six levels of four scores is 24 SHA-256 compressions per member, one
thread per member on the device.

**Visible marks never teleport.** The sim's placement is a target. The host
keeps each visible mark's current column and walks it toward its target; it
never jumps a mark inside the rendered area. That latch is presentation state,
held by the host, not the sim.

**By rung** (Presentation 2, Directing 5):

| Rung in the rendered area | What draws it | Sim tier |
| --- | --- | --- |
| Live parts, baked sprites | Lifted bodies, posed by the foreground and handed back | Near |
| A mark per individual | One mark per member at its placed column, from the field | Far (presentation) |
| Aggregate marks | A mark per band per column cell, with its count and glyph shares (Presentation 4) | Far |
| World map | Region reductions of the pyramid | Far |

### Lift

A far member is lifted when its placed column enters a frame's **outer ring**:
the frame grown by a ring width, a host setting. Lifting there, not at the
frame edge, gives the lifted body ticks of individual life off-screen before
anyone sees it. That is the equation-free "healing" step: a fresh lift carries
arbitrary fine detail (pose, hunger phase, what it was doing), and the first
ticks settle it. It also keeps arrivals coming only from unobserved ground,
which the alibi-generation work found removes pop-in.

1. The host asks `lift(site, lineage, ordinal)`. The sim resolves the ordinal
   to its group and offset, and calls `lift_shared` on that id.
2. **The body.** The representative, plus its share of the pool. Keep inherited
   variation and branch identity from the member (1338). Only unresolved
   detail is drawn by `draw(seed, "lift", [id])`, never keyed on the tick,
   so a member that stays lifted looks the same throughout. Only transient state (pose, the current act)
   keys on the tick.
3. **Conditioning.** The draw is a sample from the band's spread conditioned
   on every asserted fact that names the member, its band, its herd or its
   site. It is taken before any visible behaviour could contradict it. Where
   no draw satisfies the facts, the lift is refused and the conflict reported
   (Method 8).
4. **Accounts.** If the lifted member's books would put any account below
   zero, the lift is refused and the band stays whole.
5. The foreground poses the body and hands it back each minute through
   `hand_back`.

### Fold

A lifted member folds when three conditions hold together, the spatial band
and time hold prior art pairs:

- its pose is outside every frame's **fold ring**, wider than the lift ring
  (by 10% of the frame's size by default, the S.T.A.L.K.E.R. band);
- it has been out for the band of ticks (Directing 5);
- its **observation memory** has decayed below a threshold. Each member
  carries an integer memory that rises quickly while it is examined or framed
  near, and decays slowly after, after the LOD Trader. A member the player
  watched for a while stays lifted longer, even if nothing formally points to
  it.

Then `tier.rs` unplaces it and `fold_far` merges it; the pool takes every
difference, signed, and its ordinal returns to the herd's vacant set.

### Coupling the grains

- **Count floor.** Below a floor Ω members (a world rule, per herd and slot),
  coarse transactions are drawn member by member as seeded Bernoulli trials
  instead of applied as shares, so small populations can go extinct as they
  would in the fine sim. Hybrid models that skipped this missed extinctions in
  a quarter of runs; a floor of 5 worked where 2 did not.
- **Grain switching has hysteresis.** A region drops to the finer grain at one
  error level and returns at a lower one, so it does not flip each round.
- **Overlap ring.** The band between lift ring and fold ring holds both
  representations' totals equal: lifted members there are still counted in
  their herd's placement, so density matches on both sides of the boundary.
  Compartment-to-individual couplings without such a zone show a visible
  discontinuity.
- **Members per representative is a tested setting.** In statistical worlds a
  band may stand for at most `max_represented` members, checked by the probe
  against individual execution as a sweep. In density-dependent spatial
  models, super-individuals standing for more than about 10 shifted the
  dynamics while aggregate statistics hid it.

### Invariants

- **L1 Conservation.** Lift and fold preserve `matter()`,
  `population.totals()` and `population.count()` exactly. Fold after lift is
  the identity on every account: `fold(lift(x)) == x`, the equation-free
  consistency condition, tested as an exact integer property over drawn seeds.
- **L2 Identity.** An id in `band_identities` never folds. A named subject
  (played, pinned, related, in the record, in a legend or authored event)
  stays an individual whether watched or not and runs individually (Processes
  6), so off-site it still eats, ages and dies by the ordinary processes;
  Dwarf Fortress's "traded-away figures can never die" bug cannot arise. A
  lifted member that becomes noted (Record 2) joins that set in the same
  commit.
- **L3 Unnamed members are regenerable.** A folded member nothing points to
  keeps no id. Ids are never reissued while a handle could still name them: a
  regenerated id is fresh from `next_id`, which only grows, so a stale handle
  in a UI, a log or an isonetry replica names nothing rather than a different
  member. Record 2's rule: collected only when nothing reachable could tell it
  from its regenerated self.
- **L4 View independence.** In exact worlds the state hash after an advance
  does not depend on which members were lifted (`aggregate::compare` extended
  with frames). In statistical worlds the aggregate outside the rendered area
  agrees within the reading bound.
- **L5 Replay.** Given the genesis, the branch's commands and K1, every
  machine reaches the same state; advisory output enters only as commands.
- **L6 Reseed.** A new seed changes every draw, so the same campaign plays out
  differently. Accepted `Placement` and `Offer` commands are tied to their
  source stamp and do not carry to a reseeded branch. Fitted `Term`s are keyed
  by web shape; whether a reseed carries them is a world setting.
- **L7 Placement disruption.** A herd's count changing by one moves at most
  that member. A suitability change in one cell moves only members into or out
  of that cell's ancestor path. Crossing an age band moves no one.
- **L8 Bounded noted set.** The noted set grows with the record. Its bound is
  Record 2's graded collection (full individual, then a stub an event names,
  then the event alone), which is not yet built (sim plan S4); until it is,
  the noted count is reported per advance so its cost is visible.

## 10. History, drift and the forecast

**Accepted history.** Conserved and Pure passes are not commands: they run
inside an advance, as `percolate` does inside its process, and replay
recomputes them under K1. The checkpoint `Witness` covers the ledgers and
bands, never a plane; cell-grain conditions and fluid amounts are state
beside them, and their planes are caches like any other (case 1311).
Advisory output enters only as accepted commands, each
`Entry` carrying its integer payload and an outcome string. A plane is a
cache: dropping every plane and rebuilding it from state gives the same
planes.

**Continuity (2026-12-13, case 1338).** §9's draw from an ID applies only
to unresolved detail. Reused ordinals and replacement group IDs may not
reroll an expressed trait that already affected a transition. A region
is a reading of occupation, never a branch identifier. Separate immigration
and redrawn boundaries from births. Biomass change gives context, not
additional reproductive credit. For natural branching (1357), preserve
evidence of generations apart across folds. A count of births by tick
cannot distinguish siblings from successive generations. Preserve home
breeding site and the depth distribution within each separation window;
grouped counts must reproduce the two local majorities and the same
reset from a migrant breeding, not just arriving (1358, 1362, 1363). See [B1](../../design_docs/2026-12-13_biological_continuity_plan.md#b1-descent-and-local-selection).

**Drift.** `lineage::drift::weights` already counts a band as its count plus
its offspring since the epoch, so drift needs no field to run. The field gives
it two things it lacks:

- Band scope: a template drift per region as well as per lineage, its weights
  read from the `Members` channels reduced over the region's sites. The
  command is still `Command::Policy` or the development commit, integer, CPU.
- A success signal at crowd scale: `Biomass` and `Members` deltas per region
  over the epoch, read off the pyramid, as the evidence the success-weighted
  average reads.

Learned habit deltas stay out of the lineage net except through culture,
`absorb` zero by default (case 1262). A Burn-fitted policy is a `Term`-like
candidate for the DM or the dev bench, never a silent write.

**The forecast.** `RegionalForecast` stays what it is: the measured, integer
projection. A Burn forecast is an Advisory `Forecast` channel beside it,
scored against `RegionalModel::project` and against the fine sample before it
is shown. Its uses are offers to the DM (VTT 4) and a pre-filter on which
regions the gate should check first; it never advances a region by itself. A
region advanced over a span runs on admitted `Term`s and measured rates, both
integer.

**Observing rates, after healing.** `RegionalModel::observe` today measures
rates from the sample's first tick. Equation-free and heterogeneous multiscale
methods measure only after the fine detail of the starting state has settled,
and bound projection error by the projected span. `observe` gains:

```rust
pub struct Observation {
    pub heal: Tick,          // T0: ticks run before measuring
    pub measure: Tick,       // T - T0: ticks whose transactions set the rates
    pub seeds: Vec<u64>,     // ensemble; rates are the integer mean over seeds
    pub start: BTreeMap<Id, Region>,   // restrict(state at T0): projection starts here
}
```

- `heal` is chosen by a plateau test: rates over `[T0, T]` and over `[2·T0,
  T]` agree within a tolerance, else `T0` doubles, up to a cap that refuses
  the observation.
- Projection starts from the restricted state at `T0`, not the state before
  healing.
- `project(span)` refuses a span longer than a world-set multiple of
  `measure`; past it, the region is observed again.

## 11. The shared device, crate boundaries, and Burn versus CubeCL

**Burn or plain wgpu.** Neither alone. Authoritative kernels are CubeCL
kernels; learned work is Burn; hand-written WGSL stays for raster. Burn's wgpu
backend runs on CubeCL, so both share one runtime, one allocator and one
registered device.

| Work | Tool | Why |
| --- | --- | --- |
| Conserved and Pure kernels, keyed draws, apportion, pyramid | CubeCL `#[cube]` kernels, integer | Exact by construction; K1 is testable against the CPU reference. Burn's tensor ops make no bit-exact cross-backend promise, and its fusion may reorder work. |
| Forecasts, fitted terms, learned suitability | Burn on the wgpu backend | Tensors and autodiff for fitting; output is quantised before readback. |
| Batch lineage policy over far bands | CubeCL, integer | `LineagePolicy` is `i8` weights and `i16` drives; an `i32` accumulate is exact, and the crowd's choice is authoritative, so it is not a float matmul. |
| Bodies, terrain | WGSL raster, the tracer | Stack 8, unchanged. |

Plain wgpu compute was ruled out because it would give up CubeCL's allocator,
which the place-graph plan already names as the residency pool, and
`conatus::resident`'s planes, which the receipt proves out.

**One device.** The host owns the device and lends it as `HostDevice`
(Stack 8). The field crate registers it with CubeCL through Burn's
`init_device` with a `WgpuSetup` built from the host's instance, adapter,
device and queue, once (repeat registration
is not detected), then builds `ResidentClient::from_registered_device` from
the returned key, as resident_ground does with `init_setup` today. Burn 0.22.1
and the repo's wgpu 30.0.2 pin already coexist in isometer-lens; a Burn or
CubeCL upgrade moves with the stack's wgpu pin.

What the shared device requires, read from CubeCL 0.11.1's source:

- **Features.** CubeCL decides what to emit (i64, passthrough modules) from
  the *adapter's* features, not the device's. The host creates the device with
  every feature CubeCL will read, or the field crate filters the adapter it
  hands over; otherwise CubeCL can emit modules the device rejects.
- **Submission.** CubeCL records into its own encoder and submits every 32
  tasks (`CUBECL_WGPU_MAX_TASKS`), on flush and on read, and every 64 buffer
  writes it submits and waits on the whole device. The field crate therefore
  runs its passes as one batch at the tick boundary, never per frame, and
  flushes explicitly before the renderer reads any plane CubeCL wrote. Reads
  of results go through a mapped staging buffer after that flush.
- **Memory.** CubeCL keeps its own pool; resident planes are leased from it
  through conatus, so the renderer and the field crate do not double-allocate.
- **DX12.** A multi-thread submit-and-wait hang existed on wgpu 26; v30's code
  path appears to remove it, which the conformance suite retests.

**Crate boundaries.**

- `cosmograph` stays GPU-free (as isometer core and modulus are): it owns
  `FieldSchema`, admission, the CPU reference kernels, plane layouts as plain
  data, `Candidate` acceptance and the new commands.
- A new shared crate *(name pending)* beside it owns the CubeCL kernels, the
  Burn models and plane residency, depending on cosmograph's types, CubeCL,
  Burn and conatus. A world runs without it: Schema 10 (new rules are
  optional) holds, and the CPU reference is always present.
- `cosmograph-overlay` exposes a per-tick field view to games as one coarse
  batch with a stamp and host-minted plane handles (Stack 13). Games read
  fields; they never write them.
- The VTT's DM authority (isonetry) is the sequencer (Record 1): only it
  accepts candidates. A candidate may be computed on any peer's GPU, including
  compute shared through gemot, because acceptance checks it against the
  sequencer's own stamp.

## 12. Edge cases

| Case | What happens |
| --- | --- |
| A frame shows a column whose herd has no member placed there | Nothing is drawn; HRW places members only where they land, and nothing is fabricated (Method 8). |
| Herd changes between placement and lift (a birth, a death mid-advance) | The lift names an ordinal and a stamp; a stale stamp is refused and placement is recomputed. |
| Suitability shifts while marks are visible | Only members into or out of the changed cell's path get a new target; the host walks visible marks there, never jumps them. |
| A herd crosses an age band | Placement keys on the herd ordinal, so no one moves. |
| Lifted member eats, is wounded or dies while near | Ordinary acts and commands. Its changed books fold back into the pool, signed; a dead member folds into the dead reservoir and vacates its ordinal. |
| A lift would leave an account negative | The lift is refused and the band stays whole. `lift_shared` gains this check; the pool already tracks the sign (`band::pooled`). |
| A lifted member is re-lifted after folding | It is a new member of the same herd, with a new id and a newly drawn look, unless observation memory kept it from folding. |
| A stale handle (UI selection, log, replica) names a folded member | Ids only grow, so the handle resolves to nothing, never to another member. |
| Cell value past `u64` in a `vec2<u32>` | The pass is refused whole, as `Refusal::Overflow` does; state is unchanged. |
| Kernel divides by zero, or shifts by 32 or more | Cannot reach the hardware: the shared helpers define both, identically on CPU and device. |
| CubeCL emits a module the device rejects | Prevented by creating the device with the adapter features CubeCL reads; a rejection falls back to the CPU reference and is reported. |
| No adapter, device lost, or WebGPU without a feature the kernel needs | The CPU reference runs the Conserved and Pure passes; Advisory proposals are simply absent. State is identical either way. |
| Deliberative, travelling, authored or posed members | They never band (band.rs), so they appear in no `Members` channel; an overlay plane of individuals carries them to the far rungs. |
| Varied worlds fold by form, so slots multiply | Slots past the world's limit stay as separate groups; no approximate slot. |
| A herd falls below the count floor Ω | Coarse transactions are drawn member by member; the herd can go extinct. |
| Region re-derived (Ecology 2), a lineage arrives or goes extinct | The web shape digest changes; that region's `Term`s go back through the gate. |
| A running term drifts | The e-process over spot-checks crosses `1/α`; the term is refused mid-span and the region drops a grain. |
| A term's inputs leave its fitted range | Saturations are counted; past the limit the term is re-gated. |
| Two machines propose for the same band | The sequencer accepts the first valid one at its stamp; the second is stale and refused. |
| A frame straddles two sites | Cannot happen: `Region::Frame` names one site, and travel crosses sites map by map (Directing 5). |
| Assertions contradict the band ("the wolves here are starving" while the pool holds plenty) | Lifts draw within the assertion; where none satisfies it, the lift is refused and the conflict reported, never resolved by inventing matter. |

## 13. Checks that settle it

Each invariant is a test that either passes or does not.

- [ ] **K1 conformance matrix.** Percolate, route spread, pyramid reduction,
      sum-preserving rounding, `log2_q32`, HRW placement and SHA-256 `draw`
      against the CPU reference, byte-equal, across backend (Vulkan, DX12,
      Metal, WebGPU, a software adapter) × compiler path (WGSL through naga,
      SPIR-V passthrough, MSL passthrough) × vendor, recorded as bench
      receipts with a golden hash per kernel.
- [ ] **Integer edge cases** ported from the WebGPU CTS case generators
      (`i32_arithmetic`, including negative remainders; `bitwise_shift`,
      shifts 0 to 63) into that harness, plus NIST SHA-256 vectors.
- [ ] **G1** Pyramid roots equal `census` totals after every pass, over drawn
      worlds.
- [ ] **L1** `fold(lift(x)) == x` on every account, over drawn seeds, and lift
      then fold preserves matter, totals and count.
- [ ] **L2** A noted member survives any number of frame sweeps as the same
      id, and a noted member off-site ages and can die.
- [ ] **L4** `aggregate::compare` extended with frames sweeping over a site:
      exact worlds keep one hash; statistical worlds pass the probe's bound.
- [ ] **L5** A saved world with accepted candidates replays to the same
      `state_hash` on a machine built without the field crate.
- [ ] **L6** Two seeds over one genesis diverge in their draws; one seed twice
      agrees.
- [ ] **L7** Count ±1 moves at most one member; a single-cell weight change
      moves only members into or out of its path; an age-band crossing moves
      none.
- [ ] **Gate size.** Over planted terms with known error, the false-admission
      rate of the TOST-IUT gate stays at or below α; a deliberately wrong term
      is refused; a fitted one is admitted, then refused after a web-shape
      change; a drifting term is refused mid-span by the e-process.
- [ ] **Healing.** The plateau test picks `T0` on drawn worlds, and
      projections from `restrict(state at T0)` beat projections from the raw
      start on the same readings.
- [ ] **Count floor.** Herds below Ω go extinct at the fine sim's rate within
      the reading bound.
- [ ] **Representation sweep.** `max_represented` swept against individual
      execution under density dependence; the world default is the largest
      value that passes.

## Sources

Opened and read for the cross-examination. Crate sources were read at the
pinned versions: wgpu v30.0.2, burn-{wgpu,cubecl,fusion} 0.22.1,
cubecl-{wgpu,spirv,cpp,core,runtime} 0.11.1.

**GPU integer semantics and tooling**

- [WGSL specification](https://www.w3.org/TR/WGSL/): integer arithmetic,
  shifts, atomics
- [wgpu #8191](https://github.com/gfx-rs/wgpu/issues/8191): negative remainder
  wrong on NVIDIA Vulkan; [wgpu
  #4385](https://github.com/gfx-rs/wgpu/issues/4385): FXC division; [wgpu
  #8267](https://github.com/gfx-rs/wgpu/issues/8267): DX12 submit-and-wait
  hang
- [Burn autotune write-up](https://tracel.ai/blog/autotune-for-gpu-kernels/)
- [burn-wgpu
  init_device](https://docs.rs/burn-wgpu/0.21.0/burn_wgpu/fn.init_device.html)
- WGSL SHA-256 ports: [zeldhash-miner-gpu
  shader](https://docs.rs/crate/zeldhash-miner-gpu/0.2.2/source/src/shader.wgsl),
  [blazehash](https://docs.rs/crate/blazehash/0.2.4/source/src/gpu/sha256.rs)
- [WebGPU CTS](https://github.com/gpuweb/cts), [wgslsmith (ICST
  2023)](https://www.doc.ic.ac.uk/~afd/papers/2023/ICST.pdf),
  [Amber](https://github.com/google/amber)

**Simulation level of detail in games**

- [A-Life: an insight into ambitious
  AI](https://gamedeveloper.com/design/a-life-an-insight-into-ambitious-ai);
  [Anomaly engine
  internals](https://robe127.github.io/stalker-anomaly-modding-guide/scripting/engine-internals/)
- Sunshine-Hill: [the LOD
  Trader](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter14_Phenomenal_AI_Level-of-Detail_Control_with_the_LOD_Trader.pdf),
  [Alibi
  generation](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter37_Alibi_Generation_Fooling_All_the_Players_All_the_Time.pdf),
  [AIIDE 2010 paper](https://core.ac.uk/download/76364699.pdf)
- [Brom et al., level of detail for virtual
  humans](https://artemis.ms.mff.cuni.cz/main/papers/IVE-LOD-2006.pdf)
- [Dwarf Fortress wiki: historical
  figure](https://dwarffortresswiki.org/index.php/Historical_figure); [Kenshi
  squads
  thread](https://steamcommunity.com/app/233860/discussions/0/3276942988970004699);
  [Nemesis system](https://somtest.fandom.com/wiki/Nemeses)

**Apportionment and hashing**

- [Apportionment
  paradox](https://en.wikipedia.org/wiki/Apportionment_paradox); [Highest
  averages method](https://en.wikipedia.org/wiki/Highest_averages_method)
- [Rendezvous hashing](https://en.wikipedia.org/wiki/Rendezvous_hashing);
  [IETF weighted HRW
  draft](https://www.ietf.org/archive/id/draft-ietf-bess-weighted-hrw-01.html);
  [pvk.ca on weighted HRW](https://www.pvk.ca/posts/28/)

**Multiscale methods and hybrid models**

- Kevrekidis et al., [equation-free
  framework](https://ar5iv.labs.arxiv.org/html/physics/0209043); [lecture
  notes](https://www.csc.kth.se/~olofr/Publications/eqfree.pdf); Gear and
  Kevrekidis, [constrained
  runs](https://ar5iv.labs.arxiv.org/html/physics/0405074); [projective
  integration](https://ar5iv.labs.arxiv.org/html/math/0511360)
- [Heterogeneous multiscale methods
  review](https://www.math.pku.edu.cn/teachers/litj/notes/MultiscaleModeling2019/CiCP-Review.pdf)
- Scheffer et al. 1995,
  [super-individuals](https://catalog.comses.net/publications/50136) (abstract
  only); Parry and Evans 2008, [super-individual
  effects](https://ideas.repec.org/a/eee/ecomod/v214y2008i2p141-152.html)
- [Hybrid ABM/ODE switching](https://arxiv.org/pdf/2406.04386);
  [Jump-Switch-Flow](https://arxiv.org/html/2601.12712v1); [PDE/compartment
  coupling](https://ar5iv.arxiv.org/html/1604.08314)

**Learned terms and their verification**

- Conservative surrogates: [Richter-Powell et
  al.](https://arxiv.org/abs/2210.01741v3),
  [ProbConserv](https://arxiv.org/abs/2302.11002)
- [Intersection-union tests](https://ar5iv.labs.arxiv.org/html/2111.08694);
  [conformal prediction for surrogates](https://arxiv.org/abs/2408.09881v3);
  [tracking risk with confidence sequences](https://arxiv.org/abs/2110.06177);
  [safe anytime-valid inference](https://arxiv.org/abs/2210.01948v2)
- Jacob et al. 2018, [integer-only
  inference](https://ar5iv.labs.arxiv.org/html/1712.05877); Cont and Heidari,
  [sum-preserving rounding](https://arxiv.org/pdf/1501.00014)
- SINDy: [Brunton et al.](https://ar5iv.arxiv.org/html/1509.03580);
  [constrained SINDy](https://ar5iv.labs.arxiv.org/html/1611.03271)

Not opened: Scheffer 1995 in full, Lakens on TOST (the definition used is the
standard one), and primary sources for the Elite Dangerous background sim, X4
and Mount & Blade.
