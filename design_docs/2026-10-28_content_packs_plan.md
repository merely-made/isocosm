# Content packs

**Status · 2026-12-24:** the Ars Magica open catalog is `packs/ars5-open-catalog`, made from the open text by `scripts/extract_ars_records.py`. Its use at the table is the [tabletop application plan](2026-12-24_tabletop_application_plan.md), A3.

**Status:** 2026-10-28: cut from `2026-10-17_private_pack_authoring_plan.md`, `2026-08-08_extracted_receipts.md` and the pack parts of `2026-10-15_campaign_retirement_plan.md`, which are archived in `archive_docs/2026-10-28/`, with the Massif Press ask from the sim plan (`mesocosm/design_docs/archive_docs/2026-10-28/2026-09-22_sim_plan.md`). The private terminal authoring tool `pack-author` is landed (`crates/isocosm-system/src/pack_author/`, feature `pack-authoring`) over `ContentPackManifest` as the schema and `GeneratorPack::load` as the loader. The manifest carries optional `license` and `credit` (blank refused by `validate`). The Ars GM book panel shows the selected publication’s license and credit. Pack terms in the general VTT and terminal authoring remain CP1. 2026-11-01: edition packs landed (cases 1064, 1067): the bundled `packs/5e-srd`, `packs/pf2e-srd` and `packs/ars5` are `[edition]` packs the founding pins; pack transfer at join is not built. Open: showing terms to the table, authoring them, the appearance preview and a real tileset, distribution, and the licenses of rulesets that may ship.

**For:** packs as the unit content ships in: what a pack declares about its terms and how the VTT and the authoring tool treat them, the authoring tool's residue, how packs are distributed, how a pack's appearance is previewed and given a real tileset, and which rulesets may ship in a pack. Mark's doctrine statements are Licensing 1 (rulesets), Licensing 2 (publication) and Licensing 3 (licenses follow the layer).
Not here: where the manifest schema lives after `isocosm-campaign` retires, which is `campaign-retirement`'s question (this plan waits on it); the session carrier packs are distributed over, which is `session-network` (K0, K1); the stylesheet-versus-voxel appearance ruling, which is `board-on-isometer`; the sim's generator and pack-requirement semantics (a pack displaces generated content where the world meets its requirements), which are `sim` and `vtt-overlay` V2.

## Constraints

- **Packs made to be shared declare `license` and `credit`.** `credit` is the verbatim attribution the license asks to travel with the content. Bundled packs are enforced by the test `every_bundled_pack_declares_its_terms` (`crates/isocosm-system/src/tests/packs.rs`); a pack a user adds from their own roots may still declare nothing.
- **Example packs**: `core` ships and is the only pack the desktop host loads at boot (`crates/isocosm-genet/src/boot.rs:25`); `demo` and `watchtower` are fixtures that tests and the watchtower self-test load.
- **A ruleset ships when its license lets the wing use it without legal or community objection, checked per product** (doctrine Licensing 1). Qualifying: the 5e SRD (CC BY 4.0), Pathfinder 2e (ORC), Lancer (with attribution), and Ars Magica 5th Edition's open text (CC BY-SA 4.0, with Atlas Games' credit line; anything shipped from it is share-alike). Daggerheart does not qualify. An open text that informs the sim's design is a reference: nothing is copied into the sim. Mark, 2026-10-22: "Named profile, license per product".
- **Assets**: original assets are CC BY-SA 4.0 with an attribution entry; imported assets keep their own licenses and are recorded (doctrine Licensing 3).
- **The authoring tool stays private and terminal-only.** `ContentPackManifest` and its validator remain the real schema and `GeneratorPack::load` the loader. The tool changes no sim authority, grant, replication, catalogue admission, wire or domain hash. Authored manifests stay in their original TOML or externally supplied JSON (wing rulings 623, 624); unknown content stays in source; no new product identity encoding.

## Decisions

- Case 1281 refines VTT 5. Mark: "Let the GM enable individual rules".
- Case 1282 refines VTT 5. Mark: "Let the GM save a choice or select a reconciliation pack".
- Case 1283 refines Host 5. Mark: "Download only the content disclosed to that seat".
- Case 1284 refines Licensing 1. Mark: "Make them available as references until individually adapted".

## Phases

### CP6. Ars books in a living campaign

**Status 2026-12-02.** In progress. The target is edition play, asset generation,
world authoring and hosted play from the table's selected books. Each condition
below applies to the running family table. A parser or a compendium alone
cannot qualify a playable procedure.

