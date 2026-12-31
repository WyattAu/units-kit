//! `usize` mirrors of the byte-size constants, for limit-style call sites
//! (`const MAX_WASM_SIZE: usize = 100 * limits::MIB`).
//!
//! Estate platforms are 64-bit (`x86_64` / `aarch64`), where `usize` is `u64`
//! wide and these constants are exact. On narrower targets an oversized
//! constant fails const-evaluation at its USE site — a loud compile
//! error, never a silent truncation. That is the point of this module:
//! the alternative (`bytes::MIB as usize`) truncates quietly on 32-bit
//! and trips `clippy::unnecessary_cast` on 64-bit; switching the import
//! switches nothing else.

/// One byte, stated for symmetry at mixed-scale call sites.
pub const BYTE: usize = 1;

/// SI kilobyte: 10<sup>3</sup> bytes, exact by SI definition.
pub const KB: usize = 1_000;
/// SI megabyte: 10<sup>6</sup> bytes.
pub const MB: usize = 1_000 * KB;
/// SI gigabyte: 10<sup>9</sup> bytes.
pub const GB: usize = 1_000 * MB;
/// SI terabyte: 10<sup>12</sup> bytes.
///
/// On 32-bit targets `usize` cannot hold 10<sup>12</sup>, so the constant
/// saturates to `usize::MAX` (a 32-bit device physically cannot store a
/// terabyte, so any limit stated in TB behaves as "unbounded" there).
#[cfg(target_pointer_width = "64")]
pub const TB: usize = 1_000 * GB;
#[cfg(target_pointer_width = "32")]
/// SI terabyte on 32-bit: saturates to `usize::MAX`.
pub const TB: usize = usize::MAX;
/// SI petabyte: 10<sup>15</sup> bytes.
#[cfg(target_pointer_width = "64")]
pub const PB: usize = 1_000 * TB;
#[cfg(target_pointer_width = "32")]
/// SI petabyte on 32-bit: saturates to `usize::MAX`.
pub const PB: usize = usize::MAX;
/// SI exabyte: 10<sup>18</sup> bytes (largest SI byte constant that
/// fits 64-bit `usize`; `usize::MAX` ≈ 18.45 EB).
#[cfg(target_pointer_width = "64")]
pub const EB: usize = 1_000 * PB;
#[cfg(target_pointer_width = "32")]
/// SI exabyte on 32-bit: saturates to `usize::MAX`.
pub const EB: usize = usize::MAX;

/// IEC kibibyte: 2<sup>10</sup> = `1_024` bytes, exact by `IEC 80000-13`.
pub const KIB: usize = 1_024;
/// IEC mebibyte: 2<sup>20</sup> bytes.
pub const MIB: usize = 1_024 * KIB;
/// IEC gibibyte: 2<sup>30</sup> bytes.
pub const GIB: usize = 1_024 * MIB;
/// IEC tebibyte: 2<sup>40</sup> bytes.
#[cfg(target_pointer_width = "64")]
pub const TIB: usize = 1_024 * GIB;
/// IEC tebibyte on 32-bit: saturates to usize::MAX.
#[cfg(target_pointer_width = "32")]
/// IEC tebibyte on 32-bit: saturates to `usize::MAX`.
pub const TIB: usize = usize::MAX;
/// IEC pebibyte: 2<sup>50</sup> bytes.
#[cfg(target_pointer_width = "64")]
pub const PIB: usize = 1_024 * TIB;
/// IEC pebibyte on 32-bit: saturates to usize::MAX.
#[cfg(target_pointer_width = "32")]
/// IEC pebibyte on 32-bit: saturates to `usize::MAX`.
pub const PIB: usize = usize::MAX;
/// IEC exbibyte: 2<sup>60</sup> bytes (largest IEC byte constant that
/// fits 64-bit `usize`).
#[cfg(target_pointer_width = "64")]
pub const EIB: usize = 1_024 * PIB;
#[cfg(target_pointer_width = "32")]
/// IEC exbibyte on 32-bit: saturates to `usize::MAX`.
pub const EIB: usize = usize::MAX;

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(MIB == 1 << 20);
    const _: () = assert!(EIB == 1usize << 60);
    const _: () = assert!(KB != KIB);

    #[test]
    fn mirrors_match_the_u64_canonical_values() {
        // Literal comparison, no cast: the mirror's guarantee is "same
        // value", and both sides equal 1_048_576 independently.
        assert_eq!(MIB, 1_048_576);
        assert_eq!(GIB, 1_073_741_824);
        assert_eq!(EIB, 1_152_921_504_606_846_976);
        assert_eq!(crate::bytes::MIB, 1_048_576);
    }
}
