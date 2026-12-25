# The VTT over the sim

**Status · 2026-12-24:** the desktop application over this contract, from making a campaign to playing it, is the [tabletop application plan](2026-12-24_tabletop_application_plan.md) (case 1433).

**Status · 2026-12-20:** RS2 proposes a common outcome requirement across edition procedures without replacing their separate rules. D1 replaces sheet-dependent coverage. GM authority and declared hybrid policies remain.

**Status:** 2026-11-02: cut from `2026-10-28_vtt_overlay_plan.md`, which is archived whole in `archive_docs/2026-11-02/` (DOC_POLICY §8: its Findings and Progress had grown past its open work; the run evidence they held is appended to `archive_docs/receipts/2026-10-28_vtt_overlay_plan_receipts.md`). V0 (the profile ruled) and V1 (the contract's VTT side, `shared/cosmograph-overlay/src/vtt/`) are done. V2 is partly placed in code: native founding, journeys, items, disclosure and the session protocol exist, and since 2026-11-01 telling (case 1066), several bodies per participant (cases 1062, 1065) and the wait ladder (cases 1072, 1073, 1075). The sim-off `CampaignWorld` reading with `party_known`, the inline `TravelResolved` event and the sim-on lifted-site battlemap remain. V2 as a whole, V3 and V4 are open. RS has built Pathfinder 2e creation, GM review of the site roster (1272), shared six-second rounds (1267), Stride and ordinary combat, and Ars Magica's first slice (the `ars5` pack). F10 to F12 are built except F10c and F11c.

**For:** the VTT as a game over the Cosmograph sim: V2 (a campaign over a drawn world), V3 (the table over the sim, calibrated handoff), V4 (the played loop, W5's done-condition for the VTT), the VTT's rulesets and their edition procedures (RS, F10c and F11c), and how a ruleset reads the sim's environment at a battlemap. The VTT side of the overlay contract (ruling 154) lives in `shared/cosmograph-overlay`.
Not here: the sim itself, which is `sim` (S1, S3, S5 are the phases V2 lands under); retiring `isocosm-campaign` and moving its world into Cosmograph, which is `campaign-retirement` R3; drawing the board and the DOM board's fate, which is `board-on-isometer`; the overmap's drawing as a second camera, which is `orthographic-voxel-presentation` L10; the session carrier and host handoff, which is `session-network`; pack terms and distribution, which is `content-packs`; Eponym's recalibration of its sortie scene, which is `eponym-overlay`.

## Decisions

- **D1, an edition covers its world (2026-12-20), refines vtt.5; promoted to case 1395.** Mark: “2, but to be applying edition effects, you need to have loaded the world with that ruleset, no? so in that case, then the world is being understood in terms of that ruleset, so the "edition profile" is inherent to the played game world; how could a resident be unsheeted if you load them into a game with the rules? presumably you would apply those rules to the world and entities when you load it, no?”

  Links: area The VTT · draws on 1395 · summary Bind the edition at load for every eligible subject, independently of a materialized sheet.

- **D2, know each route separately (2026-12-20), refines record.3; promoted to case 1410.** Mark: "1; but multiple routes are possible between locations. There is no “one route”". Option 1: "Learn the route from a journey, map, report or observation. Keep the last account with its source and age, even when wrong."

  Links: area Record and history · draws on 1410 · summary Knowledge of the endpoints does not supply route knowledge. Each route has its own dated accounts.

- **D3, timed events in initiative (2026-12-20), refines vtt.8; promoted to case 1412.** Mark: "Initiative triggered events with places in the order are probably the way for timed events." "I think the round is already the time mapping necessary"

  Links: area The VTT · draws on 1412 · summary Give a timed combat event an initiative position in its round without assigning seconds to turns.

The old plan's eight decisions (its section 6) were all taken, the eighth by ruling 231 (2026-09-25) and the first to seventh by rulings 243 to 250 (2026-09-26); they stay in the archived copy (`archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:12-69`), their rulings are cases in the design record, and the Constraints below carry what still binds.

**2026-12-02.** Founding supplies persistent module rules to the campaign.
Choosing an eligible seat's foreground keeps those rules in force (1285).
The mixed-seat clock and consent checks belong to V2.6.

## Constraints

- The campaign owns no second simulation authority; a campaign with the sim off plays as today, its downtime the table's own (rulings 188, 247). Case 798: V2 opened without waiting for Mesocosm's M3.
- No peer derives a consequence, and version negotiation refuses, never degrades (the H0 and H1 laws that stand under ruling 801).
- The contract stays coarse: per-tick batches, never a call per token (ruling 244). The VTT module in `shared/cosmograph-overlay` depends on nothing sim-internal (D18, ruling 197).
- Done-conditions are draws, never fixtures (case 15).
- Every file stays under the 600-line ceiling as families move.
- Ruling 312: the environment is the sim's field on places; a ruleset only reads it at a battlemap.

## Phases

### V2. The campaign over a drawn world
The whole of V2, assembled from V2.1 to V2.6 below. It lands under `sim` S1, S3 and S5.
- Done when: "Done when a campaign founded from a seeded draw takes its places, routes, factions, characters, laws and history from the sim; an authored pack displaces generated content where the world meets its requirements and waits where it does not, until the GM forces it (rulings 89, 190); a declared downtime advances the sim with every player's yes (ruling 246) and the factions act from their members, the entropy-tape faction turn retired (ruling 247); the arcs the sim runs reach the DM as hooks (ruling 191); a party's overmap is what its characters know (ruling 84); and the campaign replays to the same hash. Lands under the sim plan's S1, S3 and S5." Headed acceptance is also open.
- Needs: `sim` S1, S3, S5; participant and party binding (a Character's owner metadata and old table discovery do not grant it, and the native campaign refuses the old travel and map-reading UI path until it exists); native polity and time consent; live transport (`session-network`).
- Rulings: 89, 190, 191, 246, 247, 84; case 798.
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:82-87` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:252-261,327-328`)

### V2.1 Native campaign reading
Found a native `Session` from the asserted history and read `CampaignWorld` from it; admit drawn places, routes, factions, characters, laws and history, with packs found natively.
- Done when: "Done when sim-off assertions replay with the sim on to one native state hash and the campaign owns no second simulation authority."
- Needs: `sim` S1, S3, S5; the assertion boundary (Q2, landed)
- Rulings: 795, 799, 801, 247
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:89-94` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:16-22`)

### V2.2 Travel, knowing and polities
Run travel and the overmap conditions (folded under 801) through the contract; replace `party_known` by native reach; require unanimous downtime consent; retire the faction turn and `legacy/campaign` once native polities act.
- Done when: not stated beyond V2; owed.
- Needs: V2.1; sim factions running; V2.4
- Rulings: 801, 246, 247, 84, 72, 205
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:96-101` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:23-26`)