1. Resolve the founding pack pins in character creation, casting, validation,
   sheet projection and seasonal actions. Let a GM select compatible books at
   founding. Done when simultaneous campaigns offer and execute their own
   records, including after reopening. Retain bare-edition saves and the bytes
   of the existing pinned core. Refuse a stale pin or ambiguous record with
   its source before changing a character, clock or dice stream.
2. Index the reviewed corpus by book, section and pinned source. Author the
   mechanics in typed records. Track references, playable procedures and
   generation recipes separately. Distinguish new records, extensions and
   explicit amendments. Done when every in-scope book is accounted for,
   cross-book references resolve against the selected set, and a GM can see
   which mechanics are executable or require a ruling.
3. Give bodies, sites and objects recipes for their actual consumers. A body
   declares parts and attachments, a site declares traversable spaces and
   connections, and an object declares dimensions, materials and use. Bind
   edition abilities to those recipes. Done when live geometry, baked art,
   tactical passage, interactions and edition sheets agree on an instance
   after changes to its body or site. Keep visual styling independently editable.
4. In the GM editor, offer the published subject, a local draw within its
   constraints, or a reference. Preview the actual records and admit them
   through the family host with a stable request key. Preserve existing
   requirements and force semantics. Done when a mixed selection survives
   retries and restores the same instances, with a rejected request leaving
   world and edition state intact.
5. Bind study to physical book copies, labs to rooms and equipment,
   enchantments to items, troupe members to bodies, and bestiary founders to
   development recipes. The catalog at the chosen date supplies the faithful
   founding block. For creatures exposed to deep time, the adapter derives
   the descendant's block from its expressed capabilities (1276). Verify both
   against the same pinned catalog. Migrate existing study indices against the original
   library order. Done when lending, interrupted study, seasonal research,
   injury, equipment changes and inheritable trait changes reach the affected
   systems and remain true on reload.
6. Resolve live and asynchronous actions against the same admitted world and
   edition. Retain accepted results, edits and exact content identities.
   Done when a second device missing a supplement can join with the assets
   appropriate to its grant, act, disconnect and return to the same history
   after host advancement and a local catalog update. An ordinary guest and
   a full replica each exercise their own disclosure and restore paths.

Cases 1281–1284 govern optional rules, amendments, ordinary-seat disclosure and
historical references. The primary edition and selected supplements are pinned
at founding. Rule choices save source-qualified IDs and field-to-choice
resolutions. Exact reconciling declarations identify their full contender set.
The GM can save changes to the choices in an existing table through the
campaign rule editor. An ordinary seat fetches the resources disclosed by its
projection. The host resolves the pinned pack bytes. A full replica has a
separate grant and restore path.

The 12 indexed third- and fourth-edition sources are selectable reference
packs. Three further fifth-edition files with an unconfirmed match to the
publisher’s release list stay in the bibliographic index.
The [overlay plan](2026-11-02_vtt_overlay_plan.md) owns edition procedures,
the [board plan](2026-10-28_board_on_isometer_plan.md) owns drawing, and the
[session plan](2026-10-28_session_network_plan.md) owns physical peer qualification.

### CP1. The VTT shows a pack's declared terms
The VTT surfaces a pack's declared `license` and `credit` to the table, and decides what an undeclared pack shows. Where it shows (pack picker, compendium, campaign-open screen) is open.
- Done when: not stated; owed.
- Needs: `campaign-retirement` (where the manifest lives); the authoring commands question below
- Rulings: -
- From: `crates/isocosm-campaign/src/content/pack.rs:104-140`; `crates/isocosm-genet/src/boot.rs:25`

