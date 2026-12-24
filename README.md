# Isocosm

One simulated world, played three ways. This repository holds the Cosmograph
simulator and the three games built over it, each in its own Cargo
workspace:

| Product | Where | What it is |
| --- | --- | --- |
| **Cosmograph** | `shared/cosmograph` | the simulator: a configurable world, history and entity generator that runs whether or not anyone is playing |
| **Isocosm** | the root workspace, `crates/isocosm-*` | a pixel-art isometric virtual tabletop with peer-to-peer play (formerly Isometry, then Isocosm: VTT) |
| **Mesocosm** | [`mesocosm/`](mesocosm/README.md) | an ecological roguelike of lineages: you are a critter in a small world of anything, refined over the ages |
| **Eponym** | [`eponym/`](eponym/README.md) | a second-person action RPG: you name one creature and live that life among peers (formerly Paredros) |

The wing's design lives in [design_docs/](design_docs/DOC_README.md) and
`mesocosm/design_docs/`, where the
[wing design record](design_docs/2026-09-18_wing_design_plan.md)
and the [sim plan](mesocosm/design_docs/2026-10-28_sim_plan.md) sit. The
products took their present names on 2026-10-30 (cases 1036 and 1037 of the record).

From this directory, select a product with `./scripts/wing.ps1 isocosm test`,
`./scripts/wing.ps1 mesocosm test`, or `./scripts/wing.ps1 eponym test`. Additional arguments are passed
to Cargo, for example `-p mesocosm-core --lib`. On other platforms, run
Cargo from the corresponding product directory; tabletop-only local
overrides can be supplied with Cargo's `--config` option. Each product's
`build.ps1` also forwards to the root dispatcher.

## Isocosm

A pixel-art isometric virtual tabletop. One player preps maps and hosts; the
group joins peer-to-peer and plays in turns. GBA-tactics look (2:1 diamond
tiles, sculpted elevation, integer-scaled pixels) with voxel-sourced
appearance baked to a locked isometric 2D lens. The core is system-agnostic:
game rules arrive as schema-plus-Lua plugins, and the substrate only knows
tiles, tokens, turns, facing, and elevation.

The [effect examples](crates/isocosm-system/data/effects/README.md) execute
nine experimental body, sight and lasting weapon procedures across D&D SRD
5.1, Pathfinder Player Core and Ars Magica Definitive Fifth Edition. Run
`cargo run -p isocosm-system --example cast_effects` for their saved lifecycle
and derived-state receipts. The desktop's **Character sheets** tab now makes
D&D Magic Weapon playable in free play: cast on a wielded table weapon,
resolve an enhanced attack, check concentration on damage and expire it with
accepted table time. The effect examples describe the exact boundaries.

<p align="center">
  <img src="assets/screenshots/battlemap-demo.png" alt="The VTT's painted battlemap with terrain, tokens, and turn order" width="900"><br>
  <sub>A painted battlemap with terrain, tokens, editing tools, and turn order in view.</sub>
</p>

### Play in a founded world

In **Generate**, choose **Mill Ford** under the quick starts. The world opens on
the ford itself, with its founders standing among their houses. Click a person
and then a square to walk them there. The side panel switches between the ford
and the places its roads reach. **Ground** switches between the site's own voxels
and flat tiles. Save it, then reopen it with `--campaign <name>` to find everyone
where they were left. **Table pages** opens the table's records, and **Board**
returns to the ground.

### Play with Ars Magica books

In **Generate**, select **Ars Magica**, open **Show supplements**, choose the
books, then open **Show optional rules** to see the options they offer.
Enable the rules the campaign uses.
When enabled amendments disagree, select the proposal to apply or a
reconciliation from a selected pack. Choose the quick-start world to found
the campaign. It saves the
book versions and hashes, enabled rules and amendment choices.

In an admitted GM table, open **Native operation authoring**. Under
**Campaign rules**, **Configure rules** opens a pending edit and **Save rules**
applies it. A selected book’s **Contents** opens its source sections, and
**Keep as a reference** saves an individual section in the campaign. Earlier
edition books are labeled **3e reference** or **4e reference**. **Character
sheets** offers the campaign’s learnable spells and identifies which have
casting procedures.

