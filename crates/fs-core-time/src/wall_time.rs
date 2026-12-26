//! `WallTime`: a local date and time without a zone.
//!
//! Pattern: Value object. It never becomes a [`Utc`](crate::Utc): that needs the rules of a zone, which belong to a port of
//! the host. The second 60 (a leap second) is refused: a calendar format that reads one maps it itself.

use std::fmt;

use crate::civil::{civil_from_days, days_from_civil, days_in_month};
use crate::date::Date;
use crate::problem::TimeProblem;
use crate::weekday::Weekday;

/// The first and the last second that have a canonical text (0000-01-01T00:00:00 and 9999-12-31T23:59:59).
const FIRST_SECOND: i64 = -62_167_219_200;
const LAST_SECOND: i64 = 253_402_300_799;

/// The length of the canonical text, `YYYY-MM-DDTHH:MM:SS`.
const TEXT_BYTES: usize = 19;

/// A local date and time without a zone: year 0 to 9999, a real calendar day, second 0 to 59 (no leap second). Ordered by
/// its fields, so by the clock on the wall. The canonical text is `YYYY-MM-DDTHH:MM:SS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WallTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

impl WallTime {
    /// A wall time from its fields.
    ///
    /// # Errors
    /// [`TimeProblem::OutOfRange`] when the year is over 9999, the day does not exist in that month and year, or the hour,
    /// minute or second is over 23, 59 or 59.
    pub fn new(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, TimeProblem> {
        if year > 9999
            || !(1..=12).contains(&month)
            || day == 0
            || day > days_in_month(year, month)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return Err(TimeProblem::OutOfRange);
        }
        Ok(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    /// Read the canonical text `YYYY-MM-DDTHH:MM:SS` and nothing else.
    ///
    /// # Errors
    /// [`TimeProblem`]: `Empty`, `TooLong` (over 19 bytes), `Character` (another shape or length) or `OutOfRange` (a date
    /// that does not exist, second 60).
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
                10 => *byte == b'T',
                13 | 16 => *byte == b':',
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
        Self::new(
            number(0, 4),
            small(5)?,
            small(8)?,
            small(11)?,
            small(14)?,
            small(17)?,
        )
    }

    /// The canonical text, `YYYY-MM-DDTHH:MM:SS`.
    #[must_use]
    pub fn text(&self) -> String {
        self.to_string()
    }

    /// The calendar day of this wall time.
    #[must_use]
    pub const fn date(&self) -> Date {
        Date::from_fields(self.year, self.month, self.day)
    }

    /// The day of the week of the calendar day.
    #[must_use]
    pub fn weekday(&self) -> Weekday {
        self.date().weekday()
    }

    /// Seconds since 1970-01-01T00:00:00 read as a wall clock: no zone, no leap second, a day is exactly 86400 seconds
    /// (negative before 1970).
    #[must_use]
    pub fn to_seconds(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day) * 86_400
            + i64::from(self.hour) * 3600
            + i64::from(self.minute) * 60
            + i64::from(self.second)
    }

    /// The wall time `seconds` seconds after 1970-01-01T00:00:00 (negative: before it).
    ///
    /// # Errors
    /// [`TimeProblem::OutOfRange`] when the value lies outside the years 0 to 9999, below -62167219200 or above
    /// 253402300799.
    pub fn from_seconds(seconds: i64) -> Result<Self, TimeProblem> {
        if !(FIRST_SECOND..=LAST_SECOND).contains(&seconds) {
            return Err(TimeProblem::OutOfRange);
        }
        let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
        let in_day = seconds.rem_euclid(86_400);
        let part = |value: i64| u8::try_from(value).map_err(|_| TimeProblem::OutOfRange);
        Self::new(
            year,
            month,
            day,
            part(in_day / 3600)?,
            part(in_day % 3600 / 60)?,
            part(in_day % 60)?,
        )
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

    /// The hour, 0 to 23.
    #[must_use]
    pub const fn hour(&self) -> u8 {
        self.hour
    }

    /// The minute, 0 to 59.
    #[must_use]
    pub const fn minute(&self) -> u8 {
        self.minute
    }

    /// The second, 0 to 59.
    #[must_use]
    pub const fn second(&self) -> u8 {
        self.second
    }
}

impl fmt::Display for WallTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}
