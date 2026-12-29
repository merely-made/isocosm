# The family session layer

**Status · 2026-12-28:** [Final shape D17–D20](2026-12-28_final_shape_plan.md) governs full replicas of long advances. Projection grants and campaign ledger records are unchanged.

**Status · 2026-12-24:** inviting, joining, presence and actions kept while the host is away are used from the interface in the [tabletop application plan](2026-12-24_tabletop_application_plan.md), A6.

**Status · 2026-12-20:** H7e replaces repeated state histories as the persistent representation. H7d, AU1–AU2, membership, sealed delivery and satellite authority still apply.

**Status:** 2026-10-28: cut from `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-14_sim_host_plan.md` (H7),
`2026-08-08_stickleback_migration_plan.md`,
`2026-07-09_shared_authority_and_collaborative_building_plan.md` and
`2026-10-15_campaign_retirement_plan.md` (the H7 follow-on), which are archived
in their products' `archive_docs/2026-10-28/`. `isonetry` has begun its remake:
`family` and `family_network` modules exist, with a host-signed
record lane over `JoinedSpace` and in-process and loopback tests. 2026-11-01: the
working table's invite and join flow is built (case 1060; `1f1d38f4` and after),
and that initial headed run stopped at custody. The ordinary table now serves
seat projections and Graphshell revision notices. A host-selected replica has a
separate signed grant for the full checkpoint and accepted log. The desktop
declares its role's custody operations to Djinn. 2026-12-12: multi-writer
`campaign_sync.rs` now consumes `JoinedSpace` (K0); carrier and authority
verification, production setup and durability (H7d), the remaining old VTT
event authority, and the tier dispositions and demand gates remain open.

**For:** one session layer for every product: one host sequences each world and
replicas take the accepted log (H7); the multi-writer campaign carrier moving
onto Stickleback `JoinedSpace` (K0 to K2); the standing gate that no step mints
a second runtime; the deferred authority tiers and creative-mode designs, and
the open questions on them. Governing statements: doctrine Host 5 (the family
session) and Record 1 (consistency is chosen per domain).

Not here: how the VTT campaign reads the sim over this layer (`vtt-overlay V2`);
where the GM store and proposal lifecycle go on retirement
(`campaign-retirement R2b`); pack distribution over the carrier
(`content-packs`); every tick, frame and search-time bar (`sim-execution`).

## Decisions

- **D1, no rule against CRDTs (2026-10-28), refines Record 1:** Mark: "No CRDTs never made any sense. It was a stupid rule to begin with. And just a misunderstanding as well to begin with. So no, that rule is gone. Get rid of that rule." Which operation families want true CRDT types stays a design question (Questions); none is ruled out.

  Links: area Host and network · draws on record.1, host.5 · summary The no-CRDTs rule is withdrawn; whether an operation family needs a true CRDT is decided on its merits.

- Case 1283 refines Host 5. Mark: "Download only the content disclosed to
  that seat". The host holds the campaign's pinned edition books and rules.
  An ordinary seat fetches the resources its projection discloses. The
  checkpoint and accepted log remain under a separate replica grant.

- **D2, retraction checkpoint (2026-12-12), refines Record 2; promoted to case 1318.** Mark: "Issue a new checkpoint baseline and retain the original log under its retention policy".

  Links: area Record and history · draws on 1318, record.2 · summary Retraction issues a fresh active baseline and keeps the original log under retention.

- **D3, authority tier dispositions (2026-12-12), refines Host 5; promoted to case 1319.** Mark: "Keep explicit host transfer and existing private saves; retire duplicate peer validation, private transfer and commit-reveal prototypes".

  Links: area Host and network · draws on 1319, host.5, record.1 · summary Keep an explicit sequencer transfer and private saves; retire peer readjudication, private transfer and commit-reveal prototypes.

- **D4, secret audiences (2026-12-12), refines Host 5; promoted to case 1320.** Mark: "Bind the channel to its Gemot group. Freeze the readers and signed revision; exclude Pull and recheck on disclosure".

  Links: area Host and network · draws on 1320, host.5 · summary Use the secret channel's signed Gemot readers and frontier, independent of the voting roster.

- **D5, fact retraction authority (2026-12-12), refines Record 2; promoted to case 1321.** Mark: "Authors can retract their own facts; retracting another person’s requires a recognized proposal".

  Links: area Record and history · draws on 1321, 1318, record.1, record.2 · summary Retract one's own collaborative fact directly; use a recognized proposal to retract another's.

- **D6, uncertain publication (2026-12-12), refines Host 5; promoted to case 1322.** Mark: "Keep .family, confirm publication per platform, and freeze for reopen if the result is uncertain".

  Links: area Host and network · draws on 1322, host.5 · summary Confirm publication of the existing family ledger before acceptance and stop serving a cut with uncertain publication until reopen.

- **D7, draft map cells (2026-12-12), refines Record 1; promoted to case 1323.** Mark: "Merge separate cells. Keep both drafts of the same cell until someone resolves them against a revision".

  Links: area Record and history · draws on 1323, record.1 · summary Merge disjoint draft cells and resolve collisions against the reviewed revision.

- **D8, dialogue ordering (2026-12-12), refines Record 1; promoted to case 1324.** Mark: "Give options stable IDs and order keys. Keep conflicting orders for explicit resolution".

  Links: area Record and history · draws on 1324, record.1 · summary Keep stable option identities and explicit order keys with unresolved concurrent orders.

- **D9, named sequencer successor (2026-12-12), refines Host 5; promoted to case 1325.** Mark: "Allow a named successor, including a different person. Sign the handoff against the last accepted record and freeze the old host. Ownership, private saves and replica rights stay separate".

  Links: area Host and network · draws on 1325, host.5, record.1 · summary One signed handoff names the successor at the last accepted cut and freezes the old writer without granting ownership, private saves or replication.

- **D10, signed reconnect (2026-12-12), refines Host 5; promoted to case 1326.** Mark: "Send a signed redirect for automatic reconnect. Offline players use the same signed successor card from the folder".

  Links: area Host and network · draws on 1326, 1325, host.5 · summary Live and offline guests follow the same signed successor card, delivered over the old connection or by folder.

- **D11, willing successor (2026-12-13), refines Host 5; promoted to case 1327.** Mark: "The named replica opts in and its existing window becomes host after replaying the frozen record. Its address stays valid."

  Links: area Host and network · draws on 1327, 1325, host.5 · summary Reuse the willing replica's existing window and carrier once the terminal record has replayed.

