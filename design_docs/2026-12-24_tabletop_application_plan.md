# The tabletop as an application

**Status · 2026-12-28:** in progress. A1 has an opt-in living campaign,
seat-followed wildlife, voted time and a separate wildlife pause.

**Status · 2026-12-24:** in progress. A1 to A7 are built and joined in the desktop application; each names what stays open. A2 records how hand edits survive reshaping (1439). The generated editor operations remain open. A2 now covers shell inputs and extensions (1446 to 1448). The proposed graph follows connections between streets and shells (1449 to 1451).

**For:** Isocosm as a complete voxel tabletop that friends share (case 1433): making a campaign, building its world, making characters, playing, running the campaign together, playing over a network, and moving things in and out as files.
Not here: the simulation (`sim`, `cosmograph-simplification`), the campaign over a drawn world and edition procedures in depth (`vtt-overlay`), the session layer's own protocol (`session-network`), pack terms and distribution (`content-packs`), and the modules as games (`one-product`).

## Constraints

- One campaign authority: `FamilyTable` over a Cosmograph `World`, saved as one `.cosm` file (1438). Every screen is a projection of it (`SESSIONS` in `crates/isocosm-native/src/endpoint.rs`), and every change is an advertised action checked again when it runs.
- Ordinary play needs no simulation (1433, doctrine VTT 1). A made world starts empty of life; the modules read and enrich the same world when a table enables them.
- A player's screen, files, lists and log carry only what their character can see or has been told. The host decides; a guest's request is never trusted.
- Interface words are the player's. No identifiers, hashes or JSON on screen.
- The rules of an edition live in `isocosm-system` and `ruleset/`; the map and the story know nothing of them.

## Phases

