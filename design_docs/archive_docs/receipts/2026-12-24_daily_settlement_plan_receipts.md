# Daily settlement checks

## 2026-12-24

Isocosm `56966f69` with this plan's change, built in a copy outside the
checkout with its own target directory. Outputs, and the sources of the
instruments named below, are in
`Code/testing/isocosm/daily-settlement-2026-12-24/`.

From `shared/cosmograph`:

- `cargo test --offline --lib population::dynamics` passed 44 tests.
  `cargo test --offline --test settled_days` passed four.
- The crate's whole suite on `0d03c48d`: every test program built by
  `cargo test --offline --no-run` and run on its own under a time limit
  of twenty minutes, ninety for the unit tests. None reached its limit.
  Of 967 unit tests 921 passed, 36 are ignored, seven failed and three
  were left out (below). In the 110 integration programs and the three
  binaries 664 tests passed, 41 are ignored, 13 failed in seven programs
  and three were left out. `cargo test --offline --doc` finished without
  error. A run on the build before the `day/fates.rs` change described
  below was recorded here as five unit failures; it had the same seven.
- All twenty failures fail the same on `56966f69` without this change,
  built from an export of that commit, with the same panics and the
  same left and right values in both trees: `exact_memo` (four tests),
  `foreground_1080` (four), `frame_tier` (one), `generated_spatial_889`
  (one), `sim` (`a_refused_advance_puts_back_everything_it_changed`),
  `site_store` (`the_sims_stored_volume_is_the_replayed_volume`),
  `upkeep_rate`
  (`every_living_body_pays_upkeep_and_every_producer_grows_at_its_period`,
  3,152 of 3,304 due producers growing in both), and the unit tests
  `cells::tests::a_world_that_declares_no_flow_or_burn_holds_no_cell_and_hashes_as_before`,
  `directing::interim::reproduction::pre958_seed9_genesis_digest_is_preserved`,
  `directing::learning_tests::cohorts::an_advance_refused_part_way_puts_what_was_learned_back`,
  `directing::tier_tests::spatial_boundaries_share_the_work_limit_and_rollback`,
  `ecology::categories_meal_tests::soft_tissue_is_eaten_as_before`,
  `spatial::handback_tests::an_accepted_handback_ends_the_journey_a_refused_one_keeps_it`
  and
  `spatial::handback_tests::under_the_rule_the_tick_asks_for_no_walk_of_a_body_in_view`.
- Six tests were left out because they do not finish: three of
  `dormancy_flat_tests` that found the world with the rule unset (two
  hours on this change, 24 minutes on `56966f69`, neither to an end) and
  three of `tests/mass_law.rs` on the same founding. `zz_dorm`, a scratch
  example, founds that world and advances it a tick at a time in a
  release build of each tree: the same groups, members and hash at
  every tenth tick to 120 (`52fa74fd0ed806c4`), 256 members grown to
  2,445, in 52 s on `56966f69` and 43 s on the change.
- `cargo clippy --offline --all-targets` finished without error. In the
  new files it warns of three functions over a hundred lines
  (`compile/traits.rs` `biology`, `day/fates.rs` `fates`, `day/growth.rs`
  `growth`), as it does of 71 others in the crate.
- From `cosmograph-host`, `cargo check --offline --all-targets --features
  fixtures,society` finished without error on `0d03c48d`.
- From `mesocosm`, `cargo check --offline --all-targets -p
  mesocosm-runtime -p mesocosm-phenotype`; from `eponym`, the same for
  `eponym-motion` and `eponym-play`; from `shared/cosmograph-overlay`,
  `cargo check --offline --all-targets`: each finished without error.

`examples/daily_days.rs`, built `--release`. Its arguments by position,
each optional: seed (1403), ticks in a day step (1440), days (30), days
between prints (5), group cap (48), real-time rates on (1), daily
settlement on (1), ticks per advance (60), individuals mode (0), refuge
(0), search (0), print what the day read (0), lives to follow (0). Each
world is `Founding::starter(seed)`, and the example asserts the world's
matter at every print.

