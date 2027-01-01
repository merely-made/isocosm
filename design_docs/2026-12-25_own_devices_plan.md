# A campaign on all of a person's devices

**Status, 2027-01-01:** Personal shelves are selectable in the native app.
Local shelf isolation, recall, deferred file actions and the separate
community declaration have automated coverage.

**Status · 2026-12-25:** built (O1 to O5). Two devices were tested as two residents in one process; two computers have not been tried.

**For:** a person who runs or plays in a campaign of their own on one device and goes on with it on another. This is Isocosm's row of mere's domain adoption plan (`mere/design_docs/mere_docs/implementation_strategy/2026-11-05_domain_adoption_plan.md`): personal saves in the shared `worlds` domain.
Not here: friends at one table (`session-network`), files handed to somebody else ([A7](2026-12-24_tabletop_application_plan.md#a7-files)), and the saves of Mesocosm and Eponym, which take the domain under their own plans.

## Decisions

- **D1, personal saves join the shared `worlds` domain and start fresh (2026-12-23), new.** Asked whether each application after Woodshed should start fresh, leave its old files where they are, and take the names proposed, with `worlds` for Isocosm, Mark: "i'll accept the recommendations."

  Links: area Host and network · draws on 1436, 1438 · plans own-devices · summary A person's own campaigns are shared between their devices through the `worlds` domain; campaigns already on disk stay as they are until asked for.

## Constraints

- The `.cosm` file on each device stays the campaign's authority while it is played (1438). The domain carries copies of what the file already accepted. Nothing in `FamilyTable`, the sim or the session layer waits on it.
- Building, playing alone and files need no identity (1436). The domain is used only when Djinn is already running; Isocosm never opens an unlock window for it, and a campaign plays the same without it.
- A `.cosm` history is one chain: each accepted record names the digest of the one before. Two devices that both play from the same point make two branches, and the sim cannot merge them. The person chooses, and neither branch is lost.
- The domain is the person's alone. It holds what the host's file holds, a GM's hidden entries included, so it is never offered to a friend or a co-GM.
- No campaign is deleted by sharing, choosing or putting away.

## The model

**Reading, not ruled.**

A *point* is a place in the chain: a sequence and the chain digest there (`checkpoint.digest` at sequence 0, `parent_digest` of a later checkpoint, `digest` of a record). Records are kept under `<session>`, the campaign's session id in hex.

| Key | Holds | When both devices changed it |
| --- | --- | --- |
| `campaign/<session>` | name, whether it is put away, when that was last set | the later one |
| `start/<session>/<digest>` | the point, and a checkpoint body | equal points are equal play; either |
| `part/<session>/<digest>` | the point it follows, the point it reaches, the points between, and a body of accepted records | either |
| `aside/<session>/<digest>` | the end of a branch the person set aside, and when | the later one |
| `open/<session>/<device>` | the device's name, the point it opened at, and when | the later one |

Bodies are stored whole in the domain's media, up to 256 MB each, and named by reference and SHA-256. A checkpoint of a large campaign is tens of megabytes, far past what a record may hold.

**Branches.** The parts join points; a point nothing follows is an end. One end not set aside is the campaign. With two or more, the start screen shows each, with the device and time it was last played. *Go on with this one* sets the others aside. *Keep as its own campaign* founds a new campaign from that end: a new session, sequence 0, and no friends or invitations, because those belong to the campaign that went on. If two devices set aside each other's choice, every end is aside and all are offered again.

**Joining parts.** A long campaign would gather hundreds of parts. When more than 32 follow one another they are joined into one, which lists the points between so that a device holding only some of them still finds its place. A file that has compacted its own ledger gives a new `start`; parts before the earliest start still needed keep their points and drop their bodies.

**Validation.** The rules the domain runs check shapes and links: keys agree with contents, digests are digests, a part reaches further than the point it follows, and each belongs to a campaign that is listed. They cannot open a body. Djinn gives them the records a save changes and the campaign and start those name, so the number of campaigns has no size limit of its own. The device that receives one checks its hash, then replays it with `FamilyReplica`, which refuses a record whose digest, parent, native cut or state differs, before anything reaches a `.cosm` file.

## Phases

### O1. The records
A crate of the records, their merge and their rules, with the WASM guest Djinn runs, as Signalman and Hocket have.
- Done when: every row above is written, read, merged and refused by a test; a chain with a fork, a joined part and a dropped body each resolve to the right ends in any order of arrival.

### O2. Out of and into a `.cosm` file
`isonetry::family` gives what a file has accepted since a point, and takes a start and parts into a new file or onto the end of one that is behind. Both hold the file's lock.
- Done when: a file taken from another's start and parts opens and plays on with the same digests; a file ahead, behind, equal and forked are told apart; a cut-off write, an altered body, a gap and another campaign's record each leave the file as it was.

### O3. Sharing from the application
A background thread joins the domain when Djinn is running, sends new play within seconds and at closing, and brings in what other devices played. Opening a campaign first brings its file up to date. While a campaign is open its file is never changed from outside.
- Done when: a campaign made on one device is on the other's start screen, is opened there, played, and carries on at the first; playing without Djinn works as before and is sent later.

### O4. What the person sees
The start screen lists campaigns from other devices, says when one is open elsewhere, still arriving, or was played on in two places, and offers the choices above. A new campaign is made for all devices or for this one. A campaign already on disk has *Keep on all my devices*. Renaming and putting away travel.
- Done when: each state and choice is driven by a scenario under `testing/table` and read back from the screen in the player's words.

### O5. Size and proof
- Done when: two devices with real Djinn code pass O3 and O4, including a fork made while apart; a campaign of 64 MB and one of 4,096 records are timed for first send, one more action, and arrival, and the numbers are in this plan's [receipts](archive_docs/receipts/2026-12-25_own_devices_plan_receipts.md).

## Edges

- **A table handed to a friend.** The old host's file is frozen by a signed handoff. That record travels like any other, so the person's other devices freeze too.
- **Friends after a change of device.** The owner's identity is the same on each device, so the campaign can be hosted from either, but the address in a friend's card is the first device's. A friend needs a new invitation until the redirect in `session-network` H7d covers this.
- **Friends after a fork.** Guests follow the branch they played. If the person goes on with the other, a guest's copy is ahead of the host and is refused as it is today; they join again.
- **Two windows on one device.** The file's lock already refuses the second.

## Personal workspace (2027-01-01)

Applies the home and disclosure rules in
`mere/design_docs/mere_docs/implementation_strategy/2026-10-28_reservoir_plan.md`
(D5–D14) and the application decisions in
`graphshell/design_docs/graphshell_docs/implementation_strategy/2027-01-01_personal_meres_plan.md`.
Owner controls retain permissions and sync.

**Done when:** Select the personal shelf when opening or founding a campaign. Recall
the shelf and isolate its files, sharing choices and device records. Show
the shared graph from the campaign when its reference is known. Verify
shelf isolation and that community recognition still uses its own route.

## Findings

- 2027-01-01. `crates/isocosm-genet/src/devices/places.rs` opens the
  shelf and the device's sharing settings at the same address. An
  offline launch recalls both; a missing or damaged address cannot
  redirect an existing shelf. The original personal shelf keeps its
  location. On an empty installation, a named campaign and hosting wait
  for the selected shelf. Invitations use their existing authority.
  Choose **Meres** to browse the current campaign, or return to
  **Campaigns** to switch shelves. `campaign_communities.rs` uses
  the prior community declaration without the personal shelf wildcard.

- 2026-12-25. `isocosm-genet` keeps a campaign in one `.cosm` ledger: a checkpoint line, then one line for each accepted record, with older lines moved to `.cosm.history` at 4,096 records or a quarter of 64 MB (`crates/isonetry/src/family/ledger.rs`).
- 2026-12-25. The host-private store in `isonetry` that retirement plan F3 keeps is not called by the application, so it does not stand in the way.
- 2026-12-25. Djinn keeps one store of sent and fetched bodies for each computer, open in one process at a time. The two-device test therefore gives each resident its own data folder.
- 2026-12-25. A device paired while Djinn was closed was never given the key to shared data, so its copy stayed empty. The fault was Djinn's (`personal_sync.rs` in Graphshell) and is fixed there; the two-device test pairs with Djinn open on the first device.
- 2026-12-25. Opening a campaign replays its records on each device, so a long campaign costs more than a large one: one more turn of a 4,000-turn campaign took about a minute to reach the other device, and of a 59 MB campaign about half a minute. One save may hold 32 MB.

## Progress

- 2026-12-25. Plan written.
- 2026-12-25. O1 to O5 built: `campaign-records` with its guest, `isonetry::family::carry`, `campaign-sharing`, and the start screen. Sharing is off until the person turns it on. `testing/table/two-devices.scenario` plays the choices through on the screen.
- 2026-12-25. What this device has taken or offered is kept in the application folder and not beside the campaigns: those are now in the documents folder, which another program may copy between devices.
- 2026-12-25. When a hosted campaign is governed by a Gemot community, that community joins the person's list in the `communities` domain (Gemot, `2026-12-25_communities_domain_plan.md`), so their other devices know of it. The list is checked at most every five seconds while hosting. It is not yet tried in a running app.
