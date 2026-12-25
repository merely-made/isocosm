# Table Editions, Packaging, and Peer Hosting

## Play in a founded world

On the first screen name the campaign, choose its rules, and under **Or a place
with people already living there** choose **Mill Ford**; then press **Make
campaign**. The world opens on the ford itself, with its founders standing among
their houses, on the same map a blank campaign uses: build, add characters,
follow one and fight exactly as the [guide](tabletop_guide.md) describes. The
ground there is finer than a blank campaign's, three cells to the foot, and
everything is still built and measured in feet. **Regions** lists the ford, the
places its roads reach and its houses.

## Ars Magica books in a campaign

In **Generate**, select **Ars Magica**, open **Show supplements**, choose the
books, and open **Show optional rules** to enable campaign options. When
enabled amendments conflict, select a proposal or a reconciliation from an
installed pack (`extends = "ars5"` in the active edition `packs` directory; see
[`../design_docs/2026-10-28_content_packs_plan.md`](../design_docs/2026-10-28_content_packs_plan.md)),
then choose the quick-start world to found the campaign.

In an admitted GM table, **Native operation authoring → Campaign rules** stages
and saves rule edits, **Contents → Keep as a reference** pins individual book
sections (including `3e reference` and `4e reference` volumes), and **Character
sheets** lists learnable spells and which ones carry casting procedures.
Invited players receive only seat-disclosed resources from the host.

To seed an admitted Ars table from a dev build in a fresh folder containing
`campaigns/`:

```sh
cargo run -p isocosm-native --features endpoint --example ars_table -- campaigns/ars_bench.cosm --book ars5-covenants
cargo run -p isocosm-genet -- --campaign "Ars Bench"
```

## Casting on the 5e Family board

On a 5e Family table, use **Character sheets** as GM to create sheets for placed
combatants. Under **Spellcasting → Action details**, submit `{"ability":"int"}`
(with optional `attack_override` or `dc_override`) and choose **Set Fire Bolt**
or **Set Shatter**.

- Grant Shatter a level 2+ slot and **Supply component or focus**; **Mark
  inorganic** applies Shatter save disadvantage.
- Set physical grid scale in **Native operation authoring** (for example
  `{"cells_per_square":1}` for five-foot native cells) before strikes fix a
  site's section grid.
- On **Table time and party**, select the controlled body (and admitted eye in
  a marked world) to target creatures, solid cells, or burst points (manual
  native coordinates accept `{"to":[12,4,9]}`).
- In **Native operation authoring**, the GM can also invoke any of the 70 5e or
  2 PF2e world records directly (for example
  `{"actor":1,"aim":{"to":[12,4,9]},"damage":"3d8"}`) or map **World
  materials** without spending spell slots or altering creature HP.

## Pathfinder 2e encounter, macOS packaging, and peer seats

Seed a two-character encounter (Arden, player rogue; Brisa, GM fighter) using
the `pf2e_table` example (`isocosm-native --features endpoint`):

```sh
mkdir -p campaigns
pf2e_table campaigns/pathfinder_bench.cosm --combat
```

To package a signed macOS `.app` bundle (requires Python 3.11+ and
`cargo-packager`; pass `--pack-root <guest-pack-folder>` to omit host-only
supplements on a guest build):

```sh
python3 scripts/package-macos.py /path/to/isocosm-genet /path/to/pf2e_table dist
```

Each device needs an unlocked Djinn identity and an `isocosm` owner grant
(`Contents/Resources/djinn/guest.json`, `host.json`, or `replica-host.json`)
using carrier `isocosm-table` (plus `mere.graphshell` delegation on the host):

1. **Guest:** run `isocosm-genet --join ./handoff` and give the emitted contact
   file to the GM.
2. **Host:** place trusted contacts in `./handoff` and start the table:

   ```sh
   isocosm-genet --host --campaign "Pathfinder Bench" --handoff ./handoff \
     --player-contact "./handoff/<guest-contact-file>" --player-participant "<participant-id>"
   ```

   Return the emitted table card and invitation to the guest's `./handoff`
   directory (or share the folder).
3. **Play and replication:** on **Table time and party**, choose **Review
   encounter roster** and **Start encounter** (6 seconds per completed PF2e
   round). For full-world replication, authorize a contact with
   `--replica-contact <file>` under `replica-host.json`; the replica joins with
   `--replicate`. To hand over sequencing, pair `--handoff-to` on the host with
   `--replicate --accept-handoff <new-ledger.cosm>` on the replica, then
   reopen later with `--resume-handoff <new-ledger.cosm> --handoff <folder>`.
