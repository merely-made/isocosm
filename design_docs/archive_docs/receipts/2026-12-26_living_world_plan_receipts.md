# New worlds that live on their own: run evidence

## 2026-12-27

Local logs: `Code/testing/isocosm/living-world-2026-12-27/`.

- Baseline: clean `shared/cosmograph` at `ab1cb8df`,
  `cargo test --release --offline -j 5 --no-fail-fast` (`baseline.log`).
  The original library test executable passed 956, ignored 36, in
  590.26 s (`baseline-lib.log`). This is not a full baseline: after the
  library compiled, W4 changed a shared fixture before `spatial_clock`
  compiled it again. That mixed build stopped at E0559 on `brood`.
- W1, W8 and the stock rule: in `mesocosm/`,
  `cargo check --offline -p mesocosm-genet -p mesocosm-runtime --tests -j 2 --message-format=short`
  passed (`meso-check.log`). This was a type check before daily harm or broods.
- Focused checks used the release test target's compiler arguments and
  dependencies with unoptimised local code while Cargo built the baseline.
  The first run (`sim-focus.log`) passed 8, failed 2, ignored the census.
  The fixture already contained a second strain. The flow check now
  identifies the strain and totals soil across both. In seed 7's first
  unrestricted turn, stock totals agreed, but carriers 180 and 215 differed
  from 172 and 190. The paired check also exercises stock turns alone on
  the same inputs.
- W1: `--include-ignored --nocapture starters_preserve_living_draws` on that
  test binary passed, 476.18 s on the busy host (`starter-census.log`).
  Seeds 0 through 255: 256 played lines with living bodies, 247 unchanged
  kingdom rosters. Replacements: 32, 67, 82, 133, 134, 138, 202, 218, 227.
  Redirects: 65 and 182. Both regenerated identically.
- W2 to W4: `sim-daily.log`, 66 passed, 2 failed before the last
  corrections to the hosting controls. One expected entry before death;
  the other compared pooled stock before its members were materialised.
- W8, Mesocosm debug tests (`meso-founding.log`). Two panel projections
  in parallel reached 11 GB private memory with 3 MB physical free on
  this shared host. Stopped that test process (`meso-memory-stop.txt`).
  The placement test ran separately: seed 1, 64 sites, 337.76 s including
  generation twice, every site settled unwatched, 63 settled with one
  life followed, matter held, and the non-daily control placed every stand.
- Replay across the change: saved a grouped real-time daily starter, seed
  7, after 1,440 ticks with the original release library. Loaded with the
  edited Mesocosm dependency and ran another day. Both hashes match the
  original, `711fc865f7fc7e60` then `e91d262f355515e9`, matter 10,752
  throughout (`legacy.rs`, `trial-2.log`; `trial.log` was a failed link).

### W3 stock trial, three years

`trial-2.log`, the edited `daily_days` linked to the same Mesocosm
Cosmograph library as the replay check. Arguments after each seed:
`1440 1095 365 48 1 1 1440 0 0 0 0 0 0 1 0 0` (daily real time, nobody
followed, stock death on, hazards off, brood one). All 4,380 daily
matter checks passed. All four founders carry the new rule; these
are new worlds rather than changes to a saved one.

| Seed | Living / lines | Hosted | Hash after 1,095 days |
| --- | --- | --- | --- |
| 7 | 92 / 5 | 0 | `1588f1c955f80a39` |
| 2026 | 141 / 6 | 1,823 | `2cbe125e47af1103` |
| 1403 | 1,251 / 9 | 40 | `4fc0928619244d15` |
| 42 | 304 / 3 | 0 | `fcda22fae2d0797c` |

### W8 and W6

- The serial panel test in `meso-quick.log` matched the page and CLI
  genesis after normalising epoch for 1, 32 and 65. The small fixture
  test expected two attempts for seed 1792522317758004600, but the
  correctly sized terrain gave a stand on the first. The corrected
  check asserts that seed and count. The separate missing-stand check
  still requires a second attempt on an unchosen seed.
- With the pre-W5 defaults the serial test
  `play_or_explain_and_reopen_the_played_world` reported missing food
  for seeds 1 and 2, then had not returned from seed 3 at 17,384,697,856
  private bytes. Stopped on memory grounds (`meso-play.log`,
  `meso-play-resource-stop.txt`). This is not a 24-seed pass.
- Tabletop: the local wing override requires an absent `armillary`.
  With repository configuration the first two checks exposed a 2024
  let chain in a 2021 crate and a missing `cambium::Clipboard` import
  (`table-direct.log`, `table-fixed.log`). Both corrected.
  `cargo check --release --offline -j 2 -p isocosm-core -p isocosm-views -p isocosm-native -p isocosm-genet --tests`
  passed (`table-tiers.log`). This checks the test targets; it neither
  executes them nor demonstrates the two map views on screen.

- W8 serial run, `meso-quick.log`: 20 passed, the one obsolete
  fixture expectation above failed. `meso-daily.log`: 5 passed, including
  the corrected fixture, page and CLI parity, ring parsing, switching
  rules on and off, and the daily play/save/reopen/advance/replay test
  on 3. The latter retained the page and opened game until the end and
  reached 16,181 MiB private. Subsequent test-only change: release each
  copy at close. `meso-types-final.log`: `cargo check --offline -j 2
  -p mesocosm-genet -p mesocosm-runtime --tests --bins` passed.
- W3, `sim-host-final.log`: all 22 focused tests passed, including
  stock entry and member-by-member death across clocks, matter,
  replay and birth ceilings.

### W4, three years with broods and hazards

`broods.py`, `broods.log`, `brood-<seed>-<stock>.log`, `summary.py`,
`comparison.txt`. Same executable as W3. Seeds 0 through 23, 42, 99,
1403, 2026; arguments after the seed
`1440 1095 365 48 1 1 1440 0 0 0 0 0 0 STOCK 1 1` for STOCK 1 and 0.
All 56 were admitted. All 61,320 daily matter checks held. Every seed
in both sets had living bodies on day one and zero bodies and lines at
all three anniversaries. The year-one line baseline is empty; it cannot
supply evidence of retention.

| Microbial death | Founders | Day 1 | Births | Deaths | Direct wounds | Starved | Other |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1/20 | 13,485 | 9,067 | 37,723 | 51,208 | 8,032 | 43,165 | 11 |
| Off | 13,485 | 9,094 | 37,676 | 51,161 | 8,079 | 43,071 | 11 |

Living members / lines. `roles.rs` uses the generator's `livings` over
the drawn bodied forms. `role-counts.log` lists the founders and their
tissue account per line. Counts reconcile with each run's starting and
first-day censuses.

| Role | Founded | Day 1, 1/20 | Day 1, off |
| --- | ---: | ---: | ---: |
| Producer | 9,612 / 204 | 6,401 / 174 | 6,406 / 174 |
| Decomposer | 2,053 / 107 | 1,111 / 75 | 1,122 / 74 |
| Grazer | 1,170 / 42 | 1,012 / 41 | 1,019 / 41 |
| Omnivore | 285 / 35 | 254 / 33 | 256 / 33 |
| Predator | 365 / 45 | 289 / 39 | 291 / 39 |

