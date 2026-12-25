# Mesocosm World Rules and CLI Flags

World-rule flags apply only when founding a new world. Resumed saves, spreads,
candidates, and witnesses retain the rules they were founded with and refuse
rule-changing flags on launch.

## Default-on loop and ecology rules

These eight rules are active by default in newly founded worlds; pass the
`--no-*` flag to found a world without one (the positive aliases such as
`--dormancy` or `--rounds-rules` remain accepted no-ops):

| Disable flag | Default behavior |
| --- | --- |
| `--no-learning` | Critters learn from outcomes (remembering recent feeding and injury sites) and weigh policy choices |
| `--no-regard` | Lineages develop regard toward your player persona, scaling how critters weigh your requests |
| `--no-drift` | Every lineage drifts its parameters by reproductive success at round end |
| `--no-draft` | Round review drafts part options from what your played lineage ate |
| `--no-sheet` | Round review previews the resulting body on the specimen sheet |
| `--no-dormancy` | Producer young lie dormant as low-upkeep seeds (`1/10` cost) and wake by season where uncrowded |
| `--no-limits` | Consumers feed only below fullness and breed only below their site lineage ceiling |
| `--no-rot` | Dead bodies return `1/50` (at least 1 unit) of remaining matter per step to site soil alongside faster decomposers |
| `--no-inherit` | Offspring grow from their lineage's current revised/drifted recipe rather than copying their parent |

## Opt-in world rules

Off unless requested when founding a world:

| Flag | Effect |
| --- | --- |
| `--climate` | Temperature, drought, and dim light add upkeep outside a body's comfort range |
| `--turn <N>` | Lets a world holder shift temperature by up to `N` degrees with keys `9` / `0` (requires `--climate`) |
| `--exertion` | Chosen acts beyond a body's ease spend matter |
| `--hosting` | Seeds a player-held microbe that rots dead matter and enters bodies (`1` to `4` toggle rot, feed, leak, enter genes) |
| `--culture <p/q>` | Credits a rational share (`0` to `1`) of fresh member practice to the lineage at a round boundary |
| `--mass-law` | Scales upkeep, meals, maturity, lifespan, and birth spacing by adult mass (`3/4` and `1/4` powers, clamped `0.25x` to `4x`) |
| `--spoilage` | Ages dead flesh from fresh to aged to toxic; intolerant mouths take harm rather than being refused |
| `--categories` | Marks stalk/trunk/root tough (harming non-grinding mouths) and separates litter, wood, and carrion |
| `--guard` | Enables armour (vs crush/pierce), spines, and toxic glands with cell/matter rent |
| `--mutualism` | Lets co-located producer and decomposer lines trade soil for tissue while both keep paying |
| `--detritus` | Meals leave dung stock at the site for dung/decomposer mouths and rot (requires `--categories`) |
| `--nutrients` | Ground holds two nutrients consumed in line-specific proportions, limiting growth by the scarcer one |
| `--repertoire` | Lowers runnable meal/defence/exchange/uptake catalog parts so lineages can reach them via editing and drift |

## Round and presentation flags

- `--rounds waiting|continuous` and `--condition <mark>`: configure round-end
  behavior and target condition (see [`../design_docs/2026-11-09_lineage_rounds_plan.md`](../design_docs/2026-11-09_lineage_rounds_plan.md)).
- `--no-shadows` and `--ambient-occlusion 0`: disable directional sun shadows
  or enclosed-ground darkening.