Install an authored amendment or reconciliation pack in the active edition
`packs` directory before starting the app. The supplement picker uses the
pack’s `extends = "ars5"` manifest entry. See the [content packs
plan](design_docs/2026-10-28_content_packs_plan.md#cp6-ars-books-in-a-living-campaign).
Invited players receive the content disclosed to their seats from the host.

To open an already admitted Ars table from a development build, run
`ars_table campaigns/ars_bench.family --book ars5-covenants` in a fresh
campaign directory with a `campaigns` subdirectory. Launch
`isocosm-genet --campaign "Ars Bench"` from the same directory. The
`ars_table` example belongs to `isocosm-native` with the `endpoint`
feature. Repeat `--book` to include additional supplements.

### Cast on the Family board

On a 5e Family table, use **Character sheets** as GM to create a sheet
for each placed combatant. In **Spellcasting**, enter `{"ability":"int"}`
under **Action details** and choose **Set Fire Bolt** or **Set Shatter**.
The sheet calculates the attack bonus from the chosen ability and
proficiency, and the save DC by adding 8. The fields `attack_override` and
`dc_override` replace their respective results for that grant only.
Resubmit the ability alone to return to calculated values.

- Give Shatter a slot of level 2 or higher and **Supply component or focus**.
  Losing the component leaves the grant intact. **Mark inorganic** gives
  that creature disadvantage on its Shatter save.
- If a five-foot square spans the site, set the physical scale first in
  **Native operation authoring**. Enter e.g. `{"cells_per_square":1}`
  for a world where each native cell represents five feet. Once a strike
  fixes a site's section grid, that site's measure takes precedence.
- On **Table time and party**, use the window for the body you control.
  In a marked world select its admitted eye. Choose a named creature for
  Fire Bolt, or select a solid cell and use the object action. A creature
  hit does not ignite terrain. Select a point and a slot for Shatter:
  the 10-foot burst includes allies and the caster. One damage roll feeds
  saves and section damage. Bodies without 5e sheets skip edition damage.
- Inspect a piece by its settled marker, even during the 200 ms motion.
  To aim by hand enter `{"to":[12,4,9]}` in native x, height, z cells.
  Choose a disclosed location on that actor’s board. Check the last cast
  and the GM’s **Table result** for rolls. Rejected casts spend nothing.
- In **Native operation authoring** the GM can rule any of the 70 5e or
  two PF2e world records. Use the actor’s body ID and a native aim, e.g.
  `{"actor":1,"aim":{"to":[12,4,9]},"damage":"3d8"}`. Include damage for
  rolled strikes; put a listed `option`, extra `points` or a `drawn` shape
  inside `aim` as needed. **World materials** maps a pack name to a world
  key; `{"key":null}` clears the override. A GM world use does not charge
  a slot or change creature HP. Use the normal cast for those effects.

### Play the Pathfinder encounter

The installed macOS app includes the table tool and its rules packs. From the
host's chosen campaign directory, these commands create a fresh two-character encounter.

```sh
export PATH="/Applications/Isocosm.app/Contents/MacOS:$PATH"
mkdir -p campaigns
pf2e_table campaigns/pathfinder_bench.family --combat
```

For a source build, the same commands use the `isocosm-genet` binary and the
`isocosm-native` example built with the `endpoint` feature. Use a fresh ledger
and a separate handoff folder for each table. The packaging command needs Python 3.11 or newer
and `cargo-packager`. Run it from the source checkout with paths to your two
built executables. It writes `dist/Isocosm.app`.

```sh
python3 scripts/package-macos.py /path/to/isocosm-genet /path/to/pf2e_table dist
```

The packaged roles require a Merely-signed build. To prepare an ordinary
guest installation without a host's supplement, stage the guest's selected
pack directories under a separate root (for example, copy only `packs/ars5`
for an Ars guest). Pass `--pack-root <root>` when packaging the guest, before
signing the bundle. The guest reads the selected supplement's disclosed
resources over the seat connection; it does not install that supplement.

The example prints the **player participant** and the two **body** IDs. Arden is
the player's rogue, and Brisa is the GM's fighter. The seat assignment below
takes the participant ID.

Each device needs an unlocked Djinn identity and an owner grant for `isocosm`.
Both seats use the device carrier labeled `isocosm-table`. The host also signs invitations for
the `mere.graphshell` delegation scope. A host can name its open persona with
`--persona <name>`. The signed app includes matching owner grant templates in
`Contents/Resources/djinn/guest.json` and `host.json`. Each pins the Merely
team and the `com.merely.isocosm` identifier. Add the file for that device's
role to the `applications` array in the selected Djinn profile's owner settings.
A host invitation requests the owner's usual per-operation approval. Only put
contacts the owner intends to invite into the host's handoff folder; the host
processes every valid contact placed there.

1. On the player's device, run `isocosm-genet --join ./handoff`. The log names
   the contact file to give the GM. Each device uses its own Djinn identity.
2. On the GM's device, put the contact in `./handoff` and start the table with
   the player's exact contact file and the participant ID printed above.

   ```sh
   isocosm-genet --host --campaign "Pathfinder Bench" --handoff ./handoff \
     --player-contact "./handoff/<guest-contact-file>" --player-participant "<participant-id>"
   ```

   Replace the two placeholders before running. Return the table card and that
   guest's invitation from the host's handoff directory to the player's handoff
   directory. A shared folder performs the same exchange. The owner-selected
   binding persists when the table reopens.
3. On **Table time and party**, the GM selects **Review encounter roster** at the
   occupied site, includes or excludes local characters, and selects **Start encounter**.
   Each completed Pathfinder round advances the campaign clock six seconds. Characters
   outside initiative can still travel and use their sheets. If Brisa wins initiative,
   the GM can select **End turn** to pass play to Arden. On Arden's turn, the
   player clicks a highlighted landing to Stride. A visible target in reach
   appears as a named Strike action on the board. The character sheets also
   carry encounter controls. Reopen the same campaign and rejoin with the
   same identity to resume from the accepted position and turn. If the devices
   exchange files by copy rather than using a shared folder, return the newly
   written table card after restarting the host, and any renewed invitation.
   If the host reports an uncertain ledger publication, close it and reopen
   the same campaign before continuing. The reopened ledger is authoritative;
   check the recorded outcome before resubmitting an action.

An ordinary invitation carries the player's views and actions. The host can
also authorize one contact to receive the full world and its accepted history
with `--replica-contact <contact-file>`. Use the packaged `replica-host.json`
grant instead of `host.json` for this role. It lets the host attest and sign
with its `isocosm/table/records/v1` key in custody. That guest carries their
`*.replica.json` offer and joins with `--replicate`.

For a guest installation without a supplement, build the macOS app with
`scripts/package-macos.py ... --pack-root <guest-pack-folder>`. Keep the
guest's base edition in that folder and omit the supplement. The invited
player receives only the resources the host discloses to that seat; joining
does not install the missing book or grant access to the full campaign.

To hand over sequencing, the named replica joins with `--replicate
--accept-handoff <new-ledger.family>` and the host selects the same contact
with `--replica-contact` and `--handoff-to`. The replica needs the host role
grant to sign its opt-in, as well as the table's independent replica offer.
Keep the old host open until the replica window says it is hosting. The old
table freezes at the accepted handoff. Connected players follow automatically;
players returning later need `table.successor.json` alongside their original
invitation. Copy the opt-in request and signed successor file when exchanging
files instead of sharing a handoff folder. Reopen the new host with
`--resume-handoff <new-ledger.family> --handoff <folder>`. The successor keeps
its existing player seat; sequencing does not transfer private saves or grants.

#### Campaign drafts

To open one scoped working log alongside `--host` or `--join`, pass
`--authoring path/to/scope.toml`. This is separate from joining a play seat.
The file names an exact campaign and branch ID (64 hex digits each), the
scope to mount, a local draft database, and the existing signed Gemot
membership stores that govern those scopes:

```toml
campaign = "<campaign ID>"
branch = "<branch ID>"
scope = "facts"
log = "drafts.redb"

[[group]]
scope = "facts"
id = "<Gemot group ID>"
store = "author-group.redb"
updates = "membership-update.json"
```

Use a locally held signed group store. `--draft-output drafts.json` keeps an
explicit local export of the admitted working records. `--draft-edit edit.json`
submits one typed campaign collaboration event through Personae custody; an
editor also needs a custody grant for the exact
`isocosm/campaign-author/v1/<campaign ID>/<branch ID>` salt. Installing or
opening Isocosm does not issue that grant. Existing signed group membership
still decides who may read or write. If arranging authoring connections
separately from the table, list the peers' carrier tickets in the optional
`peer_tickets` array at the top of the configuration. A ticket supplies an
address, not group access. The optional `updates` file carries a JSON array
of signed Gemot membership drop records. Replacing it imports the records
through Gemot's validator; the open draft lane then rechecks its readers.
Copies already retained by a reader are not erased.

#### Reviewing and publishing

Open **Drafts** in the native table window. Its rows belong only to the
configured scope. A local host with Write or Manage access to a
`campaign` or `branch` scope can select facts and choose among competing
map, dialogue, pack and inventory drafts, then click **Publish selected**.
Review again if the table revision or alternatives change. A channel such
as `facts` stays private: it has no publish control. A play invitation
doesn't open a draft scope.

Published facts and choices appear in the ordinary **Table time and party**
view and survive reopening. Unselected drafts remain in their working
scope. A chosen authoring value does not run a live action or install a
pack. When an author retracts a published fact, the host updates the active
baseline without rewriting the working log. To use recognized retractions
from other authors, the host needs an already confirmed campaign rule and
the existing voting and proposal stores, separate from all author groups:

```toml
[recognition]
moot_store = "voting-moot.redb"
proposal_log = "campaign-proposals.redb"
```

To explicitly adopt a rule when creating the table ledger, add
`--confirm-author-rule rule.toml` to that host launch:

```toml
mode = "founding"
moot = "<Gemot Moot ID, 64 hex digits>"
[campaign_policy]
type = "threshold"
required = 2
```

On an existing ledger, use `mode = "binding"`, name the recognized proposal
ID in `proposal`, and include the table `revision` you reviewed. Supply the
reviewed Moot rule in `[admission_policy]` as well as the selected campaign
rule in `[campaign_policy]`. The host checks that the separate voting log
recognized that exact binding. Opening a draft lane alone confirms nothing.

#### Author access changes

A Gemot manager can prepare an exact cutoff for an author. In the existing
`scope.toml`, set `recovery = "author-cuts"` to a private existing directory.
List all draft scopes bound to the affected group. If those scopes use
separate draft databases, set `log = "that-scope.redb"` in each corresponding
`[[group]]`; otherwise they share the top-level database, with separate logs.
Add `--stage-author-cut cut.toml` for this run:

```toml
member = "<stable Personae root, 64 hex digits>"
loss = "read" # or "pull" or "remove"
request = "gemot-author-cut.json"
```

Isocosm stages each local list and writes the unsigned request. Its status
shows where it wrote the pending request. The existing grant stands until
Gemot approves and signs exactly that membership action. Later edits are
not part of the staged acknowledgement. To abandon the request, leave it
unapproved in Gemot; no revocation follows from staging. Give only the
request, not the journal files, to Gemot. Bring the signed membership drop
back through the existing `updates` file. Keep the private recovery directory
for restart or retry. Isocosm checks the exact signed revision, signer and
digest, then recovers each scope's retained work without asking for a Gemot
membership key.

### Status

Pre-release. Built in Rust on the Merely stack
(Cambium, genet-layout, netrender); no published releases yet.

- Native campaigns run through the family host and `VttEndpoint`, including
  table time, parties, journeys, disclosed knowledge, authoring and sheets.
- The retained battlemap screenshot above records the earlier board path.
  The native Pathfinder table renders the cells, tokens and legal landings
  disclosed to the current seat.
- The family host keeps the encounter ledger. Invited players receive seat
  projections over an admitted connection. Full-world replay has a separate grant.
- A 5e SRD content pack ships in `isocosm-system` (sheets, bestiary, items,
  spells) with Lua rules via piccolo.
- Eight-crate workspace (core, campaign, graphshell, views, genet, net,
  system and VTT). The voxel appearance pipeline folded into the isometer family's
  `isometer-mesh` on 2026-09-15; `isocosm-views` bakes tileset sprites
  through `isometer_mesh::bake`.

Current plans live in [design_docs/](design_docs/DOC_README.md), including
the native table, board and session-layer work.

### Use

```sh
cargo run -p isocosm-genet                  # desktop app
cargo run -p isocosm-genet -- --campaign <name>   # restore a campaign checkpoint

cargo test --workspace --all-features        # default features skip the campaign networking lanes
```

### License

MIT OR Apache-2.0 for the tabletop crates in this workspace. The voxel bake
that was `crates/isometry-voxel` was relicensed MPL-2.0 on 2026-09-14 and
folded into the MPL-2.0 `isometer-mesh` on 2026-09-15, so the exception is
now simply the wing's own license. Mesocosm, Eponym and the shared wing
crates carry their own license files.

---

*This README was generated by AI and will be edited by the author upon
release.*

## Local checks

Enable the commit checks with `prek install --allow-missing-config`; run
`prek run --all-files` alongside the existing local gates. Check definitions
live in `.pre-commit-config.yaml`, with source-size exclusions and exceptions
in `line-ceiling.toml`. Shared house style and rollout: `mere/design_docs/mere_docs/implementation_strategy/2026-10-30_house_style_plan.md`.
