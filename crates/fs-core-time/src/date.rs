//! `Date`: a calendar day without a time and without a zone.
//!
//! Pattern: Value object. The day count and the fields agree through the shared civil arithmetic.

use std::fmt;

use crate::civil::{FIRST_DAY, LAST_DAY, civil_from_days, days_from_civil, days_in_month};
use crate::problem::TimeProblem;
use crate::weekday::Weekday;

/// The length of the canonical text, `YYYY-MM-DD`.
const TEXT_BYTES: usize = 10;

/// A calendar day: year 0 to 9999, a real day of the proleptic Gregorian calendar (leap years). Ordered by its fields, so by
/// the calendar. The canonical text is `YYYY-MM-DD`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// A date from its fields.
    ///
    /// # Errors
    /// [`TimeProblem::OutOfRange`] when the year is over 9999 or the day does not exist in that month and year.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, TimeProblem> {
        if year > 9999 || !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month)
        {
            return Err(TimeProblem::OutOfRange);
        }
        Ok(Self { year, month, day })
    }

    /// A date from fields a [`WallTime`](crate::WallTime) already checked.
    pub(crate) const fn from_fields(year: u16, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Read the canonical text `YYYY-MM-DD` and nothing else.
    ///
    /// # Errors
    /// [`TimeProblem`]: `Empty`, `TooLong` (over 10 bytes), `Character` (another shape or length) or `OutOfRange` (a date
    /// that does not exist).
    pub fn parse(text: &str) -> Result<Self, TimeProblem> {
        if text.is_empty() {
            return Err(TimeProblem::Empty);
        }
        if text.len() > TEXT_BYTES {
            return Err(TimeProblem::TooLong);
        }
        let bytes = text.as_bytes();
        if bytes.len() != TEXT_BYTES {
            return Err(TimeProblem::Character);
        }
        for (at, byte) in bytes.iter().enumerate() {
            let fits = match at {
                4 | 7 => *byte == b'-',
                _ => byte.is_ascii_digit(),
            };
            if !fits {
                return Err(TimeProblem::Character);
            }
        }
        let number = |from: usize, to: usize| {
            bytes[from..to]
                .iter()
                .fold(0_u16, |sum, b| sum * 10 + u16::from(b - b'0'))
        };
        let small =
            |from: usize| u8::try_from(number(from, from + 2)).map_err(|_| TimeProblem::OutOfRange);
        Self::new(number(0, 4), small(5)?, small(8)?)
    }

    /// The canonical text, `YYYY-MM-DD`.
    #[must_use]
    pub fn text(&self) -> String {
        self.to_string()
    }

    /// The year, 0 to 9999.
    #[must_use]
    pub const fn year(&self) -> u16 {
        self.year
    }

    /// The month, 1 to 12.
    #[must_use]
    pub const fn month(&self) -> u8 {
        self.month
    }

    /// The day of the month, 1 to 31.
    #[must_use]
    pub const fn day(&self) -> u8 {
        self.day
    }

    /// Days since 1970-01-01 (negative before it): -719528 for 0000-01-01, 2932896 for 9999-12-31.
    #[must_use]
    pub fn to_days(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// The day of the week. 1970-01-01 was a Thursday, so the index from Monday is `(days + 3)` modulo 7.
    #[must_use]
    pub fn weekday(&self) -> Weekday {
        let index = (self.to_days() + 3).rem_euclid(7);
        u8::try_from(index)
            .ok()
            .and_then(Weekday::from_monday_index)
            .unwrap_or(Weekday::Monday)
    }

    /// The date `days` days after 1970-01-01 (negative: before it).
    ///
    /// # Errors
    /// [`TimeProblem::OutOfRange`] when the day lies outside the years 0 to 9999.
    pub fn from_days(days: i64) -> Result<Self, TimeProblem> {
        if !(FIRST_DAY..=LAST_DAY).contains(&days) {
            return Err(TimeProblem::OutOfRange);
        }
        let (year, month, day) = civil_from_days(days);
        Self::new(year, month, day)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}