### A1. Start, open and leave a campaign
The start screen makes a campaign from a name, an edition, a kind of land and a size, opens, renames or puts away a saved one, or joins a friend's table. `founding/blank.rs` makes the empty world.
- Done when: a new player reaches a map they can build on without a command line, and leaves and reopens it.
- Open: a campaign put away is kept in a side folder; the app never deletes one.
- The optional [living campaign](2026-12-26_living_world_plan.md#w10-a-living-world-as-a-choice-for-an-isocosm-campaign)
  defaults off. On creation, exercise a copy with the actual table, host
  window and edition. Require settlement, advance and replay together
  (D11). Report the opening census, births and losses. The GM can stop
  wildlife without stopping the table calendar (D12). Map proposals use
  the table's vote. The unplayed ecology keeps its usual travel rule (D13).
  A consented month agreed across host, guest and replay. The native
  desktop created and reopened living campaigns and the GM stopped and
  resumed wildlife. Long votes remain slow (see W10).

### A2. The world editor
`vtt:map` and the map screen: blocks, floors, walls and rooms by size, painting, land shaping, water, ready-made pieces with chosen sizes and materials, copies saved and placed again, catalog items as loose objects, undo and redo by whoever made the change, and building rights by player and region.
- Done when: two people build in the same region at once, each undoing only their own work, and a third without the right is refused.
- Open: sculpting finer than a block, and generated pieces beyond the ready-made list.

#### Generated pieces and places

**Reading, not ruled.** Extend the same map action and preview used for pieces.
A request names the design or [settlement needs](../mesocosm/design_docs/2026-10-28_sim_plan.md#settlement-and-manufactured-form),
seed, target frame and bounds, units, materials, fixed choices and expected
source revision. The host resolves admitted definitions and checks size and
work limits **before** expansion. Show the footprint, section, access,
changes to existing work, quantities and conflicts in the player's words.
Allow fixing choices and redrawing the rest. A guest preview must not reveal
an undisclosed cellar, even as a specific failure reason.

Use [F6](../mesocosm/design_docs/2026-10-28_functional_generation_plan.md#from-a-design-to-occupied-space)
for the fit. Convert from design units to the actual destination grid once.
Show the snapped build, including its narrowest clear passage. On acceptance
the host checks current rights over every affected region, intervening edits
and the resulting fit. Apply the authorized difference once or return an
updated preview. Keep unrelated players' changes through undo and redo.
The table can place ordinary ground, works and contents without running a
population. Enabling simulation reads accepted facts; it cannot infer an
inhabitant, ownership or a working mechanism from a pattern of voxels.

**Keep the design and the edits (1439).** Reshape a placed instance without
losing local work. Preview conflicts and allow resolution or detachment.
**Reading, not ruled:** keep the admitted version, parameters, resolved base,
[component correspondence](../mesocosm/design_docs/2026-10-28_wing_phenotype_contract_plan.md#component-correspondence)
and local differences, including deliberate gaps. A base may be reproducible
from pinned inputs. Opening a save must not redraw with a later library version.

Compare the accepted base, the current work and the proposed base in the
component's frame. Treat damage and repairs since placement as
changes too: reshaping cannot silently cure damage or erase paid work.
Keep a local change where the design did not change;
take a design change where the builder did not intervene. Apply identical
changes once. Flag differing changes to the same feature, loss of an anchor
or a new obstruction, even if the changed cells do not overlap. Show which
opening, surface or attachment is affected. Let the builder keep, replace
or refit the work, then check the combined fit. Detach by retaining present
geometry, objects, rights and history while ending recipe-driven reshaping.
Undo covers that association as well as the visible blocks.

A7 distinguishes a complete saved world from an exported shape. Carry
accepted decisions and references needed to reopen the work in `.cosm`.
When a format can only carry geometry, describe that loss before export.
Importing the result must not fabricate missing occupants or history.

On founding (1441) show what was generated as an initial fact and what
happened in elapsed history. For distant identification use the [same
map or minimap projection](2026-12-20_isometer_landscape_plan.md#procedural-appearance)
as the landscape (1442). It grants neither an edit right nor extra knowledge.

**Done when** a resized house retains a hand-cut opening, a deliberately
removed wall stays removed, overlapping changes can be resolved and a
detached copy remains intact on reload. Have two builders edit neighbouring
work while a third lacks rights.
Compare preview, accepted map, save and reopen, copy, undo and redo. Try an
overlapping intervening edit, a crossing into a forbidden region, a denied
guest preview, an absent definition and a shape-only round trip. Verify
identical occupied ground with simulation off and immediately after enabling it.

#### Arranging shells

The saved construction is a [reusable definition](2026-12-28_composition_and_behavior_plan.md#g-procedural-composition).
The map tools and generator exchange the same outlines, bindings,
overrides and placement operations. The interface below is a proposal.

**Reading, not ruled.** A small node editor could expose the same
[placement rules](../mesocosm/design_docs/2026-10-28_sim_plan.md#placing-related-shells)
on this map. A node has a stable key, typed inputs and outputs, parameters
with units and locks. A connection binds an output to an input. Moving a
node on the canvas changes only the diagram. Moving a guide on the map
changes a placement proposal.

```text
seed or outline + family  -> grow or fit -> reusable shell
street + protected lane   -> free runs   -> place shells along runs
surviving wall + family   -> add wing    -> proposed change to this instance
```

Pick a generated footprint to keep its outline, lock individual edges and
gaps, or trace an outline and set its front. Offer the same named operations
for a single piece without requiring graph editing. A placement can choose
among several saved outlines, mirror an instance where allowed, face a
guide, step with the ground or return around a corner. A change to the
family previews its effect on bound instances; a local override belongs
to one occurrence. Keep recursion inside bounded rules. Refuse a same-evaluation dependency
cycle and show the offending connection. The resulting street or
support network can contain loops.

Compile to the same versioned request as a direct action. Highlight the
conflicting wall, opening or gap on the map and its source in the graph
subject to disclosure. Show what was required and what fits, separately
from preferences such as a lower secondary roof. Preview an addition
against the standing work. In simulated play offer the costed project
instead of stamping its completed shape (1448).

**From a street to a sill (1449 to 1451).** Expose
[settlement growth](../mesocosm/design_docs/2026-10-28_sim_plan.md#recursive-settlement-growth)
as operations on a guide, frontage, plot or existing piece. A street can
branch, meet a named junction or stop. A loop on the map is a legal result
of a join, even though the editor's evaluation graph has no cycle.
Distinguish a traced guide, a proposed reserve, a reservation in force,
a worn track and a built road. A preview can test a future street without
granting access or leaving wear.

Follow a selected opening out to its bay, plot, street and approach. In
the other direction, widening a guide highlights the affected plots and
roof joins. Show which measurement was borrowed and which is actually
shared. A blocked proposal names the smallest relevant choices the user
can change. With a protected tree and a fixed lane, show the footprint
shortfall rather than an acceptance button for the failed design. Respect
disclosure when the obstruction or the reason for a lock is private.

**Done when** the graph and direct controls produce identical locks, choices
and geometry for the same inputs. Reuse a footprint twice, change one
instance and detach the other. Preserve both through undo, save and reload.
Move a canvas node without moving a building; block a locked lane on the
map and verify that neither route silently fills it. Test the same shell
at one and several cells per foot. Passing spans already in destination
cells through piece scaling again must fail the dimension check.
Check that a connected street loop round-trips, that a denied reservation
leaves the lane unclaimed, and that inspecting a route cannot wear it.

### A3. Characters and rules
Sheets made and changed through forms in every edition, a bestiary, items, spells, checks, attacks, damage and healing. The Ars Magica catalog in `packs/ars5-open-catalog` supplies abilities, Virtues, Flaws, spells, equipment, templates and creatures from the open text.
- Done when: a group makes characters in each edition from the interface alone and plays an evening without editing a file.
- Open: Virtues and Flaws whose effect the engine does not compute, spell mastery, and creature powers, which the table narrates. In D&D: concentration, exhaustion, Extra Attack from levels, and the effect of spells other than Magic Weapon, Fire Bolt and Shatter.

### A4. Play on the map
Walking, following a character in third person, crossing from one region into the next, a fight started and run beside the map, tactical moves by speed, the GM acting for anyone no player has, and characters lent, asked for, and played as a copy while their player is away (case 1434).
- Done when: a fight in each edition is run from the map screen by a GM and a player.
- D&D turns count the action, bonus action, reaction, speed and attacks (`ruleset/dnd/turns.rs`), conditions and death saves are kept on the campaign, and the GM is never limited by them.
- A handoff is a numbered note in the session (`native/handoff.rs`); a copy and its return are `portable/copies.rs`, with the edition's part in `ruleset/copies.rs`. A copy uses the same gathering as a character file, so both carry the same things.
- A region's edge is crossed by walking over it (`native/map_moves.rs`); a GM moves anyone to any region. Both use Cosmograph's `Relocate`, which brings what the body carries and spends no time.
- Look inside cuts the drawn ground above a chosen height, for the eye and the pointer only (`table_map/cutaway.rs`); the following camera stays on the near side of a wall.
- Open: opportunity attacks are called by the table, not offered when someone moves away.

### A5. Story and campaign
Talk, whispers, dice and narration; a journal of people, places, things, events and notes with links, tags, pins on the map and who may read each entry.
- Done when: two people write the campaign's journal, a hidden entry stays hidden until revealed, and a character's page holds their history.

### A6. Friends
A table opens to friends on this network, over the internet or over Reticulum. A friend sends a code, the host answers with an invitation, and either can hold the GM's seat. What a friend does while the host is away is kept and sent when the host returns, and is refused in plain words when it no longer fits.
- Done when: two devices play over each of the three ways, one leaves mid-session, acts while away and returns.
- Needs: Djinn open and unlocked on each device (case 1436). Djinn asks its owner once whether Isocosm may use the identity.
- Cards travel in parts, so a large one arrives over a slow link (`family_guest/session.rs`).
- Open: playing on while the host is absent needs the handoff in `session-network` H7d reachable from the interface. Real radio links are not yet measured. Sharing without Djinn waits on a ruling in dramatis (`identity_without_djinn`).

### A7. Files
Characters, creatures, items, regions, boxes of ground, journals and whole campaigns each leave and enter by themselves: `.isocosm` (JSON), `.vox`, `.chronicle` and a `.glb` model, each described in [docs/exchange_formats.md](../docs/exchange_formats.md). A character keeps its identity and history between campaigns and games.
- Done when: a character made here is played in another Isocosm game and comes back with the same identity and a longer history.
- Open: the return trip through Mesocosm and Eponym's own screens, which do not yet read these files; a whole region as ground that comes back in (pieces up to 512 feet a side go both ways).

## Findings

- **2026-12-24.** [Mill Ford](../shared/cosmograph/datasheets/quickstart/mill-ford.toml) specifies two journeys between sites and four plots within the ford site. An editable local street needs anchors within that site as well as any journey endpoints.

- **2026-12-24.** [PieceKind::House](../crates/isocosm-core/src/table_map/pieces.rs) derives roof layers from width. Its three size controls cannot express a locked court, an attachment site or a relation between buildings. The [preview](../crates/isocosm-views/src/table_map/build/tools.rs) and [placement](../crates/isocosm-native/src/map/works.rs) expand pieces by cells per foot and read saved blocks directly.

- **2026-12-24.** [Piece](../crates/isocosm-core/src/table_map/pieces.rs) builds blocks from a kind, size, main and trim materials for 15 kinds. [Structure](../crates/isocosm-core/src/table_map.rs) stores named runs, dimensions, author and sharing. A saved copy of blocks is not an editable construction history.

- **2026-12-24.** The map projection reads one window of ground at a time in 16-foot chunks and keeps unchanged chunks, so an edit costs the chunks it touched.
- **2026-12-24.** A hostile review of the new code found that a player could add a character in a region they had never seen, that one oversized shape was expanded before it was measured, and that an accepted change was bound by the network's frame limit. Each is fixed at the host with a test (`crates/isocosm-native/tests`, `crates/isonetry/src/family`).
- **2026-12-24.** Playing the real application found what tests on made-up cards could not: the host named cards by instance number while the screens looked for `sheet:<body>`, so no sheet or fight ever opened beside the map. Cards now carry their own source id everywhere (`family_view.rs`).
- **2026-12-24.** The world generator refuses a map narrower than two regions, so the start screen's sizes begin at 2 by 2.
- **2026-12-24.** A GM acts only for characters no one else plays (case 1060). Taking one over used to need nobody's yes, which left that rule one press deep; it now asks (case 1434).
- **2026-12-24.** Rolls and results were kept but shown only at the foot of the Characters page. They now appear over the map as they happen, and in Story.
- **2026-12-24.** A card over about 290 KB, such as a large saved copy, could not reach a friend, and each new attempt failed the same way: the host measured the message as JSON, where a byte takes four letters. Sizes are now measured as sent, and a test carries a large file each way.
- **2026-12-24.** A second hostile review found ways around the rules that a dishonest friend or co-GM could use: unseating the host, writing a false handoff through the general assertion form, crossing an edge through a wall, and sending a request with no end. Each is refused at the host. The table's own notes (`journal:`, `handoff:`) can only be written by the table (`native/borrowed.rs`), and the size of a request is capped in graphshell's session loop.
- **2026-12-24.** A third review, of those fixes, found the edge rule still judged a crossing by height alone, so a leap or a sidestep got past it and an ordinary roof stopped an honest walk. A crossing is now walked cell by cell on both sides (`native/footing.rs`). A player who sets their character aside puts them back where they stood, not beside the others, because beside the others could be behind a locked door.
- **2026-12-24.** Tracing each promise in the README to its button found five that a person could not keep. An Ars Magica player had no way to move on their turn, because the encounter board was only drawn for the two square-grid editions. Any fight froze every player at the table. A second campaign's first saved file was taken for the first campaign's and never written. The flat board had no way back to the campaigns. A co-GM was promised controls that only the host has; the README now says so. The rest are fixed, with tests in `crates/isocosm-native/tests/tabletop.rs` and `crates/isocosm-views/src/table_map/tests/walking.rs`.
- **2026-12-24.** A change made to a character while their copy played was lost when the copy was kept. A GM is now told to change the copy (`ruleset/copies.rs`).
- **2026-12-24.** Two characters could stand in one spot, and nobody could leave the region they were made in, though a small campaign has four. Both are fixed at the host.

## Progress

- **2026-12-28, A1.** Added Living world for Flat, Rolling and Hills.
  Mill Ford keeps its own founding. Ordinary campaign hashes are pinned in
  [the founding tests](../crates/isocosm-native/tests/blank_table.rs).
  [W10 checks](archive_docs/receipts/2026-12-26_living_world_plan_receipts.md#2026-12-28--living-tables-and-movement).

- **2026-12-24.** Extended the placement proposal to street joins, reservations and cross-scale fit diagnostics. No editor operations landed.

- **2026-12-24.** Specified how A2 could edit and place shell recipes under 1439 and 1446 to 1448. The graph is a proposal, not a separate map or a settled interface choice.

- **2026-12-24.** Connected A2 to construction, settlement and exchange under cases 1439, 1441 and 1442. The generated preview and acceptance checks are proposed.

- **2026-12-24.** A1 to A7 landed together, with scripted play-throughs in `testing/table/` that drive the real application (`ISOCOSM_SCENARIO`, `ISOCOSM_CAPTURE_DIR`).