- **D12, pack records (2026-12-13), refines Record 1; promoted to case 1328.** Mark: "Merge different records. Keep both edits to the same record until resolved, then issue a new exact version."

  Links: area Record and history · draws on 1328, record.1 · summary Preserve same-record alternatives and publish a new exact pack version after resolving them.

- **D13, inventory drafts (2026-12-13), refines Record 1; promoted to case 1329.** Mark: "Merge different items and independent fields. Show conflicting locations, slots and values for resolution."

  Links: area Record and history · draws on 1329, record.1 · summary Merge distinct item fields and retain conflicting values, locations and slots.

- **D14, unbounded counters (2026-12-13), refines Record 1; promoted to case 1330.** Mark: "Count each authorized increase or decrease once for unbounded counters."

  Links: area Record and history · draws on 1330, record.1 · summary Count exactly once by authorized operation, separate from bounded or physical stock.

- **D15, campaign recognition policy (2026-12-13), refines Record 1; promoted to case 1331.** Mark: "Confirm a rule at creation or binding. A pack or Moot can suggest it, but the campaign must accept it."

  Links: area Record and history · draws on 1331, record.1 · summary The campaign confirms its own rule; external defaults are suggestions.

- **D16, signed author groups (2026-12-13), refines Record 1; promoted to case 1332.** Mark: "Bind each campaign, branch or channel to a signed Gemot author group. Write and Manage can edit; Read and Pull cannot. Keep voting separate."

  Links: area Record and history · draws on 1332, 1331, record.1 · summary Apply a signed scoped Gemot writer check at local and remote admission, separately from voting.

- **D17, scoped draft readers (2026-12-13), refines Host 5; promoted to case 1333.** Mark: "Yes. Read, Write and Manage see their scope’s drafts. Pull cannot, and losing membership closes the live connection."

  Links: area Host and network · draws on 1333, 1332, host.5 · summary Disclose each draft log only to its scoped Read, Write and Manage, and close already-open unauthorized sessions.

- **D18, acknowledged drafts at revocation (2026-12-13), refines Record 1; promoted to case 1334.** Mark: "Keep acknowledged drafts. At revocation, sign the last accepted operation hashes for that author and scope; reject anything beyond them."

  Links: area Record and history · draws on 1334, 1332, record.1 · summary Preserve the exact signed frontier, without treating a historical write grant as permission for a new edit.

- **D19, membership commitment (2026-12-13), refines Host 5; promoted to case 1335.** Mark: "Yes. Add an optional purpose-tagged digest to signed removals and write-losing demotions. Isocosm verifies its exact draft list against it. Preserve existing group records."

  Links: area Host and network · draws on 1335, 1334, host.5 · summary One signed group membership change commits the applicable scope frontiers, with isolation between their draft lists.

- **D20, signing remains in Gemot (2026-12-13), refines Host 5; promoted to case 1336.** Mark: "Keep signing in Gemot. Isocosm stages the draft lists, hands Gemot the digest and checks the returned membership change. Keep Isocosm grants unchanged."

  Links: area Host and network · draws on 1336, 1335, 1334, host.5 · summary Isocosm checkpoints the pending lists locally, then waits for the exact approved Gemot membership action.

- **D21, explicit campaign publication (2026-12-13), refines Record 1; promoted to case 1337.** Mark: "The host explicitly publishes selected campaign facts and resolved choices after reviewing the revision. Keep private-channel material scoped. Retractions of published facts update the active baseline."

  Links: area Record and history · draws on 1337, 1283, 1318, 1321, 1323, 1332, 1333, record.1 · summary Only the native host publishes a reviewed selection; opening a working view or granting a play seat does not publish its material.

## Constraints

One live session has one initiative order across sites (1277). A satellite
session can keep its own order and play within the scope assigned by its parent
(1278). The parent holds the campaign timeline. A second party can have a
different cast and purpose in the same campaign. See satellite sessions below.

- **The no-second-runtime gate stands and governs** (shared-authority plan,
  re-scoped 2026-08-08; Stickleback plan stop rule). In one sentence: no step
  may create a second Isocosm actor, host composition or private-delivery path
  beside the existing host session and its tactical sequencer; tactical play
  keeps the existing sequencer, and a step that would do otherwise stops. The
  archived plan states it as "Do not add a second Isocosm actor or
  private-delivery path against the retiring host-composition seam." It is
  defined nowhere else, so this sentence is its definition here. Source:
  `archive_docs/2026-10-28/2026-07-09_shared_authority_and_collaborative_building_plan.md:4-14,326-330`;
  `archive_docs/2026-10-28/2026-08-08_stickleback_migration_plan.md:52-57`.
- **One host sequences each world; a replica never reruns a product adapter to
  decide an intent** (doctrine Host 5; rulings 959, 960, 962). Requests use the
  admitted stream and Graphshell requests; accepted records use Stickleback
  joined spaces; one host stays the sole accepting writer. Replicating the full
  world is a separate grant from seeing a projection or holding a seat. The
  stack supplies protected identity and admitted connections; games map a peer
  to participant and seat; products never manufacture keys, grants or trust
  roots (962).
- **Consistency is chosen per domain** (doctrine Record 1). Where order matters
  one sequencer accepts intents against a revision; where it does not, writers
  sign concurrent operations and a type-specific materializer keeps competing
  work. The sequencer is a role, a lease or a turn, separate from edit
  authority and from the network role. Mark (Record 1): "client/server,
  host/guest are networking and authority axes intersecting. and peers can sit
  anywhere on either axis ... there could be two players with GM authority".
- **A rejected intent advances no accepted sequence; pending client intent
  stays a proposal until its host record arrives.** Source:
  `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-14_sim_host_plan.md:289-315`.
- **Version negotiation refuses, never degrades**, and no peer derives a
  consequence (the H0 and H1 laws that `vtt-overlay` keeps for the VTT
  protocol).
- **Use the decoded signed operation at admission.** Mutating the decoded
  `header.extensions` view does not change the wire bytes or digest. The
  current `JoinedSpace` arrival path decodes operations before calling the
  domain callback; `CampaignSpace` checks the operation, campaign, branch
  and event against its own rules. Transport admission does not imply a
  member's eligibility to endorse a proposal.
- **Dependency discipline:** one current Murm/transport and p2mere source in
  the dependency graph, under the workspace's family resolution rules. The
  former `mere-p2panda-net` exact tag rule applied to the retired carrier.