### V2.3 Battlemap and replay

For a hunt (1280), exercise hunters and prey already active on the site.
Enter initiative under the ordinary call rules. The animal chooses from
its legal actions after weighing the existing nudge. Exercise a nudge it
declines, resume ecological time, and verify the same bodies, grants and
injuries on replay with each accepted action accounted for once.

Keep `MapTerrain` with the sim off. With it on, lift an isometer-space site (799), lower held map edits there, and prove one accepted assertion stream converges across connected peers. The lifted-site battlemap is drawn on the scene board; the scene lowering, selection and presentation gates for it are `board-on-isometer`'s. Open from the Q9 finding: native assertion admission can accept a held map edit naming a drawn `site:<id>` even when the sim-off `Asserted` fold cannot resolve it, so a native replay applies the caller's ordered entries through `Command::Assert` without that fold as a preliminary authority. Attachment (binding an existing site, or supplying native geometry for a new one) and native placement validation are open. Ruling 809: a Character's cell and optional participant owner persist in native table metadata beside the named site; native placement and control remain V2's work.

**The lifted board (2026-12-24).** `isocosm_native::native::standing` reads a
site's volume into table squares: the surface, what covers it, the floor, and
where a body can stand. `isonetry::lift` turns the settled sites and the sites
their routes reach into `CampaignMap`s and binds a token to each person.
`BoardBinding.lifted` marks such a board. Destinations and the check that a
token stands where its body does come from the site, and the map stores no
cells of its own. The GM's paint is the difference from the ground as laid; it
survives the site changing under it. After a native event the host lifts again
and commits the result as one `NativeTableResolved`, so peers copy the boards.
The same lift serves both authorities: the session host's snapshot, and the
ledger behind a reopened `.family` campaign. A square is 5 feet, or the
table's calibrated cells per square.

- Done when the hunt handoff above passes, and: a quick-start world opens on
  the board of the site it settles with a token for each founder; moving a
  token moves that body in the sim; a square nobody can stand on refuses the
  move; an edit to the site changes the board and keeps the GM's paint; the
  saved world reopens on the same board with everyone where they were left; and
  a joined peer holds the same boards. Other battlemap criteria beyond V2 remain open.
- Needs: V2.1; `board-on-isometer`
- Rulings: 799, 243, 244, 89, 769, 809
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:103-108` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:27-29,34-40,421-429`; `archive_docs/2026-10-28/2026-09-15_board_on_isometer_plan.md:5-12`)

### V2.4 Overmap travel resolves once
Keep the selected way distinct from the intended destination (1057, 1410).
Different ways can share bridges, borders and stretches. The walker uses
the actual passage; the planner can reason only from available accounts.
A remote closure cannot change a displayed estimate, remove a choice or
silently select an open alternative before evidence reaches the traveller.

