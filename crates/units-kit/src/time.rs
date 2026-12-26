//! Time-duration constants in exact sub-second and second units, `u64`.
//!
//! Second-tier values are exact by civil-time definition: the minute,
//! hour, day, and week are defined as fixed second counts; the Julian
//! year is exactly 365.25 days (IAU); the Gregorian mean year is exact
//! arithmetic over the 400-year cycle (`146_097` days / 400). No value
//! here is a measurement.
//!
//! Deliberately absent: [`MONTH`](self) (4 to 5 weeks depending on the
//! month — ambiguous by design, refused), a bare [`YEAR`](self) (say
//! which year you mean: Julian or Gregorian-mean), daylight-saving
//! arithmetic (calendar-domain; owned by `civil-date`).

/// Nanoseconds per microsecond.
pub const NANOS_PER_MICROSECOND: u64 = 1_000;
/// Nanoseconds per millisecond.
pub const NANOS_PER_MILLISECOND: u64 = 1_000 * NANOS_PER_MICROSECOND;
/// Nanoseconds per second.
pub const NANOS_PER_SECOND: u64 = 1_000 * NANOS_PER_MILLISECOND;
/// Microseconds per millisecond.
pub const MICROS_PER_MILLISECOND: u64 = 1_000;
/// Microseconds per second.
pub const MICROS_PER_SECOND: u64 = 1_000 * MICROS_PER_MILLISECOND;
/// Milliseconds per second.
pub const MILLIS_PER_SECOND: u64 = 1_000;
/// Seconds per minute.
pub const SECS_PER_MINUTE: u64 = 60;
/// Seconds per hour.
pub const SECS_PER_HOUR: u64 = 60 * SECS_PER_MINUTE;
/// Seconds per day (a civil day at fixed offset; DST-affected local days
/// are calendar-domain and live in `civil-date`).
pub const SECS_PER_DAY: u64 = 24 * SECS_PER_HOUR;
/// Seconds per week.
pub const SECS_PER_WEEK: u64 = 7 * SECS_PER_DAY;
/// Seconds per Julian year: exactly 365.25 days (IAU definition of the
/// julian year, epoch-independent).
pub const SECS_PER_JULIAN_YEAR: u64 = 31_557_600;
/// Seconds per Gregorian mean year: the 400-year Gregorian cycle is
/// exactly `146_097` days, so the mean is exactly 365.2425 days
/// (`31_556_952` s). Use for rate normalization across multi-century
/// spans; use the Julian year for astronomy-domain rates.
pub const SECS_PER_GREGORIAN_MEAN_YEAR: u64 = 31_556_952;