- **Downtime needs consent**: ruling 246, downtime needs each player's yes,
  not a majority.

## Phases

### H7. The family session layer
`isonetry` is the family's session layer (923, 924). One peer hosts the core's
`World`. Invited players see their seat's projections and send intents to the
host. A separately authorized replica receives the accepted log. The family
stack authenticates peer identities and connections. Each game maps a peer to
its own participant and seat. The VTT uses this route today. The remaining
production admission and device setup work is tracked under H7d.
- Done when: (draft, "to be set by that assessment") "a world hosted on one peer accepts intents from a second over the stack's transport through each product's endpoint, both peers reach the same world revision and state hash, and the VTT's table runs on it with the old DM-authority core retired."
- Needs: rulings 959, 960 (recommended paths chosen 2026-10-17); K0 to K2 below; 921
  (the GM store and proposal lifecycle stay in `isonetry` until V2, outside the
  new family API); mere transport (murm, `mere-transport`)
- Rulings: 921, 923, 924, 959, 960
- From: `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-14_sim_host_plan.md:248-315`.

### Satellite sessions in one campaign

Cases 1278 and 1279 govern the parent, the prescribed scope, its reservations
and provisional exceptions, and the return. The
following is a proposed implementation. The existing host can own the
campaign and validate a returning proposal under Host 5 and Record 1.

- **When the satellite opens**, record the campaign and parent session,
  the accepted starting revision and world tick, the participating seats,
  and the sites, subsites, entities and actions in scope. Seat and module
  grants still apply. In that same agreement, record which facts, entities
  or quantities the satellite can count on. Reserve those dependencies by
  default. Both tables may name subjects or actions open to provisional
  play and later reconciliation. An exception applies only to what it names.
  Give durable places and entities explicit identities.
  Cosmograph already records attended sites, locations and frame bounds in
  `Region`. Moving a camera must never extend the right to act.
- **During play**, check an action against the recorded split agreement. If it
  would invalidate a reservation, hold that action for handoff while other
  play proceeds. Either table can use compatible facts in its own play.
  Mark an agreed provisional outcome with the scope revision so the players
  know at the time which result may change. Keep each action's intent, the facts
  and revisions it depended on, the entities or resources it changed, and
  the edition or module outcomes players received. A body, an item, a
  message or a withdrawal can connect disjoint sites. Two players seeing
  the same fact is compatible until an action depends on contradictory
  versions of it. Background calculations that neither party relied on
  can be discarded when rebuilding the campaign state.
- **On return**, validate ancestry, scope and grants at the relevant
  revisions. Start from the parent's accepted history. Replay the scoped
  events against it, replacing overlapping aggregate predictions where the
  played events supply compatible detail. Recompute downstream effects.
  A consequence crossing the boundary goes to the parent for admission.
  Compare resulting facts, costs and outcomes with those already played
  on both sides. Surface any changed lived outcome under case 274. Keep
  both source histories available while the table reviews the proposal.
  A retry must recognize the same satellite events, including an accepted
  transfer, and the campaign must charge each elapsed interval only once.

Cosmograph's `Session::merge` currently unions both native logs and replays
them at the same ending tick with matching genesis and movement semantics.
It reports changed command outcomes. It does not know about a satellite's
grant or which earlier facts a player saw and relied on. The VTT must also
reconcile `WorldSave.sections` containing initiative, sheets and module
data. A common return tick can carry several distinct revisions.

Done when two unrelated parties in different campaign sites can reopen
their sessions, return compatible actions to one history, and retry without
duplicating an effect. At one site, exercise independent subsites. Then use
different sites drawing from the same finite stock, move the same entity
across a boundary, and change a fact one party acted upon. The review must
identify the affected actions even where the sites never overlap. Reopen
the parent and verify its clock, balances, played outcomes and module state.
Run the shared-stock case twice. With the stock reserved, an outside debit
that would consume the promised quantity must wait, even while disconnected.
An unrelated action must still succeed. With both tables' prior agreement
to provisional debits, record the same debit as provisional and show any
changed outcome at reunion. Reopen both sessions and verify the same terms.
A provisional debit must still respect a separate reservation it would affect.

### H7a. Atomic replication boundary and serialized peer records
The first implementation gate: two in-process peers over serialized records
covering native plus section-only changes, unchanged bytes, refusal,
duplicate, gap and out-of-order delivery, checkpoint resume, and an unknown
section. Chosen design (959, 960): publish the accepted native log suffix and
atomic opaque section updates; the client applies authority without
re-deciding. Needed: explicit session and checkpoint identity, a monotonic
record sequence and parent digest, a native-log cut, a section digest and the
recorded revision at the checkpoint; section deletion is an explicit update;
reconnect installs one checkpoint and checks the contiguous suffix before
exposing the cut. Code and tests exist for much of this (see Findings); what
remains is checking each listed case against the done-condition.
- Done when: "Both peers must match accepted sequence, native hash, section digest and world revision."
- Needs: H7 assessment forks (959, 960); a live `World` revision resets when its save is resumed, so the checkpoint carries its own revision
- Rulings: 959, 960, 923
- From: `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-14_sim_host_plan.md:289-315`.

### H7b. Network gate
The actual consumed transport and endpoint, before each product and the VTT
table claim acceptance.
- Done when: both peers match accepted sequence, native hash, section digest and world revision (as H7a), over the real transport
- Needs: H7a
- Rulings: 923, 924
- From: `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-14_sim_host_plan.md:311-313`.

### H7c. The old VTT event authority retires
The shipping peer path uses `FamilyTable` over one `FamilyHost`. The retained
local fallback still uses old `GameSnapshot` event handlers for maps and
legacy campaigns, and the private GM and proposal data have their separate
retirement boundary. This phase is where "the old DM-authority core retired"
is made true. VTT-only parts move to `isocosm-native` (924).
- Done when: the last clause of H7's condition: the VTT's table runs on H7 "with the old DM-authority core retired."
- Needs: H7b; `campaign-retirement R2b`; `vtt-overlay V2`
- Rulings: 921, 923, 924
- From: `archive_docs/2026-10-28/2026-10-15_campaign_retirement_plan.md`
  (the H7 follow-on; harvest src `:71-77,91-94`).