Each founding member held ten units of its line's `matter:<i>-0`.
`day/fates.rs` counts starvation when tissue after gains, meals, losses,
capacity and upkeep cannot sustain one unit per member. Direct wound
deaths come from `day/harm.rs`. These are aggregate causes, not a
breakdown of deaths by role. At seed 7, same stock death, after 1,095
days: 92 living with hazards off and brood one (`trial-2.log`), zero
with either alone (`factorial.log`), zero with both (`brood-7-1.log`).

### Cross-checks

- `sim-focus-final.log`: the edited Cargo test binary passed all 68
  focused checks for daily populations, stock turns, living draws and
  brood limits. This includes clock cuts, execution modes and rollback.
- `placed-48.log`: ran the ignored `every_placed_starter_has_a_daily_form`
  from the Mesocosm test build explicitly. All seeds 0 through 47 accepted
  with physical templates and daily enabled. This is rule admission,
  not the sixteen-day wound comparison.
- `preflight.log`: standalone `preflight.rs` built by `preflight.py`
  against the same runtime as the daily host test. It uses the host's
  projection entry, stand and food checks verbatim, stopping before
  building the spatial game. Default starters 1 through 24: 3 admitted
  actor 35; 6, 7, 22 and 23 returned the no-stand sentence. The other
  19 returned the no-food sentence. The daily host test played seed 3;
  non-daily Play did not finish.
- `final-checks.log`: `house line-ceiling`, `house decisions check`,
  release checks on the four tabletop crates and Mesocosm checks on
  tests and binaries passed after the final test changes. The decisions
  checker reported existing length advisories on Processes 6 and Host 5.
  `git diff --check` passed. The checks do not establish frame output.

### W6 tabletop

- `table-address.log` was refused without the native endpoint feature.
  `table-endpoint.log`: ran `cargo test --offline --no-fail-fast -j 2
  -p isocosm-views --features isocosm-native/endpoint --lib -p isocosm-native
  --test map_projection -- --test-threads=1 a_region_search_uses_only
  a_gm_builds_undoes a_player_brings_a_character`. Both native projection
  tests and the address search test passed. They cover the host and
  guest, reopening, undisclosed regions and copying the selected address.
- Native Windows, `isocosm-genet`, isolated data, seed 7.
  `table-map/region-addresses.png` shows four regions in Westmere.
  Entering `heisaes kesew shaewit` and pressing Go to address shows the
  second region selected and the matching heading in
  `table-lookup/destination.png`. Both scripted runs returned success
  (`region-map.log`, `region-lookup.log`); waits used their cap. The
  screenshots are host views, not a physical clipboard or network test.

### W8 on screen

The native Windows Mesocosm founding editor projected seed 3 and showed
both Watch this world and Play this world (`mesocosm-map/record.json`,
`mesocosm-map/captures/founding.png`). Repeated on seeds 1 and 6, with
the corresponding no-food and no-stand sentence asserted in each
scenario (`record-1.json`, `record-6.json` and matching captures).
All three scenarios returned success. The outer shell failed to redirect
the last two consoles after both had finished; the native records are
the evidence. These runs check the page, not the launched game window.

### Release and repository checks

- In `shared/cosmograph`, `cargo test --release --offline -j 4
  --no-fail-fast --message-format=short -- --test-threads=4` completed
  successfully on the edited sources (`candidate-release.log`). Across
  114 test summaries: 1,642 passed, 0 failed, 77 ignored. The library
  accounted for 963 passes and 36 ignored. W1's 256-seed census and
  W2's placement census were run separately as above.
- `candidate.log`: stopped the duplicate full unoptimised run after the
  release suite finished. It had 363 passes in the first executable
  (`candidate-stop.txt`). Only the separate focused run of 68 tests
  completed on that debug binary.
- At the repository root, `prek run --all-files` with Cargo offline
  passed the line ceiling, decisions regeneration and check, Clippy,
  all four convergence checks and the patches check. The pack JSON
  hook found nothing to check (`all-hooks.log`).

### W2, sixteen days on both clocks

`wounds.log`: `minute.py` linked `hazards_minute.rs` against the rebuilt
release library. Grouped execution, unplaced `Founding::starter` with
`real_time` set, nobody followed. Each seed ran twice, once with daily
populations and once without. Matter matched the opening value after
each of 80 daily steps and 115,200 single-minute steps.

The day column counts `daily_tally().killed_by_wounds`. The minute
column counts distinct targets of watched `body:hazard` actions that
died at the action tick and had zero living cells at the root when
inspected after the tick. This is an estimate, not a cause-of-death
field. Living columns count members of living lineage groups at tick
23,040. This test did not exercise the placed host.

| Seed | Wound deaths, day | Minute estimate | Living, day | Living, minute |
| --- | ---: | ---: | ---: | ---: |
| 1 | 379 | 829 | 0 | 0 |
| 3 | 66 | 256 | 1 | 128 |
| 5 | 164 | 639 | 0 | 0 |
| 7 | 40 | 200 | 0 | 0 |
| 1403 | 667 | 1,179 | 0 | 0 |
| Total | 1,316 | 3,103 | 1 | 128 |

The daily count was lower in all five pairs. The counts are not rates
per exposed member. The worlds also differ in population history, and
the instruments classify deaths differently. These data do not establish
agreement within sampling error or isolate the effect of the draw key.

## 2026-12-27 · Crossed causes before changing the clock

`isolate.log`: 28 starters, one year with microbial death, no follower.
Each row changes only the two named controls. These are settled worlds.
A zero hazard omits the wound and rest processes together.

| Original minute hazard | Brood | Empty | Living at year one | Births |
| --- | --- | ---: | ---: | ---: |
| Off | One | 0 | 4,841 | 16,071 |
| Off | Derived | 1 (seed 7) | 9,706 | 76,375 |
| On | One | 28 | 0 | 37,704 |
| On | Derived | 28 | 0 | 37,723 |

The rate and severity are `HarmFounding::default` at `9b0ae46d` and
`harm::hazard::{RATE,CELLS}` at `59fdd248`. At the latter commit
`shared/isocosm/src/directing/interim/reproduction.rs` sets `EPOCH = 60`
and requires `tick == EPOCH * 3`. Failure ticks 161 and 164 in that
commit message are not the duration of the battery.

## 2026-12-27 · Placements before compression

`window.log`: on seed 3, enumerating template stand windows by site and
bounds gave 268 distinct windows, 75 with water. Window 194, site 19,
had 34,755,110 water cells. At 56 bytes per former key and value that is
1.81 GiB before the tree or temporary collections. This is a lower bound
for the former index, not a measured peak.

## 2026-12-27 · D2 and D4, before vacancy (D6)

`ground-paired.log`, `ground-day-*`, `ground-minute-*`: same founder,
ground period 72, site-keyed draws, stock death on. The minute control
clears daily settlement **after** generation to keep the same draw.
Grouped, 16 days, day cuts of 1,440 ticks or minute cuts of 60,
matter checked daily. The minute counter is incremented on the commit
of a lethal hazard wound, rolled back on failure.

