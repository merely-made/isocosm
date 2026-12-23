# Prior art for the simulator

**Date:** 2026-09-18. [Geography sources checked 2026-12-21](#geography-from-the-world-to-a-site), [propagation](#incremental-connectivity-and-timed-transfers) and [inhabited geography](#inhabited-geography) measured 2026-12-22.

*Names, 2026-10-30 (wing design record, cases 1036 and 1037): the products are Isocosm (the VTT), Mesocosm and Eponym, peers without a family prefix; the sim they share is Cosmograph. Earlier names: the VTT was Isometry, then Isocosm: VTT; the sim was Isocosm; Eponym was Paredros. Verbatim rulings and quotations keep the old words.*

**Status, 2026-09-18:** brief, for Mark's reading before W2 opens. Nothing
here is a ruling; it is the references the wing already gives, mapped to the
simulator's design questions, plus references it has not considered, each
named for the mechanism it is prior art for. Every game claim is from
general knowledge and is marked so; academic references are named by author
and year so they can be checked; nothing was verified against source today
except where the status column says.

**Owns:** the prior-art map for the
[wing design record](../../design_docs/2026-09-18_wing_design_plan.md)'s sim tier (§3) and its
parallelism section (§4.7), and the genre question Mark raised for Mesocosm.

**Does not own:** the influence set for the games' overlays, which is the
founding record's (§1, the influence set and the integrated taste record of
2026-09-09) and each vessel brief's; rendering prior art, which the record's
§4.6 carries; or any ruling.

**Method.** A reference here is prior art for a *mechanism*, never a target.
Each row says what the reference did, which section of the sim it bears on,
and what to take or avoid. The record's rule stands: any claim that reaches a
ruling is checked first, and a claim about a game's internals is checked by
reading it or its developers' own account, not by playing it.

---

## 0. What the wing already cites, mapped to the sim

| Reference | Cited in | Bears on | What it is prior art for |
| --- | --- | --- | --- |
| Dwarf Fortress | founding record, Law B, isoscape plan | §3.4, §3.6, generation, the overlay contract | Worldgen then centuries of history before play; one world played as fortress, adventurer and legends viewer; rumours spreading by witnesses; z-levels viewed one at a time, which is the focus cut. The strongest existing proof that one sim can be played several ways |
| Rain World | ruling 9, tastes | Mesocosm's overlay; §3.5 | Creatures with their own lives and indifference to the player. Also, as generally described, a two-tier creature simulation: full physics in the visited room, an abstract simulation of creatures moving between rooms elsewhere, which is the record's background and foreground in one shipped game |
| Caves of Qud | ruling 9, tastes | §3.4, factions, generation | Generated history, sultans, cults and factions with reputations; history that the world then references in its own text |
| Kenshi | vessel briefs, tastes | Eponym's overlay; §3.2 | A world with no protagonist: factions, bases and economies that carry on; long unattended stretches |
| RimWorld | tastes | Overlay pacing; §4.7 as the counter-example | Needs and moods as utility, a storyteller pacing events, real time with pause. Its single-threaded tick is the thing the record's §4.7 exists to avoid |
| Mount & Blade | tastes | §3.2 polities, the overlay contract | Kingdoms, lords and armies moving on a live campaign map with battles as instances: two scopes of one world, and polities that change without the player |
| Rogue Legacy | founding record | Lineage | The generational loop the wing was founded on |
| XCOM 2 | tastes | Ensemble | A roster you attach to because its members' histories differ |
| Nemesis system, Shadow of Mordor | tastes | §3.4 | Named enemies who remember and return; the floor for remembrance |
| Veloren | isoscape plan | Generation, §3.5, §4.7 | Open-source Rust: chunked worldgen and RTSim, a far-tier simulation of characters and economies outside the loaded area, readable in source |
| Spore | founding record | Anti-pattern | Several games glued at their seams; the hollowing the one-substrate law exists against |
| Diablo, Spelunky, Unexplored | board discussion 2026-09-16 | Generation | Template with random fill; cyclic dungeon generation for adventures with fixed anchors |
| Tactics Ogre, FFTA, Voxatron, Katamari, Scavengers' Reign, Breath of the Wild, Balatro, Vagante, PSO, Clone Drone, CDDA, Disco Elysium, Barony, Delver, Gotcha Force, Sword Hero | tastes and rulings | The overlays | Presentation, combat, discovery, atmosphere; not the sim's |

The gaps in that set, for a simulator: nothing on society at scale, nothing on
polities that rise and fall unattended, nothing on knowledge propagation as a
model, nothing on the engineering of a background simulation beside a
foreground one except by implication, and nothing academic.

## 1. Ecology, and the wildlife question

Mark asked whether "ecology sim" is right for Mesocosm, or "wildlife sim".
The prior art splits the same way the record does. The sim tier is an
ecology: populations, trophic flow, fields, lineages, nobody's point of view.
The overlay is a wildlife game: one critter's life, first person, its senses
and its hunger. Mesocosm's CLAUDE.md already says "ecological roguelike of
lineages", which is both halves in order. "Wildlife sim" names the overlay's
seat, not the sim, and would undersell what runs when nobody is playing.

