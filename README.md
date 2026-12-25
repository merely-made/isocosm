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

A voxel tabletop you share with friends. You build a world out of blocks
together, make characters in it, walk around it in third person, and play
your campaign there. Anyone at the table can help build, write and run it. The
world is one saved file, and it works over an ordinary network, the internet
or Reticulum.

```sh
cargo run --release -p isocosm-genet
```

### Start

The first screen lists your campaigns. To make one, give it a name, choose the
rules (D&D SRD 5.1, Pathfinder or Ars Magica), the kind of land and a size,
and press **Make campaign**. You arrive on empty ground as the GM. The land is
divided into regions about half a kilometer (2,048 feet) on a side, from four
in a small campaign to sixty-four in a large one.

Campaigns are saved as you play, in
`~/Library/Application Support/Isocosm/campaigns`, or in a `campaigns` folder
beside where you start the app if there is one. A campaign is its `.family`
file and the `.family.history` file beside it: copy both, or use **Files** to
save the whole campaign as one.
**Rename** and **Put away** sit under each campaign; putting one away moves it
to a `put away` folder beside the others, and it can be brought back.

### Build

Open **Build** beside the map, or press B.

| Tool | Does |
| --- | --- |
| Place, Remove, Paint | adds, digs out or changes blocks, as single blocks, floors, room walls or balls; drag to stretch |
| Pieces | puts down houses, trees, furniture and other ready-made things in a size and material you choose |
| Ground, Water | raises, lowers, smooths and levels land; fills and drains water |
| Loosen, Objects | turns blocks into one loose object, then picks it up, moves it or turns it |
| Copy | keeps a box of what you built, to put down again anywhere |

Undo and redo (Cmd+Z, Cmd+Shift+Z) take back your own changes and leave other
people's alone. The GM chooses who may build, and where.

### People and rules

**People** adds characters and creatures and says who plays them. A character's
sheet opens beside the map when you pick them. **Make a character** fills it
in from the edition's own choices, **Use a creature** takes one from the
bestiary, and the sheet's buttons roll its checks, attacks and spells. Every
roll goes into the table's log.

The GM can change any sheet, move anyone and end any turn, and acts for
everyone no player has. A player can let the GM act for their character too,
with **A GM may play them too** in **People**, and turn it off again. Choosing
someone else under **Played by** asks the character's player first.

If a player is away and has not allowed that, the GM can press **Play on with a
copy**. The copy takes the character's place on the map and is a character of
its own. When the player comes back they choose **Keep what happened**, which
makes the copy's story, sheet and belongings the character's, or **Leave it
out**, which drops them and counts the time as downtime.

Ars Magica campaigns also get an open catalog of abilities, Virtues, Flaws,
spells, equipment, templates and creatures. Some Virtues, Flaws, spells and
creature powers are described for the table to rule on; the app does not
calculate those. To learn from another player's character, that character
presses **Offer to teach for a season** first.

### Play

Pick your character and press F to follow them. Walk with W A S D, the arrows
or a right-click, turn the view with Q and E, and zoom by scrolling. Walking off
the edge of a region takes you into the next one, and your view goes with you.
Press **Look inside** (C) to take off roofs and see into rooms and cellars.
The GM sees everyone in **People**, wherever they are, and can go to them or
bring them to the region on screen.
**Set aside** takes a character off the map; **Put on the map** brings a player's
character back where they stood.

The GM presses **Start a fight**, chooses who is in it and rolls initiative.
On your turn the map marks where you can go. **End turn** passes play on, and
everyone outside the fight can keep moving.

In a D&D fight your turn has an action, a bonus action, a reaction and your
speed, and the strip above the map shows what is left. The sheet offers Dash,
Dodge, Disengage and Help, and every roll can have advantage or disadvantage.
Out of turn you can still strike once with your reaction. A character at 0 hit
points falls unconscious and rolls death saves; a creature from the bestiary
goes down. The GM is not held to these limits and can give anyone another
action. Casting a spell spends its slot and writes its text in the log. Magic
Weapon, Fire Bolt and Shatter are worked out for you, and the table decides
what the others do.

