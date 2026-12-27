# units-kit

Unit-scale constants: SI decimal byte sizes (kB..EB), IEC binary byte
sizes (KiB..EiB), and exact time durations (sub-second tier through the
Julian and Gregorian-mean years) — one home, so estate call sites stop
re-deriving `86_400` and `1024 * 1024` privately.

Created from the 2026-12-26 estate survey: unit literals are re-derived
across src code of a dozen-plus projects (~400 sites), each a private
spelling of the same physical quantity — `100 * 1024 * 1024` sandbox
limits in ferro, `1024 * 1024` export limits in ai-memory, `86_400`
day math in pdfcraft, `10 * 1024 * 1024` wrappers in ironclaw. This kit
is the one implementation those sites adopt (adoption sweep tracked in
estate-registries `ideas/`).

Package name: `units-kit` (crates.io `units` is an abandoned 2015
squatter crate, 0.1.0, never updated); the lib target stays `units`, so
call sites read `units::bytes::MIB` and `units::time::SECS_PER_DAY` as
designed.

## Claims (stated honestly)

- Every constant is **exact by definition** — SI/IEC prefixes by their
  standards, the Julian year by IAU definition (365.25 days), the
  Gregorian mean year by exact 400-year-cycle arithmetic (146_097
  days / 400 = 31_556_952 s). Nothing is measured, rounded, or
  platform-dependent.
- `no_std`, no `unsafe`, zero runtime deps, zero dev deps (tests are
  const assertions and core integer arithmetic). The const assertions
  in `tests/definitions.rs` compile the spec into every build.
- Constants in `bytes`/`time` are `u64`; `as usize` truncates silently
  on 16/32-bit targets for the PB/EB/PIB/EIB tier. Limit-style call
  sites use the `limits` module instead (`const MAX: usize =
  100 * limits::MIB`) — exact on 64-bit, loud compile error on
  narrower targets, never silent.
- Refused by design: `MONTH` (ambiguous), bare `YEAR` (say which), bit
  constants (bytes only), formatters/parsers/dimensional analysis
  (one concern).

## Not covered (one home per concern)

- Calendar dates and DST: `civil-date`.
- Money, rounding policies, ISO 4217: `decimal-money`.
- Measured physical constants (`c`, `h`, `k_B`): no tier yet — zero
  estate duplication as of 2026-12-26 (EP-3: extract on ≥3 consumers,
  not speculatively).

## Usage

```rust
use units::limits::MIB;
use units::time::SECS_PER_DAY;

const MAX_WASM_SIZE: usize = 100 * MIB;
const TTL_SECS: u64 = 30 * SECS_PER_DAY;
```
