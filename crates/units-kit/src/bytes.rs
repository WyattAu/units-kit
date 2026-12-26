//! Byte-size constants: SI decimal powers (kB..EB) and IEC binary powers
//! (KiB..EiB), `u64`. Both scales are spelled in full because they are
//! **not** the same numbers and conflating them is the classic
//! 1 KB = 1024 B defect.
//!
//! Names follow IEC/IEEE 1541: lowercase-`i` names carry the binary
//! meaning. Estate call sites previously spelled these as multiplication
//! chains (`100 * 1024 * 1024`) — adopt as `100 * MIB` (or the explicit
//! product kept local when the factor itself is domain data).

/// One byte, stated for symmetry at mixed-scale call sites.
pub const BYTE: u64 = 1;

/// SI kilobyte: 10<sup>3</sup> bytes, exact by SI definition.
pub const KB: u64 = 1_000;
/// SI megabyte: 10<sup>6</sup> bytes.
pub const MB: u64 = 1_000 * KB;
/// SI gigabyte: 10<sup>9</sup> bytes.
pub const GB: u64 = 1_000 * MB;
/// SI terabyte: 10<sup>12</sup> bytes.
pub const TB: u64 = 1_000 * GB;
/// SI petabyte: 10<sup>15</sup> bytes.
pub const PB: u64 = 1_000 * TB;
/// SI exabyte: 10<sup>18</sup> bytes (largest SI byte constant that fits
/// `u64`; `u64::MAX` ≈ 18.45 EB).
pub const EB: u64 = 1_000 * PB;

/// IEC kibibyte: 2<sup>10</sup> = `1_024` bytes, exact by `IEC 80000-13`.
pub const KIB: u64 = 1_024;
/// IEC mebibyte: 2<sup>20</sup> bytes.
pub const MIB: u64 = 1_024 * KIB;
/// IEC gibibyte: 2<sup>30</sup> bytes.
pub const GIB: u64 = 1_024 * MIB;
/// IEC tebibyte: 2<sup>40</sup> bytes.
pub const TIB: u64 = 1_024 * GIB;
/// IEC pebibyte: 2<sup>50</sup> bytes.
pub const PIB: u64 = 1_024 * TIB;
/// IEC exbibyte: 2<sup>60</sup> bytes (largest IEC byte constant that
/// fits `u64`).
pub const EIB: u64 = 1_024 * PIB;
