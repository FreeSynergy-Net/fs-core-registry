//! Why an answer, or a name only an answer carries, is refused.
//!
//! The reasons of the length-prefixed fields (a cut, an over-long field, text that is not UTF-8, trailing bytes, a wrong
//! version or domain) are defined once in [`CommandError`] and carried here whole as [`AnswerError::Read`].
//!
//! Pattern: Value Object - a closed list of reasons.

use std::fmt;

use crate::CommandError;

/// Why an answer is refused when it is built, written or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerError {
    /// A refusal name is not a kebab word, or a door code is a reserved one.
    BadName,
    /// A detail text of a refusal is longer than 1 KiB.
    DetailTooLong,
    /// An answer tag, or the basic type number of an output, is unknown.
    UnknownTag,
    /// A presence byte is neither 0 nor 1, or it disagrees with its field.
    BadPresence,
    /// A reason of the shared field layout, as this crate defines it.
    Read(CommandError),
}

impl From<CommandError> for AnswerError {
    fn from(error: CommandError) -> Self {
        Self::Read(error)
    }
}

impl fmt::Display for AnswerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName => f.write_str("a name is not valid"),
            Self::DetailTooLong => f.write_str("a detail text is too long"),
            Self::UnknownTag => f.write_str("unknown tag"),
            Self::BadPresence => f.write_str("bad presence byte"),
            Self::Read(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for AnswerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            _ => None,
        }
    }
}