- Sixteen days on seeds 1403, 42, 2026, 99 and 7. By the day,
  `<seed> 1440 16 1 48 1 1 60`: 489, 462, 324, 41 and 27 living, with 14,
  7, 20, 3 and 11 lines alive, in 688, 521, 720, 43 and 265 ms. By the
  minute, `<seed> 1440 16 1 48 1 0 60`: 529, 508, 362, 35 and 12 living,
  with 14, 7, 22, 3 and 7 lines; 529, 606, 48 and 92 s for seeds 42, 2026,
  99 and 7. Seed 1403 by the minute is a thirty-day run stopped at day
  seventeen. The minute runs were taken on an earlier build of this
  change, with the setting off.
- Sixteen days by day steps of 60, 240, 480, 720, 1,440 and 2,880 ticks
  on seeds 1403, 42 and 2026, `<seed> <ticks> <n> <n> 48 1 1 <ticks>`
  with n the steps in 23,040 ticks: the plan's figures (Findings, five
  worlds).
- Thirty days, seed 1403, advanced an hour at a time
  (`1403 1440 30 5 48 1 1 60`) and a day at a time
  (`1403 1440 30 5 48 1 1 1440`): hash `c066f4cc2561965b` both ways, 478
  living on day thirty, 2.4 s and 2.5 s.
- Three years, `<seed> 1440 1095 365 48 1 1 1440`, on seeds 1403, 7, 42,
  2026 and 99: 63, 5, 266, 4 and 1 living, with 7, 3, 3, 3 and 1 lines, in
  20.1, 2.0, 16.4, 12.5 and 0.6 s. No place was refused and no group
  went over the cap. These ran while the test suite held the machine.
- One life followed, `1403 1440 10 1 48 1 1 60 0 0 0 0 1`: 134 of 135
  places settled, ten days in 86.0 s, 508 living on day ten against 509
  unfollowed.

Instruments, run from `examples/` and not kept in the tree:

- `zz_ties 7 2` logged every departure of two days by the minute in
  seed 7 with the moves due on that tick and the road the scheduler's
  tie draw names: 53 departures, each on the member's own turn, 47 on
  the road the draw names.
- `zz_turnk 42 3 5 576 4` logged each growth turn of line 5 in seed 42
  over three days with the member's lit canopy and the canopy of its
  founding body laid to the same holding three units at a time: 1,903
  turns, the two equal on 1,457.
- `zz_canopy 42 6` summed lit canopy over each line at day six as its
  bodies stood and as laid by each rule: line 5 reads 115,456 as stood,
  68,800 laid in one go, 119,552 laid by threes.
- `zz_reach 7 3 0 4` by the minute and `zz_reach 7 3 1 4` by the day
  traced the stock of line 29 through member 202 and every body and
  place it reached.
- `zz_feeds 42 13 0` by the minute and `zz_feeds 42 16 1` by the day
  printed each line's living members and holdings by day: line 5 holds
  8,398 at day six by the minute and 7,380 by the day, read before the
  tie was drawn.
- `zz_roads`, a unit test beside the day step's own and not kept in the
  tree, ran two days by the minute and at every departure read the
  member's row, the moves due and what the member had learned and
  remembered the tick before. Seed 7, 106 s: 53 departures, the tie
  alone names 47, the tie among the moves of highest learned weight 53,
  learning sets a move aside in 12, and 7 leave in a mood that is not
  low, each bitten there within 60 ticks. Seed 42, 1,289 s: 284
  departures, 229, 284, 97 and 1. No departure in either is one a
  sensing body's reading of its neighbours would change.

