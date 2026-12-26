//! `WallTime`: a local date and time without a zone.
//!
//! Pattern: Value object. It never becomes a [`Utc`](crate::Utc): that needs the rules of a zone, which belong to a port of
//! the host. The second 60 (a leap second) is refused: a calendar format that reads one maps it itself.

use std::fmt;

use crate::problem::TimeProblem;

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

/// Whether a year is a leap year of the proleptic Gregorian calendar.
fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// The number of days of a month (1 to 12) in a year.
fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
