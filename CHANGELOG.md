# Changelog

All notable changes to units-kit. Format: Keep a Changelog; versioning: semver.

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