A debug build stopped on seed 2026's third day with a subtraction
overflow in `day/fates.rs`: a partner's exchange (`day/growth.rs`) gives
out of the window's own gain, and can give more than the row opened the
window with. Both sums now add before they take. `examples/daily_days.rs`
built without `--release` then ran a year of each of the five seeds,
`<seed> 1440 365 73 48 1 1 1440`, with no overflow and the release
runs' counts at day 365: 383, 307, 42, 2 and 8 living. Ninety days of
forty more seeds, `<seed> 1440 90 90 48 1 1 1440`, ran the same way, and
so did thirty days of seeds 7 and 1403 by day steps of 50, 70, 432,
1,000, 1,300, 2,000, 2,880 and 10,080 ticks.

`zz_host`, a scratch example, ran three years by the day,
`<seed> 1095 365 <factor>`, with the hosted stocks' period multiplied
by one, two and four; the plan's table (Findings, the stocks' pace) is
its output.

The thinning under real-time rates:

- A year of seed 99 by the minute, `99 1440 365 30 48 1 0 60`: 20 min
  20 s, 4 living of 2 lines on day 360. A month of seed 7 by the minute,
  `7 1440 30 1 48 1 0 60`: no member living from day 22.
- Sixty days of seed 7 by day steps of 50, 60, 70, 90, 120, 240, 480,
  720, 1,300, 1,380, 1,440, 1,500 and 1,600 ticks, `7 <ticks> <n> <n> 48
  1 1 <ticks>` with n the steps in 86,400 ticks: 10, 0, 17, 10, 0, 0,
  10, 0, 0, 10, 12, 5 and 0 living.