| Seed | Wound deaths, day | Minute | Living, day | Minute |
| --- | ---: | ---: | ---: | ---: |
| 1 | 20 | 33 | 11 | 235 |
| 3 | 0 | 0 | 363 | 337 |
| 5 | 0 | 0 | 177 | 82 |
| 7 | 0 | 1 | 112 | 103 |
| 1403 | 2 | 8 | 82 | 261 |
| Total | 22 | 42 | 745 | 1,018 |

The gap is 20 against a square-root-of-combined-count error scale
of 8. A shared roll does not force shared exposure. Most direct
deaths are concentrated in two pairs. This does not meet W2.

`seed7-summary2.log`: with derived broods, stock death on and hazards
off, seed 7 emptied on day 31: 20,171 fixed, 15,222
drained, 5,956 upkeep, 1,046 provisioned, 127 births and 344 starvation
losses. It held 22 members on day 365 with brood one. Without stock
death, with derived broods and hazards off, it emptied on day 25.
The ground-clock hazard with derived broods left it empty by days
38 and 21 respectively with and without stock death.

## 2026-12-27 · Compressed entry and old label data

`compressed-play.log`, debug Mesocosm host, two tests passed. Daily
and non-daily seed 3 both played, saved, reopened, advanced and replayed.
In the non-daily sweep 6, 7, 22 and 23 had no stand; the other 19
refusals named food. Sampled private bytes reached 246,026,240 in
this run, not a measured peak. The earlier stop at 16.2 GiB is retained.
`water.log` caught a test writing to a paged volume. The corrected
test edits a realized volume and replays the edit on the paged one.
`water-fixed.log`, release, Isometer core 80 passed, 2 ignored;
space 84 passed, 1 ignored. Includes expanded postcard map equivalence,
exact and lower labels across gaps, and rederivation after edits.

## 2026-12-27 · Cache and founding controls

`runs.log`: all 268 seed 3 stand windows were below the geometry
budget individually. The 34,755,110 labels in window 194 fit 65,536
runs. `legacy6.log`: old save, hashes `711fc865f7fc7e60` and
`e91d262f355515e9` after days one and two, matter 10,752 each.

`ground-years.log`, D4 before D6, microbial death on: years one to
three finished on 0 to 10. Seeds 0, 1, 2, 5 and 7 were empty at
the end. The superseded run was stopped after two anniversaries
on seed 11 under host memory pressure (`ground-resource-stop.txt`).
Expired weak entries for changed daily bodies are now pruned when
the validation cache grows beyond twice the current group count
(with a floor of 256 groups).

`drain-summary.log`, `nofeed-summary.log`: seed 7, stock death
on. Disabling microbial take entirely left 150 in a year with
derived broods and hazards off. Making just the live-feed trait
absent, retaining decomposition, also left 150. With one birth
instead, 105; with derived broods and D6 hazards, 159.
The feed change was confined to the control executable.

## 2026-12-27 · Occupancy

`exposure-paired.log`, same procedure as D4, now with D6. Each
boundary held matter. Hit and death counters on both clocks count
committed injuries, not an estimate from the dead population.

| Seed | Hits by day | By minute | Wound deaths by day | By minute | Living by day | By minute |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 983 | 1,768 | 4 | 6 | 73 | 272 |
| 3 | 298 | 287 | 0 | 0 | 365 | 338 |
| 5 | 608 | 472 | 0 | 0 | 208 | 85 |
| 7 | 84 | 73 | 0 | 0 | 120 | 106 |
| 1403 | 1,900 | 2,161 | 0 | 0 | 151 | 264 |
| Total | 3,873 | 4,761 | 4 | 6 | 917 | 1,065 |

The gap is 2 on the same descriptive scale as D4, sqrt(10) = 3.16.
That is not a test of equal risk: the streams are paired, all
lethal wounds were in one world and exposure diverges. In
`exposure-day-1-1.log` day one cost 1,103 in healing, 1,021
in upkeep, with 1,468 fixed and 76 starved. Its 165 hits and seven
misses exercise both paths. The seed 7 day-one assertion failed
in `cg-lib6.log` (61 passed, one failed); that seed had hits but
no misses before the first day ended.

`exposure-years-7-1.log`: 1,095 days, 240 founders, 148 births,
388 deaths, 358 starved, none killed by a wound. W4 fails even
with occupancy. No control on feeding or broods in this run.

## 2026-12-27 · Defaults and map

- `cg-lib6.log` and `cg-default.log`: with seed 1 the vacancy,
  boundary cuts, matter and execution modes check passed. The latter
  release library run passed 968 and ignored 36 but caught a test whose
  minute control inherited the new daily default. Explicitly disabling
  daily in the control restored two different clocks; the five hosted
  tests passed (`cg-hosted5.log`).
- `meso6.log` built the old starter then ran two assertions for the
  new defaults. `meso-default.log`, clean comparison of the new
  starter: three founding page tests passed including Play, reopen and
  replay, three placed runtime tests passed including 48 starters and
  the three tiers in Play and Watch, and the band disclosure and hash
  test passed. The first capture tried to write to a directory.
- Native Mesocosm founding, seed 3: `mesocosm-map/captures/atlas5.png`
  (108 frames) showed 14 by 2 sites stretched across a square. With
  hulls and overlay using the grid proportions, advancing one tick
  and opening the map gave `mesocosm-map/captures/atlas6.png`
  (141 frames). Address: thirish shidroch zouzosh. Reopening the
  full-span map by address, minimap and disclosure tests passed
  (`atlas6.log`). The second capture also showed Play checking a
  settled site before it had a chance to place its inhabitants.
- `native-play5.log`: the standalone Play host accepted seed 3 and
  then missed its native presentation deadline (10 seconds, zero
  frames). The founding map capture above is not a play capture.
- `prek-default.log`: Clippy finished, but the hook detected edits
  to the wake path and its test during the run. Repeat after staging.

- `wake-play.log`: both original and advanced entry tests passed.
  On taking up a life the settled site first completes its window,
  wakes and places the band. The one-tick projection's actor has a
  physical stand and matter is unchanged. `mesocosm-map/captures/atlas7.png`
  (141 frames) now shows the separate food refusal, not a missing
  stand. Neither the test nor the host moves food to meet the check.

## 2026-12-27 · Three-year results with D6, first eleven seeds

`exposure-years.log`, `roles-d6-1-11.txt`: stock death on, full
period-derived broods. Matter checked daily, no place unread. These
are the first eleven complete runs, not a replacement for the 28
pairs. Annual census by role uses `role-counts.log` at founding and
surviving lineage numbers. Loss of a line is not a cause of death.

| Seed | Founded | Year three | Lines at year one | At year three | Lethal wounds | Starved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 588 | 156 | 4 | 1 | 1 | 9526 |
| 1 | 384 | 19 | 1 | 1 | 11 | 3710 |
| 2 | 288 | 0 | 0 | 0 | 113 | 708 |
| 3 | 396 | 329 | 9 | 7 | 0 | 1859 |
| 4 | 120 | 199 | 5 | 4 | 0 | 620 |
| 5 | 450 | 894 | 7 | 5 | 0 | 11380 |
| 6 | 330 | 189 | 1 | 1 | 0 | 4566 |
| 7 | 240 | 0 | 0 | 0 | 0 | 358 |
| 8 | 324 | 524 | 5 | 3 | 0 | 4489 |
| 9 | 480 | 142 | 1 | 1 | 0 | 10747 |
| 10 | 240 | 0 | 0 | 0 | 0 | 307 |