For terrain fit the overmap uses the same passage check as an embodied
mover. A result for the same requirements and current passage can be reused
under case 1291. The host still resolves the journey and its other consequences.

`GameEvent::TravelResolved` is an inline-struct variant whose clock, encounter and exhaustion consequences peers apply as they always did. It needs its own protocol break and qualification beyond the current protocol version. (This was the protocol hardening plan's H2, folded into V2 by ruling 801; the H here is not `sim-host`'s.) Still open from H0: a peer that never sends `Hello` is not version-gated and can push `Rolled`. The late-join replay receipt from the adjudication residue is carried here.
- Done when: "Done when an overmap journey is one explicit `Resolved` naming every consequence; split-party clocks reconcile from the payload, never from peer derivation; a late joiner rebuilds the same state from the log alone; and a headed two-peer receipt exists."
- Needs: V2.2
- Rulings: 801
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:110-115` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:286-306`; `archive_docs/2026-10-28/2026-08-08_extracted_receipts.md:29-33`)

### V2.5 The overmap's readings
**Reading, not ruled.** Key the route separately from its endpoints and
travel time. Identify its ordered directed passages where known. Keep
partial accounts partial. A report records the source, observation date
where known, receipt date, described stretch, claimed conditions and cost.
The route's physical revision belongs to the world. New evidence may
correct a report; rebuilding the view cannot refresh it. Disclose only
what a member shared, preserving differing accounts (854, 858, 871).
An unmarked road can identify a passage only when unique. A save with
no observation does not entitle the loader to invent one. An old implicit
disclosure that cannot replay needs an explicit import diagnosis.

**Done when** a resident who knows two towns but neither road sees neither.
Learn a ford, disclose it, then learn a bridge with the same endpoints and
travel time. The party knows only the ford until the bridge is disclosed.
Keep both at equal cost, reverse storage order and select each. Block one
offscreen; the stored account remains unchanged through save and rejoin.
A report of a washed-out bridge changes only the knowledge it supports.
Physically recheck any shared stretch on approach (1407).

The overmap shows territory around each site the party knows, tinted by meaning the VTT owns (faction control where a claim exists, biome otherwise), over a generated backdrop, with cells that select their site and answer hover with its facts, and never a cell for a site the party does not know. The watchtower atlas (fixed region backdrop, clickable polygon areas) changes its source to the sim's place graph and reach field. The drawing itself is `orthographic-voxel-presentation` L10 (the overmap as a second camera held at R4, the canvas renderer retired, ruling 437).
- Done when: "Done when the sites and their discovery come from the sim through the contract, never from authored positions or `party_known`; the campaign shown is a draw under a seed nobody chose; and one capture shows the overmap from a past standpoint differing from the present on at least one site's version (the reach field's arrival entries: what was believed then, what the table knows now, what was retconned, which map version a character held)."
- Needs: V2.1, V2.2; `orthographic-voxel-presentation` L10
- Rulings: 801, 437, 84
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:117-122` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:307-326`)

### V2.6 Table time and downtime consent
**Timed events (1412).** An event due in combat resolves at its place
in that round's order. The last fighter can pass the gate only if it is
still open on that turn. Do not derive initiative from the fraction of the
round elapsed, or elapsed world time from a turn's index. Preserve explicit
edition rules for triggers, duration and reactions. An unrelated outside
activity retains its deadline on the common clock.

**Reading, not ruled.** Distinguish an actor's turn from an event entry.
Keep the latter's cause, due round, order key under the encounter rules
and disposition. A gate needs neither a character token nor actions. When
the event comes up, check whether the mechanism can still close, post the
consequence once and update passage fit for later actors. Retire or cancel
the same pending cause on the world clock. Preserve outstanding causes if
combat ends early. The save includes the order, cursor and resolved events.

**Done when** two fighters can pass before the gate closes and two cannot
afterward. Add a fifth actor from another site, wait on a held turn and
resume from saves on either side of the event. Require the same relative
order among the original entries, one closure and one round's time. Jam
the gate before its entry: the later fighter can still pass. Check the
unchanged deadline of an outside activity and that a hidden cause cannot
be read off the public order.

The VTT's own downtime logic in `crates/isocosm-views/src/downtime.rs`: every saved bound table player, disconnected included, holds downtime unless they release their own hold (851); a proposal binds its original tick and player roster, and a change needs a new proposal (852); a self-released hold covers current and future proposals until the player retakes it (855); the DM explicitly chooses which ready proposal advances (856). Pace (860) is native sim code outside the society layer and is not here. The sim's society plan does not test any of this; the tests belong here.
Case 1293 allows a proposal to name a maximum duration and optional stopping
conditions. Bind each condition to the seat whose knowledge or grants make
the event observable. At the first matching tick or required decision, record
the actual interval and settle only the elapsed time across modules. Reveal
the reason according to each seat's access. Continuing needs a new proposal
from that tick under the existing consent and standing-release rules.
`native/time.rs` currently advances the full declared duration, and
`native/time/transition.rs` checks that exact endpoint on replay. Both
paths need to recognize the earlier endpoint.

