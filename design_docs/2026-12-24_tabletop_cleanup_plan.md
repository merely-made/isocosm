# Tabletop cleanup

**Status · 2026-12-25:** landed, K1 to K7. What the audit found and this plan leaves is under Findings as Open. Rulings 1437 (the voxel map is the one map) and 1438 (a saved world is a `.cosm` file) settled K6 and K7.

**For:** one consistent tabletop under the [application plan](2026-12-24_tabletop_application_plan.md): code left by earlier migrations removed, one way of doing each thing, the interface in the player's words, and exchange files other programs can read and write. An audit of the root workspace on 2026-12-24 produced the list; each item is sorted below as delete, merge, wire up or keep.
Not here: new features, the simulation, and Mesocosm and Eponym.

## Constraints

- Nothing a saved campaign needs is removed: a `.family` file written by any committed build still opens, and is renamed to `.cosm` when it does (1438). Saves of the flat board are not kept (1437).
- A removal lands with its tests, its documentation and its `SOURCE-NOTICES.md` rows in the same change.
- Code a ruling asks for but nothing yet calls is wired up or stays listed here; it is not deleted without the ruling changing.
- No second implementation is added to replace one being removed.

## Phases

### K1. Exchange files
One codec for each format, a written description, and files that say where they came from.
- `.vox` is read and written by `isometer_mesh::vox` alone; `bake::load_vox` uses it and `dot_vox` is gone. Axes keep their hand (file `(x, -z - 1, y)`), a missing palette is MagicaVoxel's default, hidden nodes and layers and later frames are left out, and large shapes are split into models of 256.
- `.isocosm` carries the producer and the content packs it draws on with their license and credit lines; a character's journal has one shape (`journal.entries`, `journal.links`); the body fields nothing read are gone; an older or newer version is refused by name.
- A whole region is offered only in the forms that can be made from it: `.vox` always, a map file when it fits the 512-foot limit.
- The `.glb` export writes the look's colours and a matte material itself.
- One base64 implementation and one file-name rule.
- [docs/exchange_formats.md](../docs/exchange_formats.md) describes every file.
- Done when: a file written by the app is read back identically, a `.vox` made in MagicaVoxel arrives the right way round, and the reference matches the code.
- Open: whole-region ground that can be brought back in; a body's exact shape into a world without its lineage; Mesocosm and Eponym reading these files.

### K2. Dead code
Removed because nothing reaches it and no ruling asks for it.
- The earlier iroh session bridge in the desktop app and `isonetry` (`net.rs`, `net/`, `iroh_link*`, the `iroh` feature and its examples). Friends connect through the stack (`family_network/reach`).
- The governance overlay in the views, whose state only tests set.
- Constructors, bench variants and guards without callers in `isocosm-native`; `narrate.rs` and the two-dimensional sight rules in `isocosm-core`; `content/construction.rs` in `isocosm-campaign`; the Lua world-emission hooks in `isocosm-system`.
- Unused dependencies, style rules, re-exports, scripts and images.
- Done when: `cargo check --workspace --all-features --all-targets` is clean of unused-item warnings in the root crates, and the line count of the root workspace has fallen by what was listed.

### K3. One vocabulary
- Encounter actions and cards are named for the encounter, not for Pathfinder (`vtt.encounter-*`, one board prefix), since every edition uses them.
- Messages say GM. Seat cards show names, not participant numbers. Region is the word for a part of the map.
- One `Edition` type and one list of editions; section keys are constants declared once.
- Words on screen are written at their source; the after-the-fact rewriting in `vtt_page/words.rs` and behaviour that depends on a message's wording are removed.
- Done when: no player-facing string carries an identifier, a number standing for a person, or another edition's term, and no code branches on message text.

### K4. Stale assumptions in the app
- The start screen appears unless a campaign or a network seat was named on the command line.
- A campaign keeps the name it was given; the file is named for it.
- The map follows the window's size.
- The limit on friends at one table is counted and enforced.
- One place decides where campaigns, exchanged files and saved codes live on each system.
- Done when: each is covered by a test or a scenario.

### K5. Documents
`CLAUDE.md`, the README, `DOC_README.md`, the crate READMEs and descriptions, and the board, overlay, retirement and session plans say what the code does. The guide for players is [docs/tabletop_guide.md](../docs/tabletop_guide.md).
- Done when: no document names a file, crate, feature or command that is gone.

