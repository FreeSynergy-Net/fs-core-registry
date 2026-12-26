//! The instant `Utc`.
//!
//! Pattern: Value object.

use crate::civil::civil_from_days;

/// An instant in UTC: milliseconds since 1970-01-01T00:00:00Z. Compared and sorted as numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Utc(i64);

/// The first and the last instant that have a canonical text (0000-01-01T00:00:00.000Z and 9999-12-31T23:59:59.999Z).
const FIRST_MS: i64 = -62_167_219_200_000;
const LAST_MS: i64 = 253_402_300_799_999;

impl Utc {
    /// The instant `ms` milliseconds after the epoch (negative: before it).
    #[must_use]
    pub fn from_millis(ms: i64) -> Self {
        Self(ms)
    }

    /// Milliseconds since the epoch.
    #[must_use]
    pub fn millis(&self) -> i64 {
        self.0
    }

    /// The canonical text, `YYYY-MM-DDTHH:MM:SS.mmmZ`; `None` for an instant no calendar year 0 to 9999 can show.
    #[must_use]
    pub fn to_rfc3339(&self) -> Option<String> {
        if !(FIRST_MS..=LAST_MS).contains(&self.0) {
            return None;
        }
        let days = self.0.div_euclid(86_400_000);
        let in_day = self.0.rem_euclid(86_400_000);
        let (year, month, day) = civil_from_days(days);
        let (hour, minute, second, milli) = (
            in_day / 3_600_000,
            in_day % 3_600_000 / 60_000,
            in_day % 60_000 / 1000,
            in_day % 1000,
        );
        Some(format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z"
        ))
    }
}
