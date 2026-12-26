//! The civil-date arithmetic of the proleptic Gregorian calendar, shared by `Date`, `WallTime` and `Utc`.
//!
//! Pattern: Pure functions (no state, no clock, no zone).

/// Days from 1970-01-01 to 0000-01-01, negated: day count of the first day of year 0.
pub(crate) const FIRST_DAY: i64 = -719_528;
/// The day count of 9999-12-31.
pub(crate) const LAST_DAY: i64 = 2_932_896;

/// Whether a year is a leap year.
pub(crate) fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// The number of days of a month (1 to 12) in a year.
pub(crate) fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 of a calendar date that exists (negative before 1970).
pub(crate) fn days_from_civil(year: u16, month: u8, day: u8) -> i64 {
    let (month, day) = (i64::from(month), i64::from(day));
    let year = i64::from(year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The calendar date `(year, month, day)` of a day count since 1970-01-01. The caller keeps the count inside
/// `FIRST_DAY..=LAST_DAY`, so the year fits `u16`.
pub(crate) fn civil_from_days(days: i64) -> (u16, u8, u8) {
    // The callers check the range first; a count outside the supported span is a bug of the caller, caught in debug builds.
    debug_assert!(
        (FIRST_DAY..=LAST_DAY).contains(&days),
        "day count outside the supported span"
    );
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        u16::try_from(year).unwrap_or(u16::MAX),
        u8::try_from(month).unwrap_or(0),
        u8::try_from(day).unwrap_or(0),
    )
}
