//! Unit-scale constants: byte sizes (SI + IEC binary) and exact time
//! durations, in one home, so the estate stops re-deriving `86_400` and
//! `1024 * 1024` at every call site.
//!
//! The 2026-12-26 survey found unit-scale literals re-derived across the
//! estate in src code of a dozen-plus projects (~400 sites), e.g.
//! `ferro/crates/wasm-host/src/sandbox.rs:6` (`100 * 1024 * 1024`),
//! `ai-memory/crates/ai-memory-workstream/src/transcript.rs:27-31`
//! (`1024 * 1024` family), `ironclaw/src/tools/wasm/wrapper.rs:402`
//! (`10 * 1024 * 1024`), `pdfcraft/xtask/src/demo_pdf/pdf.rs:78`
//! (`86_400`). Each site is a private spelling of the same physical
//! quantity; this kit is the one implementation those sites adopt.
//!
//! # Claims (stated honestly)
//!
//! Every constant here is **exact by definition**, not a measured value:
//! SI/IEC prefixes are defined by their standards, the Julian year
//! (365.25 days) is exact by IAU definition, and the Gregorian mean year
//! is exact arithmetic over the 400-year cycle (`146_097` days). Nothing
//! in this crate depends on platform, locale, or hardware.
//!
//! This crate does **not** cover: physical constants measured by
//! experiment (`c`, `h`, `k_B` — zero estate duplication as of the
//! 2026-12-26 survey, so per extraction policy EP-3 there is no tier for
//! them yet), calendar dates (owned by `civil-date`), money (owned by
//! `decimal-money`), or formatters/parsers/dimensional analysis (one
//! concern: the constants themselves).
//!
//! # `usize` caveat
//!
//! Constants are `u64`. Casting to `usize` (`MIB as usize`) is exact on
//! 64-bit targets; on 16/32-bit targets the PB/EB/PIB/EIB tier
//! truncates silently. Cast only what fits the target's pointer width,
//! or gate with `target_pointer_width`.

#![no_std]
#![forbid(unsafe_code)]

pub mod bytes;
pub mod limits;
pub mod time;