Eight still occupied, five held at least half their founding members,
seven at least half their year-one lines with a living line. The
lost lines were 81 producers, 47 decomposers, 20 predators, 11 grazers
and six omnivores. Seed 2 lost ten producer, nine decomposer, three
predator and two grazer lines, spending 11,821 to heal and 9,130 on
upkeep against 26,689 fixed. Seed 7 lost eight producer, seven predator
and five decomposer lines. Seed 10 lost eight producer, seven decomposer,
two predator and one omnivore line. It fixed 21,234 and spent 5,817
on healing and 8,015 on upkeep. These are gross world transfers; the
counts do not assign a particular transfer to a particular death.

## 2026-12-27 · Recheck after waking

`cg-final5.log`: Cosmograph, release library, 969 passed, none failed,
36 ignored. `prek-complete.log`: the repository checks passed after
staging, with no pack JSON to check. No change to upstream pins.

`exposure-years-11-1.log`, D6: 587 survivors on five lines at 1,095
days, hash `d79d6988e4723313`. Sampled private bytes reached
17,124,098,048 on the measurement binary (`exposure-usage.log`).
Pruning weak entries alone did not bound retention: an entry held a
canopy that could itself hold the body. The starter build prunes
against the actual population and discards unused canopy readings.
The run above is not a memory reading of that build.

## 2026-12-27 · Site rolls on the first day

`site_rolls.rs`, `site-rolls.log`: read the generated process and
enumerate slot 0 at every due tick after each genesis start across
the 28 starters, using `draw` with the dynamics seed, domain
`amount` and [site, tick, 0]. Compare to the daily counters after
1,440 ticks, stock death on, nobody followed. All held matter.

Across 2,143 sites there were 42,860 possible slots (period 72).
2,977 passed the rate. Of these, 2,741 landed and 229 were counted
vacancy misses. The other seven were all on seed 99, which had
two, two and three successful rolls at empty sites 4, 12 and 13
(`site-99.log`). An empty target list stops the loop before the
vacancy test. Fourteen direct wound deaths and 584 starvation
deaths were recorded. A starvation count cannot tell how much
healing contributed to it.

Seed 0 started at tick 2,629,800. With 98 sites, rate 7, wound 4,
there were 220 successful rolls, 26 vacancy misses, 194 wounds,
zero lethal wounds and 65 starvation deaths. Rest cost 1,230 and
upkeep 1,193 against 2,316 fixed.

## 2026-12-27 · Standalone Play

`native-play6.log`, debug build, active profiling, seed 3,
`settle 12`: 15 frames, one capture, `mesocosm-map/captures/play6.png`.
At tick 2,629,800 the receipt has zero steps, nine poses at site 4,
controlled and followed member 35 placed, fault empty. The picture
shows the minimap, vitals, sky and a little ground. The controlled
body is not evident. One borrowed round reported 2,539,838 us.
As with `native-play5.log`, the wider and side attempts
(`native-play7.log`, `native-play8.log`) both failed the 10 s
presentation deadline with zero presented frames. These runs
overlapped CPU-heavy checks. They do not isolate the cause.

## 2026-12-27 · W4 partial repeat, stock death on

`roles-d6-1-14.txt` reads the unpruned exposure run for seeds 0
through 13. Eleven were occupied, seven held half their founding
members, nine had a living line and at least half their year-one
lines. Seeds 2, 7 and 10 emptied. Lost lines: 97 producers, 52
decomposers, 23 predators, 18 grazers and eight omnivores.
These are fourteen of 28, not the paired three-year total.

## 2026-12-27 · Daily retention and replay

`cache5.log`: release `cargo test --test settled_days`, five passed.
Release `daily_days` before and after pruning by live population,
with D6 and microbial return on. Four-second samples of process
private bytes, not a guaranteed maximum. Wall times include other
work on the host. Earlier program: `exposure`; final: `cache5`.

| Seed | Hash at 1,095 days, both | Seconds before / after | Largest private bytes sample before / after |
| --- | --- | ---: | ---: |
| 0 | `d35486f3da4e8cbd` | 421.60 / 77.91 | 5,541,715,968 / 198,365,184 |
| 11 | `d79d6988e4723313` | 3,444.28 / 179.31 | 17,124,098,048 / 192,835,584 |

For 0 through 13 the final hashes and all tallies at days 1, 365,
730 and 1,095 matched. The earlier run was replaced during seed 14
at 6,599,303,168 private bytes (`exposure-replaced.txt`), retaining
its partial log. The table below uses the final executable throughout.

## 2026-12-27 · W4 complete pairs after D6

`paired-verified.log`, `cache5-years-<seed>-<stock>.log`, release
`daily_days SEED 1440 1095 365 48 1 1 1440 0 0 0 0 0 0 STOCK 1 1 0`,
seeds 0 to 23, 42, 99, 1403, 2026. No follower, grouped execution.
Each of 56 runs admitted the day step and reported no unread place.
61,320 daily matter checks passed.

| Return | Occupied | Half founding members | Half year-one lines | Living at year three | Births | Deaths | Lethal wounds | Starved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1/20 | 23 | 13 | 18 | 10,764 | 204,076 | 206,797 | 318 | 123,567 |
| Off | 19 | 7 | 17 | 4,928 | 113,779 | 122,336 | 315 | 80,359 |

Each condition uses all 28 starters. Empty at year one cannot show
retention. With return five were empty by then, all still empty
at year three. Without return 1, 2, 7, 17, 19, 99 and 2026 were
empty in year one, joined by 8 and 15 by year three. Seed 10
ended with 36 without return and zero with it.

Living members / lines, from `role-accounts-final.txt`, a census
at each anniversary keyed by seed and founding tissue account.
Counts reconciled with all 433 founding lines and with the final
living members and lines in each run.

| Role | Founded | Year three, 1/20 | Year three, off |
| --- | ---: | ---: | ---: |
| Producer | 9,612 / 204 | 8,886 / 28 | 3,774 / 26 |
| Decomposer | 2,053 / 107 | 997 / 10 | 510 / 4 |
| Grazer | 1,170 / 42 | 716 / 8 | 453 / 8 |
| Omnivore | 285 / 35 | 87 / 9 | 92 / 11 |
| Predator | 365 / 45 | 78 / 6 | 99 / 9 |

Empty worlds with return. Starvation is the shortfall in a
line's tissue after the day's transfers in `day/fates.rs`.
Healing draws reserve then tissue and pays soil. Gross transfers
do not identify which individual would have survived without a hit.

| Seed | Lost lines | Fixed | Healing | Upkeep | Provisioned | Lethal wounds | Starved |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 10 producers, 9 decomposers, 3 predators, 2 grazers | 26,689 | 11,821 | 9,130 | 842 | 113 | 708 |
| 7 | 8 producers, 7 predators, 5 decomposers | 24,017 | 1,507 | 6,648 | 1,237 | 0 | 358 |
| 10 | 8 producers, 7 decomposers, 2 predators, 1 omnivore | 21,234 | 5,817 | 8,015 | 2,027 | 0 | 307 |
| 19 | 4 producers, 2 decomposers | 23,354 | 17,386 | 8,959 | 395 | 133 | 1,285 |
| 99 | 2 producers, 1 predator | 372 | 393 | 377 | 30 | 11 | 87 |

