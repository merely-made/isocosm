# Collaborative Campaign Drafts and Gemot Cutoffs

## Mounting a scoped draft log

Pass `--authoring path/to/scope.toml` alongside `--host` or `--join` to open a
scoped working log over locally held signed Gemot membership stores (separate
from a play seat):

```toml
campaign = "<campaign ID, 64 hex digits>"
branch = "<branch ID, 64 hex digits>"
scope = "facts"
log = "drafts.redb"

[[group]]
scope = "facts"
id = "<Gemot group ID>"
store = "author-group.redb"
updates = "membership-update.json"
```

- `--draft-output drafts.json` exports admitted working records locally.
- `--draft-edit edit.json` submits a typed collaboration event through Personae
  custody (requiring an explicit grant for salt
  `isocosm/campaign-author/v1/<campaign ID>/<branch ID>`).
- Optional top-level `peer_tickets` supply carrier addresses without granting
  group access; replacing `updates` imports signed Gemot membership drop
  records through Gemot's validator and rechecks open readers.

## Reviewing, publishing, and retraction rules

Open **Drafts** in the native table window. A local host with Write or Manage
access on a `campaign` or `branch` scope can select facts and competing map,
dialogue, pack, or inventory drafts and click **Publish selected** (`facts`
channels stay private and omit publish controls). Published selections appear
in **Table time and party** without executing live actions or installing packs.

To recognize retractions from other authors, supply separate voting and
proposal stores in `scope.toml`:

```toml
[recognition]
moot_store = "voting-moot.redb"
proposal_log = "campaign-proposals.redb"
```

Adopt a campaign rule at ledger creation with `--confirm-author-rule rule.toml`:

```toml
mode = "founding" # or "binding" with proposal, revision, and [admission_policy]
moot = "<Gemot Moot ID, 64 hex digits>"
[campaign_policy]
type = "threshold"
required = 2
```

## Staging an author access cutoff

A Gemot manager can stage a cutoff by setting `recovery = "author-cuts"` (a
private existing directory) in `scope.toml`, listing every draft scope bound to
the affected group, and launching once with `--stage-author-cut cut.toml`:

```toml
member = "<stable Personae root, 64 hex digits>"
loss = "read" # or "pull" or "remove"
request = "gemot-author-cut.json"
```

Isocosm stages local lists and writes the unsigned `request` file while leaving
the existing grant active until Gemot approves and signs that exact membership
action. Hand only the request JSON (never the private recovery journal) to
Gemot, then import the signed drop back via `updates` so Isocosm verifies the
revision, signer, and digest and recovers retained work.
