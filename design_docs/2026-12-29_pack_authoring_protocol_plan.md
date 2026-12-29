# Pack authoring protocol

**Status: landed, 2026-12-29.**

## Decisions

Applies `eidetic:authoring D1` and `eidetic:authoring D2` in
`eidetic/design_docs/eidetic_docs/implementation_strategy/2026-12-29_authoring_plan.md`.
The local pack author owns its session. A caller's revision still cannot
authorize writes to a reopened session.

## Phases and done-conditions

- **Submission.** Bind each edit or undo proposal to the owner and open
  source instance. Reject stale submissions and malformed proposals before
  history changes. Preserve the CLI and existing receipt format.
- **Publication.** The owner still builds and indexes the draft, publishes
  its history, and only then returns an applied outcome. A draft may have
  diagnostics. Saving, activating and distributing a pack remain distinct.
  Exercise undo, stale versions, syntax errors and save conflicts.

## Findings

- 2026-12-29. `crates/isocosm-system/src/pack_author/mod.rs` already uses
  the shared proposal. Its `Session::publish` swaps the snapshot and
  publishes history after `Snapshot::build` succeeds.

## Progress

- 2026-12-29. Matched the common request to the pack author's owner boundary.
- 2026-12-29. Edits, undo and structured commands now submit through
  `PackOwner`. Structural preview still compares the intended manifest
  before submission. Reopening or replaying a request refuses without
  advancing the session. The CLI retains its receipt and diagnostics.