## 2026-12-27 · D7

Release `daily_days SEED 1440 1095 365 48 1 1 1440 0 0 0 0 0 0 STOCK 0 1 0`.
Generated rules, grouped, none followed. Both settings: 28 clean exits,
28 terminal hashes, 30,660 daily matter checks. The workers' first
summary checked the starvation column instead of hits and printed
"failure". Re-read the original outputs by field name, verified all
censuses against the sum of lines and founders plus births less deaths.
Every hit, miss, direct wound death, healing payment and refusal count
was zero. Local `living-world-2026-12-27/events-{verified,accounts}.txt`
holds the hashes and the seed, line tissue account and three censuses.

| Seed | Founders | Return: alive | Lines Y1 / Y3 | Off: alive | Lines Y1 / Y3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 588 | 143 | 9 / 3 | 3 | 4 / 1 |
| 1 | 384 | 122 | 1 / 1 | 0 | 2 / 0 |
| 2 | 288 | 34 | 4 / 2 | 7 | 3 / 2 |
| 3 | 396 | 350 | 9 / 7 | 350 | 9 / 7 |
| 4 | 120 | 174 | 4 / 4 | 113 | 4 / 4 |
| 5 | 450 | 602 | 7 / 7 | 602 | 7 / 7 |
| 6 | 330 | 257 | 1 / 1 | 257 | 1 / 1 |
| 7 | 240 | 0 | 0 / 0 | 0 | 0 / 0 |
| 8 | 324 | 487 | 5 / 4 | 363 | 6 / 3 |
| 9 | 480 | 151 | 6 / 3 | 151 | 6 / 3 |
| 10 | 240 | 200 | 5 / 1 | 4 | 3 / 1 |
| 11 | 900 | 455 | 7 / 5 | 416 | 7 / 5 |
| 12 | 108 | 167 | 3 / 2 | 15 | 3 / 3 |
| 13 | 660 | 283 | 7 / 2 | 71 | 5 / 5 |
| 14 | 1080 | 1633 | 4 / 2 | 1633 | 4 / 2 |
| 15 | 672 | 90 | 1 / 1 | 10 | 2 / 1 |
| 16 | 720 | 427 | 14 / 3 | 29 | 13 / 7 |
| 17 | 756 | 96 | 1 / 1 | 0 | 0 / 0 |
| 18 | 120 | 61 | 3 / 3 | 61 | 3 / 3 |
| 19 | 672 | 822 | 4 / 3 | 898 | 4 / 4 |
| 20 | 480 | 301 | 3 / 2 | 301 | 3 / 2 |
| 21 | 168 | 288 | 6 / 5 | 40 | 4 / 3 |
| 22 | 768 | 294 | 4 / 2 | 38 | 5 / 1 |
| 23 | 360 | 571 | 10 / 5 | 38 | 5 / 3 |
| 42 | 726 | 260 | 3 / 1 | 353 | 4 / 4 |
| 99 | 57 | 72 | 3 / 3 | 72 | 3 / 3 |
| 1403 | 810 | 108 | 6 / 1 | 33 | 12 / 6 |
| 2026 | 588 | 188 | 2 / 2 | 0 | 0 / 0 |

| Role | Start: members / lines | Return Y3 | Off Y3 |
| --- | ---: | ---: | ---: |
| Producer | 9,612 / 204 | 6,524 / 34 | 4,589 / 43 |
| Decomposer | 2,053 / 107 | 1,281 / 11 | 644 / 4 |
| Grazer | 1,170 / 42 | 577 / 12 | 414 / 13 |
| Omnivore | 285 / 35 | 142 / 10 | 102 / 11 |
| Predator | 365 / 45 | 112 / 9 | 109 / 10 |

The three W4 counts are 27 / 16 / 21 with return and 24 / 10 / 21
without. Year one must be nonempty for the last count. Return:
194,827 births, 199,676 deaths, 121,969 starved. Off: 119,434 births,
127,061 deaths, 85,466 starved. Seeds 1, 7, 17 and 2026 emptied
without return; seed 7 emptied in both. On 7 with return, eight
producer, five decomposer and seven predator tissue accounts emptied:
240 founders plus 127 births, 344 starvation losses in 367 deaths.
20,171 fixed, 5,956 upkeep, 1,046 provisioned. These are gross flows.
A world fixing more than it pays in upkeep can still lose the tissue
of every body. The earlier seed 7 controls separated live host feeding
from stock death. They did not identify a replacement rule.

## 2026-12-27 · W9 automatic passage

The first four-tick comparison diverged in native state. The worker
omitted the placement and attention changes made between ordinary
minutes. Both paths now do that work. The runtime test binary ran
six focused tests: ordinary and passing cuts, reopen in flight, replay,
altered physical digest rejection, new input, foreground holds, the
pursuit predicate, and injected first-tick meal, fight and birth
boundaries. All six passed (7.95 s). This was a direct test build of
the runtime with the dependencies from Cargo's debug build. The combined
Genet test build stopped in the separately changing founding diagram
(`scenery::fit::centred_units`).

An earlier optimized runtime build, before the between-minute change,
ran the Play preflight without the renderer. Seed 3, member 35, site 4:
four ticks took 2.771 s; save, reopen and replay agreed at
`a6cc406d7c32b132`. This is not a comparison against ordinary ticks
or a timed day. Seeds 1, 42 and 1403 had stands but failed the food
check. The diagnostic did not substitute other starts. The one-second
reading and year timings are unverified.

With the corrected runtime (debug dependencies, unoptimized runtime),
seed 3 followed the same member at the same site, passing up to 12 minutes
at a time. The native world admitted a nudge to neighbouring site 18,
shown as 19 bands with 20 members. After 120 ticks (86.658 s), the
creature was still in site 4. Reopen and replay matched
`c94a3d25e71d0dd8`. An admitted nudge does not establish that a life
crossed. This is not the W5 ten-day crossing.

## 2026-12-27 · W10 generated candidates and the host

The ordinary three-edition and Mill Ford cases passed. The living Blank
case reached the generated-head refusal in `cosmograph-host::founding`:
the head needs an admitted joint witness (875, 885). No campaign was
offered by that run. The following test was of the simulation candidate
alone, not an exception to the host's admission rule.

On seed 3 the diagnostic took `Blank::genesis`, joined a participant
with a VTT window on region zero, enabled daily running, advanced one
minute and saved and replayed it. Each returned no `daily_refusal`,
no unread regions and the same state hash on reopen. Debug build, other
compilation running. Times in milliseconds for the minute and replay.

| Land | Regions | Settled | Poses | Minute | Replay |
| --- | ---: | ---: | ---: | ---: | ---: |
| Flat | 4 | 3 | 23 | 27 | 357 |
| Rolling | 16 | 15 | 19 | 140 | 1125 |
| Hills | 64 | 63 | 24 | 91 | 1168 |

