//! `TimeProblem`: why a text or a number is not one of the calendar values.
//!
//! Pattern: Value object (one closed set of reasons, shared by `WallTime`, `Zone` and `Span`).

use std::fmt;

/// Why a text or a number is not a [`WallTime`](crate::WallTime), a [`Zone`](crate::Zone) or a [`Span`](crate::Span).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeProblem {
    /// The text is empty.
    Empty,
    /// The text is longer than its limit.
    TooLong,
    /// A character or the shape of the text is wrong (also a spelling that is not the canonical one).
    Character,
    /// A number is over its limit, the date does not exist, or the second is 60.
    OutOfRange,
}

impl TimeProblem {
    /// The stable code text of the reason.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => "time-problem-empty",
            Self::TooLong => "time-problem-too-long",
            Self::Character => "time-problem-character",
            Self::OutOfRange => "time-problem-out-of-range",
        }
    }
}

impl fmt::Display for TimeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "time text is empty",
            Self::TooLong => "time text is too long",
            Self::Character => "time text has a wrong character or shape",
            Self::OutOfRange => "time number is out of range",
        })
    }
}

impl std::error::Error for TimeProblem {}