- Open acceptance (1267–1268): during an encounter an outside seat completes
  a timed act on the same elapsed clock. Opening a lineage review spends no
  world time. A held epoch advance leaves the world at its original cut.
  After consent, all seats see one accepted advance, including on reopen.
- Open acceptance (1277): admit a second site's roster to the live initiative order. Preserve turns already taken and charge a single round on the session clock. Outside seats remain able to act.
- Open acceptance (1270): run a printed activity in an edition-led campaign. Another seat acts before it finishes. Reopen during the activity and verify its outstanding choices, elapsed time and costs against the edition. An adaptation identifies the selected profile.
- Needs: V2.2 (unanimous consent, ruling 246)
- Rulings: 851, 852, 855, 856, 246; 860 for pace only
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:124-129` (itself from `mesocosm/design_docs/archive_docs/2026-10-28/2026-10-14_stock_title_plan.md:162-166`)

### V3. The table over the sim
An adjudicated action at a battlemap returns through the handoff and passes the sim's invariants. The bench (the design record's W4) runs the calibration check over seeded draws.
- Done when: "Done when an adjudicated action at a battlemap returns through the handoff and passes the sim's invariants (ruling 154); the bench check of ruling 114 runs over seeded draws for Pathfinder 2e's skeleton first (ruling 249), a fight with no player choices resolving in the same distribution as the sim's own (rulings 115, 116, 123, 221 to 223) within the world's tolerance (ruling 209), and a ruleset that fails it plays only in a debug or experimental mode that warns when the campaign opens and marks every receipt and save uncalibrated (rulings 189, 250); a campaign with the sim off plays as today, its downtime the table's own, and still writes its facts as notes so the sim can be switched on later over the same history (rulings 188, 248); and a death at the table is reversed by the rules as re-embodiment (rulings 61, 62)."
- Case 1014 (2026-10-30, Mark: "Ruleset leads"): a table campaign defaults to ruleset-led, so the bench clause above binds an edition only where a world it plays in is sim-led; ruleset-led play needs no calibration.
- Needs: V1 (done); V2's world; the bench (W4); the grain and condition questions below
- Rulings: 114, 154, 249, 250, 189, 188, 248, 61, 62, 209, 1014
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:131-137` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:262-273`)

### V4. The played loop
W5's done-condition for the VTT.
- Done when: "Done when, from a seed nobody chose, a campaign hosted by one DM and joined by one player over the session lane plays three sessions with downtime between them on Cosmograph: a battlemap fight resolved by the ruleset, a downtime every player agreed to, in which factions act and the DM takes up a hook, a travel that reveals what the characters know, a death reversed by rules, and facts the DM committed; players see what their characters know and the DM the truth; the receipts replay on both peers to the same hash; and the fungible agree in distribution within the world's stated tolerance (ruling 113)."
- Needs: V1 (done), V2, V3; `session-network` H7
- Rulings: 113
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:139-144` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:274-284`)

### RS. Rulesets as versioned editions

Case 1294 lets a character and an admitted lineage enter an ongoing campaign.
The chargen request carries established kin, including kin elsewhere, and any
explicit last-survivor constraint into the denizen creator (P6).

Cases 1287–1289 connect edition choices with world generation. Project an
existing resident's relations under the seat's disclosure. For a new
character, turn the edition draft's choices into criteria for subjects,
relations, circumstances and event conditions. The host previews and admits
the resulting world changes. The GM's private queue groups suggestions by
scene. Earlier simulation events resolve their own dependencies from the
world. A scene shows which premises still fit and which established facts
overtook its proposals, so the GM can revise the affected entries.
One-product P6 defines the generation and resolution rules.

Rulings 538 to 543 (2026-10-03): the VTT plays recognized editions faithfully as versioned rulesets, keeping the GM's decision points and recording their rulings, with a toolkit grown from what they repeat. A world chooses whether the sim or its ruleset leads, and 114's calibration holds only where the sim leads. An encounter across systems runs under a named hybrid profile. Ars Magica 5th Edition joins 5e and Pathfinder 2e (522). In a ruleset-led world an edition's own state persists beside the body with declared relations (542), and its procedures run unattended under declared decision policies (543). No phase or done-condition carried these.
- Built, by the old plan's Progress (`archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:279-290`): Pathfinder 2e creation from a saved, explained draft (cases 1020, 1021, 1026, 1029 to 1031), the founding panel's edition picker (case 1033), encounter mode, Stride over admitted characters (case 1042) and ordinary combat (cases 1047, 1050); Ars Magica's first slice as the `ars5` pack (cases 1063, 1068, 1069).
- Open, by the same lines: flanking is tested as geometry, not yet over a native party in the running game; "Take a class kit" is refused for want of an ORC record (case 1042); Ars troupe play (case 1065's several bodies), recovery rolls at sunrise and sunset, aging and the Wound-cell question below; the 5e SRD, specified meanwhile.
- Done when: not stated; owed.
- Needs: V3; the sim-led versus ruleset-led world switch; `content-packs` for which rulesets may ship (doctrine Licensing 1)
- 2026-12-02. Ars reads the campaign’s selected books. Drafts and sheets use the same record IDs as the host. Study uses stable library-copy IDs and the GM can link a copy to a physical item. The [content packs plan, CP6](2026-10-28_content_packs_plan.md#cp6-ars-books-in-a-living-campaign) tracks corpus coverage, world assets and hosting.
- 2026-12-02. Cases 1281 and 1282 make individual optional rules and amendment
  resolutions saved campaign choices. The native rule editor validates a
  pending edit against the selected pack set and the existing edition state
  before the host publishes it. Manual source options are adjudicated by the
  GM. Case 1284 keeps the 12 historical Ars books as selectable references
  until individually adapted. Ordinary seat disclosure is governed by case
  1283 in the [session plan](2026-10-28_session_network_plan.md#h7d-production-admission-setup-and-durability).
- Order (case 1013, 2026-10-30, Mark: "PF2e first"): Pathfinder 2e's Player Core Remaster is completed first for character creation and ordinary play; 5e SRD and Ars Magica are specified meanwhile. The default is ruleset-led (case 1014).
- Rulings: 538, 539, 540, 541, 522, 542, 543, 114, 1013, 1014, 1281, 1282, 1284
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:146-152` (itself from `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:42-50`)