## 2026-12-27 · W7 movement

A debug-assertion test build of the current Cosmograph sources with
Cargo's release-test dependencies ran 32 tests under
`directing::movement` and `population::dynamics::tests::day`. All
passed. These cover the written rule, the turn record with a changed
demonstration as a negative control, unseen rivals, a changed menu
order, a sample against 10,000 individual choices, new and legacy
movement ties and daily settlement. These are not recorded human
sessions, a second machine, or the full cross-tier comparison.

The release `rhythm_paid` suite passed all nine tests, including the
paid step and deliberate stay, silent control, refit check and save
replay. That build preceded automatic lesson boundaries.

A later debug library with the automatic lesson boundary passed all
ten `rhythm_paid` tests (test built with rustc against Cargo's Isocosm
dependencies). The added control ended a life with one pending paid
demonstration. Exactly one lesson preceded the death command, nothing
remained to be credited and replay gave the same hash.

## 2026-12-27 · Product checks

`cargo check --workspace --all-targets --all-features` in Isocosm passed
after correcting the label borrow on the local map. Mesocosm's
`cargo check --all-targets -p mesocosm-runtime -p mesocosm-genet`
passed with Scenograph 3d74c329. This resolves the earlier compile
block above; it was a check, not a rerun of the combined test suite.
The local W10 switch, windows, map and pause work are not in the
published changes. The generated admission test still prevents starting
a table through that path. At the time, campaign admission and the
treatment of biological deadlines during a pause were open. See
living-world D11–D12 for the subsequent rulings.

## 2026-12-28 · Scale and replay

Readings from the local 2026-12-27 runs. Different builds and workloads;
these are not extrapolations of one another. Local evidence under
`Code/testing/isocosm/living-world-2026-12-27/`:

- **W4, unattended.** The 28 D7 runs with microbial return
  (`events-years-*-1.log`, release, period-derived broods, nobody
  followed) took a median 17.867 s per 1,095 days, or 16.32 ms per
  simulated day within that median. Longest: 130.545 s on seed 14,
  180 sites, 1,080 members at founding and 1,633 at the end. These are
  whole runs, not per-frame or worst-tick measurements.
- **W9, one native Play trace.** In `native-play6.log` ten
  `seal.native` spans totalled 3,834,240 µs. The 53 `geometry.build`
  spans totalled 41,978 µs. The former covers the continuation's native
  fingerprint, the latter only one part of geometry work. Spans can
  nest. This is a reason to profile publication, not attribution of a
  whole frame or a played-day result.
- **W10, isolated candidate.** The seed 3 debug Flat case above ran
  43,830 ticks of downtime with one of four regions awake, three
  settled and 23 initial poses. `campaign_check.rs` against
  `Blank::genesis` recorded 1,562,745 evaluations in 1,250.79 s.
  `Session::load` and the state hash comparison succeeded in
  5,798.61 s (`living-month.log`). Other work was running. This was
  neither an admitted table nor a host/guest exercise.
- **Cosmograph.** `cargo test --release --offline -j 2` in
  `shared/cosmograph` (`events-full.log`): 114 results, 1,655 passed,
  zero failed, 77 ignored. The build preceded the final W7 automatic
  lesson boundary; its separate checks above still apply.

## 2026-12-28 · Living tables and movement

Windows x64. Local runs under `Code/testing/isocosm/w10-2026-12-28`.
Times below are observations under concurrent load. A map endpoint run
includes projections, not GPU presentation.

- **D11.** [Founding](../../../crates/isocosm-native/tests/blank_table.rs)
  compared ordinary 5e, PF2, Ars and carried Mill Ford openings against
  pre-switch genesis digests and state hashes. With Living world, seed 3
  produced 88, 352 and 1,409 wild members on 2×2 Flat, 4×4 Rolling and
  8×8 Hills. 23, 19 and 24 poses respectively. No refusal. Three, fifteen
  and sixty-three regions settled. All survived the witness minute with
  zero new lives. Admission is bound to the opening save, execution,
  host and product sections, not the seed alone. The exercised copy ages;
  the offered table does not. See [negative controls](../../../crates/isocosm-native/tests/living_campaign.rs).
- **D12.** Two pauses of 43,830 and 1,441 ticks, interleaved with 17
  and 48 active ticks, preserved population, settlement frontiers and
  biological age relative to an uninterrupted run. Replayed saves retained
  the later calendar dates. The Cosmograph founder with two days left to
  maturity still needed both days after a stopped month.
- **Time vote, failed control.** The first release host refused the
  active month after 219.56 s (`month1.log`). Its commit gate replayed the
  entire interval in one budget, even though the table had advanced in
  bounded steps. The operation budget ran out at tick 2,633,699. The
  process name in that diagnostic identifies the next evaluation, not a
  wound. D7 stands. The host journal and replica now replay living
  intervals through the same bounded path as a load; the operation limit
  itself has not changed.
- **D13.** [Movement](../../../shared/cosmograph/src/directing/movement/tests.rs)
  compared the seeded sample of 64 against 10,000 single choices on each
  of 0, 1, 3, 42, 1403 and 2026, with roads reversed. The full sample
  matched exactly; the small sample stayed within three standard errors.
  A [separate tier comparison](../../../shared/cosmograph/src/population/dynamics/tests/rings.rs)
  opened one decision on each clock with a written preference against
  staying (weight −120), migration threshold 1,000, decisions and
  journeys one minute,
  policy removed and feeding deferred. All road counts matched across the
  minute, ring and day for 11, 8, 20, 10, 9 and 10 members respectively.
  This compares destinations, not individual identities.
- **Competing meals, failed control.** With feeding due too, both
  background clocks retained 5 of 11 on seed 0, 4 of 20 on 3 and 3 of
  10 on 2026 where the minute retained zero (`tiers4.log` versus
  `tiers5.log`). The background clocks use the fraction of unfed turns
  before ranking roads. The minute ranks competing actions before calling
  the movement rule. These are forced decisions, not migration rates in
  starter play. An instrumented run of the same test (`trace3.log`)
  logged each offered action's score, applicable needs, need bonus and
  waiting score. For these 68 at their home sites, the need list was
  empty and the need bonus and waiting score were both zero. All
  242 roads scored 0. Fifteen members also had a meal scored −1. Feeding
  was feasible for 5, 0, 6, 1, 0 and 3; the aggregate reduction was 5,
  0, 4, 0, 0 and 3. It cannot be read as twelve particular individuals
  choosing to eat. The diagnostic ran before the permanent test's
  summary replaced per-option logging.
- **Ordinary decisions.** A diagnostic linked to the release Cosmograph
  library (`default1.log`) tracked those same 68 starting members. With
  ordinary processes, policies, travel times and thresholds, align the
  observation clocks to one minute: all stayed at their home site.
  Restore the actual 1/60/1,440-minute clocks and compare after a day:
  one was away or en route on each clock (seed 42, from 43 to 42).
  Disable W7 and repeat: one again, from 43 to 33. The other five seeds
  had no surviving founder away in that sample. Endpoints are not
  counts of journeys taken during the day. The two background clocks
  had four fewer live founder IDs on 42 either way. The diagnostic
  originally counted missing IDs as dead. Checking the cohorts
  (`seed42.log`, `seed42b.log`) found groups 235–236 and 519–520
  reissued in pairs with the same lineage, birth and location. All ten
  members were accounted for: nine at home, one away. Aggregation can
  retire IDs without killing anyone.
