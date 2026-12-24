# Founding Worlds and the Lineage Editor

## Native founding editor

Launch `mesocosm-genet` with zero arguments (or press **E** on **New World**,
or run `mesocosm-genet --founding-editor --seed 104`) to open the world and
lineage editor.

- **World conditions:** configures seed, population, cohort size, starting
  stock range, climate preset, and water level. Kingdom and goods weights come
  from `shared/cosmograph/datasheets/catalog/kingdoms.toml` and `goods.toml`;
  every drawn world guarantees enough light-fixing founders to feed the rest.
- **Find a persistent ecology:** compares the active seed against two draws via
  a regional estimate, simulates two finalists for 96 ticks, and offers **Open
  suggested world** for the highest surviving founder fraction.
- **Lineage body maps:** pick a lineage (`Play this lineage` selects it for
  directing), drag attached growth runs around parent sockets, edit repeats and
  variation, attach catalogue parts, or load a single-lineage TOML.
- **Project founding and compare:** **Project founding** grows founders at tick
  zero to step or scrub time, inspect specimen joints and functional tissues,
  or run **Forecast this ecology** (96 ticks ahead). **Compare edit** places an
  edited body map or world setting beside the original at the same tick (driven
  in tests by [`../testing/bench/native-founding-comparison.scenario`](../testing/bench/native-founding-comparison.scenario)).
- **Saving and entering:** **Save projection** writes `entry.json`, the
  founding TOML, and per-lineage TOMLs under `~/Mesocosm/worlds/` (override via
  `MESOCOSM_WORLD_DIR`). **Enter this world** opens play at the chosen site and
  tick, writing `world.json` on exit (resume with `mesocosm-genet --watch <world.json>`
  or `--enter-world <entry.json>`).

## Plant founding studies and browser comparison editor

- **Compare frond forms:** compares two foundings on a shared slider (plants
  alone vs plants with grazers) from
  [`../../shared/cosmograph/examples/frond-allocation.toml`](../../shared/cosmograph/examples/frond-allocation.toml),
  fitting nine fixing cells into one blade or three.
- **Grow a resident pocket:** scrubs two timelines with or without fungal
  lining and exchange-organ contact on the same patch.
- **Browser comparison editor (`tools/lineage-editor/`):** serves the
  [`optional-gland.toml`](../../shared/cosmograph/examples/optional-gland.toml)
  template over loopback with interactive attachment dragging, **Survival
  check** (35 ticks plus three extra habitat seeds), TOML/save export, and
  **Enter in Mesocosm**. Build the Cosmograph helper binaries and game first:

  ```sh
  cargo build --release --manifest-path shared/cosmograph/Cargo.toml \
    --example lineage_preview --example pocket_preview --bin cosmograph-bench
  cargo build --release --manifest-path mesocosm/Cargo.toml -p mesocosm-genet --bin mesocosm-genet
  python3 mesocosm/tools/lineage-editor/serve.py --open \
    --game /path/to/release/mesocosm-genet \
    --bin-dir /path/to/cosmograph/release
  ```

- **Root and litter trial:** forks seed 9 at tick 6 across 24 units of root and
  litter phosphorus through tick 24 with and without fungal contact:

  ```sh
  cargo run --release --manifest-path shared/cosmograph/Cargo.toml --example root_patch -- /path/to/root-trial
  python3 mesocosm/tools/lineage-editor/root_report.py /path/to/root-trial
  ```