### K6. One map
The voxel map (`table_map`) is the tabletop's map (1437). The scene board, the flat board behind it and everything that serves only them are removed.
- Founded worlds open on the voxel map from the start screen, beside blank campaigns: Mill Ford and every world `founding` makes, at the cell size the founding gives them. The founders stand where the founding put them and are moved by the map's own actions.
- Removed after that: the scene board and flat board screens and panels (`scene/`, `board.rs` and what only they call), `maps/*.json` and `campaigns/*.redb` saves and their code, the earlier session protocol and reducer in `isonetry`, the lift from a site to a board (`isonetry::lift`, `native::standing`), the tests that drive only these, `isocosm-graphshell`'s fixture endpoint, `CampaignMap` (retirement plan R2a), and the parts of `isocosm-core` (grid, iso, path, template, turn, event, map) nothing else uses.
- The environment-variable self-tests are deleted with the application fields that exist only for them; scenarios under `testing/table` cover the application.
- Done when: one map surface remains, nothing in the workspace builds the other, a founded world is opened, built on and played from the start screen, and no self-test switch is read.

### K7. One extension
A saved Cosmograph world is a `.cosm` file (1438).
- The tabletop writes `<name>.cosm` with `<name>.cosm.history` and a lock file beside it; the extension is one constant (`isocosm_core::table_files::WORLD_FILE`) and the endings are `isonetry::family`'s.
- Opening a `.family` campaign renames it and its history; the start screen lists both until then.
- Friend copies, examples, scripts, tests and documents use the new name.
- Done when: no code or document names `.family` except the rename, and a campaign saved before the change opens, is renamed and plays.
- Open: Mesocosm and Eponym saves take the extension under their own plans.

### Kept
- `campaign_secrets` (D4) and campaign governance events (D14, D15): ruled, not yet called by the app. Wire up under the session network plan.
- `pack_author`: a deliberate authoring tool.
- The chronicle's earlier readers (ruling 1040) and `MESOBODY`: the wing's formats, not the tabletop's.
- The whole-file reader for `.family` ledgers: committed builds wrote that form.
- `FAMILY_FORMAT_VERSION` stays 1. This session changed how a record's bytes are packed, and the reader accepts both packings; raising the number would refuse every campaign already saved. Builds that cannot talk to each other are told apart by the version in a friend code (`share/codes.rs`).

## Findings

