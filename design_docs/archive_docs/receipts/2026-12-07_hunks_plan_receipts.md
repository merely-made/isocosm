# Hunks and the destructible board: receipts

## 2026-12-13, H20: Family casts and presentation

Windows development build, O-PC. See the [plan](../../2026-12-07_hunks_plan.md).
Local logs and PNGs: `Code/testing/isocosm/2026-12-13-family-board/`.

- `cargo test -p isocosm-native --features endpoint --lib --test ruleset_world --test ruleset_spells --test ruleset_play --test ruleset_pf2e_stride --test ruleset_pf2e_combat`:
  49 passed. Includes all 70 5e and two PF2e GM records, a refused
  out-of-cut aim, a stale repeat, slot consumption, the replica,
  the overhang and a severed pillar with zero displacement.
- `cargo test -p isocosm-views -p isocosm-genet --lib -- encounter::tests::`:
  four passed, including rejected staging, retained frames, target picking
  and the 640 × 300 GPU draw. At synthetic 0, 100 and 200 ms, sync through
  GPU wait cost 474.195, 11.239 and 4.687 ms. These are scene costs.
- `cargo test -p isocosm-genet --bin isocosm-genet -- host_routing::disclosed_board::`:
  three passed, including settled aim via the painted control, stale seat
  withdrawal and the existing stride action.
- `cargo check --workspace --all-features --all-targets` passed.
  The repository-wide line check still flags bodied.rs, planet/app.js
  and founding/view.rs outside H20. The staged check passed.
- The initial desktop capture refused an unstaged producer and overflowed
  the stack. Rebuilt with staged publication. Exported the host before
  and after the test cast via `ISOCOSM_BOARD_READY` and
  `ISOCOSM_BOARD_FIXTURE`. Opened `isocosm-genet --campaign overhang`
  and `--campaign after` with `ISOCOSM_PROFILE=1` and separate
  `ISOCOSM_CAPTURE_DIR` directories. Both closed with exit 0. The first
  presents the two Fire Bolt target kinds and Shatter; the second shows
  46 thunder at [28,5,35], three emptied sections and settled rings.
  The endpoint test made the cast; the desktop resumed each snapshot.
- First accepted motion frame to first accepted final frame on resume:
  594.218 ms with capture, 1311.647 ms without, while builds ran.
  One intermediate image in each run. Warm scene production in the first
  run took 9.578 and 3.997 ms, but native submission took 275.650 and
  244.450 ms including raster work. These runs verify publication and
  the final target, not a smooth 200 ms desktop animation.

## 2026-12-13, H20: quiet-host comparison

Apple M4, macOS 26.5.1, development build at `d1569ece`. Same
`after.family`, all 1,019 package name/version/source tuples matched.
Before each run 96–97% CPU idle, 81–84% idle during launch and playback;
no compiler jobs. Accepted start to end was 288.554 ms with capture,
258.251 ms without. The latter showed three intermediate frames, at
76.342, 137.970 and 198.367 ms. Warm scene production took 0.764–0.854 ms.
The idle host was faster, but did not meet 200 ms. The measurements do
not isolate workload from hardware, OS or build differences. Profiles and
capture: `Code/testing/isocosm/2026-12-13-family-board-m4/`.
