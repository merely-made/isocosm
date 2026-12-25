# Everyday life checks

## 2026-12-13

Isocosm `45a881c6`, with local records being edited. From
`shared/cosmograph`, `cargo test --offline --test society_goals --test telling -j 3`
passed five goal tests and four telling tests. Existing unused-manifest
and dead-code warnings. Local analysis in
`Code/testing/isocosm/everyday-life-2026-12-13/`:

- Linked `acts.rs` with rustc to the resulting debug Cosmograph library.
  A fresh `quickstart::session("mill-ford", 42, Execution::Individuals)`
  per run. All ordered pairs of distinct founders × required milling grade
  1–3, danger 0, share 2, danger cap 1. One branch uses `Social::Consider`,
  another starts afresh with `Form`, then `Exercise` only when formed.
  Of 90, 20 accepted and 70 refused in Consider; zero new agreements.
  Form made 20, each exercised once. Every verdict agreed with held
  grade ≥ requested grade in this set. The probe did not check production.
- For all four initial tenancies, both parties and one outsider per
  tenancy × four EndReason values. All 32 party requests succeeded and
  their repeats failed without another deed. All 16 outsider requests
  failed without changing the home or adding a deed. Each successful
  closure ended the tenancy without a change of resident site. All eight
  WorkDone closures had zero recorded exercises.
- `read_words.py` checked the SHA-256 in Soothsayer `5b78430` against the
  local Open English Wordnet 2025 archive, then looked up the lowercased
  Rust spellings, without splitting compounds. Of 40 EffectKind variants,
  13 had zero exact verb matches, three one, 24 multiple. Carry had 40,
  Keep 22, Transfer nine. This measures name ambiguity, not concept coverage.
- `Mill-Ford.html` embeds the recorded rows. English definitions and
  derivational links use OEWN and Princeton WordNet with attribution.
  The loans, possible ambitions and two language histories are explicit
  design contrasts. `check.cjs` exercised 388 control combinations and all
  six views at desktop and narrow widths in headless Chrome. The checks
  cover page mechanics, not the validity of every proposed interpretation.

## 2026-12-24

Isocosm `b65c2ae9` (fast-forward from `96fb78a2` changed only the Mordial
plan; same Rust sources). From the checkout root with the checkout's normal
target, `cargo test --offline --manifest-path shared/cosmograph/Cargo.toml --test society_goals --test telling -j 3`
passed five native goal tests and four telling tests. Existing compiler
warnings. These exercise real accepted acts, explicit participation and
knowledge boundaries, not autonomous requests or a working quest UI.

Local `Code/testing/isocosm/2026-12-24-eponym-quests/acts.rs`, linked with
rustc against that build's Cosmograph library. Each branch starts afresh
from `quickstart::session("mill-ford", 42, Execution::Individuals)`.

- Each of four initial tenancies, each party separately: all eight
  `Social::End` requests with `WorkDone` succeeded with zero exercises.
  Eight repeats failed without a second deed. Four attempts by nonparties
  failed, leaving the agreement standing and deed count unchanged.
- All 30 ordered pairs of distinct founders: `Social::Form` for milling
  grade 1, danger 0, share 2, danger cap 1. Ten formed; twenty did not.
  Exercising each formed agreement once recorded one exercise and added
  one deed. The tick, sites, spreads and projects compared equal before
  and after each exercise. This checks those fields, not the entire state.
  The Eponym vocabulary weights a performed deed separately; this run
  used Mill Ford, not Eponym's client or its weights.
