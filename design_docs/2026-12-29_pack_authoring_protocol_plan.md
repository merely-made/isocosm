# Pack authoring protocol

**Status, 2027-01-01:** The 2026-12-29 local protocol now accepts
one-use handoffs. Draft publication, refusal and undo are tested in
the owner. The shared broker and launcher have separate host checks.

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

## Local draft handoff (2027-01-01)

Applies the home and disclosure rules in
`mere/design_docs/mere_docs/implementation_strategy/2026-10-28_reservoir_plan.md`
(D5–D14) and the application decisions in
`graphshell/design_docs/graphshell_docs/implementation_strategy/2027-01-01_personal_meres_plan.md`.
Owner controls retain permissions and sync.
Joint edits follow D8–D12 of
`graphshell/design_docs/graphshell_docs/implementation_strategy/2026-12-29_common_authoring_plan.md`.

**Done when:** Route a handed-off pack edit through the running pack author. Require
local confirmation of the proposed edits, recheck the open source and
revision, and return the owner's actual outcome. Verify refusal, stale
rejection and publication without saving or distributing a pack.

### Live draft requests

The existing `pack-author` JSON-lines session owns the offer; a handoff
does not open a file by path. `share` takes the current `base`, a public
`label` and a nonempty half-open `start` / `end` UTF-8 byte range. Only
that label is listed. `poll` returns a read request naming the caller and
tool, then a separate request showing the exact edits. Reply with
`{"op":"confirm","request":1,"allow":true}` using the number in that
prompt; `false` refuses and closes the offer. Keep polling for preflight
and the one requested application. The session returns its own change
receipt with `saved:false`. `stop_sharing`, editing, undoing or closing
the session revokes the offer. Existing `undo` and `save` commands still
require a current base. This local exchange does not publish a pack or
touch campaign recognition.

## Findings

- 2027-01-01. `crates/isocosm-system/src/pack_author/live.rs` rechecks
  the running session and its bounded UTF-8 window. The owner tests
  replace, copy and move, including a split scalar, an escaping target,
  overlapping changes and reuse after editing. A confirmed edit lands
  in ordinary history and undo restores the unsaved source. The CLI
  rejects a stale or invalid window before contacting the resident.

- 2026-12-29. `crates/isocosm-system/src/pack_author/mod.rs` already uses
  the shared proposal. Its `Session::publish` swaps the snapshot and
  publishes history after `Snapshot::build` succeeds.

## Progress

- 2026-12-29. Matched the common request to the pack author's owner boundary.
- 2026-12-29. Edits, undo and structured commands now submit through
  `PackOwner`. Structural preview still compares the intended manifest
  before submission. Reopening or replaying a request refuses without
  advancing the session. The CLI retains its receipt and diagnostics.