| Reference | Kind | What it did | Bears on |
| --- | --- | --- | --- |
| SimLife (1992), SimEarth | ecosystem sim | Populations, genomes and biomes at the whole-world scale, no protagonist | §3.5's aggregate tier |
| Creatures (1996) | life sim | Norns with a simulated biochemistry, genome and neural net; the deepest shipped organism model, and kleptoplasty's nearest relative in that its chemistry is real | §3.3's first shape; the body noun |
| Niche | lineage sim | A tribe of critters on hex tiles, genes inherited across generations, survival as selection; the closest shipped game to "a lineage changes a trait" | Mesocosm's overlay; §3.2 lineage |
| Ancestors: The Humankind Odyssey | lineage sim | Generations across millions of years; skills learned by one generation fixed in the next; the timescale ruling 3 gives Mesocosm | Lineage; deep time |
| Species: Artificial Life, Real Evolution; Bibites; Thrive; Keiwan's Evolution | evolution sims | Open-ended evolution of bodies and behaviour from selection alone; what "unpredictable results" looks like when it works and when it degenerates | §3.5; the generator's space |
| Ecosystem (2021) | evolution sim | Fish whose bodies and nervous systems evolve in a physical ocean; water-world ecology as the whole game | Ruling 28's water; §3.6 |
| Equilinox, Eco, The Sapling | ecosystem sims | Player-planted ecologies with population dynamics; Eco adds a society over the ecology with laws | §2 tier boundary between ecology and society |
| Tokyo Jungle, Shelter, WolfQuest, Maneater | wildlife games | An animal's life in a hostile place; hunger, predation, offspring; the overlay's genre proper | Mesocosm's overlay |
| Tierra, Avida, Polyworld, Framsticks | artificial life | Digital organisms, open-ended, the research lineage behind every evolution sim | §3.5; what "cohort" can mean |

Models to read, all checkable by author and year:

- **Lotka and Volterra** predator-prey equations, and Rosenzweig-MacArthur's
  stable version: the far-tier form of a population, two numbers and a rate.
- **Individual-based models**, Grimm and Railsback's book (2005), and the
  NetLogo wolf-sheep model: the near-tier form, and the literature on when
  the two agree, which is exactly foregrounding.
- **Dynamic Energy Budget theory**, Kooijman: one energy model for every
  organism, intake to reserve to growth, maintenance and reproduction. It is
  metabolize as a theory, and it scales.
- **Kleiber's law** and metabolic scaling theory (West, Brown, Enquist,
  1997): metabolic rate against mass to the three-quarter power. Size gates
  what you can take, as the tastes say, with a formula.
- **The Madingley model** (Harfoot et al., 2014): a general ecosystem model
  that simulates every functional group on Earth as cohorts rather than
  individuals. It is §3.5's "aggregate what isn't foregrounded" as a
  published, running system.
- **Ecopath with Ecosim** (Christensen and Walters): trophic flow networks
  with mass balance; the trophic grammar's ancestor.
- **Island biogeography** (MacArthur and Wilson) and **metapopulations**
  (Levins): what a region rung holds when places are nodes.

## 2. Society

| Reference | What it did | Bears on |
| --- | --- | --- |
| Songs of Syx | Thousands of citizens with races, needs, religion and class, a city that riots and secedes; the largest shipped society simulation per screen | §3.2 factions and polities; §3.5 |
| Dwarf Fortress, fortress mode | Personalities, relationships, needs, tantrum spirals and cults emerging from individuals; the tavern, the temple, the guild | §3.2; society "adapting and reforming according to the goals and abilities of its inhabitants" |
| The Sims | Needs as utilities, the origin of utility AI in games; relationships as scored edges | §3.3's first shape at the individual rung |
| Crusader Kings II and III | Character-driven politics: opinions, schemes, secrets, claims, councils; a polity as the sum of its characters' methods | §3.2 collective action methodology; §3.4 secrets as partial knowledge |
| King of Dragon Pass, Six Ages | The player is a clan; a ring of advisors argues; decisions are collective and mythic. The cleanest shipped picture of "a thing has state because it has a way of deciding" | Ruling 9 |
| Shadows of Doubt | A city whose citizens have routines, jobs, homes and knowledge; the game is reading evidence of what they did. A knowledge graph as the world | §3.4's reach; §3.7 |
| Watch Dogs Legion | Every citizen recruitable and playable, each with a generated life | Eponym's "they can replace you" |
| Wildermyth; Massive Chalice | Heroes who age, marry, have children and become legends or monsters across a campaign of decades or centuries | Lineage across epochs; divinity by legend |
| Prom Week, Comme il Faut (McCoy, Mateas et al., 2010) | A social physics: rules over social state that fire as moves | §3.3's first shape for social processes |
| Versu (Evans and Short, 2013) | Social practices as first-class objects that characters enter and leave; conversation as practice | The same, with dialogue |
| Talk of the Town (Ryan, 2015) | A generated town over a century: characters know things, tell each other, misremember and forget, and the errors propagate | §3.4's reach field with error; the strongest academic cite for ruling 5 |
| Sugarscape (Epstein and Axtell, 1996) | Trade, culture, conflict and wealth inequality emerging from agents on a grid with rules | The society layer as agentless plus agent processes |
| Axelrod's cultural dissemination (1997); Schelling segregation (1971) | Culture spreading by similarity; districts forming from mild preference | Factions as relations; districts on the place graph |

## 3. Polities, narratives and arcs

| Reference | What it did | Bears on |
| --- | --- | --- |
| WorldBox | A god sandbox where kingdoms, cultures, wars and plagues rise and fall with the player only nudging. The closest shipped thing to "polities that substantially change the world if left unattended" | Ruling 2's third layer |
| Mount & Blade; Bannerlord | Kingdoms at war on a live map, lords with clans and influence, fiefs changing hands without the player | Polities at campaign scale |
| Dominions | Nations, pretender gods, magic and armies in a simultaneous-turn world; divinity as a playable position | Rulings 7 and 2 |
| Shadows of Forbidden Gods | A hidden power corrupting a map of nobles and cities; polities as things to be acted on from beneath | Divinity as an agent among agents |
| Dwarf Fortress worldgen | Civilizations founding sites, warring, splitting and dying over centuries before the player arrives; legends mode as the reading of it | Deep time; rung transitions |
| Ultima Ratio Regum (Johnson) | Generated cultures with their own religions, clothing, architecture and speech; culture as the thing generated, not placed | Generation of factions and polities |
| Crusader Kings | Dynasties as the continuity across polities | Lineage as a historical entity |
| Unexplored; Dormans (2010, 2017) | Mission graphs realized as space graphs; cyclic generation with locks and keys | Variation of an authored adventure; §3.7 |
| Storylets: Fallen London, Wildermyth, Short's writing | Narrative as a pool of conditioned pieces the world state selects from | Narratives and arcs as processes |
| Ceptre (Martens, 2015) | Linear logic as a narrative and game rule language: rules consume and produce facts | A candidate shape for §3.3's rung transitions |
| Tale-Spin (Meehan, 1977), Universe (Lebowitz, 1985), Façade (Mateas and Stern, 2005) | The story generation lineage: plans, goals and a drama manager | What "narratively significant" has meant in the literature |
| Cliodynamics, Turchin (2003 onward), and the Seshat databank | Structural-demographic theory: population pressure, elite overproduction and state fiscal stress cycling into instability; Ibn Khaldun's group solidarity as the cycle's engine | A model, with data behind it, for polities rising and falling |