- **Release, W10.** `cargo test --release -p isocosm-native --features endpoint`
  with the living filter on `blank_table`, `portable`, `living_campaign`
  and `tabletop` (`month2.log`). The three sizes opened in 0.432, 1.352
  and 7.581 s. An Ars 2×2 table had two regions awake and two settled.
  A pan added no entry. A guest could not stop the sim; the host
  could not spend the month without consent. After a stopped month,
  a resumed 43,830-tick vote took **291.944 s** for the host including
  journal validation, **159.687 s** for guest record application and
  **178.259 s** for a separate reopen and replay. Equal host and replica
  saves, equal reopened cut and guest map, hash **6708375571714315862**.
  This exercise used local family replication, not a network latency
  measurement. It is too slow for an interactive vote.
- **Rounds.** Same build, a fight with 88 wild members. Ten six-second
  rounds including both turns and projections advanced exactly one minute.
  120.25, 122.27, 117.29, 108.40, 101.98, 116.40, 112.79, 108.92,
  108.45 and 117.67 ms. An earlier release run gave 106–126 ms. Neither
  measures player-perceived frame pacing.
- **File and disclosure controls.** Separate runs of the release test
  binaries covered all three `living_campaign` tests, including an extra
  awake region refusing admission and a paused .cosm ledger copied,
  reopened and resumed. The first positive visibility test failed:
  player arrival put the eye at (1024,6,1024), well beyond its 120-cell
  reach of (1959,4,747). With GM placement at (1963,2,747), the guest
  saw exactly that one of 23 while the GM viewed a different site
  (`guest3.log`, test relinked against the same release libraries).
  All ten paid pulse tests passed, as did the incomplete ordinary
  ecology witness refusal.
- **Desktop.** The native start screen capture shows Living world on.
  A new campaign reported 207 surviving of 207. A later run reopened
  the family ledger. The presentation watchdog failed after 10 s on
  creation and reopen. The same dev build failed the same check making
  an ordinary campaign (`screen4.log`). A matching failure in the
  control does not establish a cause or qualify native presentation.
- **Reproducibility.** Windows x64 and `wasm32-wasip1` (Node WASI,
  same host) passed the 512-turn refit, altered-record refusal,
  written-table and 10,000-member draw tests. The fitted rule's digest
  is `adb11260629f8beaa21bd97408f8d7766b13043bde02701d87bb058fd0576d02`.
  This is a cross-target check, not a second physical machine or human
  play. Earlier focused native coverage: 89 units passed with the
  external historical archive test ignored; the incomplete real
  trajectory was refused. Final tier tests include the competing meal
  alongside the isolated movement test.
- **Runtime checks.** Mesocosm runtime's native child placements,
  offspring windows, food step across a window and actual journey
  with restoration all passed (`mesosite.log`). Cosmograph's last
  focused native run passed 12 units, the incomplete ordinary offer
  control and three paid performance checks (`finalsim.log`). These
  demonstrate occupancy and motion. They are not a full account
  of defensible territory or Mordial D prices.
- **Desktop follow-up (same day).** The earlier watchdog failure and
  a separate shader failure were both reproduced. Two of 31 map tests
  failed to find `brick_walk_skip` with Seiche e63d3ed. Restoring
  750ecc6 from the map commit ee52adf8 gave 31/31 twice. The native
  window still stalled with the same 10 s watchdog: 67,396 redraws on
  reopen, 71,061 on living creation, 99,442 on ordinary creation.
  The host reported a rasterization refusal (`screen12.log`). Old Genet
  2dc1c31 predates the late-frame recovery in c8f77d798f0. Genet alone
  failed to compile against old Netrender (`FontResource.axes`).
  Restore the map commit's Genet 215e5bf with its genet-taffy 0.17.0
  and Netrender 5296b44. All changed resolutions at the root now match
  that commit. The independent Isometer dependency inspection timed
  out with an earlier local set; its published set resolved offline.
- **Final native runs.** Full all-feature, all-target workspace check
  and 44/44 `isocosm-views` table map tests passed (`postgenet2.log`).
  Mandrake reopened River Valley on the GM map (`desktop9.log`, 74
  frames). With the switch on, Alder Vale opened with 207 wild, 207
  surviving, zero new and zero lost in the witness. Stop and Resume
  both worked (`screen15`, four captures, 796 frames). Leaving the
  switch off opened Larch Vale without the wildlife control (`screen16`,
  two captures, 775 frames). Both creation scripts reached the wait
  cap for quiescence, then passed the GM and map assertions. These are
  presentation checks, not frame-time measurements. The presentation
  watchdog remained at 10 s.

## 2026-12-28 · lineage entry and outstanding checks

Local runs in `Code/testing/isocosm/w8-lineage-2026-12-28`. Before the
entry change, with the rules of `6b15a6fd`:

- **W8.** The generated census (`census.log`) examined the played
  line's actual living members, stands and food search on starter seeds
  1–24. Every line had at least one placed resident. On 6, 7, 22 and
  23 the first member lacked a stand. Only 3 met the old first-member
  food check; 3, 15, 18 and 22 had a qualifying meal near *some*
  member. Seed 1 had 91 residents at 59 homes, 84 placed at 52 homes
  and zero qualifying meals in range. This measures a snapshot, not
  starvation or survival.
- **W5, W6 and W7.** On 1, 3, 42 and 1403, eight attempts to move
  the first member, at entry and just before its turn, produced no
  crossing (`roads`, `timed`, `more`). On 1, the first member's
  wait was 250 ticks against a 60-tick request. Given only staying and
  the road to 60, its movement draw picked staying. For a positive
  crossing we inspected alternatives (`select.log`), chose member 199 at
  site 62 and actually requested the road to 2. This is a selected
  positive control, not a rate. A learning rule choosing to stay is
  distinct from another need taking the decision.
- **W6.** In `wake.log`, before D22, on arrival at +162, all seven
  previously mapped residents were present and none placed. At +163
  both the simulation and the physical view had 113, 114, 228, 230 and
  232 near their bands. Members 229 and 231 had bodies but the
  placement retry reported "no supported unoccupied habitat stand
  within placement budget". These were internal readings, not knowledge
  automatically given to the played life. The short run reopened and
  replayed to `f797c36f0ebb2a75`.
- **W9.** Instrumented release, concurrent builds, before D14, bypassing
  just the food preflight for the same first actors. The ordinary stop
  settings found no need across 1,440 ticks. The background runtime,
  excluding drawing, already missed the one-second reading. Each passed
  reopen and replay. Each logged 2,880 scheduler and spatial preparation
  calls before reopening. Times are inclusive, not additive.

  | Seed | Member | Day, seconds | Spatial preparation | Scheduler | Hash |
  | --- | --- | ---: | ---: | ---: | --- |
  | 1 | 110 | 76.081 | 19.24 | 3.69 | `6ae0433252a8c1f3` |
  | 42 | 132 | 174.489 | 42.47 | 4.78 | `6d3f784abbb154f4` |
  | 1403 | 174 | 274.036 | 68.98 | 10.64 | `3fef809c5340405b` |

  `days.log` is a diagnostic, not a rendered day or a measured year.
