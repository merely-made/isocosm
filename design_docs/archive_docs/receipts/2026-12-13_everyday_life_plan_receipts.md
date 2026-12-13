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
