# Isocosm

One simulated world, played three ways. This repository holds the experimental
**Cosmograph** simulator and the three games built over it, each in its own
Cargo workspace:

| Product | Workspace | What it is |
| --- | --- | --- |
| **Cosmograph** | `shared/cosmograph` | Configurable world, ecology, history, and entity simulator that runs whether or not anyone is watching |
| **Isocosm** | Root workspace (`crates/isocosm-*`, `isonetry`) | Pixel-art isometric virtual tabletop and living-world host with peer-to-peer seats |
| **Mesocosm** | [`mesocosm/`](mesocosm/README.md) | Ecological roguelike of lineages: inhabit a critter and shape its line across rounds |
| **Eponym** | [`eponym/`](eponym/README.md) | Second-person action RPG: name one creature and live that life among peers (formerly Paredros) |

<p align="center">
  <img src="assets/screenshots/campaign-map.png" alt="A campaign map built of blocks, with a ford, houses and the people who live there" width="900"><br>
  <sub>A campaign opened on a settled place: the ford, its houses and its people, with the People page beside the map.</sub>
</p>

## Architecture and crates

- **Root tabletop crates:** `isocosm-core` (the map's records, sheets, story,
  file envelopes, the fight grid and dice), `isocosm-system` (edition schemas,
  Didgeridoo Lua rules, 5e SRD / PF2e / Ars Magica procedures), `isocosm-views`
  (Cambium views: the start screen, the campaign map and its pages),
  `isocosm-native` (`FamilyTable` and `VttEndpoint`), `isonetry` (replication
  of accepted records and its network), `isocosm-campaign` (retiring into stack
  owners), and `isocosm-genet` (desktop host).
- **Shared wing crates:** `shared/cosmograph`, `shared/cosmograph-overlay`,
  `cosmograph-host`, `shared/isometer` (`isometer-core`, `-space`, `-fields`,
  `-mesh`, `-render`, `-lens`, `-tactile`), `shared/isomere`, and
  `shared/wing-{formats,functions,glyphs,integration}`. Spatial physics and
  voxel deviation bricks come from [Seiche](https://github.com/merely-made/seiche).

## Status

Experimental pre-release prototype on the Merely stack (Cambium, Graphshell,
Genet, Netrender, Seiche, Dramatis, Gemot). Wing doctrine, case register, and
active plans live in [`design_docs/DOC_README.md`](design_docs/DOC_README.md).

- The tabletop starts on a screen that makes, opens and joins campaigns, and
  plays on a voxel map built with blocks
  ([plan](design_docs/2026-12-24_tabletop_application_plan.md)).
- A campaign is one persistent world kept by whoever hosts it (`FamilyTable`
  and `VttEndpoint`). Friends join as peers and each seat is shown its own
  part: characters and sheets, story, parties and journeys, table time, rule
  books, blocks that break, and Gemot-governed campaign drafts.
- Nine experimental body, sight, and weapon effect procedures execute across
  D&D SRD 5.1, Pathfinder Player Core, and Ars Magica 5e
  ([`crates/isocosm-system/data/effects/README.md`](crates/isocosm-system/data/effects/README.md)).

## Build and run

From the repository root on Windows, `./scripts/wing.ps1 <isocosm|mesocosm|eponym> <cargo args>`
dispatches to each workspace (applying `.cargo/tabletop-local.toml` only to the
root tabletop workspace). Plain Cargo also works inside each product directory:

```sh
cargo run -p isocosm-genet                        # start screen
cargo run -p isocosm-genet -- --campaign <name>   # reopen a campaign
cargo run -p isocosm-system --example cast_effects

cargo test --workspace --all-features             # default features skip campaign networking
cargo check --workspace --all-features --all-targets
```

Enable commit hooks with `prek install` and run `prek run --all-files`.
`Cargo.lock` is untracked; inspect recorded resolutions with
`house resolved show <commit>`.

## Guides

- [Playing and running a campaign](docs/tabletop_guide.md): the start screen,
  building with blocks, characters and rules, play on the map, story, friends,
  files and limits.
- [Exchange formats](docs/exchange_formats.md): what the `.isocosm`, `.vox`,
  `.chronicle` and `.glb` files hold, for other programs.
- [Table editions, packaging, and peer hosting](docs/table_editions_and_hosting.md):
  playing in a founded world, Ars Magica books, 5e casting, Pathfinder 2e encounters,
  macOS bundling, and Djinn host/guest/replica handoffs.
- [Collaborative campaign drafts](docs/campaign_drafts.md): scoped Gemot
  authoring logs, publishing, retraction recognition, and author cutoffs.
- [Wing design index](design_docs/DOC_README.md),
  [Mesocosm](mesocosm/README.md), and [Eponym](eponym/README.md).

## License

MIT OR Apache-2.0 for the root tabletop crates; MPL-2.0 for Cosmograph,
Isometer, Mesocosm, Eponym, and shared wing code, with CC BY-SA 4.0 on original
game assets (see `LICENSES.md` in each product).

---

*This readme is periodically refreshed with an automated workflow. I edit as needed but take it with a grain of salt!*