### CP2. Authoring-tool toolchain residue
`cargo` 1.97.1 could not resolve the workspace because Eidetic's chartulary manifest overrode a workspace dependency's `default-features` (a cargo 1.98+ form) while declaring `rust-version = "1.97.1"`; the plan called it "outside this plan". **Blocker cleared 2026-11-02:** Eidetic `6bea2a3` (2026-10-20, "Let cargo 1.97.1 resolve muniment's workspace dependency") is an ancestor of the pinned `613799af`, and `cargo +1.97.1 metadata --format-version 1 --offline` exits 0 from the workspace root. The authoring gates ran rustc and rustdoc 1.97.1 under cargo 1.99.1. A package-wide `-D warnings` run also exposed an existing `needless_borrow` in `crates/isocosm-system/src/sys/generator.rs`, left unchanged and not re-checked.
- Done when: cargo 1.97.1 resolves the workspace (met 2026-11-02, above); the `needless_borrow` is re-checked or fixed.
- Needs: nothing for resolution (the Eidetic fix is `6bea2a3`); the shared MSRV policy (mere's family composition thesis brief) governs the qualification
- Rulings: -
- From: `archive_docs/2026-10-28/2026-10-17_private_pack_authoring_plan.md:30-33,195-200`

### CP3. Appearance preview and a real tileset
Two residues split out of the campaign-packs plan in the 2026-08-08 extraction: a pack appearance preview and a real tileset (shared with the gameplay roadmap's residue). They depend on which theory of appearance the VTT takes (ruled 2026-10-30, case 1019).
- Done when: not stated; owed.
- Needs: `board-on-isometer`'s stylesheet-versus-voxel appearance ruling, which is made (case 1019, 2026-10-30: "Voxel source, classes bind"). Whether the look editor's live preview (built, board plan Progress 2026-10-30) is this phase's appearance preview is not decided here.
- Rulings: -
- From: `archive_docs/2026-10-28/2026-08-08_extracted_receipts.md:24-26,32-34`

### CP4. Rulesets that may ship
Mark's ask to Massif Press on Discord (Lancer is Massif Press's) is not done, and it is Mark's to make. Doctrine Licensing 1 lists Lancer as qualifying "with attribution"; the ask is what makes the attribution and any further terms concrete. Each ruleset's license is checked per product before it ships in a pack, and its `license` and `credit` are declared in the pack manifest (CP1). The VTT's list of editions to play is `vtt-overlay` RS.
- Done when: not stated; owed.
- Needs: Mark (the ask); CP1
- Rulings: 40, 522, 541 (doctrine Licensing 1)
- From: `mesocosm/design_docs/archive_docs/2026-10-28/2026-09-22_sim_plan.md:864-869`

### CP5. Publishing `isocosm-system`
The authoring tool's optional git dependencies (`mere-source-edit` on branch main, and the `mark-ik/taplo` fork by revision) are outside `isocosm-native`'s closure but would block publishing `isocosm-system` itself. Nothing is owed unless `isocosm-system` is ever published.
- Done when: not stated; owed (only if `isocosm-system` is to be published).
- Needs: `campaign-retirement` R4
- Rulings: 917 (publishable crates)
- From: `archive_docs/2026-10-28/2026-10-17_private_pack_authoring_plan.md:76-78,174-183,274`

## Deferred and parked

- **Pack distribution over Stickleback**: waits on K0 and K1 and "does not drive them". Also the distribution half of the worldbuilding residue is not separately tracked. Waits on `session-network` K0, K1. From: `archive_docs/2026-10-28/2026-08-08_stickleback_migration_plan.md:55-57`; `archive_docs/2026-10-28/2026-08-08_extracted_receipts.md:24-26`.
- **A headed authoring surface**: no GUI; "GUI adoption" and broader product certification are not claimed. Durable history, crash-recovery guarantees and a serializable handle API are outside the pass (history is per process, bounded, default text-only). Waits on a GUI consumer, and on Knot or Woodshed as a "mature second consumer" that "can establish the next lifecycle need independently of Cosmograph's development schedule". From: `archive_docs/2026-10-28/2026-10-17_private_pack_authoring_plan.md:47-51,76-78`.
- **Save limits not qualified**: the final content check and rename is not compare-and-swap against an uncooperative writer; directory-fsync durability, ACL and xattr preservation and nonlocal filesystems are unverified; a lease from another host, or a PID reused by a live process (after a reboot, say), needs manual inspection and removal; when a third saver arrives while another reclaims, the restore step can still leave two holders; symlink manifests are inspected but not replaced. Waits on no plan; picked up if the tool is adopted beyond private use. From: `archive_docs/2026-10-28/2026-10-17_private_pack_authoring_plan.md:111-117,210-212`.
- **Publishing the taplo fork**: the fork is not registry taplo 0.14 and is not on crates.io; upstream master's 2025-05 to 2026-07 commits are not merged and upstreaming would rebase; the fork's formatter keeps comments and values in multiline inline tables but does not lay them out. Shared API extraction beyond the small `mere-source-edit` operation stays deferred. Waits on `campaign-retirement` R4 if `isocosm-system` is ever published (CP5). From: `archive_docs/2026-10-28/2026-10-17_private_pack_authoring_plan.md:174-183,274`.

## Questions for Mark

- **Authoring commands for terms**: should `pack-author` get structure-aware commands for manifest-level `license` and `credit`? The existing `set_generator_field` sets only `id`, `name`, `default_args`, `script` and `fixtures`; the new keys are reachable only by ordinary text edits, and `check` returns the typed manifest (blank terms refused by `validate`). The example packs' declared terms are asserted by the bundled-packs test. Wing rulings 623, 624 keep manifests in their original TOML or external JSON. From: `archive_docs/2026-10-28/2026-10-17_private_pack_authoring_plan.md:145-172`.
- **What an undeclared pack shows**: the VTT must decide what the table sees for a pack that declares no terms (a user-added pack may declare none), and where declared terms appear. Options named in the old plan: pack picker, compendium, campaign-open screen. From: `crates/isocosm-campaign/src/content/pack.rs:104-140`.

## Findings

- 2026-12-02: `founding/editions.rs` resolves a primary and additional pins.
  At assessment `ruleset::edition` retained only the edition key, Ars sheets
  and actions read the bundled core, and the effect registry loaded all installed
  packs. `native/pack/admission.rs` stages preview and acceptance for an entire
  adventure. Its legacy session handler and the shipping family endpoint both preview and admit adventures. At
  assessment `ruleset/ars.rs` identified library copies by vector index.
- 2026-12-02: `EditionPack::load` reads declared record files from a pack
  directory and hashes them with the manifest. `bundled()` discovers valid
  edition manifests in the active `packs` directory once per process. An
  author-supplied directory there with a unique ID and `[edition]` declaring
  `extends = "ars5"` is offered by the supplement picker after restart. The
  active root is the source checkout’s `packs` in development when an adjacent
  directory is absent, `packs` beside a standalone executable, or
  `Contents/Resources/packs` in a macOS bundle. `ISOCOSM_PACK_DIRS` is a generator
  and appearance path. Edition installation through the UI is open.
- 2026-12-02: `ars::policy` reads version-1 TOML `[[rule]]` and
  `[[reconciliation]]` rows from `[edition.records].options` in selected packs.
  Active executable amendments can replace apprenticeship spell levels,
  maximum virtue points or the first wound band. Each proposal names its
  field and supplies a checked integer. A reconciliation names the same field,
  a replacement integer and the full set of competing proposal IDs. The
  published options currently available to the GM are manual.

- 2026-10-28: nothing outside tests reads `license` or `credit`; the only use is the example-pack assertion in `crates/isocosm-system/src/tests/packs.rs`.
- 2026-10-28: `ContentPackManifest::validate` refuses a blank `license` or `credit` (`BlankTerms`) in `crates/isocosm-campaign/src/content/pack.rs`; the bundled packs under `crates/isocosm-system/examples/packs/` are `core`, `demo`, `watchtower`.
- 2026-10-28: the workspace toolchain is pinned to 1.99.1 (`rust-toolchain.toml`), so CP2's 1.97.1 resolution failure matters only to a consumer on the older cargo; the `needless_borrow` claim was not re-checked.
- 2026-10-28: the old campaign-packs decision 12 (spread as a DM-authority operation) is superseded by rulings 154 and 243.
- 2026-10-28: the pack-authoring plan's phases P1 to P8 are landed and are not carried; only its limits and deferrals are.
- 2026-11-01: edition packs (cases 1064, 1067) are the manifest's `[edition]` section, read by `isocosm_campaign::EditionPack` (`crates/isocosm-campaign/src/content/edition.rs`) and hashed with SHA-256 over the manifest and record files. The bundled ones are `packs/5e-srd` (CC-BY-4.0), `packs/pf2e-srd` (`LicenseRef-ORC`) and `packs/ars5` (CC-BY-SA-4.0, records only, no system yet); `.gitattributes` keeps `packs/**` LF so a pin is the same on every machine. The SRD items, bestiary and spells were JSON; the pre-commit pack rule (ruling 624, Method 10) refused them in a pack, so they are TOML now, converted by a round-trip-checked script (nulls dropped as absent options, challenge ratings as floats). No build or packaging step yet copies `packs/` beside a shipped executable.
- 2026-11-01: the founding record's `edition` is a pack set (`founding/editions.rs`): a bare key in older saves, reading as the edition's bundled pack, or the edition with pinned packs (id, version, hash) and an optional hybrid profile. A pin this host's bundled pack does not match is refused; pack transfer at join is not built.

## Progress

- 2026-12-02, CP6. Founding passes the GM’s edition and book pins through
  local and actor-backed quickstarts and generated preview acceptance. Ars
  character drafts, sheets, effect resolution, study and wounds read the
  campaign catalog. Earlier bare-edition saves still resolve the bundled base.
- The [pinned reviewed corpus](https://github.com/OriginalMadman/Ars-Magica-Open-License/tree/5384ec89ff2c9c201157b1df346f5d84b9452272/reviewed)
  has 58 distinct texts and 27,085 indexed headings. The 43 independently
  selectable fifth-edition books matched to the [publisher’s release list](https://www.atlas-games.com/arsmagica/openars)
  contain 22,384 sections. In 28 books, 1,804 sections expose the source lines
  giving Arts, level, range, duration and target. Variant spells, talisman
  effects and rituals keep their own section IDs and source context. `python scripts/index_ars_corpus.py --packs packs --check`
  verifies upstream blobs and generated pack files. A GM can open a selected
  publication, traverse its headings, and keep individual references in the
  family ledger. The saved locator includes pack ID, hash, record and section.
- Case 1284 adds 12 independently selectable historical reference books
  (three third-edition and nine fourth-edition), with 2,755 section locators.
  All 55 selectable publications now cover 25,139 sections. Each historical
  book is labeled by edition and supplies headings and source links.
- Cases 1281 and 1282 add the same saved choices to founding and the admitted
  GM's rule editor. The selected books *Legends of Hermes*, *Between Sand &
  Sea*, *Transforming Mythic Europe* and *Lords of Men* offer 22 individual
  manual options, including the two source-specific swarm entries. Matching
  amendments compose. Where enabled values disagree, save a winning
  proposal or use an exact selected reconciliation. The editor revalidates the
  configured catalog and current edition state before publishing a change.
- All eight spells in *Covenants*, chapter four, “New Spells” have typed
  learnable records alongside the twenty existing core spells. These eight
  have no automated casting procedures. The two native core casts still
  use their compiled procedures. Reference entries carry no executable rules.
- A library copy has its own identity. Older study records migrate against
  the original library order. The GM can associate a copy with an already
  admitted physical item and see its current site, pose and carrier.
  When the table selects *Covenants*, the copy’s GM card can draw its pack
  voxel art. Lending and interruption rules, laboratory work, body/site
  recipes and published and local generation choices remain open. Case 1283
  keeps ordinary guest content on the seat-disclosure path. H7d owns the
  physical-device join and rejoin gate for a guest missing a supplement.

- Windows verification of cases 1281–1284. The founding picker, rules engine,
  running GM editor, and campaign tests passed. Two GM windows editing the
  same table preserved the committed choice. A separate host installation
  loaded two authored wound amendments from disk, refused an unresolved
  save, and reopened the saved winner. With an exact reconciliation selected,
  the same damage produced a Light Wound where the base rule gives Heavy.
  The authored values were test inputs.
- The loopback guest ran in a separate process with only the base Ars edition
  installed. Its invitation let it select *The Invisible Glass-worker* from
  *Covenants*, and the host recorded the selection. The guest could not fetch
  the GM’s reference cards, complete spell or reference files, or a separately
  granted replica checkpoint. The desktop enabled *Swarms* and saved exactly
  one family entry. Replay and reopening the ledger restored the same rule.
  Captures and logs are under `testing/isocosm/ars-campaign-rules/`.

- Verification on Windows, 2026-12-02. The campaign, native, system, views
  and session library tests plus the selected integration tests passed
  (312 passed, five ignored). Three Python importer tests passed.
  The desktop reopened an admitted family ledger with the exact core and
  *Covenants* pins and followed six book controls to *The Invisible
  Glass-worker*. The rendered card showed its source lines, ReTe 4, Touch,
  Mom and Ind. Browsing added zero family records. The capture and ledger
  live under the workspace’s `testing/isocosm/ars-library/`. This run was
  on one Windows machine. Physical two-device rejoin remains open.

- 2026-10-28: cut from the private pack authoring plan, the extracted-receipts residues and the pack lines of the campaign retirement plan.
- 2026-11-01: edition packs, step 1 of cases 1064 and 1067: the loader, the subsystem registry (`founding/subsystems.rs`, decision points from the adapters' action groups) with the founding conflict check, the 5e SRD, Pathfinder 2e and effect records moved into `packs/` (`effects.toml` stays compiled), founding offering the bundled editions and pinning the chosen pack. Next: sending a campaign's packs at join, checked against the pins.
- 2026-11-02: CP2's cargo 1.97.1 blocker cleared: `cargo +1.97.1 metadata --format-version 1 --offline` exits 0 from the root, Eidetic `6bea2a3` being in the pin (closure round, Mark: "Apply all"). The `needless_borrow` stays unchecked.