- `zz_ledger`, a scratch example, sums every account of the world by
  holder: living bodies, dead bodies and the ground. `<seed> 1440 1095
  365` gave the plan's table (Findings, where the matter goes); `7 0 22
  2` is seed 7 by the minute; `7 1440 22 22 1` and `7 60 22 22 1` list
  each place's ground and the bodies standing there on day 22.
- Two return rules for hosted stocks behind an environment switch in a
  scratch copy of `population/dynamics/hosting.rs`; the patch is with
  the instruments. `daily_days <seed> 1440 1095 365 48 1 1 1440` under
  neither, each and both gave the plan's table (Findings, a trial
  return).
- Seed 99 at the rates as founded, by the minute, `99 5 360 30 48 0 0
  5`: lines 0, 1 and 2 hold 5, 26 and 26 members at the start, none, 1
  and 26 at tick 150, and line 1 stands alone from tick 600 with 80
  members at tick 1,800. `99 5 1 1 48 0 1 5 0 0 0 1` and `99 1440 1 1 48
  1 1 1440 0 0 0 1` print each body's periods under the two sets of
  rates.

From the repository root, in a clone at `56966f69` with the change
staged: `house line-ceiling` over the staged files, `house decisions
regen --stage`, `house decisions check`, and `house convergence` for the
root, `eponym`, `mesocosm` and `shared/wing-integration` manifests
passed. `house patches --check` against the sibling checkouts fails on
`56966f69`'s own manifests, whose patch rows lack `oxsdatatypes`; the
change touches no manifest.

`cargo clippy --offline --all-targets` from the root stopped in
`cambium-rootstock`: the cached checkout of Cambium calls
`register_font_face_bytes` with a borrowed face where the cached Genet
takes it by value. With the lock file of a checkout last built on
2026-12-14 it stops in `isometer-space`, which needs a newer seiche
than that file pins. `cargo clippy --offline --all-targets -p
isocosm-core -p isocosm-campaign -p isocosm-system -p isocosm-native -p
isonetry` finished with warnings and no error.

Not compiled, for that reason: `isocosm-views`, `isocosm-genet`,
`isocosm-graphshell`, `mesocosm-genet`, `mesocosm-views`, `eponym-sortie`
and `eponym-client`. The change adds four public fields
(`Founding::daily`, `Founding::real_time`, `Rules::daily`,
`State::settled`) and the module `population::dynamics`, and removes or
alters no public item. Those seven crates build a `Founding` twelve
times, each with a rest, and build no `Rules` or `State`. `prek run
--all-files` was not run whole; its steps are the checks above.

After `0d03c48d` the comments were taken out of the change's source
files, 302 lines with nothing else in the diff, and its 22 new files
were listed in `SOURCE-NOTICES.md`. On that tree, from
`shared/cosmograph`: `cargo test --offline --lib population::dynamics`
passed 44 tests and `--test settled_days` four; `cargo clippy --offline
--all-targets` finished without error, with the same three warnings in
the new files; sixteen days of seeds 1403 and 7 by the day end at 489
and 27 living with 14 and 11 lines, as before. `house line-ceiling`,
`house decisions regen --stage` and `house decisions check` passed on
it. The whole suite was not run again on it.

Merged with main at `b6e6c833`, which since `56966f69` changed nothing
under `shared` or `cosmograph-host` and no manifest, so the merged tree
holds both as above. A lexer that keeps strings whole found the 41
sources equal to their text at `0d03c48d` but for 302 comments. On the
merged tree `house line-ceiling`, `house decisions check` and the four
`house convergence` runs passed; from `shared/cosmograph`, `cargo check
--offline --no-default-features --all-targets` finished without error;
from the root, `cargo clippy --offline --all-targets -p isocosm-core -p
isocosm-campaign -p isocosm-system -p isocosm-native -p isonetry`
finished without error, `isocosm-native` and `isonetry` being two of the
four crates main had changed. The other two, `isocosm-views` and
`isocosm-genet`, do not build here (above); main's changes to them add
or remove no line naming `Founding`, `Rules` or `State`.

## Tiers, addresses and learned roads (S5)

On main at `1bfbbb92` with S5 in the working tree, from
`shared/cosmograph`, builds in `C:\t\cargo-targets\isocosm`.

One followed life, seed 1403, `daily_days` in release, seconds a world
day and the hash at the end:

| Build | Rings | Days | Seconds | Hash |
| --- | --- | --- | --- | --- |
| before | none | 2 | 6.6, 5.75 | `ef826f5b0d190340` |
| after | none | 2 | 1.5, 1.2 | `ef826f5b0d190340` |
| after | none | 3 | 4.03 in all | `91faf16f29ee4be1` |
| after | default | 3 | 4.04 in all | `7f6a3701fdb69bfd` |

The last two end at the same 749 living. With the default ring, seeds 7
and 42 take 5.2 and 6.0 s for three days.

Nobody followed, no rings: thirty days of seed 1403 give
`c066f4cc2561965b` in 0.64 s, and sixteen days of seeds 7 and 42 end at
27 living of 11 lines and 462 of 7, all as recorded above.

Merged with main at `c8de26ce` (`adbd81aa`, pushed as `96fb78a2`),
whose sources are the ones tested here. `cargo test --release`, every
unit test and 112 test programs: 1,625 passed and none failed, 36 unit
tests ignored. `cargo check --all-targets` finished without error in
`cosmograph-host` (features `fixtures,society`),
`shared/cosmograph-overlay`, the whole of `mesocosm` and `eponym`, the
root workspace with all features, and `shared/cosmograph` without
default features; `cargo clippy --all-targets` in `shared/cosmograph`
finished without error. The merge brings `ac493188`, which holds every
creature to its route's travel period, and the hashes above are the same
on it. On a busier machine the builds before and after that merge took
8.5 s each for the three days with the ring.

### What a hosted stock gives back, tried (S6)

`instruments/stock_death_trial.patch` over the S5 tree, `zz_days <seed>
1440 1095 365 48 1 1 1440 0 0 0 0 0 0` with `ZZ_STOCK` 23 (proposed), 21
(soil still eaten), 15 (whole units only) and 7 (at least one unit), and
`ZZ_DIE` 20 or 40. Total matter was asserted unchanged at each report.
Outputs in `Code/testing/isocosm/daily-settlement-2026-12-24/stock_death_trial`.
The trial code is not in the tree.

