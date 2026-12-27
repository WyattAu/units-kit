# Changelog

All notable changes to units-kit. Format: Keep a Changelog; versioning: semver.

## [0.2.0] - 2026-12-27

### Added

- `units::limits`: `usize` mirrors of the byte-size constants for
  limit-style call sites (`const MAX: usize = 100 * limits::MIB`). On
  64-bit targets exact; on narrower targets oversized constants fail
  const-evaluation at the use site — loud by design, never silently
  truncated. Supersedes the 0.1.0 "no usize variants" refusal: the
  adoption sweep showed limit sites are the dominant shape, and the
  `as usize` alternative truncates quietly on 32-bit and trips
  `clippy::unnecessary_cast` on 64-bit.
- First crates.io publish (name `units-kit`; crates.io `units` is a
  2015 squatter).

## [0.1.0] - 2026-12-26

### Added

- `units::bytes`: SI decimal byte constants (KB, MB, GB, TB, PB, EB) and
  IEC binary byte constants (KIB, MIB, GIB, TIB, PIB, EIB), `u64`,
  exact by SI/IEC definition.
- `units::time`: sub-second tier (nano/micro/milli per larger unit) and
  exact second constants (minute, hour, day, week, Julian year
  31_557_600 s, Gregorian mean year 31_556_952 s), `u64`.
- Const assertions in `tests/definitions.rs` compile every definitional
  identity into every build.
- Survey note (2026-12-26): unit literals re-derived across ~400 src
  sites in a dozen-plus estate projects (ferro 58, ai-memory 52,
  Tachyon 38, ironclaw 35, pdfcraft 34, chisel-doc 31, CivitForge 22,
  clawdius* 21×3, aether-core 21, impeccable 20, QuestHive 18,
  suture 17 — src-only counts, forks and upstreams excluded). Adoption
  sweep is tracked in estate-registries ideas, not bundled here.
