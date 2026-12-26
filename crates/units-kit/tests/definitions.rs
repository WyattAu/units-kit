//! Compile-time and runtime checks that the constants equal their
//! definitional spellings. The const assertions live in a `const`
//! context, so a typo'd constant cannot compile anywhere; the runtime
//! tests make the same facts visible in test output.

use units::bytes::{BYTE, EB, EIB, GB, GIB, KB, KIB, MB, MIB, PB, PIB, TB, TIB};
use units::time::{
    MICROS_PER_MILLISECOND, MICROS_PER_SECOND, MILLIS_PER_SECOND, NANOS_PER_MICROSECOND,
    NANOS_PER_MILLISECOND, NANOS_PER_SECOND, SECS_PER_DAY, SECS_PER_GREGORIAN_MEAN_YEAR,
    SECS_PER_HOUR, SECS_PER_JULIAN_YEAR, SECS_PER_MINUTE, SECS_PER_WEEK,
};

// Binary scale is powers of two, spelled both ways.
const _: () = assert!(KIB == 1_024);
const _: () = assert!(MIB == 1 << 20);
const _: () = assert!(GIB == 1 << 30);
const _: () = assert!(TIB == 1u64 << 40);
const _: () = assert!(PIB == 1u64 << 50);
const _: () = assert!(EIB == 1u64 << 60);

// SI scale is decimal powers of ten.
const _: () = assert!(KB == 10u64.pow(3));
const _: () = assert!(MB == 10u64.pow(6));
const _: () = assert!(GB == 10u64.pow(9));
const _: () = assert!(TB == 10u64.pow(12));
const _: () = assert!(PB == 10u64.pow(15));
const _: () = assert!(EB == 10u64.pow(18));

// The two scales are not the same numbers (the 1 KB = 1024 B defect).
const _: () = assert!(KB != KIB);
const _: () = assert!(MB != MIB);
const _: () = assert!(GB != GIB);

// Time tier composes from its definitions.
const _: () = assert!(SECS_PER_MINUTE == 60);
const _: () = assert!(SECS_PER_HOUR == 60 * SECS_PER_MINUTE);
const _: () = assert!(SECS_PER_DAY == 24 * SECS_PER_HOUR);
const _: () = assert!(SECS_PER_WEEK == 7 * SECS_PER_DAY);

// Julian year: exactly 365.25 days.
const _: () = assert!(SECS_PER_JULIAN_YEAR == 365 * SECS_PER_DAY + SECS_PER_DAY / 4);
const _: () = assert!(SECS_PER_JULIAN_YEAR == 31_557_600);

// Gregorian mean year: 400-year cycle is exactly 146_097 days.
const _: () = assert!(SECS_PER_GREGORIAN_MEAN_YEAR * 400 == 146_097 * SECS_PER_DAY);
const _: () = assert!(SECS_PER_GREGORIAN_MEAN_YEAR == 31_556_952);

// Sub-second tier composes from its definitions.
const _: () = assert!(NANOS_PER_SECOND == 1_000_000_000);
const _: () = assert!(NANOS_PER_MILLISECOND * MILLIS_PER_SECOND == NANOS_PER_SECOND);
const _: () = assert!(MICROS_PER_SECOND * 1_000 == NANOS_PER_SECOND);
const _: () = assert!(NANOS_PER_MICROSECOND * MICROS_PER_SECOND == NANOS_PER_SECOND);

#[test]
fn byte_constants_match_definitions() {
    assert_eq!(BYTE, 1);
    assert_eq!(KIB, 1_024);
    assert_eq!(MIB, 1_048_576);
    assert_eq!(GIB, 1_073_741_824);
    assert_eq!(KB, 1_000);
    assert_eq!(MB, 1_000_000);
    assert_eq!(GB, 1_000_000_000);
}

#[test]
fn time_constants_match_definitions() {
    assert_eq!(SECS_PER_DAY, 86_400);
    assert_eq!(SECS_PER_WEEK, 604_800);
    assert_eq!(SECS_PER_JULIAN_YEAR, 31_557_600);
    assert_eq!(SECS_PER_GREGORIAN_MEAN_YEAR, 31_556_952);
    assert_eq!(MILLIS_PER_SECOND, 1_000);
}