- 2026-12-24. The earlier `.vox` writer and both readers swapped y and z without negating one axis, which mirrors the model; `bake::load_vox` also read the palette one slot off. `make_hood.py` was written against the mirror and is corrected with its asset.
- 2026-12-24. `Shape::Box` excludes its far corner (`isometer-space/src/edit/shape.rs`). Two test fixtures built walls of no thickness and passed for that reason.
- 2026-12-24. A campaign's name lived only in its file name, lowercased with punctuation replaced, so "Goblin's Road" came back as "Goblin S Road" (`isocosm-genet/src/start.rs`).
- 2026-12-24. Any command-line argument, including `--persona`, suppressed the start screen.
- 2026-12-24. A quick-start genesis declared no voxel templates, because `Templates::declare` required a generator founding record; `Templates::declare_footprint` declares them from the footprint alone.
- 2026-12-24. The map built its renderer bricks under the historical cap of 2,047, which a 128-foot view of 4-inch cells exceeds; it now sizes them to the card (`table_map/scene.rs`).
- 2026-12-24. A saved copy of a structure carries no cell size, so it changes size between worlds of different cells. Open.
- 2026-12-24. Building near someone could leave them unable to move: a roof over a standing character changed which clear space their cell belonged to, and the place the game held for them stopped matching. An edit now stands such a character again where they are (`native/map_people.rs`, `keep_standing`), and an undo entry is the edit's own, not the last one written.
- 2026-12-24. `isocosm-native` did not compile without its `endpoint` feature: `native/map_people.rs` and `native/map_moves.rs` use `isocosm-core`, which was optional. It is a plain dependency now.
- 2026-12-24. The desktop app subtracted the flat board's 228-pixel side panel from the window's width and the map added it back (`table_map/pointer.rs`). The map takes the window's width.
- 2026-12-24. The look designer (a layer per slot, colours from swatches) was reachable only from the flat board, and a character on the campaign map had one of eight fixed looks. It is on the People page now. A character's tags are written once in the world, so what was changed from the starting look is a dated record about the character (`native/appearance.rs`), set by `vtt.map-appearance`.
- 2026-12-25. A map with number keys does not read back inside a flattened or tagged record, which is how the `.isocosm` envelope holds its asset. `TokenAppearance` writes its colour indexes as strings itself (`isocosm-core/src/appearance.rs`).
- 2026-12-25. A pack's class names a display style, and nothing on the campaign map applies it. Open.
- 2026-12-25. An item sort's `materials` list was read by nothing; an item's stated material now applies only when its sort lists it.
- 2026-12-25. A test wrote a campaign file when `ISOCOSM_BOARD_READY` or `ISOCOSM_BOARD_FIXTURE` was set, for the self-tests that are gone (`isocosm-native/tests/ruleset_world/board.rs`). Removed.
- 2026-12-25. The views reworded the authority's titles before showing them (`isocosm-views/src/vtt_page/words.rs`: "Native operation authoring" became "World tools", "Seat cut" became "Your seat"). The guides used the authority's words and so named pages nobody saw. The authority now says the shown words itself.
- 2026-12-25. Cosmograph's own refusals say "native" and "disclosed" (about 380 strings in `shared/cosmograph`). They reach the status line, so `plain_words` still drops those two words there and in stored story notes, and nowhere else. Open: whether the simulator's refusals should be worded for players at all, or mapped to the VTT's own.
- 2026-12-25. Cards still carry values meant for programs (`Native body`, `Library copy`, `Physical item`, `Carried by`, `Site`, `Participant`), which the views hide by label. Open: they belong in a card's structured value, as the sheet and fight views already are.
- 2026-12-25. Built and tested, and called by nothing in the app: `isonetry::campaign_moot` (Gemot governance of a campaign), `isonetry::campaign_secrets` (Murm group membership for a secret's audience), `campaign_space::counters`, and on the fight grid `Lattice::distance3`, `Lattice::level_of`, `emanation` and `path_to`. Kept; each is a connection still to make. Open.
- 2026-12-25. Asking the compiler what is unreachable only works when types reached through another type's fields count as reached; a first pass that went by names alone would have removed `FilesUi::take_request`, which the app calls through `UiState`.
- 2026-12-25. Two types are named `Edition` in `isocosm-system`: `active_effects::Edition` (all three editions, saved by name) and `lattice::Edition` (the two with square-grid rules). `isocosm-native` passes `Option<lattice::Edition>` with `None` standing for Ars Magica, and places an Ars fight on the 5e lattice. Making them one type meant deciding what cover, falls and jumps are for Ars Magica on a grid. Ruled 2026-12-25: Ars Magica reads the grid the 5e way until it has rules of its own. Closed.
- 2026-12-25. Identifiers named for the flat board still label parts of the campaign map: `board_root`, `board_css`, `BoardSource`, `BoardProducer`, the `vtt-family` style class, the probe screen `"board"`, `TokenAppearance` and `TokenBodies`. New names are a naming round (doctrine, Naming 3), not a rename made in passing. Named 2026-12-25; see Progress. Closed. Left over: `isocosm_core::Look` (how a character looks) and `isocosm_native::map::Look` (where a seat's map is looking) are two types with one name in neighbouring crates. Open.
- 2026-12-25. Found by the audit and left as they are, each needing a change to what a campaign stores or to the rules engine's input rather than a removal. Open.
  - The game's version number counts features (1 to 19) and is inside the bytes the campaign's hash covers.
  - A blank campaign founds with a made-up 4 by 3 map and one storylet, because `Content::validate` requires a starting map and a final storylet.
  - Seats are optional in a campaign's records, though every campaign founded now has them.
  - The rules engine takes a `MapDocument`; `ruleset::State::map` builds one with every token at the origin to feed it.
  - Movement and terrain edits each have two paths in `isocosm-native` (`native/movement.rs` and `map_moves.rs`; `physical_map` and `map/works`).
  - Grid calibration is optional (`cells_per_square`), though cells are always one size.
  - Buttons, rows and status lines are written separately in `table_map/page.rs`, `start.rs` and `vtt_page.rs`.
  - `isocosm-system` keeps `effect_catalogue` and the Pathfinder Lua skeleton with its travel hooks, which no shipped pack uses.

## Progress

- 2026-12-24. K1 landed, with the first K4 items (start screen, campaign names).
- 2026-12-24. K6, first half: a quick-start world founds as a campaign (`founding::Quickstart`) and is offered on the start screen. Reach, sight, step, headroom, the view window, the camera, tools, pieces and labels take the world's cells per foot, so Mill Ford's 4-inch cells are built on and walked in feet. The switch that put a founded world on the scene board is gone (`table_board.rs`, `family_ground.rs`, `TableBoard`). `testing/table/a-settled-place.scenario` plays it.
- 2026-12-24. K6, the desktop app: the flat board's routing, panels, saves and generators, the earlier session bridge and the self-tests are gone from `isocosm-genet` (24,000 lines to 12,000). `FamilyTable::open` opens a saved campaign; seating a table from a founded world is test code (`bench.rs`).
- 2026-12-24. K6, the views: `isocosm-views` holds the start screen, the campaign map and its pages, the encounter picture, forms and the stylesheet those use (29,000 lines to 12,000). `UiState` has 20 fields where it had 151. The crate no longer depends on `isocosm-native`, `isonetry`, `cosmograph`, `sceno` or `muniment`.
- 2026-12-24. K6: `isocosm-graphshell`, whose endpoint served a fixture of the flat board, is removed. The table's cards reach Graphshell through `VttEndpoint` in `isocosm-native`.
- 2026-12-25. The look designer is on the People page for a new character and for one already on the map; the look is kept by the authority, drawn on the map, written into `.glb` and `.isocosm` files, and copied to a stand-in. The looks offered come from the packs.
- 2026-12-25. K2, the network crate: the earlier session layer is gone from `isonetry` (`protocol`, `session`, `native_table`, `lift`, `mode_game`, `source_time`, `sim`, `iroh_link`, their examples and tests, and the `vtt` and `iroh` features; 14,000 lines). It holds `family`, `family_network` and the campaign authoring space. The seat record the desktop app stores (`PeerParticipant`) is the app's own type, written as before.
- 2026-12-25. K2, the lower crates: what nothing reaches, counting a crate's own tests and tools as users, is removed from `isocosm-native` (founding entries and per-table accessors without callers, four transition validators), `isocosm-system` and `isocosm-campaign` (with `content/construction.rs`, which nothing called, and its `wing-functions` dependency). In `isocosm-core` the flat board's event model, turn list, scene narration, flat templates and drawing helpers are removed with their tests; `MapDocument` no longer carries appearances or stances.
- 2026-12-25. K5: the README shows the campaign map and describes the crates as they are; the hosting guide names the pages the app shows; `CLAUDE.md` describes the campaign as accepted records replicated to seats.
- 2026-12-25. K3: the offers every edition shares are named for the encounter (`vtt.encounter-start`, `-join`, `-include-`, `-exclude-`, `-confirm`, `-cancel`, `-end`, `vtt.end-turn`, `vtt.board-move-`), with one card prefix (`encounter-roster:`, `encounter-site:`, `encounter-board:`) and badge `encounter-board-v1`. Offers that are Pathfinder's alone keep `vtt.pf2e-`. A move on the grid says Stride only in Pathfinder.
- 2026-12-25. K3: messages say GM. Seat cards name people (the kept name, else "Player n"). The roster says region.
- 2026-12-25. K3: pages and cards carry the names players see at their source (`Table`, `Journeys`, `Overmap`, `Knowledge`, `Adventures`, `World tools`, `Characters`; `Your seat`, `What you know`, `Map scale`), and the authority's strings no longer say native, disclosed, payload or projection. The views' name tables are gone.
- 2026-12-25. K3: nothing branches on a message's words. A sheet lists the offers that are GM changes (`SheetView::changes`); an accepted action leaves the status line empty; a refusal is worded where it is made.
- 2026-12-25. K3: the campaign section key and the game section key are each declared once (`founding::CAMPAIGN_SECTION`, `endpoint::MODE`) and used by name in the app, the tests and the examples.
- 2026-12-25. K4: a full table is refused by the stack. The host passes the number of friends seated to the stack's admission (`reach::admit`), whose limit is `invited::MAX_SESSIONS`; it was passed 0, and a ninth friend was admitted and then dropped. The map already follows the window (`map_size`, covered in `table_map/tests.rs`).
- 2026-12-25. K4: a saved code or invitation goes to the exchange folder through `exchange::write`, which never replaces a file; it went to Downloads under a fixed name.
- 2026-12-25. K3: the names chosen in the naming round are applied: `app_root`, `app_css`, `MapSource`, `MapProducer`, `Look`, `LookBodies`, and the style class `vtt-table`. The probe's `board` screen, which meant nothing loaded yet, reads `waiting` like the other such state; `start` already names the start screen.
- 2026-12-25. K3: one `Edition` type (`isocosm_system::Edition`: 5e, Pathfinder, Ars Magica). The grid-only type is gone, and with it the `None` that stood for Ars Magica in `isocosm-native`. Ars Magica reads diagonals, cover, falls and jumps as 5e does, and is placed as before. World-effect records stay with the two editions whose packs carry them (`ruleset::world::edition`).
- 2026-12-25. K4: campaigns live in the `Isocosm` folder in documents, the folder exchanged files use, as ruled 2026-12-25. `boot::campaign_folder` is the one place that decides, for the start screen, the Files page and saved codes; a `campaigns` folder beside the app still takes its place when there is one. A campaign file put in the folder is on the start screen, so bringing one in from the Files page is gone (`FileRequest::CopyIn`), and the Files page no longer lists campaigns. Campaigns an earlier version kept in the application folder are moved on start (`exchange::gather`), never over a file already there. What sharing keeps for a table (identity, invitations, a joined table's copy) stays in the application folder.
