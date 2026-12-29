# Final shape: run evidence

## 2026-12-28 · W5 saved paths and vote baseline

The Refuge opening converted through v6 to v8 at tick 1,580,760 with
three commands, matter 15,650 and witness *99b0147441700974*. Re-importing
the v6 conversion produced the same v8 native data as the shipped opening.
A two-tick continuation replayed at *c6a5b0bd07ffad28*. Its two-link
bookmark was 497 bytes plus the shared objects; the standalone trace was
891,097 bytes. Split, revisit, remove, replace, reorder and append all ran
through the CLI. The earlier and continued exports matched byte for byte
with their respective originals. The CLI refused an unmarked replacement
and an attempt to overwrite the source bookmark.

The W5 timing cuts are separate. *FamilyHost::accept* uses the typed batch
path. The VTT time vote at fde4bbac passed a mutable session to *product_sections*,
so journal admission verified its suffix by replay. That was advance work,
not part of loading the checkpoint.

**Measured 2026-12-28.** The existing living campaign vote test
(*crates/isocosm-native/tests/portable.rs*, seed 3, four regions, two seats)
advanced 43,830 biological ticks. The host, replica and restored world
agreed at state hash *6708375571714315862*, also the pre-migration result.
The file test starts a new ledger from that state, drops the writer,
opens a fresh host and compares the full saved world, including sections.
It does not flush the OS file cache or reload an outstanding month-long suffix.

| Build | Host advance | Replica apply | Decode and restore native world | Save .cosm | Save plus reopen .cosm |
|---|---:|---:|---:|---:|---:|
| Debug | 1,809.57 s | 705.30 s | 484.02 ms | 1,165.69 ms | 2,334.12 ms |
| Release | 215.59 s | 101.90 s | 27.35 ms | 41.88 ms | 89.06 ms |

The 2,310,694-byte checkpoint meets the one-second target on this host
in release. This measures restore at a save point, not the cost of
advancing the world or the memory used by a long campaign's archive.
Repeat with *cargo test --release -p isocosm-native --features endpoint
--test portable -- a_living_world_follows_seats_not_camera_motion_and_obeys_the_time_vote --nocapture*.

## 2026-12-28 · W5 time vote

Windows, release. Same seed 3 opening, two seats in different regions of
four, GM pause and resume, then one living month. Test moved to
[portable/month.rs](../../../crates/isocosm-native/tests/portable/month.rs).
The release command above still selects it. A separate run with
*COSMOGRAPH_PROFILE_ACTIVE=sum* reports the stage counters; use an isolated
test because those counters are process-wide.

| Uninstrumented release | fde4bbac | Single-pass host and checkpoint |
|---|---:|---:|
| Host vote through the endpoint | 215.588 s | 76.858 s |
| Full replica, ordinary replay | 101.896 s | 79.091 s (independent audit) |
| Create, encode, decode and apply checkpoint locally | not used | 150.707 ms |
| World decode and restore | 27.35 ms | 84.09 ms |
| .cosm save and reopen at the cut | 89.06 ms | 200.03 ms |

After tightening the separate inflated-size and frame checks, a second
uninstrumented release run on the final code measured **72.704 s** for
the host, **138.275 ms** for the checkpoint round trip locally, **59.293 s**
for audit and **150.221 ms** for .cosm save and reopen. The byte counts
and state hash were unchanged. These are individual runs on a shared
machine, not a performance guarantee.

The host timing excludes checkpoint delivery. The checkpoint path includes
capture, compression, wire encoding and decoding and predecessor checks,
excluding signing and network latency. The audit starts on the same path
before the vote. The signed lane is tested separately. Same original state
hash *6708375571714315862*, identical full saves including section bytes and
an unchanged 2,310,694-byte file. The accepted record with its compressed
attachment was 243,691 bytes. The sync budget is tighter than the 64 MiB
batch limit: Murm's default is a 1 MiB frame. Allow two CBOR bytes for
each byte of the raw operation body and reserve 1 KiB for the fixed header
and synchronization envelope. Account for both live and catch-up delivery.

