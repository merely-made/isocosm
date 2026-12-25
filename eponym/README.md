# Eponym

Eponym is an experimental second-person action RPG in a persistent generated
world (formerly Paredros), housed under `eponym/` in the
[Isocosm umbrella repository](../README.md) with its own Cargo workspace. You
name one creature and ordinarily inhabit that life until it dies, alongside
other named creatures living across settlements, ruins, surface, and
underground sites.

## Workspace and status

Early prototype over `shared/cosmograph` and `shared/cosmograph-overlay/src/eponym/`.
Four crates live in `eponym/crates/`: `eponym-client`, `eponym-motion`,
`eponym-play`, and `eponym-sortie` (drawing bodies through `shared/isometer` and
physics through [Seiche](https://github.com/merely-made/seiche)). Active plans
live in [`design_docs/DOC_README.md`](design_docs/DOC_README.md) and
[`design_docs/2026-10-28_eponym_overlay_plan.md`](design_docs/2026-10-28_eponym_overlay_plan.md).

- The `session` client plays in rounds (one minute of motion submitted as a
  worker job, speed selectable on `1`/`2`/`4`/`8`), switching live between
  overview, over-the-shoulder, and first-person cameras.
- Supports holding multiple bodies, passing place/event knowledge through
  telling, and part-severing injuries on the Cosmograph harm path.
- Full life-driving integration (E3) and two-peer played sessions (E4) remain
  open.

## Build and run

Run from `eponym/` (or via `../scripts/wing.ps1 eponym ...` from the umbrella
root):

```sh
cargo run -p eponym-client --bin session    # round-based played client
cargo run -p eponym-client --bin crossing   # damaged-crossing contact sandbox
cargo run -p eponym-sortie --bin sortie     # single sortie and return probe
cargo run -p eponym-client --bin room       # headed room rendering probe
cargo test --workspace
```

- **`session` controls:** `WASD` moves, arrows aim, `Space` charges/strikes (or
  hold left mouse), `E` picks up items, `R` rests, `V` cycles camera views,
  `1`/`2`/`4`/`8` set round speed, `Ctrl+S`/`Ctrl+L` save and load, `I`/`J`
  trigger debug injury/join, and `Esc` closes (`EPONYM_ROUNDS=0` disables round
  founding; `PAREDROS_SESSION_SMOKE=1` runs the scripted smoke check).
- **`crossing` controls:** `WASD` moves, arrows/right-drag orbit, wheel zooms,
  `Shift` braces, `E` handles the board, `Q`/`T` attach and `G` releases a
  tether, `Space` strikes, `R` repairs, `F` requests a counterstrike, and
  `1`/`2` restart as crawler or climber (`PAREDROS_CROSSING_SMOKE=1` runs
  deterministic capture/replay).

## License

MPL-2.0 for game code and documentation; CC BY-SA 4.0 for original game assets
(see [`LICENSES.md`](LICENSES.md)).

---

*This readme is periodically refreshed with an automated workflow. I edit as needed but take it with a grain of salt!*