- **W10.** Instrumented release portable campaign test, two seats,
  Ars, seed 3, four regions, pause then resume (`vote.log`). One
  test passed. Profile deltas exclude setup and earlier commands.
  The 43,830-tick month took 444.768 s on the host, 221.290 s on
  guest apply and 241.326 s on replay. The scheduler ran 87,660,
  43,830 and 43,830 times respectively (443.45, 220.69 and 240.68 s).
  Nested ripening ran 17,862,140 times on the host and 8,931,070 on
  each guest pass. State agreed at `6708375571714315862`. Concurrent
  load affects durations. Count ratios establish duplicated host
  work independently of wall time.
- **W5 baseline.** `cross.log`: starting in member 199 of site 62 with
  a single Take, travel requested at +160, landed at 2 at +162. With
  the seven automatic stops disabled for this diagnostic, 14,400 ticks
  took 999.547 s. Save, reopen and replay agreed at `4fa76b3a9a8c2862`.
  This used the old entry and template, not the new roster.
- **W9 control.** On 1 with a three-tick cap, `trace3.log` has six
  scheduler calls, six independent preparations and six product
  `clock.total` rows. Attaching the foreground before advancing instead
  of in the round gave three calls (`attached.log`). Both reopened and
  replayed to `926b87bee8e8eec`. That isolates a redundant first pass,
  not a factor of two to apply to every later day.

### Checks on the revised path

- **W8 and W9.** `page3.log`, four focused native library tests passed.
  Seed 1's unplaced watch initially failed after switching homes:
  refreshing existing physical bodies had not added the newly taken
  resident (`page2.log`). The new transition binds the generated
  positions again, refuses a missing subject, and reopens the new
  deployment too. The other cases cover a two-resident selection with
  one focus, stale rejection, reprojecting, starters 1, 3 and 6 and a
  meal outside the site. `rcheck.log`: eight passage tests passed,
  including the first camera change, a real fork of the native session,
  the same-cut queue, cancellation, same-world replay, interruption by
  a deployed member or explicit pin, and an unrelated lineage control.
- **Native entry.** Mandrake, seed 1 (`entry.scenario`, `entry.png`,
  `capture1.log`): project, Play, inspect 59 sites for 91 residents,
  select site 0, add 110 and read the proposed focus and Begin expedition.
  152 frames, one capture. The first capture read "1 residents".
  After correction the same path asserted "1 resident · 1 available
  to deploy" (`capture2.log`, `picker.png`, 154 frames). A separate
  desktop run selected site 2, added 113 and 114, then moved the camera
  focus from 113 to 114 without changing the pair (`multi.log`,
  `party.png`, 197 frames). Launch and save checks use the shared
  entry code, not a click into a second desktop process.
- **W7 on a second physical machine.** Q-PC, Darwin x86_64, Node
  v26.12.0, WASI preview 1, `qpc.log`. The same Cosmograph WASI test
  module used on O-PC ran in memory with no preopened directories.
  `an_ordered_record_teaches_turns_without_inventing_a_rival` passed
  (one selected test). It fits 512 turns, checks the fixed record and
  rule digests including `adb11260629f8beaa21bd97408f8d7766b13043bde02701d87bb058fd0576d02`,
  and rejects a changed record. The movement code and test are unchanged
  from the earlier Windows and same-host WebAssembly check. This is not
  a native macOS build or human play.

- **W8 census and fringe.** `matrix2.log`, release `placed_play`. All
  24 seeds deployed one placed member at its actual home. The four
  substitutions for a first member without a stand were 6: 101 at 6,
  7: 17 at 5, 22: 233 at 58, 23: 104 at 7. Only 3 and 22 detected a
  food target at entry. On 3 a separate explicit fringe request began
  at a neighbouring home pending a decision, not at the destination.
- **W9 day.** Same release test binary, after the attention fix and
  before D23–D24. Each reached 1,440 ticks with ordinary stops on,
  then reopened and replayed to the same hash. Times include simulation
  and publication, exclude drawing, and were taken under concurrent
  load. These are single-publication controls, not measurements of
  the new one-second stretches.

  | Seed | Member | Seconds | Hash |
  | --- | ---: | ---: | --- |
  | 1 | 110 | 47.459 | `c3d6d2850b3daaad` |
  | 42 | 132 | 108.816 | `35ad2e443a2280b` |
  | 1403 | 174 | 119.444 | `87a7076f4691e39b` |

  The one-second **day** reading failed before drawing. Stop that
  measurement here under the plan's rule. A played year and the cost of
  the full presentation loop remain unmeasured.
- **W9 publication.** `rfinal.log`: nine passage and worker tests
  passed. The setting defaults to 1,000 ms. A zero budget forces a
  deterministic publication every simulated minute, including on a
  fast machine. Save and reopen at +1 of a five-tick pass. Interrupt
  there and the nudge is logged at +1. Without interruption the pass
  ends at +5 and agrees with five separate steps and with replay.
- **W5–W7.** `cg3.log`: 38 Cosmograph tests passed, one ignored;
  the minimap bands check passed too. Six seeds, 68 road choices per
  clock with migration favoured. With only roads due, all three
  distributions agreed by site. With food due as well, 12 stayed on
  each of the two background clocks and zero by the minute. The
  conservation and personal-history controls check matter, birth tick
  and a member's recorded movement history on each clock. A first
  attempt to put that history into the founding was correctly refused
  (`cgagain.log`); set it after founding, before the comparison. These
  controls do not measure long-run survival or disturbance response.
- **W5 and W6 crossing.** `roads2.log`, release `placed_play`. Both
  checks deploy seed 1's member 199 at site 62. One real request for 2
  at entry was still awaiting a decision after 160 ticks. Acted on
  at +161, resident at 2 at +162. Of seven previously mapped residents,
  five had stands and two did not at +162. Physical and simulation
  placement agreed for each ID. The test passes the prior seven IDs
  as known to the count query, not as a sighting for 199. The separate
  undisclosed control reports zero. The 164-tick check reopened and
  replayed to `d05a1462816278`. Ten days (14,400 ticks) took 1,023.491 s
  before reopen and replay, both matching `7c2f7304a237c755`; the
  reopened deployment was still 199. This isolates crossing and waking:
  ordinary need stops disabled, at most a day per pass, one publication
  per pass. It is not a timing of ordinary play with D23–D24.
- **Final runtime checks.** `checkfinal.log`: checked the runtime and
  native application including tests. All 41 ordinary runtime library
  tests passed, with two explicit profiling tests excluded.
  `placedfinal.log`: the seven ordinary release placement tests
  passed on the same pre-stretch binary as the separate four explicit
  runs above, including the daily-form check on 0–47. The all-feature,
  all-target root workspace check and whole-tree hooks passed
  (`rootcheck.log`, `gates.log`).

## 2026-12-28 · W10 downtime after Final shape W5

The before/after host and replica counts, times and replay comparison are
in the [W5 receipt](2026-12-28_final_shape_plan_receipts.md).
