// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What `--help` prints.

pub const HELP: &str = "\
mesocosm-genet: run Mesocosm in a window over a native Cosmograph session

  --frames N      run N frames and exit
  --render-scale N  draw the viewport at 1/N resolution, nearest scaled (1..8, default 1)
  --size WxH      initial window size in logical pixels (default 960x540)
  --seed N        world seed
  --play          a playable world: founds at once, no ecology witness
  --body-roster   use the historical authored roster for a new play world
  --body-founding NAME  new-play body roster (default SpacedRoster; Drawn uses random recipes)
  --body-proportions varied|fixed  native proportions (ordinary play: varied; explicit presets: fixed)
  --habitat site|patch  new-play territory (default: the whole native site)
  Camera: +/- zoom; O whole-site overview/return; Z/V turn; C section view;
          Y cycles overview, over the shoulder and first person
  --epoch N       play epoch ticks (default 60)
  --hour H        play world's starting hour, 0 to 23 (default 7)
  --soil P        play world's founding soil, percent (default 100)
  --candidate-attempts N  cap unchosen A1 structural candidates (default 128, max 128)
  --unchosen-seed use the native clock-sourced new-world seed (ordinary default)
  --curve N       run N headless demo steps; save explicit --trace and --receipt outputs
  --start W:E     wait at most W epochs for habitability, then add E epochs
                  W:E:SITE also picks the start site, in the lineage's
                  range or one route step beyond it
  --rounds MODE   capped (default), waiting for a call, or continuous: how a round runs past its span
  --condition     each epoch's par is the matter the line left alone would hold; beat it to end the round
  --no-RULE       found a new world without one of: learning, regard, drift, draft, sheet
  --drift         the default for a new world, accepted as a no-op alias: a lineage's template moves to its members' average at a boundary
  --draft         the default for a new world, accepted as a no-op alias: the player drafts one pick a round within a budget
  --sheet         the default for a new world, accepted as a no-op alias: show what a grown body would be beside each offer
  --rounds-rules  --drift, --draft and --sheet together
  --climate       world rule: temperature, and upkeep that rises outside a body's comfort band
  --regard        the default for a new world, accepted as a no-op alias: lineages you come to know, and their regard for you, which starts a bond
  --exertion      world rule: chosen acts past a body's ease in a span spend matter
  --hosting       world rule: a microbe lineage you can hold; it rots dead matter and enters bodies
  --culture N/D   enable learning and drift; absorb N/D of new practice once per boundary
  --learning      the default for a new world, accepted as a no-op alias: members learn (it founds each deciding lineage a policy)
  --mass-law      world rule: upkeep, meals, life and breeding scale with a body's adult mass (3/4 and 1/4 powers)
  --dormancy      the default for a new generated A1 world, accepted as a no-op alias: producers' young lie dormant as
                  seeds, waking by season where the site is not crowded (a crowding brake)
  --no-dormancy   found a new generated A1 world without the crowding brake
  --limits        the default for a new generated A1 world, accepted as a no-op alias: consumers (grazers, predators,
                  omnivores and decomposers) feed only while not full and breed only below a per-site ceiling
  --no-limits     found a new generated A1 world without the consumers' limits
  --rot           the default for a new generated A1 world, accepted as a no-op alias: dead bodies give a slow
                  share of their matter to the site's soil, without a decomposer
  --no-rot        found a new generated A1 world without rot
  --inherit       the default for a new generated A1 world, accepted as a no-op alias: young grow from their line's
                  current recipe, so a revision or drift the line took passes down to its young
  --inherited-variation PERCENT   vary inherited body regions in a new generated A1 world
  --cohort-births                count routine far births in their cohorts (requires --population-band)
  --foreground-walks             the round's foreground walks bodies in view; the tick does not (E10)
  --route-refusal-limit COUNT    a food route search ends with no route after this many refused edges (E10)
  --population-band TICKS        fold the far population by age bands in a new generated A1 world
  --no-inherit    found a new generated A1 world whose young copy their parent, as before
  --spoilage      world rule (off unless asked): a dead body's flesh is fresh, then aged, then toxic with time since
                  death, and a mouth that eats what it does not tolerate (toxic flesh, decomposer flesh) takes harm
                  instead of being refused
  --repertoire    world rule (off unless asked): runnable catalog parts that act at the meal (mouths, tolerance organs)
                  become kinds the world declares, which lines reach by editing and drift; no line is founded with one
  --categories    world rule (off unless asked): tough plant matter (stalk, trunk, root) harms a mouth with no grinding
                  instead of being refused, and dead matter is classed litter, wood or carrion, each taken by the
                  mouths that take it; wood rots as fast as the rest
  --guard         world rule (off unless asked): defence and counter-defence. A part's armour resists a bite by the
                  mouth's attack, a spined part wounds its eater, a body with glands harms what eats it, unless the
                  eater tolerates it; each costs cells and a standing rent of matter. Lowered catalog parts carry them
  --mutualism     world rule (off unless asked): a producer line and a decomposer line at one site trade soil for
                  tissue, each paying only while the other does; a line that stops giving stops receiving. Lowered
                  catalog exchange parts carry it (a decomposer line has no recipe to edit yet, so only plants take one)
  --detritus      world rule (off unless asked; needs --categories): an animal's meal leaves a share of what it took at
                  its site as dung, a dead stock of its own that a dead-stock mouth not limited to other classes (a
                  decomposer's root, a lowered dung mouth) takes and that rot returns to the soil
  --nutrients     world rule (off unless asked): the ground holds two nutrients, a producer needs both in a fixed
                  proportion that differs by line and fixes only as far as the scarcer allows, and what returns to
                  the ground is sorted back in the proportion it was drawn; a producer short of one declines by
                  upkeep. Lowered scarce-uptake organs draw the nutrient a site holds least of
  --turn N        let a holder of the world turn its temperature up to N degrees (needs --climate)
                  (the round flags apply to an ordinary new generated world, like --start)
  --mode MODE     survival or creative, using the native view
  --population N  founding population (default: the founding's own)
  --ecology-rates RATE  a1 (ordinary default) or stock (requires an authored witness)
  --bodies MODE   smooth (default, contact gait), voxels, hybrid (live near, images far), boxes or capsules
  --body-budget N maximum detailed bodies in the section
  --body-light N  body light scale, sun and ambient (default 1 matches terrain, zero is dark)
  --no-shadows    the sun passes through whatever stands in its way
  --ambient-occlusion N  how much enclosed ground darkens, 0 for none to 1 (default 0.5)
  --light-step Q  hybrid sun quantum, 0 for exact (default 1/32)
  --body-display E  default body style: srgb (baseline) or neutral (Neutral tonemap, 2.2 curve)
  --sun S         sky light: fixed (bench default), sim (play default) or a tick number
  --terrain-style MODE  auto (habitat), classic or habitat
  --camera MODE   dimetric (default), dimetric-south/west/north, isometric, isometric-south/west/north, oblique, side, across, terrarium-east/south/west/north
  --slab H        view half-height in voxels (automatic at world entry)
  --view-depth D  visible depth, 1..1024 voxels (default: surface frame or 16 for sections)
  --capture PATH  write the final frame as a PNG
  --trace PATH    write the session's save as the trace
  --no-trace      omit the session save (default behavior remains enabled)
  --receipt PATH  write the run's receipt
  --replay PATH   replay a recorded save headlessly and check its hash
  --enter-world PATH  join an unplayed Cosmograph save as a watcher at its saved tick
  --watch-site ID  select the starting site with --enter-world
  --watch PATH    take a recorded save up and play on in the window
  --spatial PATH  load explicit authored poses and operation geometry
  --graft PATH    apply an explicit native Carry input after spatial admission
  --spread PATH   found from explicit native stocks/rules and logged author spread steps
  --ecology-witness PATH  require one authored joint native witness before a new-world offer
  --ecology-candidate PATH  supply complete authored generated rules, lifecycle and joint witness
  --scenario PATH drive the run from a text scenario and exit 1 if it fails
  --founding-editor  open the native world and lineage editor (default without arguments)
  --bench         open the bench over a native session (1280x900)
  --bench-world   play an explicit dev world through the core and Assembly
  --component-scene compare native component scene storage; requires --dev
  --bench-epoch N dev-world epoch ticks (default 60); requires --bench-world
  --dev           enable the dev lane and its keys (DT1, DT2, DT3)
  --paused        start the dev clock paused before window warmup; requires --dev
  --follow ID     start the camera on this body (presentation only)

--capture, --trace and --receipt default to scratch names under
<Code>/testing/mesocosm/, never the golden ps1_played.* fixture.
--no-trace omits the save output; it cannot be combined with --trace.

controls: click or E/Space point out, right click or Q direct the creature,
  S speciate, arrows pan, Z/V rotate, C surface/section, Esc quit
in the direction panel: Up/Down select, Enter or click the panel confirms,
  Escape closes it. Suggest an act shows the creature's available alternatives.
at a checkpoint the keys narrow:
  Enter  carry on (keep the parent, take the first heir, close the boundary)
  T      take the body on offer
  Tab    at a loss with several heirs, move among them; Enter takes the chosen one
at any time in a round (a refusal shows in the vitals notice):
  W      stop directing and watch the critter while the world runs
  D      call the round (waiting or continuous, once the span has passed)
  A      extend a capped round past its span, once
  H      forfeit the round when no body of the line is left
at the boundary the trait board comes up:
  Tab    move among the offers
  R      commit the selected offer
when the lineage or authored global world ends, or while watching:
  Up/Down or Tab select a visible body, a start (a lineage and a
  site; a fringe one is a journey), Watch, or New World
  Enter or click the pane applies the selected choice; W watches, N requests
  a new world. At New World, E opens the lineage editor. Esc saves the configured trace and quits; a new run starts
  separately through the startup flags, and --watch PATH resumes this world.
  At a pending new-world request, W cancels the request and keeps watching.
with --dev, host-only keys (none reaches the session's log):
  P pause, . step, , step ten, [ ] speed, N/B follow next/previous, M follow
  the played body, I inspect parts, J/L walk them, U clear
and four dev intents, which do enter the log and mark the run assisted:
  X end the epoch, F force a birth, K kill, G place matter
  (the runtime refuses F and K until native has a command for them)

a scenario is one verb a line (blank lines and # comments skipped):
  act NAME        a key letter above, or follow ID, follow-nearest, demo STEPS,
                  view-overview, view-over-the-shoulder, view-first-person
  settle N        pump N frames
  wait [CAP]      hold until the host reports quiet
  assert text S   S is on a chrome lane that is on screen
  assert snap F OP V   hash, mode, camera, view, eye, tick, steps, frames, dev,
                  dev-intents, assisted, queued, controlled, follow, site,
                  living, checkpoint, boundary, fault, paused, inspecting
  assert event S  S is in what the runtime answered
  capture NAME    a PNG, at NAME if it is a path or beside the fixtures if not
  log WORDS       into the run's log";