| Host aggregate profile | Before calls | After calls | Before total | After total |
|---|---:|---:|---:|---:|
| schedule.total | 87,660 | 43,830 | 408.160 s | 72.050 s |
| pass.ripen (attention and timers) | 17,862,140 | 1,202,028 | 146.373 s | 7.847 s |
| schedule.prepare | 87,660 | 43,830 | 80.387 s | 8.471 s |
| schedule.settle | 87,660 | 43,830 | 41.992 s | 1.935 s |

The first row includes the rest. These times are **not** shares in seconds
of the uninstrumented run. Profiling collects every span under a mutex and
the machine also ran concurrent builds. Compare call counts directly.
The old host replayed its own month. Even one old pass ran *pass.ripen*
8,931,070 times. With identical process call counts, 7,729,042 redundant
refreshes disappeared from a single pass. The new preparation subtotals
were 4.595 s for process clocks, 3.032 s for targets and 0.689 s for filings.
The audit's call counts match the new host on every label. The checkpoint
path executed zero scheduler turns. The original, audited and restored worlds
all advanced exactly 43,830 living ticks, preserving the two seated regions.

The root release tests *timeskip*, *endpoint*, *seats*, *family_endpoint*,
*living_campaign* and *ruleset_pf2e* passed (26), as did the full *portable*
binary (7). The failed-publication control leaves consent usable, rejects
a stale cut and retries once. Cosmograph passed *attention*, *witness*,
*schedule*, *scheduled_meals*, *border_arrivals_1057*, *epoch* and
*continuity* (60) and both *schedule::memo_tests*. The host library passed
77 tests; 7 explicitly ignored measurement or filesystem fixtures were
outside the ordinary suite. The root workspace all-feature all-target check
passed. The first two profile builds combined a new test with the earlier
library or manifest during compilation. A fresh build with matching inputs
produced the after profile. Local logs: *Code/testing/isocosm/w5-time-vote-2026-12-28*.

Cosmograph and host runs are local. The Isonetry run used
`cargo test -p isonetry --features family-net --lib -- family --test-threads=2`
(53 passed; the crash-test helper is spawned by its parent). Two local
Iroh endpoints carried a world containing an unchanged 1,200,000-byte
section. The one-tick record replayed. A day restored from the signed
checkpoint on the live connection. A guest subscribing only **after**
publication restored the 1,441-tick result from the signed log. Both
checked the full save and opaque sections. Duplicate publication stayed
idempotent. Separate controls covered an oversized frame, an undersized
batch, an inflated image exceeding its decode limit, null attachment,
wrong parent, changed prefix or section delta, damaged accounts and
recovery via the original accepted result. This is local transport
coverage, not a network timing of the seed 3 month.

## 2026-12-28 · Native integration checkout

Windows evidence: `Code/testing/isocosm/2026-12-28-final-shape/`.
The three-product source audit and 15 controls passed. The macOS packaging
check exercised configuration and the two supplied paths with a stand-in
packager. The M4 host lacks cargo-packager; this was not an app bundle run.

- `m4-222901`: stock m4-7, 261 frames, 22 successful draws, two target
  textures. `extended-223207`: fixed sun and 24 extra single steps, 47
  successful draws, still two target textures. Compare the far and close
  images for the terrain seam and obscured body.
- `table-223457` failed to focus a scrolled field and followed Ada Wren.
  `table-224034` added a seventh person but still followed Ada.
  `table-224326` passed at 2,881 frames, with the distinct newcomer and
  both position checks. The reruns used the scenario receipt without PNGs.
- `table-224139` refused a stale subject before campaign creation.
  `table-224618` passed at 1,461 frames with eight captures. The Lineage
  image is a playing phase, not a review. The later tab naming, duplicate
  Story removal, hover and singular tick wording are not in that capture.
  The host can exit zero when a script fails; check RESULT in the receipt.
- Host, rendering, lens and space libraries: 353 passed and 14 ignored.
  The projected-seat test reopens the same ledger and refuses both module
  Step requests without changing sequence or tick. This does not check
  guest mode transport, subsequent votes, walk animation or the month budget.
