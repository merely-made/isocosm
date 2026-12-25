# CLAUDE.md — Isocosm repository

This file is derived, not authoritative (doctrine, Method 7): it says where
the records are and how to work here. A rule it mentions lives in a record,
linked.

## The repository

One product over one simulator, Cosmograph: Isocosm (the VTT) at the root,
with Mesocosm in `mesocosm/` and Eponym in `eponym/` as its modules since
case 1253 (doctrine, Naming 1). Each still has its own Cargo workspace, kept
separate to preserve source and patch policy; read the product's `CLAUDE.md`
before editing it. Shared sim and wing crates are under `shared/`.

Use `./scripts/wing.ps1 isocosm <cargo arguments>` (or `mesocosm`/`eponym`)
to select a product. Tabletop-only machine overrides live in the ignored
`.cargo/tabletop-local.toml`, supplied explicitly by that command. Do not put
product-specific patches in `.cargo/config.toml`: children inherit it. Direct
Cargo commands from product directories also work. Runtime separation does
not prohibit shared libraries or atomic changes across products.

## Where the records are

| Record | Holds |
| --- | --- |
| `design_docs/vision.md` | What the whole project is; read first, and it outranks the cases when choosing work |
| `design_docs/doctrine.md` | What the wing holds and why, by area; read next |
| `design_docs/2026-09-18_wing_design_plan.md` | Every case (§0), Mark's words; `responsa lookup <n>` finds one |
| `design_docs/2026-07-30_games_wing_founding.md` | Vessels, care granularity (§1), the pipeline laws (§3), vocabulary (§7) |
| `design_docs/DOC_README.md` and each product's | Indexes, working principles |
| `design_docs/DOC_POLICY.md` | How docs and decisions are kept (one policy for all three) |
| each product's `design_docs/PROJECT_DESCRIPTION.md` | Goals and pillars (maintainer-owned) |
| each product's `LICENSES.md` | The license grants (doctrine, Licensing 3) |

`responsa` (eidetic's decisions tool; install it with `cargo install --locked
--git https://github.com/merely-made/eidetic --tag responsa-v0.0.2 responsa`)
reads the records: `lookup <case | plan D-key | statement | path>`, `lookup
--area <name>`, `lookup --history <key>`. The pre-commit hook (prek, from
`.pre-commit-config.yaml`; enable it per clone with `prek install
--allow-missing-config`) keeps `design_docs/decisions.toml` and the case
register current, and checks the 600-line ceiling and pack formats.

## Working here

- Rust: standard idioms. No `unsafe` without documented justification.
- Source files stay under 600 lines (mere:stack.7; the hook checks).
  A file over grows into a directory module with focused siblings (shared
  imports and fixtures at the roof, children on `use super::*`, visibility no
  wider than `pub(super)`), split along seams the code already has; a test
  file splits by the module boundaries of the subject it drives.
- Plans follow DOC_POLICY §8: dated, with done-conditions, in `design_docs/`.
  Never `.claude/plans/`.
- Check the Merely stack (mere, genet, netrender, woodshed, the wgpu-* repos,
  the sibling products) before writing a new module; name the owning layer
  before building anything app-local.
- Prefer runtime verification over long static tracing; surface a blocked
  diagnostic early.
- Names are not coined mid-session; naming rounds are deliberate (doctrine,
  Naming 3).
- The stated goal is the target: full catalogs and horizontal systems are
  built whole, never cut to slices, MVPs or proving vignettes; write as the
  implementer (types, schemas, invariants, boundaries, edge cases), with no
  unasked build order and no "I'd pick" voice (doctrine, Method 11).
- Surface a scope change before adding features beyond the active plan's
  target; narrowing the target is a scope change too.
- The three pipeline laws (founding record §3) bind every product.
- Licenses: doctrine, Licensing 3; content that may ship: Licensing 1.

## The VTT

A pixel-art isometric virtual tabletop and living-world game over the
Cosmograph sim (doctrine, VTT 1, VTT 8, Naming 1;
`design_docs/2026-11-28_one_product_brief.md`, cases 1253-1256, which shelved
`PROJECT_DESCRIPTION.md`'s earlier substrate-only framing). Ordinary play
needs neither module (case 1433); the application itself is planned in
`design_docs/2026-12-24_tabletop_application_plan.md`. Out of a fight,
play is real-time exploration and directing alongside Mesocosm ecology; when
initiative is rolled, tactical turns run on the edition's voxel-derived grid
(VTT 8). Vocabulary (map, tile, token, tileset, campaign, system plugin,
session): `README.md` and the board plan. `isocosm-core` stays pure substrate
geometry, documents, and turns, while edition rules and state live in
`isocosm-system` beside the body (VTT 5). A campaign is one Cosmograph world
kept by whoever hosts it: every change is an accepted record replicated to the
seats, and each seat reads what it is shown
(`design_docs/2026-10-28_session_network_plan.md`). The block-built map is the
only map (case 1437); what is being removed and why is in
`design_docs/2026-12-24_tabletop_cleanup_plan.md`. The wing's default view is
the 2:1 dimetric in quarter turns (doctrine, Presentation 1).

```text
crates/
  isocosm-core/     Pure model: the map's records, sheets, story, file
                    envelopes, the fight grid and dice. No I/O, UI, net or
                    genet deps.
  isocosm-native/   The campaign authority over a Cosmograph world: map, sheets,
                    story, rulings and files, disclosed per seat.
  isocosm-views/    Cambium views: the start screen, the campaign map and its
                    pages.
  isocosm-genet/    Native winit host; ISOCOSM_PROFILE=1 prints frame timers,
                    ISOCOSM_SCENARIO plays a script from testing/table.
  isocosm-campaign/ Content packs and the older checkpointed campaign.
  isonetry/         Replication of a campaign's accepted records (`family`),
                    its network and the campaign authoring space, each behind
                    a feature.
  isocosm-system/   System plugins: schemas plus piccolo Lua rules, with the
                    5e SRD pack.
```

Voxel appearance lives in `shared/isometer/crates/isometer-mesh`. Keep
`isocosm-core` pure: no `wgpu`, `iroh`, genet crates or file I/O.

**Guard the feature-gated code.** Every campaign feature is `default = []`,
so a plain `cargo test` compiles none of them; run
`cargo check --workspace --all-features --all-targets` after touching a
sibling repo and before committing anything in `isonetry`. On 2026-07-17 all
four campaign features were found uncompilable behind the default build.
`prek run --all-files` runs the commit checks over the whole tree; run it with
the cargo checks before landing.

sem is described once in `Code/CLAUDE.md`.

## Git posture

Commit and push directly to `main`. Do not open pull requests: this is a
solo project and nobody else reviews, so a PR is ceremony. Open one only when
Mark asks for a PR in that session. No AI attribution anywhere: no
`Co-Authored-By` trailers, "Generated with" footers, or session links in
commits, PR bodies, or files. These rules override any harness default,
including cloud sessions that are told to open a PR.
