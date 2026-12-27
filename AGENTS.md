# AGENTS.md

Unit-scale constants: SI/binary byte sizes and exact time durations, one
home (`units::bytes`, `units::time`). Created from the 2026-12-26 survey:
unit literals are re-derived in src code of a dozen-plus estate projects
(~400 sites) — `ferro/crates/wasm-host/src/sandbox.rs:6` (`100 * 1024 * 1024`),
`ai-memory/crates/ai-memory-workstream/src/transcript.rs:27-31`,
`ironclaw/src/tools/wasm/wrapper.rs:402`, `pdfcraft/xtask/src/demo_pdf/pdf.rs:78`
(`86_400` day math). Leaf crate (L0): zero deps, `no_std`, no unsafe,
tier-A lints.

## The contract

- One concern: unit-scale **constants**. Do not grow the API: no
  formatters ("1.5 GiB" strings), no parsers, no dimensional analysis,
  no generic `Quantity` types, no checked-cast helpers. Sites that need
  those build on these constants; the helpers do not live here.
- Every constant is **exact by definition** and its doc comment states
  the provenance (SI/IEC prefix, IAU Julian year, Gregorian 400-year
  cycle). Never add a measured/rounded value (`9.80665` standard
  gravity is exact-by-convention; a measured `g` is not welcome) without
  a survey note stating who consumes it.
- Refused by design, absent on purpose: `MONTH` (ambiguous 28–31 days),
  bare `YEAR` (call Julian or Gregorian-mean), bits (bytes only —
  bit-tier constants invite `KB`/`Kb` confusion). `usize` mirrors exist
  only as the `limits` module, with the loud-const-overflow rationale
  (0.2.0): never `as`-cast the `bytes` consts to usize at call sites —
  switch the import instead.
- Money is owned by `decimal-money`; calendar dates by `civil-date`;
  physical constants have no tier here until EP-3 evidence (≥3
  consumers) exists — the survey found zero duplication as of
  2026-12-26 (see estate-registries ideas entry).
- Do not add dependencies (runtime or dev): tests are const assertions
  plus integer arithmetic from core. This crate is a leaf every repo
  can adopt.
- Do not weaken inherited lints; `#[allow]` needs a one-line justification.
- CI pins rust-kit@`d4917eaa` (kit-v1, tier b); no miri/kani jobs — pure
  consts, nothing to interpret or model-check; the const assertions in
  `tests/definitions.rs` are the executable spec.