### H7d. Production admission, setup and durability
Mixed-seat acceptance (1267, 1268 and 1285): admit a conventional GM and eligible
module players to one sequenced campaign. Outside actions and encounter
actions share the accepted clock. Rejoining restores the seat's disclosed
view at that time. Check that opening lineage review with an ordinary
character seat cannot acquire an ungranted operation (1283).

Two native Genet windows on one Mac can play the same Pathfinder table through
independent Djinn identities. The owner binds a contact to an existing player
seat. Graphshell serves its projections and announces revisions. Murm's
`JoinedSpace` carries the single-host World log for an explicitly invited
replica. K0 covers multi-writer campaigns. Packaged grants, a session on two
physical devices from separately signed installations and recovery after
power loss remain open here. Separate native development runs have exercised
the physical PF2e and Ars paths below.
- First VTT release check (2026-11-23). Two people use separately installed
  copies on two physical machines. The host opens a saved world and invites
  the player. The player joins the granted seat and takes a legal encounter
  action that injures an identified creature. Both close and reopen. The
  same player rejoins the same seat with its permissions, and both see the
  same creature, location and recorded injury. Record the accepted action and
  the native state after rejoin.
- Edition content (case 1283). One physical device hosts the pinned
  supplement. Another device lacking the supplement joins an ordinary seat
  and reads its disclosed resources, including after reconnect. An attempt
  to fetch an undisclosed resource is refused. A separately granted replica
  restores the accepted checkpoint and log. Qualify both paths with the
  [content packs plan, CP6](2026-10-28_content_packs_plan.md#cp6-ars-books-in-a-living-campaign).
- Keep the `.family` format. Confirm file publication before advancing the
  ledger or acknowledging the change. If replacement may have happened but
  confirmation fails, the host stops serving that cut until the existing
  ledger is reopened and verified (1322). Process termination and true power
  loss are distinct recovery checks.
- The archived plan also tracks K0 and H7c. The single-host, two-seat
  encounter already runs while those migrations remain open.
- Rulings: 1283, 1322
- From: `archive_docs/2026-10-28/2026-08-08_stickleback_migration_plan.md:3-12`.

### H7e. Save the change once

**Retire** edition logs inside every published state, ID allocation from
retained vector length, complete ledger rewrites on every append, and replay
from genesis as the price of a normal load. Raising the 4,096-entry limit
or the 64 MiB file budget moves the failure. Changing the encoding alone
retains quadratic growth. Preserve genesis replay as the independent
verification path and preserve real prior saves.

**Authority and identity.** The current authority orders requests. Distinguish
a retry key scoped to its author and branch from the accepted action identity.
The latter survives compaction, presentation, and save/reload. Persist the
next sequence and the original draw keys. A repeated request retrieves the
original disposition, including rejection where retry semantics require it;
a conflicting payload under that key is refused. A fork cites its parent
root and cut; it cannot allocate a sibling's future ID. Keep published,
private working and satellite records distinct. A satellite's provisional
actions are not independent commitments on the parent.

The [local history library](2026-12-28_final_shape_plan.md#saved-paths)
(cases 1535–1540) is distinct from the accepted ledger. A replacement
starts another history, never a rewrite of a signed turn or a satellite
proposal. A .cosm v1 checkpoint carries its own native save. Verify the
original envelope before migrating v6 or v7; write v8 at the next
checkpoint. Retain the accepted sequence and parent digest for the suffix.

**Data boundaries, proposed.**

| Owner | Write | Rebuild or derive |
|---|---|---|
| `isocosm-native` ruleset | Edition state changes, exact choices, rolls, outstanding effects and dispositions under the accepted ID | Paged history, summaries and narration; preserve edition and pack revisions |
| Cosmograph history | Versioned founding and generator reference, spatial deviation roots, stocks, identities, action counters, in-flight transfers, deadlines, open causes, beliefs and obligations | Derived indices, scene, active solver caches. Put any consequential solver state in the admitted record first |
| Isonetry Family | Branch head, previous accepted revision, immutable ordered segment, changed section references, checkpoint root and retained ranges | Verified suffix, rejoin material and filtered projections. A hash witness alone is not a resumable image |
| Host and seat | Authorized checkpoint and cursor for this audience, accepted requests, pending rights changes | Reissue after policy change. A hidden action need not expose a sequence gap, private entity ID or material count |

Use a versioned projection of the last accepted state with structural sharing,
not a full materialization of all possible cells. The checkpoint identifies
the exact ordered prefix it represents. Store history once per authority;
rights-filtered copies are different disclosures. Counters and IDs stay
integer-exact, including on the web. A browser reader must reject an unsafe
number instead of silently identifying two actions as one.

**Write and recover.** Stage and check changed pages and the new segment,
make them durable, then publish a single head transition against the previous
revision. A crash before publication leaves the old head readable. After
publication the suffix is complete. Retry after a lost acknowledgement
returns the same action. Bound work by changes, the maintained index and
configured segment/checkpoint budgets. Account for checkpoint construction,
temporary space and old readers. Rotate before admission would strand the
next write. If retained data genuinely cannot fit, refuse before any debit,
report which budget and retained roots block progress, and leave the last
published save recoverable. Never silently erase a campaign to fit.

Reachability includes active and retained branch heads, rejoin obligations,
in-flight satellite agreements, permitted archival histories, legend and
the retention requirements of AU1. Revoke future access and replace active
reader baselines after retraction. A prior disclosure cannot be undone.
After a reader falls behind the retained suffix, send a fresh permitted
checkpoint, not the private authority image. Distinguish ordinary collection
of simulation detail from erasure of the accepted record.

**Existing saves.** Read a retained ledger at its declared version. Recover
history only from verified prefixes, preserve discontinuities as branches or
explicit conflicts, preserve historical roll keys, and validate each new
root against the old replay. Write a new file, reopen it and compare before
offering it as the active save. Keep the old file untouched. Retire the old
writer and runtime projection once real fixture readers work. Do not keep two
parallel authorities.

**Done when** a continuing edition campaign crosses both former limits with
rotation, a measured bound on normal replay, and linear retained bytes for
fixed-size actions with fixed-size state changes. Count cumulative bytes
written as well as retained bytes at doubled lengths. Include growing
inventories separately. Interrupt each publish boundary, corrupt or omit a
segment, retry across restart, fork and rejoin during rotation, retract,
revoke, and return a satellite across a checkpoint. Compare permitted views
for GM, invited seat and newly admitted seat; full replay and resume must
agree on labelled state, exact rolls, IDs and outstanding work. Detect a
changed past roll even if the present HP total happens to match.

### K0. `JoinedSpace` adoption
`campaign_sync.rs` consumes `JoinedSpace`; direct `LogSync` and `SyncedSpace`
assembly is deleted. K0 removes the direct assembly, not endpoint binding:
`JoinedSpace::join` takes the host and peer source from the already-mounted
Murm overlay. The loaded-machine flake in the host bridge test belongs to the
bridge receipt, not to this. `CampaignSpace::to_operation` is already shaped
like gemot's `to_operation_seed`, so the rebase is a lift; the one
Isocosm-only shape is the three-field `CampaignExt` with its `parents` DAG.
Isocosm keeps its domain grammar, authorization, materializer and tactical
sequencer; Stickleback owns membership, log transport and sync. A K0 receipt
should show the decoded-only admission path explicitly (Constraints).
- Done when: "the existing multi-writer campaign receipts re-green on the new path and the deleted assembly has no survivors (grep receipt)."
- Needs: the no-second-runtime gate; the dependency discipline above
- Rulings: the gate; W1 2026-09-18 "keep"
- From: `archive_docs/2026-10-28/2026-08-08_stickleback_migration_plan.md:35-38,61-92`.

### K1. Authority receipts on the new carrier
Authorization, materializer and conflict handling proven unchanged over
Stickleback transport.
- Done when: "a two-writer concurrent-edit receipt and a refused-unauthorized-operation receipt both pass on `JoinedSpace`."
- Needs: K0
- Rulings: -
- From: `archive_docs/2026-10-28/2026-08-08_stickleback_migration_plan.md:40-44`.

### K2. Superseded-tier sweep
The old tiers' machinery (private stores, peer revalidation, secrets,
commit-reveal) is either deleted or explicitly retained with a named reason.
This is the same work as dispositioning Tiers 1 to 3 below.
- Done when: "the shared-authority plan's tier sections carry per-tier dispositions and the code matches them."
- Needs: K0, K1; the tier items below (T1 to T3)
- Rulings: -
- From: `archive_docs/2026-10-28/2026-08-08_stickleback_migration_plan.md:46-50`.

### AU1. Retraction before strangers co-author
`Retract(fact_id)` tombstones the fact and issues a new checkpoint baseline
without it. The original log remains under its retention policy (1318).
The author can retract their own fact. Another author must use a typed,
recognized proposal (1321). The promise is active-state removal from the
collaborative fact section, not retroactive deletion or a change to native replay.
- Done when: an admitted tombstone removes the fact from current views; an
  existing peer and a late joiner reach the same active checkpoint and hash;
  reopening and retry do not resurrect the fact; a refused retraction leaves
  the active state unchanged; and the original log is retained separately
  under its policy.
- Needs: the campaign authoring endpoint to publish from its working log
- Rulings: 1318, 1321, 1337
- From: `archive_docs/2026-10-28/2026-07-09_shared_authority_and_collaborative_building_plan.md:285-293`.

### AU2. Collaborative domains
Drafts and facts, maps, packs, dialogue, inventory and equipment, then world
simulation records. Each needs an operation grammar, validation, a
deterministic materializer, conflict-preserving UI, policy hooks, retraction
semantics and offline and convergence tests. Draft map cells and dialogue
positions share the signed campaign working log. Merge disjoint cells; when
drafts touch the same cell, keep the competing changes. Dialogue options have
stable IDs independent of order keys. Different order keys for one option,
or a tie between different options, require explicit resolution. A resolution
names the revision and exact reviewed candidates; its accepted state is kept
apart from native map editing, live dialogue effects and physical stock.
- Done when: concurrent disjoint map cells are visible together, alternatives
  for one cell and competing orders are retained, stale resolutions refuse
  without mutating the accepted state, and approved choices survive a
  checkpoint rejoin. Cases 1328 to 1330 require exact post-resolution pack
  versions, preserved inventory field conflicts, and idempotent authorized
  unbounded counter changes. The desktop authoring surfaces need their own
  acceptance and disclosure checks.
- Needs: K0 and the campaign authoring endpoint
- Rulings: 1323, 1324, 1328, 1329, 1330, 1331, 1337
- From: `archive_docs/2026-10-28/2026-07-09_shared_authority_and_collaborative_building_plan.md:295-302,331-333`.

## Deferred and parked
K2 dispositions follow case 1319. The retired designs remain in the archived
[shared-authority plan](archive_docs/2026-10-28/2026-07-09_shared_authority_and_collaborative_building_plan.md).

- **T1/T4. Retained: explicit host transfer.** The old holder signs a named
  successor at the last accepted record and freezes. The successor may be
  another Personae root; ownership, private saves and existing replica grants
  remain separate. The same signed successor card redirects connected players
  and goes in the handoff folder for offline players. Done when the old writer
  still refuses after reopening, the named successor continues the accepted
  sequence, connected guests reconnect automatically, and guests who were
  offline reconnect from the folder with matching state. Reject a wrong
  predecessor, wrong holder and ungranted seat. A refused mid-transfer action
  may be submitted against the fresh cut, never replayed automatically.
  The named replica opts in, replays the terminal record, and takes over the
  same bound carrier in its existing window (1327).
- **T2. Retired: duplicate peer admission.** A replica checks signed record
  ancestry and recorded outcomes; it does not readjudicate intentions or
  rotate authority as a consequence of initiative.
- **T3/T5. Retired: commit-reveal and regenerated-secret prototypes.** Keep
  existing private saves and normal, host-approved reveals. Any campaign
  governance decision uses its own policy rather than these prototypes.
- **CR1. Creative mode as a graph-tending game**: per-channel, per-player modes
  as permission-plus-rulebook presets; mode flips as logged events; attachment
  rule as floor; pack-authored shape constraints per kind; gaps as the prompt
  deck; rounds, focus, palette, veto; tombstones as the X-card floor; playing a
  faction as survival over the faction-turn channel. Survival, edit and
  creative are the three modes; none of the creative machinery exists in code.
  Waits on `vtt-overlay V2` (the sim holds the graph; attachment rules need the
  place and relationship graph), pack data and AU1. Edit mode is on by default
  at every table (156, 245). From: same file `:155-248`.
- **CR2. Prep-time co-authoring**: the preview table goes multiplayer (any peer
  proposes and locks fields; commit gate DM in Tier 1, quorum in Tier 3); a
  draft channel (`WorldFact` kind "draft") baked into pack data on acceptance;
  attribution as provenance. Waits on CR1 and worldbuilding generator
  governance. From: same file `:250-265`.
- **CR3. Session-time truths**: Microscope-style history rounds; Fate-style
  declarations (cost validated by the system plugin, acceptance by the table's
  commit gate); player-authored secrets entering the GM layer. Waits on CR1.
  From: same file `:267-283`.
- **Murm items deferred by the 2026-07-12 Murm peer-runtime plan**: secret
  publication and receipt, payload sealing, cabal-key rotation after removal and
  desktop actor wiring. `murm-replication` must own accepted-operation
  processing, service lifecycle, retention, checkpoints and native-drop import
  before Isocosm rebases as a later domain consumer. Same-Moot founding
  conflicts use that Moot's admission context; unrelated founding Moots stay
  restricted. Waits on `murm-replication` (mere) and K0. From: same file
  `:313-330`.

## Recognition rule

The campaign confirms its rule at creation or binding (1331). The evaluator
supports any eligible member, a fixed threshold, a fractional threshold and
unanimity. A pack or Moot may suggest a rule; the campaign must still accept
it. The signed governance binding retains the selected rule.

## Findings

- **2026-12-28 · Full-replica votes (1541–1544).** The host has a
  different cut by the time it drains a batch if another change followed
  the vote. Capture the result at commit. The optional *advance_checkpoint*
  belongs to the signed operation body, outside the accepted-record digest
  and file ledger. A bare record remains readable by the replay path. The
  pinned signature covers the whole body, including the result. Check the
  signed log link, then the accepted parent against the replica head and
  the image anchor against the **new** accepted digest. Check the revision,
  native prefix and suffix, tick, witness, sections after applying the
  changes, and v8 image before replacing the live world. An invalid image
  does not excuse missing, reordered or rejected operations. A guest with
  only a seat never joins this channel.

**2026-12-20 · Repeated edition prefixes.** On retained Pathfinder
campaign copies the log within each successive edition section was the
previous prefix plus new rows. Preserving the other fields and folding
only those rows reconstructed every compared section; deliberately losing
a prior row broke equality. This is a comparison of decoded section content
from [Family records](../crates/isonetry/src/family.rs), not a replacement
encoding or evidence of crash safety. Never assume every future operation
is append-only; represent replacements and forks explicitly.

- **2026-12-20.** `crates/isocosm-native/src/ruleset.rs` refuses at 4,096 log rows. `crates/isonetry/src/family.rs::section_diff` replaces changed bytes wholesale. `family/ledger.rs` caps the file by default and `family/durable.rs` publishes by replacement. A retained PF2e file had prefix histories rather than independent additions. `shared/cosmograph/src/history.rs` checkpoints include verification data; normal replay reconstructs from genesis.
- 2026-12-12: the same `.family` ledger format now confirms the staging and
  publication operations before reporting acceptance. `cosmograph-host/src/file_save.rs`
  uses same-directory write-through replacement on Windows, and confirms the
  parent on Unix; the Apple path also flushes the replacement file. The
  family journal refuses further work and the desktop stops serving the cut
  on uncertain publication. These mechanisms do not certify loss of device power.
- 2026-12-12: `campaign_secrets.rs` takes a verified Gemot group store, not a
  caller-provided reader set, and checks channel, group, stable reader root
  and signed frontier again before disclosure. A still-pending membership
  dependency blocks capture and disclosure even while the prior frontier is
  visible. A definitively rejected operation does not change the frontier.
  A private disclosure endpoint does not yet consume this metadata; no new
  delivery path was opened.
- 2026-12-12: `campaign_space/facts.rs` publishes a tombstoned collaborative
  baseline through `FamilyHost`. Only the active section changes; the
  original working log and native world replay stay intact. `drafts.rs`
  folds signed map and dialogue authoring changes and admits resolutions
  through the same host, without making them live world actions. The same
  draft cut holds exact pack-record alternatives and conflicting inventory
  fields and slots; a reviewed pack yields the new corpus's content address.
  Authorized unbounded counter deltas are counted once in a separate accepted
  section. The desktop has an opt-in scoped draft log and an authorized
  local export; conflict-resolution panels and pack installation remain open.
- 2026-12-12: K0 moved in `6e3022f2`. `campaign_sync.rs` uses
  `IrohOverlay::space_parts` and `JoinedSpace::join`; it no longer imports or
  assembles `LogSync` or `SyncedSpace`. `69abdc2c` moved invitations to the
  device carrier and current `InvitationParty` signature, superseding the
  stale-signature finding below. `FamilyTable::admitted_endpoint` is called
  by the live owner-thread host in `family_host_net.rs`; the earlier unused
  registration helper was not the production entry point.
- 2026-12-12: a stored seat invitation is mandatory even for a pre-existing
  participant binding. The desktop bounds accepted and queued peer streams
  together. The macOS package configuration includes a distinct replica-host
  grant template for record signing and attestation; an owner must explicitly
  add their chosen role grant. These changes do not establish signed-install
  or two-physical-device evidence. Mixed module seat acceptance also depends
  on `one-product` P2's adapters on the shared campaign host.
- 2026-12-13: Windows and Linux ran the core `isonetry` all-features suite.
  Windows passed 52 tests; Linux passed 53 including the pending-membership
  case. On both hosts the passing termination test spawns its ignored helper.
  The concurrent-author and outsider-refusal K1 receipt is on real loopback
  JoinedSpace, not two physical desktop peers in one session.
- 2026-12-13: the signed handoff is an accepted control record. A retained
  marker freezes reopened ledgers until verified successor activation. The
  admitted carrier can present the signed redirect as a resource and the
  handoff folder carries its signed ancestry. The opted-in native replica can
  adopt that cut using its already-bound carrier. A new full-world replication
  lane under the successor is a separate grant and remains open.
- 2026-12-13: a Windows development build ran the prepared PF2e encounter
  over two authenticated loopback transports. Participant 17 moved body 18
  to [28, 1, 28]. At sequence 87 its accepted Strike reduced body 19 from
  23 to 16 HP. Reopen and rejoin retained that injury and the exact seat.
  The pack-missing Ars child process independently joined an ordinary seat,
  fetched disclosed content, and received a refusal for undisclosed content.
  These were not separately signed installs on two devices.
- 2026-12-13: physical T-PC hosted and physical Y-PC joined the prepared
  PF2e encounter using separate Linux development processes. The player
  joined seat 17 and moved body 18 to [28, 1, 28]. Its roll of 18 dealt 7
  damage to body 19 at [26, 1, 26], reducing HP from 23 to 16 at sequence
  87. The host reopened the saved world and the same guest rejoined in a
  fresh process. The guest saw the same disclosed tokens and Strike, the
  host retained the same grant and damage, and rejoining did not append a
  second Strike or grant replica access. The reverse direction, Y-PC
  hosting T-PC, passed the same checks. Before installing the local pack,
  Y-PC correctly refused to start the PF2e host. These were automated
  two-device runs of development executables, not a signed install or
  attended release qualification (H7d).
- 2026-12-13: the native handoff test reused the signed successor's existing
  device carrier and replayed the exact terminal record before activating
  that writer. A connected guest followed the signed resource, an offline
  guest returned with only the successor card and original invitation, and
  an admitted seat action advanced only the successor's ledger.
- 2026-12-13: T-PC (Fedora) hosted the pinned `ars5-covenants` book for
  O-PC (Windows), whose guest installation contained only 21,762 bytes of
  base Ars content. The ordinary player rejoined, read *The Invisible
  Glass-worker*, was refused two GM addresses, two raw pack files and the
  replica checkpoint, and successfully cast the disclosed spell. A
  separately granted replica on the host restored matching world state
  at accepted sequence 85. The opposite direction timed out on both
  attempts. These were unsigned development binaries and synthetic
  identities, not two independently signed installations (H7d/CP6).
- 2026-12-13: scoped campaign authoring derives a distinct signed-document
  door and stored topic per bound scope. The local and remote writers check
  the stable Personae root against settled Gemot Write/Manage permissions
  before insertion. Read/Write/Manage may fetch drafts only in their scope;
  Pull is refused. Before importing a changed signed Gemot drop, the desktop
  closes the selected draft lane's streams and admits readers again against
  the verified result. Updates observed in that group store also rejudge live
  sessions. The import uses the existing store, without a new delivery
  service. This working log is
  not the voting electorate, a private delivery path, or a native World action.
- 2026-12-13: a committed Gemot removal or write-losing demotion carries
  one purpose-tagged digest of all configured affected authoring cutoffs.
  Each scope retains its own accepted operation ids and only opaque sibling
  digests. A late authorized reader can recover the acknowledged edits, but
  a backdated signature, changed list or substituted scope fails admission.
  The writer signature binds the exact draft lane and verified membership
  heads. A stale offline device can retain a draft, but it stops appearing
  in the working view if that draft is outside the signed cutoff. A later
  restoration of Write access admits new drafts, without reviving the
  unacknowledged drafts made under the old permission.
  Ordinary group records without the tagged digest are unchanged; they
  end an effective Write grant without inventing evidence of past
  acknowledgement. A later regrant cannot revive work from that old grant
  without proof of a retained list.
- 2026-12-13: desktop authoring can stage the manager's acknowledged lists
  and export a Gemot approval request containing the digest, manager, exact
  revision and proposed membership change. Local staged lists survive
  reopening. While pending, the existing writer grant stands and subsequent
  drafts are not acknowledged by that request. A request may be abandoned
  without treating the writer as revoked. Only Gemot signs the change:
  the existing signed membership import validates the returned action and
  recovers the same scoped acknowledgements on retry. The Isocosm app
  requests no Gemot membership key.
- 2026-12-13: a native Genet development test carried a signed fact from
  the configured host to a configured scoped reader, then imported an
  approved Gemot membership request through the normal signed drop path.
  Removing the reader closed the draft view without withdrawing the
  separate play seat or granting replica access. A durable redb reopen
  recovered the exact signed cutoff and reissued the same acknowledgement
  on retry; a backdated edit outside the cutoff still refused. These were
  synthetic identities on a development build, not signed install
  qualification. The complete core suite passed 60 tests on Windows with
  the published Gemot approval API and on Fedora with the tested supplier
  source. The recovery journal uses the platform-confirmed save path; on
  Windows the recovery tests also exercise its long journal filenames.
- 2026-12-13: the Fedora native app test held an unpublished campaign fact
  away from an admitted seat, refused a stale review, and disclosed the fact
  only after the host published the selection. The baseline survived ledger
  reopen; a signed withdrawal removed the fact for the rejoining seat and
  did not require the optional vote store. The app refused a guest or a
  reopened table's founding claim. A separate binding test refused an
  inexact policy and accepted the reviewed, recognized Moot suggestion.
  Core fixtures check existing and late replica baselines, and
  reject work backdated across a previous untagged loss of Write.
- 2026-12-13: the live, admitted `CampaignPublicationCut` carries the
  `world_revision`, `candidates` and `accepted` fields of the
  `CampaignDraftCut` that backs Drafts. The typed `pack_version` and
  `inventory_preview` folds use those same fields. The unscoped `draft_cut`
  entry exists only in tests. Deriving an exact new authored pack version
  does not build or install a pack; reviewing inventory does not change
  physical stock.
- 2026-12-10: `campaign-murm` no longer depends on Murm. `murm::CabalMembership`
  was its only import (`crates/isonetry/src/campaign_secrets.rs`), and nothing
  outside that module's tests calls `CampaignSecretMembership::capture` or
  `verify_current`, so no caller builds the audience from a running cabal. Both
  take the channel, members and revision directly; no field, feature or error
  is renamed. The root manifest's `murm` dependency and its retinue patch went
  with it. `cargo check --workspace --all-features --all-targets` stops in
  `family_network/invited.rs` before and after this change: graphshell-host's
  `InvitationTerms` has no `salt` field and `Invitation::hello` takes an
  `InvitationParty` (graphshell `8e7640e`), so `family-net`, and with it
  `isocosm-genet`, does not build against graphshell's `main`. Every other
  workspace member checks with every other feature and all targets.
- 2026-10-31, working table: the shipping desktop has had no two-peer path since
  566903f5 (2026-10-17): `--host`/`--join` still parse (`isocosm-genet/src/boot.rs:48`)
  but nothing spawns a transport, and `register_admitted_family_session` has no
  caller. Peer-to-participant bindings were written only by the H7 bench fixture.
- 2026-10-31, working table: seats are grants (case 1059) in the table's game
  bytes, `native::seats` (`GameBindings::seats`, absent on tables from before
  grants, where the trusted host's DM window stands as before). A GM window
  must hold the grant (`seats::require_held`, checked on every table input,
  ruleset action and projection). Body control is one rule,
  `native::seat_controls`: a player window acts for its played body, a GM
  window for a body no one else plays; a GM *edits* any living body's sheet
  (`ruleset::frame::edit`), which is not acting for it.
- 2026-10-28: `crates/isonetry/src/campaign_sync.rs` still imports
  `murm_replication::SyncedSpace` and `p2panda_net::LogSync` directly (lines 3,
  7); K0 is open. `JoinedSpace` appears only in `family_network.rs`
  (single-host family records).
- 2026-10-28: the H7a cases exist as tests: duplicate, gapped, reordered and
  checkpoint-resumed records are checked in `crates/isonetry/src/family/tests.rs`
  (`assert_converged` compares entries, tick, state hash and section digest);
  unknown format versions refuse in the same file; a loopback test over an
  admitted Graphshell stream and a host-signed lane
  (`family_network/tests.rs`) exists. What was not found: a run over the
  production transport on two machines, production admission, or the VTT table
  running on this layer.
- 2026-10-28: `PROTOCOL_VERSION` is 22 (`crates/isonetry/src/protocol.rs:26`);
  `isonetry`'s default feature is still `vtt`, which carries the old VTT API and
  `isocosm-campaign`.
- 2026-10-28: no `Retract`, host handoff or commit-reveal code was found by
  grep (checked against the code today).
- 2026-10-28: the shared-authority plan's sequencing items 1 and 2 are "landed
  locally 2026-07-11" but cite Moot, Murm and Personae pieces; the plan itself
  says Tier 1 still needs live transfer.
- 2026-10-28: the "no CRDTs" line is gone from the three CLAUDE.md files (D1).
- 2026-11-12: `shared/wing-integration/tests/family_network/mesocosm.rs:38` does not compile under `cargo check --locked --all-targets` in that lock root: `LoopSettings` (Isocosm's own `continuation` crate) is missing the fields `condition` and `rounds`, so the test predates a change to that struct. Seen during the engine split's P4 relock (`89c2e207`); a lock cannot change a path crate, so it predates the relock, but it was read, not baselined at the earlier commit. The libraries check clean.

## Progress

- **2026-12-20.** H7e. Direct debit preview and admission in
  [commands](../shared/cosmograph/src/projects/debit/commands.rs)
  now isolate simulation state rather than cloning the session log and
  checkpoint vector for each injury. This does not change the format
  or solve repeated prefixes in edition publications.
- 2026-11-22. On one Mac, two Genet processes connected through separate
  development residents with owner-configured grants. The owner started
  the encounter, the ordinary player clicked a board landing and struck a
  visible target, and the player saw the saved position after both windows
  reopened. The host ledger stayed at sequence 83 across rejoin, with the
  same action history and positions. The host used its active persona. A named host with the same
  grant was refused during delegation signing. See `README.md` for the
  player handoff and `crates/isocosm-genet/src/family_guest_tests/encounter.rs`
  for the repeatable transport and ledger check.
- 2026-11-22. All six `shared/wing-integration` family network tests passed
  with that workspace's locked dependencies. They cover a Mesocosm loop
  configuration, an Eponym time step, VTT seat and party actions, and signed
  record transfer. The Mesocosm fixture now supplies the `LoopSettings`
  fields called out in the November 12 entry.
- 2026-10-31, working table steps 1-2: GM grants per participant, any number
  or none, a GM on the player roster, claim/withdraw/consent/release with the
  yes of every seated GM or, with none, every bound player; the "distinct DM"
  rules in time and joint journeys are gone. Tests: `crates/isocosm-native/tests/seats.rs`.
- 2026-10-31, working table step 3: a peer at the player seat over two real
  `P2pandaTransport`s and an admitted stream joins the party with its own body,
  gives its yes to the GM's downtime and claims the GM seat; its projection
  shows no GM roster controls; the GM's yes seats it and the replica converges
  at each step (`shared/wing-integration/tests/family_network/vtt.rs`,
  `a_player_peer_joins_consents_and_is_seated_as_gm_over_the_transport`). The
  host still chooses the peer's participant; step 4 binds it from admission.
- 2026-11-01, working table step 4 (part): the wing pins mere 5431b896, where
  co-op's invitation was lifted into `graphshell_host::invitation` (mere
  stack-lift D4, isocosm case 1060). The table's owner invites a guest's
  contact: one accepted record joins a native participant and binds it to the
  guest's transport key, keeping the grant in the table's access section;
  admission rechecks that grant and seats the peer from its admitted key
  (`isocosm-genet/src/family_invite.rs`). The app's invite and join flow and
  the headed two-process capture are open: Djinn on this machine refuses
  "isocosm is not an application this device admits", and its vault is locked.
- 2026-11-01, working table step 4 (flow): the invite and join flow is built.
  `--host --handoff DIR` binds the transport on the custody identity's derived
  key, republishes the signed record lane, signs the bootstrap checkpoint and
  writes the family card (`table.card.json`: card, attested record key,
  checkpoint descriptor); each guest contact file in DIR is invited and its
  invitation written beside it. `--join DIR` writes the guest's contact, waits
  for its invitation and the card, dials, fetches the checkpoint in chunks,
  installs a replica on the signed lane and shows the projections the owner
  serves its seat. Generic pieces are `isonetry::family_network::invited`; the
  app's are `family_host_net.rs`, `family_guest.rs` and `peer_session.rs`. A
  two-transport test with dev identities joins, claims the GM seat and
  converges (`family_guest_tests.rs`). The headed host run here stops at
  custody: Djinn still refuses the app. Not checked here: a macOS build (no
  Apple target or SDK on this machine) and reachability between this machine
  and the iMac (the card's ticket carries direct addresses, no relay).
- 2026-10-28: cut from the sim host plan's H7, the Stickleback migration plan,
  the shared-authority plan and the campaign retirement plan's H7 follow-on.

- **2026-12-20.** H7e specifies the change of authority storage, restore and compatibility tests. No save format changed.

- **2026-12-28.** [Final shape W5](2026-12-28_final_shape_plan.md) carries
  long-advance checkpoints on the full replica's existing authenticated log.
  Compress the attachment before signing. Bound inflated data by the wire
  limit and the signed body by batch, wire and sync frame sizes. Omit the
  image if necessary; never omit the accepted record to make room for it.
  *FamilyReplica::apply* remains the replay and audit path.