### Story

**Story** holds the table's talk, with whispers, dice (`/roll 2d6+3`) and
narration, and a journal of people, places, things and events. Entries can be
linked, tagged, pinned to the map, and kept from chosen players until you
reveal them.

### Friends

Playing together uses your [Djinn](https://github.com/merely-made/graphshell/tree/main/host/ports/mere-resident)
identity, so each of you needs Djinn open and unlocked. The first time, Djinn
asks whether Isocosm may use it: say yes, then try again. Everything else works
without Djinn.

1. Your friend opens **Join a friend's table**, enters a name, presses
   **Make my code** and sends you the code.
2. You open **Friends**, choose this network, the internet or Reticulum, press
   **Open this table to friends**, then **Paste a friend's code**. You get an
   invitation to send back. Only that friend can use it, for seven days;
   after that, **New invitation** beside their name makes another.
3. They paste it and join.

Everyone needs the same version of Isocosm. What a friend does while you are
away is kept and sent when your table opens again, up to 64 actions; answering
a question, such as whether someone may take a character, needs you both to be
there. Whoever is hosting can make a friend a GM together with them, or remove
a friend, which leaves their characters for others to play. Nobody can take the
GM's seat from whoever made the campaign.

### Files

**Files** saves and brings in characters, creatures, items, ground, the
journal and whole campaigns, each as its own file. Ground and buildings also
travel as MagicaVoxel `.vox`, and characters as a 3D model. A character keeps
their identity and history in every campaign and every Isocosm game that opens
them. Changes a player's file would make to a sheet wait for the GM. Files go
to and come from the `Isocosm` folder in your documents.

### Limits

| What | Most |
| --- | --- |
| Characters a player adds for themselves | 8 living |
| Saved copies of what you built | 32, of 20,000 blocks each and 80,000 together |
| One file | 16 MB; 1.5 MB when you are at a friend's table |
| One journal entry | 4,000 letters and 8 tags |

### Books and world rulings

An Ars Magica campaign made on the start screen has the books in `packs/` that
extend `ars5`. In **World tools**, **Configure rules** turns optional rules on
and settles amendments that disagree, a book's **Contents** opens its
sections, and **Keep as a reference** saves one in the campaign. Books of
earlier editions are labeled **3e reference** or **4e reference**. To add a
book of your own, put its pack beside the others with `extends = "ars5"` in its
manifest before starting the app
([content packs plan](design_docs/2026-10-28_content_packs_plan.md#cp6-ars-books-in-a-living-campaign)).
Friends receive only what the host shows them; joining installs nothing.

The Ars Magica catalog in `packs/ars5-open-catalog` is made from the open text
that Atlas Games released. To rebuild it, fetch that text at the revision named
in [SOURCE-NOTICES.md](SOURCE-NOTICES.md) and run
`python3 scripts/extract_ars_records.py --source <folder>`; `--check` compares
instead of writing.

**World tools** also lets the GM rule any of the spells that change the world
itself, such as fire, walls and shattered stone. **World materials** says what
a pack's material is in this world.

### Host from the command line

The **Friends** panel is the ordinary way to play together. The commands below
suit packaged installations, separate machines without a screen in reach, and
seats that need the full world or take over hosting.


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
Djinn asks for the grant the first time, or you can install one yourself.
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

Pre-release. Built in Rust on the Merely stack (Cambium, genet-layout,
netrender); no published releases yet. What works and what is still open is
kept in the [tabletop plan](design_docs/2026-12-24_tabletop_application_plan.md);
the other plans are in [design_docs/](design_docs/DOC_README.md).

The scripts in `testing/table/` play the real app from the start screen and
take pictures as they go:

```sh
ISOCOSM_SCENARIO=testing/table/first-evening.scenario ISOCOSM_CAPTURE_DIR=/tmp/evening cargo run -p isocosm-genet
```

### Use

```sh
cargo run -p isocosm-genet                        # start screen
cargo run -p isocosm-genet -- --campaign <name>   # open a saved campaign directly

cargo test --workspace --all-features             # default features skip the campaign networking lanes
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
