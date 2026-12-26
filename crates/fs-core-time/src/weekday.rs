//! `Weekday`: a day of the week, Monday to Sunday.
//!
//! Pattern: Value object (a closed set of seven words, ordered by its index from Monday).

use std::fmt;

/// A day of the week. The index counts from Monday (Monday 0 to Sunday 6) and the order follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// Index 0.
    Monday,
    /// Index 1.
    Tuesday,
    /// Index 2.
    Wednesday,
    /// Index 3.
    Thursday,
    /// Index 4.
    Friday,
    /// Index 5.
    Saturday,
    /// Index 6.
    Sunday,
}

impl Weekday {
    /// The weekday with this index counted from Monday: 0 is Monday, 6 is Sunday, anything above is `None`.
    #[must_use]
    pub const fn from_monday_index(index: u8) -> Option<Self> {
        Some(match index {
            0 => Self::Monday,
            1 => Self::Tuesday,
            2 => Self::Wednesday,
            3 => Self::Thursday,
            4 => Self::Friday,
            5 => Self::Saturday,
            6 => Self::Sunday,
            _ => return None,
        })
    }

    /// The index counted from Monday: Monday 0 to Sunday 6.
    #[must_use]
    pub const fn monday_index(self) -> u8 {
        self as u8
    }

    /// The code key of the day, `monday` to `sunday` (lower case English). It is a stable key for storage and logs, not text for a
    /// person: a screen shows a weekday only through a text object.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Monday => "monday",
            Self::Tuesday => "tuesday",
            Self::Wednesday => "wednesday",
            Self::Thursday => "thursday",
            Self::Friday => "friday",
            Self::Saturday => "saturday",
            Self::Sunday => "sunday",
        }
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
