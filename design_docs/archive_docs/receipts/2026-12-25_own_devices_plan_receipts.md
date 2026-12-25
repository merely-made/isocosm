# A campaign on all of a person's devices: receipts

## 2026-12-25, O5 timings

Measured in O5 with real Djinn code on one eight-thread Linux desktop that other builds were using, in an optimized build. Each device's Djinn was restarted between steps, so arrival includes finding the other device again.

| | 4,000 turns | 44 MB of maps (59 MB in the file) |
| --- | --- | --- |
| First send | 0.4 s | 10.8 s |
| First arrival, after the send | 14.0 s | 13.0 s |
| One more turn played and sent | 13.4 s | 5.5 s |
| One more turn's arrival, after the send | 45.2 s | 28.6 s |

Opening a campaign replays its records, on each device, so 4,000 turns cost more than 59 MB. The large one was saved in four parts, since one save may hold 32 MB.

Run: `campaigns_are_timed` in `crates/campaign-sharing/src/tests/resident.rs`, with `--release`.

## 2026-12-25, joined with main at `c13cb180`

- `testing/table/two-devices.scenario` passes on T-PC with all six captures.
- `a_campaign_follows_a_person_between_two_devices` passes on Y-PC (Linux) in 435 s. On iMac-M4 (macOS) it fails: the laptop never receives the campaign. The two residents find each other over the local network there. The cause is not established.
