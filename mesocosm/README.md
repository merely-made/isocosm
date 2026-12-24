# Mesocosm

Mesocosm is an experimental ecological roguelike of lineages, housed under
`mesocosm/` in the [Isocosm umbrella repository](../README.md) with its own
Cargo workspace. You inhabit a critter in an enclosed mid-scale ecosystem, grow
by metabolizing other organisms, die, and guide your lineage across rounds as
the world retains what earlier generations did to it.

## Workspace and status

Early prototype running as an overlay on `shared/cosmograph`. Four crates live
under `mesocosm/crates/`: `mesocosm-runtime`, `mesocosm-views`,
`mesocosm-phenotype`, and `mesocosm-genet`. Active plans sit in
[`design_docs/DOC_README.md`](design_docs/DOC_README.md) (including the
[game plan](design_docs/2026-12-16_mesocosm_game_plan.md),
[overlay plan](design_docs/2026-10-28_mesocosm_overlay_plan.md), and
[Cosmograph sim plan](design_docs/2026-10-28_sim_plan.md)).

- Native founding editor (`mesocosm-genet` with zero arguments) draws weighted
  founders, previews 96-tick persistence, edits lineage body maps, and compares
  world or anatomy edits side by side.
- Newly founded worlds enable the five round-loop rules (member learning,
  player regard, drift, meal-based part drafting, and specimen sheet preview)
  plus three ecological brakes (seed dormancy, consumer fullness/site ceilings,
  and baseline rot), with twelve additional biological and climate rules opt-in
  via CLI flags.
- Three camera views (overview, over-the-shoulder, and perspective first
  person) cycle live with `Y`. Full end-to-end played-loop certification (M4)
  remains open.

## Build and run

Run from `mesocosm/` (or via `../scripts/wing.ps1 mesocosm ...` from the
umbrella root):

```sh
cargo run -p mesocosm-genet                       # founding editor and game window
cargo run -p mesocosm-genet -- --bench --seed 7   # specimen bench
cargo run -p mesocosm-genet -- --help             # full CLI flag and key reference
cargo test --workspace
```

**Controls:** click or `E`/`Space` to point something out; right-click a body
or site (or press `Q`) to ask your critter to approach, avoid, stay near, or
**Suggest an act** (weighed by its bond to you). `S` speciates, `D` calls the
round, `A` extends a capped round, `H` forfeits an extinct line, `Tab` cycles
heirs, arrows pan, `Z`/`V` rotate, `C` toggles surface/section, `Y` cycles
camera views, `+/-` zoom, and `Esc` saves and exits.

## Guides

- [Founding worlds and the lineage editor](docs/founding_and_lineage_editor.md):
  native founding workflow, plant frond/pocket experiments, the browser
  comparison tool (`tools/lineage-editor/`), and the root/litter trial.
- [World rules and CLI flags](docs/world_rules.md): default-on loop/ecology
  rules and opt-in biological, nutrient, and climate flags.
- [Mesocosm design index](design_docs/DOC_README.md) and
  [Wing design index](../design_docs/DOC_README.md).

## License

MPL-2.0 for game code and documentation; CC BY-SA 4.0 for original game assets
(see [`LICENSES.md`](LICENSES.md)).

---

*This readme is periodically refreshed with an automated workflow. I edit as needed but take it with a grain of salt!*