## 4. The record, memory and significance

| Reference | What it did | Bears on |
| --- | --- | --- |
| Dwarf Fortress rumours and legends | Events known by witnesses and spread by travellers; artifacts' fame; the legends viewer as the record | §3.4 |
| Nemesis system | A named enemy who remembers the encounter and returns changed | Remembrance as the floor |
| Crusader Kings secrets and hooks | Knowledge held by some characters, discoverable, tradeable | Partial knowledge as a relation |
| Talk of the Town | Knowledge that decays and mutates as it passes | The reach field's error term |
| Daley and Kendall rumour model (1964); SIR on networks | Rumour spread as an epidemic over a graph; ignorants, spreaders, stiflers | The reach field's dynamics on the place graph |
| Novelty search (Lehman and Stanley, 2011); quality diversity and MAP-Elites (Mouret and Clune, 2015) | Algorithms that keep an archive of solutions by novelty and quality across a behaviour space. Ruling 4's gates, novelty and quality, are these words in their technical sense | The hagiograph's promotion gate |
| Bayesian surprise (Itti and Baldi, 2009) | Surprise as the change a datum makes to a model | A candidate definition of "unprecedented" |
| The Sims' memories; Wildermyth's legacy | Per-character memory that changes later behaviour | Foreground deviation records |

## 5. Worlds, generation and branching

| Reference | What it did | Bears on |
| --- | --- | --- |
| Dwarf Fortress, three modes | One generated world played as a fortress, as an adventurer, or read in legends mode; retire a fortress and visit it as an adventurer. **The existence proof for ruling 1** | The overlay contract |
| Armok Vision, DFHack, Dwarf Therapist | Third-party renderers and viewers over Dwarf Fortress's running state | Ruling 27's swappable renderer; the bench |
| Cataclysm: Dark Days Ahead | The reality bubble: a fixed region around the player is simulated in full, everything outside is frozen and caught up on return; the overmap above it | The foreground boundary and catch-up, as shipped |
| Kenshi; Project Zomboid | Off-screen factions and a meta-game that runs coarsely | Far tier |
| Veloren | Rust source: chunk generation, erosion, sites, RTSim | The relationship of regional drainage to local ground, checked below |
| Minecraft | Seeded chunked worlds, biomes, structures; the derivation rule at consumer scale | §1, §3.6 |
| No Man's Sky; Elite Dangerous | Whole planets and a galaxy derived from a seed and never stored | §1 at the largest scale |
| Unexplored 2 | A persistent generated world across permadeath runs with legacy | Branching and legacy |
| Amit Patel's polygon map generation (2010) | Voronoi cells, elevation and moisture, rivers and biomes; the standard readable region generator | The region rung |
| Cordonnier et al. (2016); Genevaux et al. (2013); Mei et al. (2007) | Terrain from uplift and fluvial erosion; river networks first; fast hydraulic erosion | Continents and relief, ruling 11 |
| Diamond-square, Perlin and simplex noise | Where Mesocosm's relief already comes from | Baseline |
| Wave function collapse (Gumin, 2016); model synthesis (Merrell, 2007) | Local-constraint fill from a small vocabulary | Castles, wings and walls |
| CGA shape grammar (Müller et al., 2006) | Procedural buildings by grammar | Settlements |
| Compton's "10,000 bowls of oatmeal" (2016) | Perceptual uniqueness versus mere variation | What "unpredictable results" must mean to a player |
| Shaker, Togelius and Nelson (2016); Short and Adams (2017) | The two standard books on procedural content | Reference shelf |
| git | Branching, merging, a record of what was asserted | Ruling 7 |

### Geography from the world to a site

**Checked 2026-12-21.** The September list identified techniques. The
[November survey](../../design_docs/archive_docs/2026-11-02/2026-11-01_living_worlds_research.md)
added plate tectonics, WorldEngine and feedback from living cover. The
[field brief](2026-12-03_field_substrate_brief.md) separates weather
readings from state that persists. None of those settles how to generate
a catchment. The comparisons below concern algorithms and code, not a
recommendation to take a dependency or a claim about performance here.

