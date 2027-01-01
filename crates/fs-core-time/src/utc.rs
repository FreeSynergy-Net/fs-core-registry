//! The instant `Utc`.
//!
//! Pattern: Value object.

use crate::civil::civil_from_days;
use crate::problem::TimeProblem;
use crate::wall_time::WallTime;

/// An instant in UTC: milliseconds since 1970-01-01T00:00:00Z. Compared and sorted as numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Utc(i64);

/// The first and the last instant that have a canonical text (0000-01-01T00:00:00.000Z and 9999-12-31T23:59:59.999Z).
const FIRST_MS: i64 = -62_167_219_200_000;
const LAST_MS: i64 = 253_402_300_799_999;
/// The longest text `parse` reads: `YYYY-MM-DDTHH:MM:SS.mmmZ`.
const MILLIS_TEXT_BYTES: usize = 24;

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

    /// Reads the canonical text `YYYY-MM-DDTHH:MM:SS.mmmZ`, or the same with whole seconds, `YYYY-MM-DDTHH:MM:SSZ` (the text an older list
    /// wrote); nothing else: no offset, no other fraction length, no space for the `T`. The inverse of [`Utc::to_rfc3339`]. The
    /// rules of the date and the second (no second 60) are the ones of [`WallTime::parse`].
    ///
    /// # Errors
    /// [`TimeProblem`]: `Empty`, `TooLong` (over 24 bytes), `Character` (another shape or length, a fraction that is not exactly three
    /// digits, no `Z`, a non-ASCII byte) or `OutOfRange` (a date that does not exist, hour 24, second 60).
    pub fn parse(text: &str) -> Result<Self, TimeProblem> {
        if text.is_empty() {
            return Err(TimeProblem::Empty);
        }
        if text.len() > MILLIS_TEXT_BYTES {
            return Err(TimeProblem::TooLong);
        }
        if !text.is_ascii() || !text.ends_with('Z') {
            return Err(TimeProblem::Character);
        }
        let body = &text[..text.len() - 1];
        let (seconds, milli) = match body.len() {
            19 => (body, 0),
            23 => {
                let (whole, fraction) = body.split_at(19);
                let digits = fraction
                    .strip_prefix('.')
                    .filter(|d| d.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or(TimeProblem::Character)?;
                (
                    whole,
                    digits
                        .bytes()
                        .fold(0_i64, |sum, b| sum * 10 + i64::from(b - b'0')),
                )
            }
            _ => return Err(TimeProblem::Character),
        };
        let wall = WallTime::parse(seconds)?;
        Ok(Self(wall.to_seconds() * 1000 + milli))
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