### RS2. Account for the outcome

Retire three substitutes for a result: a line of narration, an eligibility
filter treated as a physical fact, and an activity on a character sheet
treated as a reservation of the resource. Keep versioned rules, the GM's
actual decisions and the separation of edition, native and display state.
Apply this to authored, automated, manual and unattended procedures wherever
their declared consequences cross records.

**Proposed boundary.** A procedure reads its admitted branch, revision, actor,
authority, applicable sources and enabled options, declared targets,
exposure and live reservations. It returns the applied rule, choices and
draws, affected identities, debits, dispositions, pending decisions and
observer-safe descriptions. A manual fact needs an authority and an explicit
result too. State changes refer to that canonical action. A message can omit
a fact; it cannot make a missing fact true. Use
[session H7e](2026-10-28_session_network_plan.md#h7e-save-the-change-once)
for durable identity, retry and publication. Do not introduce a second
independently advancing edition clock or a generic combat formula.

| Pressure on the model | Required replacement |
|---|---|
| Pathfinder 2e: thrown item | Distinguish consumed ammunition, recoverable object, breakage, relocation and unresolved landing under actual rules. Retain the thrower's item identity, ownership, surviving properties, quantity and destination or reason pending. Determine any landing from the real attack and occupied space. A sentence cannot grant recovery. |
| Ars Magica: seasons and copies | Index access by the actual copy or other scarce resource and overlapping interval, alongside the student. Let the procedure say whether simultaneous use is compatible. Account for loans, rights, interruption, replacement and loss; revalidate before granting learning. Keep jointly authorized study different from a second unauthorized use. |
| D&D 5e: area effects | Establish actual exposure from the appropriate placement and line of effect, then classify eligible edition targets, affected native matter and unresolved crossings. Preserve one damage roll where required, a distinct correctly keyed save per eligible sheet and the GM's creature/object and inorganic decisions. One subject cannot be debited through both routes. |

**Bind the world once (D1).** On founding and load, bind the chosen edition,
versioned options, catalogues and any explicit hybrid scope. Apply them to
the world and all eligible residents, including those outside the current
scene. The edition is part of what a resident *is in this campaign*.
It is not applied by opening a sheet, joining initiative or becoming a target.
Keep three questions distinct:

- **Coverage:** which rules govern this subject? Resolve from the campaign,
  creature or object classification and any declared crossing. Case 538's
  choice of which system leads does not decide whether a sheet was printed.
  A plain board without a sim or an unloaded edition acquires no invented
  subjects or effects.
- **Profile:** what would those rules say about the subject at this revision?
  Bind a reproducible derivation for the entire eligible population, including
  future arrivals, births and generated regions. Materialize locally on
  demand. Founding at the published date uses catalogue blocks; changed
  descendants derive from expressed capabilities (1276). Preserve rolls and
  GM choices. Never consume an extra draw because a sheet was viewed.
- **State:** what already happened to this resident? Save the edition's own
  HP, spent slots, conditions, modifications and other exceptions beside the
  native identity (542). Merge them with the correct baseline before use.
  A lost cache cannot heal anyone. A ruleset change requires the existing
  campaign conversion decision. Do not silently rebind an old save to a newer
  catalogue.

**Replace roster-driven discovery.** Query actual exposure, not the keys of
`map.sheets`. Use the same profile resolver for target previews within a
seat's knowledge, area effects, encounter rosters, automated acts, defence
and manual sheets. Stable native identity and order govern; a temporary
32-bit token is not a world identity. Keep GM confirmation of initiative
separate from exposure. Use aggregate representation only where the edition
permits it; distinguish each resident whose save or outcome matters.

Case 1395 refines the sheet exclusion in 1369. Shatter uses the ordinary
creature save unless the GM marks an inorganic exception. A missing cached
sheet is never immunity. A genuinely out-of-scope subject has no invented
save. A missing required rule is an explicit unresolved adjudication under
the authority's policy, not a silent skip, free native fallback or half-paid
cast. Keep hidden subjects out of unauthorized dice, prompts and narration.

**Done when** the catalogue of active procedures classifies every enduring
change and its next reader. Include all three editions and a declared mixed
encounter. Restore and rejoin as GM and player, pick up or fail to recover
the thrown object, contest one copy with two students and interrupt between
starts and settlement, repeat the same area with a target behind cover,
a private resident and a cold, opened, then evicted profile. Reverse the
old Shatter test: opening the sheet cannot change targets, saving throws,
draw order or damage. Change actual eligibility or composition as a positive
control. Include a new arrival and a native ID above the old token range.
Opening the world must not enumerate all potential residents. Replay an ambiguous ruling
and retry a lost acknowledgement. Check state, balances, permissions and
the next legal choice. Delete the location while retaining the narration,
or award credit despite missing access: the tests must reject both.

### F10c and F11c. Edition procedures still open
Case 1290 extends the edition's saved effect instances across module boundaries.
Bind a shared reference to the originating instance and expose it through
the observer's detection rules. Dispatch a requested change to the originating
resolver and publish its accepted lifecycle change to the affected consumers.

F10a, F10b, F11a, F11b and F12 are built, with their receipts in `archive_docs/receipts/2026-10-28_vtt_overlay_plan_receipts.md`. These stay open. F10c: native persistent-effect bindings and permanent devices; F11 supplies the VTT lifecycle for the three temporary weapon spells, and a timed note is not an enchantment. F11c: complete edition exceptions, desktop casting for the other eight procedures, scene body and lighting consumers, concentration integration with other damage sources, live multiplayer admission and cross-map migration. Named work: D&D confined-space fitting, equipment meshes, object targets and Strength advantage rolls; PF2e group casting; Ars stress and botch, full resistance and laboratory devices. F12's first adapter is free play: initiative, class progression and other damage sources are not wired; native physical item enchantment and articulated weapon reach stay open, and the live peer gate is the session lane's. Native magic and calibration for unattended worlds are separate gates (`functional-generation`).
- The cross-module binding is complete when an eligible consumer can discover and target the same saved instance after reopen, and consumers see the outcome of an allowed or refused operation under its originating rules.
- Needs: the existing native `rules::Effect` and `Process` grammar; `isocosm-system` for edition content and inspection; `functional-generation` F4 for F10c; `session-network` for the live peer gate.
- Rulings: `functional-generation` D1.
- From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:162-231`.
- Usage and exact supported profiles: [effect procedures](../crates/isocosm-system/data/effects/README.md).

## Deferred and parked

- **Follow-ons waiting on V2**: a reusable character library and Knot prose editing (W5); initializing parties other than the session party and their tactical doorway updates (W9); independent per-party map views and party-membership editing (W7). Parties and their knowledge then come from the sim. Waits on V2. From: `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:410-417`.
- **The environment interaction matrix** (fire on grease, water plus lightning, water plus cold): expressed as process definitions a world declares, with area spells as ruleset intents whose effects those processes carry; a pack forces a process where the world lacks it. No VTT work is scheduled; the processes are the sim's. Waits on `sim` (processes and field passes) and V3. Rulings 12, 32, 72, 98, 154, 189, 190, 243, 249, 250, 257. From: `archive_docs/2026-10-28/2026-07-08_environmental_surfaces_plan.md:24-61`.

## Questions for Mark

- **RS2 resolved by D1.** Coverage is inherent at load. Explicitly declared
  crossings and missing source material are not cache misses.

- **Overmap choices (still Mark's)**: faction tint against biome tint where both exist; whether a known cell's undiscovered edges clip hard or fade; whether baked map thumbnails are worth a backdrop. Bears on V2.5. From: `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:322-325`.
- **Readings awaiting a ruling or confirmation**: (a) `ActionResolved`'s fields (request id, rolls, sheet deltas, beats, defeated, displaced, conditions) are the handoff's outcome, with dice and beats left at the table; (b) stances and emotes stay the table's; (c) the 23-variant `GameEvent` split: map token moves are per-tick batches; turn order, `Rolled`, `SheetSet`, `Emoted`, `StanceSet`, `MapStored`, `MapActivated` and `Generation` stay the table's; `Fact`, `CharacterCreated`, `ItemModifierRevealed` and `World` are assertions; `PartyMoved`, `PartyPaceSet`, `TransitionResolved` and `TravelResolved` travel; `NodeRevealed` is knowledge; `InventorySet` and `ItemTransfer` are exchange; `TimeAdvanced` is downtime (confirmed variant by variant in V1); (d) a sim-off campaign's downtime is the table's own. Rulings 154, 244, 247, 188. From: `archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:156,167-190,371-373`.
- **Grain of the field read at a battlemap (open, for V3)**: the cell, or the tile's five-voxel face (ruling 244's per-tick batches). From: `archive_docs/2026-10-28/2026-07-08_environmental_surfaces_plan.md:62-66`.
- **Conditions the world has no process for**: whether a ruleset may declare one, and what an uncalibrated one shows (rulings 189, 250). From: `archive_docs/2026-10-28/2026-07-08_environmental_surfaces_plan.md:66-67`.
- **Wound cells scaled by body size**: a native Wound lands on one drawn part (the admitted body: 38 parts of 8 or 9 cells, 314 in all) and takes no more than it holds, so body-scaled counts sever a part at every Wound level; the provisional Ars 5/15/25/50 and Pathfinder 5 (cells over the living parts, at least one) stand. Case 1069. From: `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:282,285`.

## Findings

- **2026-12-24.** A quick-start world had no ground at all:
  `Pack::genesis` cleared the footprint, so no site could be lifted. A pack now
  declares its ground, its shapes and its founders' body
  (`shared/cosmograph/src/quickstart/ground.rs`).
- **2026-12-24.** Each native event loads its world several times, and a load
  replays every entry. `Replay::load` now keeps the last four worlds by the
  digest of their whole save (`crates/isocosm-native/src/native/loaded.rs`).
  A save that continues a held world replays only its new entries through
  `Session::load_after`, which checks the same checkpoints and final state as a
  full load. Anything else is loaded in full.
- **2026-12-24.** `hunks::islands` restarted its flood for every cell beside a
  cut, and a wide carve repeated the same ground each time. A flood that meets
  ground already found to be held now stops there, with the same islands.
- **2026-12-20.** `crates/isocosm-system/src/pf2e/play.rs` stores
  `Encounter.order` as token turns. In `crates/isocosm-native/src/ruleset/`,
  `pathfinder/play.rs` begins a turn by reading a character token. EndTurn
  calls `elapsed.rs::advance_round` at wrap. The elapsed clock need not
  subdivide turns to admit events. The order must distinguish them.

- **2026-12-20.** `crates/isocosm-native/src/native/reading/disclosure.rs`
  reads current routes between known sites. In `shared/cosmograph/src/`,
  `journey.rs::route` can select a side but takes the first match without
  one. `party.rs` projects routes to endpoints and travel time. An isolated
  check of that projection and the party set merged two equal-cost parallel
  crossings. Varying one cost retained both. Cost cannot supply identity.

- **2026-12-20, D1.** In `crates/isocosm-native/src`, `ruleset.rs` resolves
  the edition but initializes an empty sheet map and narrows IDs in `token`.
  `ruleset/actions.rs` creates sheets separately. The Shatter difference in
  `tests/ruleset_spells.rs` is therefore an intentional old rule to replace,
  not a property of the geometry or the spell.

- **2026-12-20.** `crates/isocosm-native/src/ruleset/pathfinder/play/strike.rs` spends the throw without recording the landing described by its text. `ruleset/ars.rs` tracks study by actor. `ruleset/spells/aim.rs` and `tests/ruleset_spells.rs` intentionally distinguish a resident before and after a sheet is attached. D1 replaces the sheet-based membership test; checking actual eligibility still matters.

Findings of landed work stay in the archived plan (`archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:245-276`) and their numbers in the receipts file; these bear on what is open.

- 2026-11-01, 1066: visit notes are not written by visits. A visit is recorded in three places (`journey::leave`, the staged pace act `stage/staged/pace.rs:32`, and custody following `custody/follow.rs:90,100`), two of them without the simulation's note writer, and the note budget is 100,000 per world; the visits themselves are already kept on each body. Telling reads residence and visits to copy a place note instead, so every told place is a note while no journey adds one.
- 2026-11-01, 1066: offered events by hop depth. On the mill-ford quick-start table (6 living bodies, 22 events, seeds 1 to 3, up to tick 300) every body knows every event, so nothing is offered at any depth. In the small generated worlds (3 sites, 48 bodies) co-located pairs differ by at most 5 events and depth 1 already offers all of them. In a larger world (8 sites, 240 bodies, seed 5, tick 50; 40 bodies paired regardless of site) the unknown set is median 23, p90 78, max 92, and depth 1 offers median 15, p90 45, max 62; depths 2 and 3 offer exactly what depth 1 does (seed 23 alike). No readability cap is needed on today's tables; a large world's reunions could offer dozens on one card.
- 2026-10-30, RS: languages offer only generic common names (Draconic, Dwarven, Elven, Fey, Gnomish, Goblin, Halfling, Orcish); Jotun, Sakvroth, Taldane and the uncommon list are held back pending a reserved-material check.
- 2026-10-30, RS: the 1016 filter is license ORC and `remaster: true` together, enforced by the record loader. Rage of Elements carries OGL with `remaster: true`; Beginner Box heritages pass the filter but sit outside Player Core and the 1021 slice. The foundryvtt/pf2e default branch is `v14-dev`; `tree/master` links are dead.
- 2026-10-30, RS: Player Core leaves some background Lores to the player to name (a city, a cult). The draft records the book's description for those; terrain Lores offer Player Core's nine terrain types. Raised by Belief needs a deity and is refused with that reason; languages beyond the ancestry's fixed ones are not chosen yet.
- 2026-10-30, F12: `isocosm-native::sheets` advertises controls through the current seat cut; a player can cast on their own wielded weapon but cannot grant slots, edit sheets or override reach. Weapon and explicit external damage call `active_effects::concentration_check`, retaining the actual faces. Native downtime settles expiry in the same accepted transaction. The first adapter is free play; initiative, class progression and other damage sources are not wired here.
- 2026-10-28, F10b: the existing allocation and growth fixtures now also execute through `Session` and restore the exact state, entries and witness. Sensory allocation changes the native area reading without creating matter. Recipe growth adds paid parts without creating matter. Neither demonstrates darkvision, temporary resizing, polymorph, or an edition-native spell procedure. Persistent enchantment, suppression and dispelling have no native binding; a note's text lifetime and the function evaluator's charge storage do not provide one.
- 2026-11-02: re-checked against the tree for V2.2 and V2.4: `GameEvent::TravelResolved` is still an inline-struct variant (`crates/isonetry/src/protocol.rs:416`), emitted at `crates/isocosm-genet/src/overmap.rs:133`, and `PROTOCOL_VERSION` is 25 (`protocol.rs:27`); `party_known` still lives in `crates/isocosm-native/src/founding/content.rs:18` and `crates/isocosm-campaign/src/content/world/{types,ops}.rs`; no `FactionVerb` remains. This replaces the 2026-10-28 lines of the old plan (`archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md:269-270`), which read protocol 22 at `protocol.rs:26`.

## Progress

- **2026-12-24.** V2.3, the lifted board: built, except the hunt handoff. Mill
  Ford has a river, a road with a ford, four houses, trees and six founders
  with bodies, and opens on that board. Moves are free outside initiative and
  refuse while Pathfinder initiative runs, where Stride owns them.
- **2026-12-20.** V2.5 and V2.6. For a traveller, finish the journey or observe a
  supplied route statement. Select **Choose this passage** on that record
  to direct the next leg, or **Clear this choice**. Distinct named roads
  and border crossings remain separate even at equal cost. Read the dates
  on accounts, not as proof the passage is open today. Tell a co-present
  traveller one route or disclose it to the party. Sharing a place alone
  does not share a road. Sharing the body's map includes its disclosed
  routes. Selection cannot create a road. The physical check runs at
  departure. Rescue and rechecking a shared stretch en route remain V2.4.

  In Pathfinder, use the GM event controls to schedule a named cause
  after a particular token in a round. For example,
  `{"cause":"east latch","round":1,"after":42,"effect":{"ClosePassage":{"site":1,"min":[1,1,1],"max":[1,2,1]}}}`
  closes a board passage, not a terrain edit. The GM may cancel a pending
  event, reopen a passage or admit reinforcements. An early exit returns
  pending deadlines to elapsed time. See
  [initiative](../crates/isocosm-native/src/ruleset/initiative.rs) and
  [event tests](../crates/isocosm-native/tests/ruleset_pf2e_stride/events.rs).

- 2026-12-20: D1 binds the edition at load and replaces the materialized-sheet criterion. Runtime pending.

- 2026-11-02: cut from `2026-10-28_vtt_overlay_plan.md`, archived whole as `archive_docs/2026-11-02/2026-10-28_vtt_overlay_plan.md`. Its landings to date, one line each, are in that file's Progress (lines 277-295); their run evidence is in `archive_docs/receipts/2026-10-28_vtt_overlay_plan_receipts.md`.

- **2026-12-20.** RS2 sets the three edition contracts and their negative controls. No procedure or pack changed.