| Question | What to take | Limit |
| --- | --- | --- |
| Where do ranges and islands come from? | [Cortial et al., 2019](https://onlinelibrary.wiley.com/doi/abs/10.1111/cgf.13614) use interacting plates to shape continents, island arcs and ranges. [Cordonnier et al., 2016](https://onlinelibrary.wiley.com/doi/10.1111/cgf.12820) can instead start from a supplied pattern of rising ground and evolve drainage and relief together. | Plates are one source of uplift. A region, a plane and a moving world's back need not be fragments of an Earth simulation. Neither method requires pretending the inhabitants witnessed geological time. |
| What if a valley or river is already specified? | [Génevaux et al., 2013](https://cs.purdue.edu/homes/bbenes/papers/Genevaux13ToG.pdf) grow terrain around a branching river system. Preserve an authored outlet or confluence when filling in slopes. | A channel describes a path. It does not establish a water supply. Check gradient, storage and outflow separately. |
| What happens between scales? | [Cortial et al., 2020](https://perso.liris.cnrs.fr/apeytavi/website/publication/hal-02967067/) preserve major water and land features while subdividing. In Rust, compare [Veloren's world simulation](https://docs.veloren.net/src/veloren_world/sim/mod.rs.html), [erosion](https://docs.veloren.net/src/veloren_world/sim/erosion.rs.html) and [local columns](https://docs.veloren.net/src/veloren_world/column.rs.html). | Keep the direction of dependence. Do not allocate one hydrology record per fine column. Even one 64-byte record per site at full span costs 16 GiB. |
| What is under the surface? | [Sculpting Mountains](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Cordonnier-IEEE_Transactions_on_Visualization_and_Computer_Graphics-2018-Sculpting_Mountains_Interactive_Terrain_Modeling_Based_on_Subsur.pdf) connects folded layers to exposed rock. [Paris et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/cgf.14420) connect cave passages to inlets, outlets, fractures and permeability. | Generate the structure that mining, seepage and traversal read. A decorative cliff texture or random hole cannot substitute for it. |
| Which low ground reaches the sea? | [Mapgen2](https://github.com/redblobgames/mapgen2/blob/master/water.js) floods from an outside region. [Priority-Flood](https://arxiv.org/abs/1511.04463) gives the spill heights for many water levels at once. | Use the actual source set and connections. A map edge is only appropriate when it really represents the outside ocean. Treat filled elevations as a query, not a replacement for the land. |
| What makes a lake? | [Barnes, Callaghan and Wickert, 2021](https://esurf.copernicus.org/articles/9/105/2021/index.html) keep nested depressions, storage and overflow paths. A dry basin can be a real feature. | Separate a possible outlet, a source at a maintained level (1316) and a finite quantity of water. A graph of spill heights alone predicts neither discharge nor water level. |
| What carries rain over a divide? | [Patel's Mapgen4](https://www.redblobgames.com/maps/mapgen4/) connects wind, evaporation and rainfall to rivers. [His cylinder](https://www.redblobgames.com/x/2505-mapgen-cylinder/) addresses wrapping. [Smith and Barstad](https://training.weather.gov/wdtd/courses/woc/winter/physiogeographic/cool-season-orographic/story_content/external_files/Smith%20and%20Barstad%202004.pdf) explain why local slope alone can yield more rain than the wind brought. | Check the budget across windward and leeward ground. [Vegetation feedback](https://www.annualreviews.org/content/journals/10.1146/annurev-environ-102017-030136) can differ in sign by place. Do not award a fixed rain bonus per tree. |
| What can we reuse from WorldEngine? | Compare its [sequence of fields](https://github.com/Mindwerks/worldengine/blob/master/worldengine/generation.py) with its [precipitation calculation](https://github.com/Mindwerks/worldengine/blob/master/worldengine/simulations/precipitation.py). | The latter uses noise and temperature. It does not route moisture around our topology. Its output is not evidence of a functioning regional water cycle. |

**Rust candidates.** [fastlem](https://docs.rs/fastlem/latest/fastlem/)
accepts uplift, erodibility and outlets. Its planar example is a way to
compare relief on a regional mesh, not a topology or a voxel generator.
Use [RichDEM](https://docs.rs/richdem/latest/richdem/) as an independent
surface reference. Its fill agreed with the direct four-way search on
one test plane. Neither check establishes flow through edited passages.

**Reading, not ruled.** Make the central test a continuous valley. A
source above a pass, a channel through it and a downstream wetland must
agree about which way water can move, how much arrives and when. Ask for
the wetland first. Refine upstream in the opposite order. Change a sill
or the supply. The river, rock exposed in a cut, crossings, usable habitat
and resident ranges must all respond to the same change. A sea, an inland
outlet and a closed world require different boundary conditions. A
rendering page is never a shoreline.

See [the scale and boundary checks](../../design_docs/2026-12-20_isometer_landscape_plan.md#findings)
and [the settlement checks](2026-10-28_sim_plan.md#s9-worlds-that-demand-different-strategies).

### Regional models and edited ground

**Checked 2026-12-21, outside the game.** One question is spatial:
what is at a given location? Another is causal: what depends on the
passage at that location? A spatial index answers only the first.
See the [proposed division of work](../../design_docs/2026-12-20_isometer_landscape_plan.md#regional-geography-and-voxel-edits).

| Take | Adapt for the game |
| --- | --- |
| [fastlem](https://crates.io/crates/fastlem) for regional relief experiments | Supply the world's own points and outlets. The random-site helper in 0.1.4 uses a constant seed. Do not generate independent watersheds at page edges or replay floating-point erosion to restore a save. |
| [rstar](https://crates.io/crates/rstar) for spatial lookup, [geo](https://crates.io/crates/geo) for planar intersection, [GDAL](https://gdal.org/en/stable/user/raster_data_model.html) for file conversion | Use signed, local coordinates per chart and the world's seam transforms. Carry coverage and datum explicitly. A raster of solid heights cannot represent stacked openings. |
| [Basic Model Interface](https://bmi.csdms.io/en/stable/bmi.spec.html) for the questions to ask a model | Identify the grid, units, variable location and time interval. Add the world, branch, source revision and which process may spend the stock. No file conversion between simulation steps. |
| [Barnes's parallel Priority-Flood](https://richard.science/sci/2016_barnes_ppf.pdf#page=10) for joining local spill graphs, [Fill–Spill–Merge](https://esurf.copernicus.org/articles/9/105/2021/) for finite basin storage | Retain minimum crossing heights for surface paths. Join open spans through faces for tunnels. Directly edited connections can split. The papers do not supply a dynamic 3D world solver. |

**Terrain generation.** On a planar fastlem mesh of 4,096 points in
a 100 × 100 square, outlets below coordinate 3 on the second axis,
rstar and a direct scan selected the same 795 points in the
central fifth along the first axis. Raising uplift there from 1 to 3
changed 3,753 elevations after at most 20 iterations. The repeated
higher-uplift run agreed at every point on this host. This demonstrates
nonlocal effects, not geological accuracy or cross-platform replay.

**Surface control.** Use the [64 planes and outer-edge convention](../../design_docs/2026-12-20_isometer_landscape_plan.md#findings)
at one suggested sea level per plane. Label connected low cells within
each tile. Join labels only across open faces, then trace the components
connected to the actual source set. With tile widths of 8, 16 and 32 the
answer matched both a direct search and the Rust RichDEM four-neighbour
fill at every one of the 1,048,576 locations. The [Rust port](https://github.com/opengeos/richdem-rs/blob/main/Cargo.toml)
was an independent reference, not a runtime dependency.

**Under the ridge.** At seed 35, round-trip the solid elevation raster
through GDAL. For this comparison alone, use one column per sample.
At water height 944, keep the two layers at 943 and 944. Of 549 interior
cuts at 943 linking low ground to the sea with the roof above 944, use one
with the largest gain: `x=44 y=943 z=121`, ground height 1074. Stage it in
Nisus as one removal in an 8³ brick. A subscription reported one brick;
the retained branch was unchanged and a stale commit was refused.

Relabel just the affected tile and solve the joined graph again. At
the upper layer 3,114 reachable positions became 3,366. The 252 changes
spanned fourteen 8 × 8 tiles, thirteen outside the cut tile. Resealing
restored connectivity to the original result. Both states agreed with
a six-neighbour search. All surface heights stayed fixed. This was a
selected stress case and a complete graph solve, not a typical edit
cost, full terrain lift, timed flow or evidence of regional scaling.

**Negative control.** In a separate Nisus brick with four layers each
of rock and water, editing one rock returned one cell change but made
all 512 positions readable from storage, including all 256 untouched
water cells. [The current classification](../../shared/cosmograph/src/cells/window.rs)
uses stored presence where a connected supply test is needed.

### Incremental connectivity and timed transfers

**2026-12-22, independent CPU comparison.** The surface check above
rejoined every tile. This one keeps a hierarchy of boundary connections.
It borrows the local and global separation from [parallel Priority-Flood](https://richard.science/sci/2016_barnes_ppf.pdf#page=10).
It measures binary reach at one fixed level at a time, not a changing
spill-height graph. For irregular networks [Holm, de Lichtenberg and
Thorup](https://www.cs.princeton.edu/courses/archive/fall07/cos521/handouts/poly.pdf)
give a different approach to finding replacement paths on deletion.
Their time bounds do not apply to this measurement.

**Workload.** Use the elevation draw and cardinal smoothing of
[Cosmograph](../../shared/cosmograph/src/map/grid.rs) at `b8f18ed9`,
seed 35 on a forced plane of 16,384 × 16,384 sites. Give the outer
edge ocean access for this comparison only. Site side 65,536 spans
2³⁰ base cells per axis, but the input is one bit per site, 32 MiB.
There are 64 × 64 samples per leaf, four children per parent, nine
levels and 87,381 summaries. Toggle 4,096 single positions in a fixed
pseudorandom order, then undo in reverse. Times include computing the
reachable count. MiB count the mask and reserved node, interval, area
and membership storage, excluding allocator overhead and scratch.
Single-threaded optimized Rust on a shared Ryzen 9 7940HS. Use work
counts for comparisons across runs.

| Sea level | Initially reached | Index MiB | Edits changing the count | Root joins, recombine on area change → pass area differences |
| --- | ---: | ---: | ---: | ---: |
| Suggested 990 | 110,108,757 | 181.1 | 2,612 | 2,621 → 4 |
| Fixed 936 | 452,021 | 213.2 | 15 | 32 → 3 |

At the suggested level the paired median fell from 1,328 to 69 µs.
The 95th percentile was 172 µs, with at most two structural levels
visited at that percentile. The largest change in count was 53,960.
The most expensive path by input size still examined 45,935 child
intervals. A height bound alone gives no latency guarantee. At the
fixed level changing the leaf side from 64 to 32 reduced the median
from 43 to 22 µs in the size comparison but raised storage to 400.5 MiB.
Dense global indexing is not a free substitute for regional founding.

**Repeat with point checks.** Two implementations of the site sampler
produced identical masks. At the suggested level, building the index
from that mask cost 6.7 and 13.2 seconds in the paired and repeat runs.
Full searches cost 6.8–15.5 seconds, versus 24–40 ms at the lower level
where little ground could reach the edge. In the repeat the optimized
median at the suggested level was 53 µs, p95 226 µs, p99 13.8 ms and
maximum 29.7 ms. The work counts repeated; the tails did not. With
the edited map held fixed, point lookups at the 4,096 edit positions
matched the independent search at both heights (p95 about 11 µs).
Windows peak working sets including the reference search were 227 MiB
and 260 MiB respectively. Sampling the mask is extra. The accelerated
external producer spent 35–41 CPU seconds on that pass. A regional
start should not pay either whole-plane cost.

**Controls.** A full flood at the start and end checks the aggregate.
Compare both update methods after each change, then reverse them and
check the original root. A first merge followed a partly shortened
parent chain instead of its final representative. It passed 2,048
small edits but missed 205,141 sites on the wetter full plane. Resolve
each child to its final representative before publishing. The corrected
index matched the full count at both ends. In the two-layer passage
above, opening and resealing each rebuilt four summaries. Individual
queries matched all 16,384 upper positions in both states.

**Span is different from diversity.** A second test spans 2³⁰ × 2³⁰
individual positions, repeating identical full blocks and a straight
wall with two independent gates. One side has a source. With 64-wide
leaves it took 25 levels to replace the gate path. Closing one gate
changes reach by one position. Closing the last withdraws access from
576,460,751,229,681,665 positions including the gate. The test changes
an aggregate answer, not the water at every destination. The repetition
is deliberate. Just a dense bit per surface position would take 128 PiB.

**Delivery is a separate cost.** In a synthetic 256 × 256 network each
transfer takes one step. Route an integer pulse down one channel or
split it over two neighbours, including a hold for eight steps. Coalesce
contributions at each receiver. Compare all amounts and outlet totals at
every step and check conservation. Over 256 steps the channel visited
256 receivers, the branching pulse 22,469, against 16,777,216 checks for
a full sweep. With every region initially active the queue visited
8,421,376 entries yet took 98 ms against 41 ms for the sweep (medians of
seven runs). Across five-run density comparisons the queue still won
near 21% of possible visits and lost at 33% for scattered starts, 38%
for contiguous bands. Those are workload observations. Choose the kernel
by local measured cost without changing the clock or rules.

See [the world contract](../../design_docs/2026-12-20_isometer_landscape_plan.md#regional-geography-and-voxel-edits).
This does not time the coupled game, a moving 3D water front, sediment,
biology, save transactions or rendering.

### Inhabited geography

**Two different measurements, 2026-12-22.** The published
[food web example](../../shared/cosmograph/examples/food_web.rs) at
`7e480edb`, release build, arguments `35 12`, used the normal grouped
session. On 30 sites it went from 276 to 418 lives. Median advance
204 ms elapsed, 24,219 evaluations and 3,328 accepted over 12 advances.
Forcing a 16 by 16 plane of side 256 with the same seed gave 44 to 68
lives, 201 ms median, 101,413 evaluations and 1,860 accepted. The area
and founding density matter. Both conserved mass and replayed their
save to the same witness. Neither runs the following experiment.

**Population experiment.** Use a local snapshot of the draft Cosmograph
`population/dynamics` runner with its own generated bodies, diet
compilation, claims, settling, movement and recycling. A measurement
harness constructs regions directly from those compiled populations,
supplies environmental conditions and exchanges water and nutrients.
This avoids constructing a separate founding entity for every entry.
The result is a cost for the combined calculation, not a speedup ratio
against Session. The clocks and work performed differ.

- Same seed 35 plane as above, one site sample per 65,536 cells on
  each axis. Check the 268,435,456 smoothed elevations against the mask
  and distinguish the 110,108,757 ocean sites from 47,073,442 isolated
  low sites. Retain regional height and fractions of ocean, isolated
  low ground and ground below 936. An earlier run misread two channel
  offsets and was rejected. All three area totals are now checked.
- Generate flora, fauna and fungi with seed 1403. Distribute overlapping
  rosters by latitude band and ocean fraction. Each occupied region and
  form has a distribution over hunger, maturity and dormancy, with local
  stocks. Members can travel to adjacent populations of the same form
  in one to three advances. Without speed rules the draft produced zero
  routes in all four seeds tested. Enable its existing body speed rule
  (`Speed::froude` with argument 1000) for the comparisons below.
- Water held in soil, surface runoff, downwind vapour and mobile soil
  stock advance before the population step. More living producer matter
  increases retention and evaporation. Water availability gates growth,
  waking and exchange. Wind travels east, runoff follows one lower
  cardinal neighbour. Account for external water, losses and transfers
  in flight. The geography rules are experimental. The ground and
  ocean connection stay fixed during a run.

**Costs.** Start with 1,610,612,736 lives. Divide that count evenly among
the local populations and scale the opening resource allowance with
regional membership. Each row below measures 64 complete advances on a
shared Ryzen 9 7940HS, one simulation thread. CPU is Windows process
time per advance. Elapsed times use the individual advances. Peak is
the process working set through the loop, including setup but excluding
the separate full-plane preparation. One advance has no assigned
real-world duration. These are different simulated geographies, not
equivalent partitions: changing the regions changes contact and travel.

**Uneven local richness.** In a matched comparison group the regions by
how closely ocean and other terrain divide their area. Give half the
regions 8 forms each, six sixteenths 16, one sixteenth 32 and the most
evenly coastal sixteenth 64. This distribution is a workload, not a
founding rule. Compare with 16 throughout on the very same geographic
classes. Opening membership, living matter and number of local
populations match. Diet, movement links, producer share and available
stocks differ. Total opening matter differs by less than 1%.

| Regions | Local populations | CPU ms, even → mixed | Mixed elapsed median / p95 ms | Mixed peak MiB | Lives at 64, millions |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 65,536 | 15.6 → 18.3 | 21.4 / 154.8 | 50 | 1,035 |
| 16,384 | 262,144 | 62.7 → 74.5 | 118.5 / 326.2 | 143 | 1,034 |
| 65,536 | 1,048,576 | 256.3 → 295.7 | 461.8 / 742.3 | 517 | 1,005 |

The largest mixed run evaluated 588.8 million feeding candidates
over the 64 advances, up from 355.4 million. Only 101.9 million
transfers paid anything. The water, cover and nutrient pass took
11% of elapsed loop time. A count of populations misses the cost of
putting more kinds together. On the smallest grid the peak went from
624,384 candidates to 991,232. With 65,536 populations active at
opening that takes the mixed case over the starter's million-unit
work limit while the even case fits. A mixed repeat on that grid
matched work and final fingerprint at 17.3 ms CPU and 56.5 ms p95.

**Separate richness and resolution.** Use the latitude and ocean
classes rather than the equally sized coastal bands. Vary the number
of forms everywhere or change the geographic unit.

| Regions | Forms per region | Local populations | Peak feeding candidates | CPU ms | Elapsed median / p95 ms | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 8 | 32,768 | 137,868 | 7.3 | 11.9 / 40.6 | 35 |
| 4,096 | 16 | 65,536 | 627,032 | 14.2 | 24.4 / 92.0 | 50 |
| 4,096 | 32 | 131,072 | 2,187,654 | 30.5 | 62.0 / 145.3 | 81 |
| 4,096 | 64 | 262,144 | 8,916,992 | 78.1 | 154.8 / 542.9 | 147 |
| 16,384 | 16 | 262,144 | 2,508,128 | 60.8 | 113.2 / 278.5 | 147 |
| 65,536 | 16 | 1,048,576 | 10,040,691 | 244.9 | 424.1 / 768.4 | 526 |

The 16-form, 4,096-region run used 55 forms in 12 local combinations.
The 64-form row is the contrasting case of one everywhere-present
roster. The measurement raised the draft work limit: the largest sweep
exceeds a million even before considering feeding pairs. It cannot run
as one ordinary budgeted game action. A repeat of the 4,096 by 16 case
matched work counts and the final regional and settled-stock fingerprint.
Both used 14.2 ms CPU, while elapsed p95 changed from 92 to 47 ms.
Three other roster seeds cost 13.2 to 15.4 ms CPU. Cutting the number
of lives by 1,024 at the same 65,536 entries cost 14.9 ms CPU. Reducing
headcount alone did not buy time.

**What changed away from a clearing?** In 64 of 4,096 regions convert
three quarters of each active producer group, rounded down, into local
carrion. Disable migration and mineral transfer in both arms. Check
the membership, matter and water balances after every advance. Compare
each region outside the clearing with its untouched counterpart.
Over 32 advances, rain differed in 198 other regions from advance 2
onward, living matter in 10 from advance 10 and member count in 10
from advance 14. Repeat with cover held at its opening value in the
water calculation: all outside differences disappear. This shows a
causal path through the water system, not a calibrated weather model.

**Persistence is the failure.** Continue the 4,096-region mixed run
to 512 advances. Only 70.4 million members remained, 4.4% of opening.
In the last 128 advances deaths still outnumbered births 99.5 million
to 39.6 million. The number of feeding transfers that paid fell from
19.8 million in the first 128 to 2.1 million in the last 128.

In the moving 4,096 by 16 latitude and ocean run, 432
million of the 1,053 million surviving after 64 advances were in transit.
By advance 512 only 85.8 million remained, including travellers.
The final 128 advances still recorded 69.3 million births against
111.7 million deaths. Holding cover fixed left 89.4 million, disabling
water coupling entirely left 109.9 million and disabling movement alone
left 98.3 million. Even the 64-form mix fell to 123.2 million by 512.
The loss cannot be assigned to water feedback alone. Conservation and
births are poor substitutes for sustained renewal.

Local inputs, source snapshot, checks and timings:
`Code/testing/isocosm/inhabited-7e480edb`. No timing here includes
the cost of running detailed actors, social decisions, voxel edits,
recomputing drainage, rendering or saving the coupled world. See
[S9](2026-10-28_sim_plan.md#s9-worlds-that-demand-different-strategies)
for the implications for contact and range.

### Population size and habitat boundaries

**2026-12-22.** The separately reported dense load test and the
[geography experiment](#inhabited-geography) use the same draft
Cosmograph population solver. Compared all eight Rust files under
`shared/cosmograph/src/population/dynamics/` with the retained source
snapshot. The only difference was the harness include in the copy.
The solver is local work, not present on the published base of this
comparison. The side run's timings and nine integration test results
were reported separately, not rerun here.

**What the dense run actually measures.** The draft's
`examples/population_rates.rs` uses a generated roster repeated over
linked habitats. It reports the minimum number of active rows entering
settlement over the run. Active includes dormant members and excludes
empty rows. The closing member count includes travellers. A minimum
of 74,285 active rows out of 131,072 is not a final count of surviving
lineages. A lineage can have many rows. A 120-step paced timing on this
fixture cannot set the duration of a regional ecology step.

**The fixture changes the census after making the rules.** It generates
one group of 4,096 per form in two sites. In this composed founding the
share for a lineage occupying one site is 4,096. The
[default limits](../../shared/cosmograph/src/ecology/limits.rs) write a
birth condition based on that share. Where applied, it gives 12,288
for consumers and 40,960 for decomposers. The fixture then replaces
the sites and member counts. The draft compiler still reads the old
`MembersBelow` and settlement subtracts the row's current membership
from that ceiling, stopping at zero. A row installed with 4,096,000
members can have zero room for births while another process still
finds food. This is a valid load comparison; it is not a comparison
of ecologically equivalent founding densities.

**Boundary control.** Use the retained executable, 64 forms everywhere,
seed 1403. Disable water feedback, weather, transport and mobile routes.
Use the same two ground templates equally often. Fix 268,435,456 members,
14,151,952,384 matter units and the compiled rule set. Divide the opening
members and resources over different numbers of independent habitats.

| Habitats | Members per local form | Births by 14 | Lives after 120 | Lives after 512 |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 65,536 | 53,238,776 | 113,668,113 | 33,311,914 |
| 256 | 16,384 | 74,156,706 | 140,338,417 | 37,971,727 |
| 1,024 | 4,096 | 133,039,003 | 71,894,380 | 16,738,895 |

These runs change the actual pools of competitors, local limits and
draw keys. They do not isolate any one cause of the differences. That
is the point: treating storage pages as habitats would make all three
change when the world is repartitioned. The exact control in
[E6c](2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit)
must hold physical opportunities fixed.

**Occupied is not feeding.** At 64 habitats and 4,096 members per local
form there were 814 active rows entering advance 120 and 291 entering
512. Both horizons reported exactly 1,410,130 cumulative positive
feeding transfers. Other processes continued. With 4,096,000 members
per form the corresponding counts were 2,317 and 1,400 active rows,
with positive transfers growing from 1,392,802 to 4,323,720. Moving
the same smaller starting population through the water-coupled run at
512 left 2,281,778 living with movement enabled versus 426,916 without
it. A high transit count alone is not evidence that movement hurts.

**Scope.** The counts establish loss, not which level disappeared or
whether replacement was possible under [Ecology 2–4](../../design_docs/doctrine.md#ecology-2-regions-follow-biomass).
Check local losses against actual source populations and arrivals.
The draft runs accelerated rates and excludes world-time provisioning.
Local commands and member balances: `Code/testing/isocosm/process-design-23a43e3a`.

### Exchanging voxel worlds

Mark: "interoperability is key, as always", specifically "with voxel
stuff". Applies case 16. The [earlier survey](../../design_docs/archive_docs/2026-10-22/2026-09-18_wing_design_plan_sections.md)
already identified these formats. **Reading, not ruled:** choose by
what has to survive a round trip.

| Exchange | What it preserves | What still belongs to the world |
| --- | --- | --- |
| A surface | A [height grid](https://www.usgs.gov/faqs/what-a-digital-elevation-model-dem) gives one ground height per sample. An overhead picture can supply appearance. Both can be generated. | Multiple surfaces at one location, the interior and the meaning of the material. An Earth image is optional. |
| An authored object | [MagicaVoxel](https://github.com/ephtracy/voxel-model/blob/master/MagicaVoxel-file-format-vox.txt) carries models and palette entries. See [Svet's scene reader](https://github.com/IgorKonovalov/Svet/blob/main/crates/svet-assets/src/scene.rs) for assembling parts. | A colour does not identify a substance. A [Mordial](../../design_docs/2026-11-15_mordial_brief.md) body export accompanies its lineage record. |
| A bounded volume | [OpenVDB](https://www.openvdb.org/documentation/doxygen/overview.html) has sparse grids with transforms. Exchange material indices and a separate coverage mask. [NanoVDB](https://www.openvdb.org/documentation/doxygen/NanoVDB_FAQ.html) is a candidate for read-mostly GPU access. | Name the material keys and units and locate the volume in the world. Neither a grid's background nor an inactive value establishes whether the sender meant empty or omitted. |

**Checked 2026-12-21 outside the game.** Wrote an integer material grid
with [OpenVDB-rs 0.1.0](https://docs.rs/crate/OpenVDB-rs/latest) and
read it independently with [vdb-rs 0.6.0](https://docs.rs/crate/vdb-rs/0.6.0).
For each axis use −8 through 7. Put soil (3) at y = 7, leave air (0)
at y = 2 through 5 where z ≥ 0 and put rock (2) elsewhere. All 3,584
occupied coordinates and values and 512 absences agreed. This tests
negative addresses and a hollow, not transforms, unknown coverage, an
editor round trip, the game save or performance at world scale.

The [Isometer loader](../../shared/isometer/crates/isometer-mesh/src/bake/vox.rs)
at `8f977530` retained all 190 occupied positions and their RGB values
from the [hood](../../crates/isocosm-system/examples/packs/core/appearance/hood.vox).
A version 150 PACK of two 3 × 4 × 5 models, each with one voxel at
(1, 2, 3), file palette indices 1 and 2 respectively, returned only
the first model. With first colour `#e40b1e` and a black last
entry it returned black for that voxel. The reader uses the first
model and rotates the palette after the parser has already zero-based
the index. This checks loader output, not a rendered frame.

## 6. Divinity and long lives

| Reference | What it did | Bears on |
| --- | --- | --- |
| Dominions | A god as the player's position over a nation | Ruling 7's divinity |
| Black & White; Populous; From Dust; Reus; ActRaiser | Gods acting on a world through terrain, miracles and a creature | Divinity as handles on agentless processes |
| WorldBox | Divinity as nudging a world that runs anyway | Same |
| Dwarf Fortress gods, megabeasts and night creatures | Beings that outlast civilizations and are worshipped or feared by them | Longevity by trait; motifs |
| Wildermyth; Massive Chalice | Heroes who become legends, monsters or relics; bloodlines over centuries | The chain of heirs |
| NetHack bones files | A dead run's remains met by a later one | Already cited; branching's ancestor |

## 7. Engineering the simulation

| Reference | What it did | Bears on |
| --- | --- | --- |
| Factorio | A deterministic single-threaded update with parallel preparation and lockstep multiplayer; its developer blog is the best public account of determinism under load | §4.7's merge; replay hashes |
| Dwarf Fortress; RimWorld | Single-threaded ticks that hit the wall | The counter-examples |
| Paradox's grand strategy | Per-province parallelism with a public history of nondeterminism bugs | What to avoid |
| Minecraft's Folia | Region-threaded ticking of one world | Sharding by place |
| Bevy ECS; Unity DOTS | Systems scheduled in parallel by declared data access | In-shard parallelism |
| Rain World's abstract layer; CDDA's reality bubble; Kenshi's off-screen sim | Shipped two-tier simulation | §3.5 and ruling 6 |
| Discrete-event simulation; Time Warp (Jefferson, 1985) | Due-event queues; optimistic parallel simulation with rollback | §3.5's scheduler; a warning about what parallel DES costs |
| Gaffer on Games, "Floating Point Determinism" | Why the same code differs across machines and what to do | Rulings 15 and 28's line |

## 8. What to take into W2

- **Mesocosm's label:** the sim is an ecology; the overlay is a wildlife
  roguelike of lineages. Keep "ecological roguelike of lineages".
- **Generator:** see [the geographic comparisons](#geography-from-the-world-to-a-site).
  Veloren's RTSim remains a separate question about offscreen actors.
- **Read before the record section:** Talk of the Town for reach with
  error; the quality-diversity literature for the promotion gate, since
  ruling 4's words are its words.
- **Read before the agents section:** the Madingley model and Dynamic
  Energy Budget theory for cohorts and metabolize; King of Dragon Pass for
  collective action methodology; Turchin for polities rising and falling.
- **Read before the parallelism section:** Factorio's blog and CDDA's
  reality bubble.
- **The existence proof to keep in front of every W2 question:** Dwarf
  Fortress is one generated world with a history, played three ways, with
  third-party renderers over its state. Everything the record asks for has
  shipped at least once, in one program, single-threaded, in ASCII.

## Findings

- 2026-09-18: the founding record's influence set and taste record hold
  around thirty references, all for the overlays; the sim tier had none of
  its own before this brief.
- 2026-09-18: nothing in this brief is verified against source. The
  Rain World abstract-layer claim, the CDDA reality-bubble claim and the
  Dwarf Fortress rumour claim are the three most load-bearing and should
  be checked against developer accounts before W2 cites them in a ruling.
