//! Why a command is refused (the answer of a call shares the reasons).
//!
//! Pattern: Value Object - a closed list of reasons.

use std::fmt;

/// Why a command or an answer is refused when it is built, written or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    /// More than 32 parameters.
    TooManyParams,
    /// A parameter name is given twice.
    DuplicateParam,
    /// A parameter value is longer than 1 KiB.
    ParamValueTooLong,
    /// The canonical target text is longer than 2 KiB.
    TargetTooLong,
    /// A detail text of an answer is longer than 1 KiB (the answer of a call shares this error).
    DetailTooLong,
    /// A name is not a checked name of its type.
    BadName,
    /// An object id is not a UUID of version 7.
    BadObjectId,
    /// The first byte is not the version this crate reads.
    WrongVersion,
    /// The domain tag is not the one of this form.
    WrongDomain,
    /// The bytes end inside a field or before the last field.
    Truncated,
    /// A field is longer than its limit.
    FieldTooLong,
    /// A text field is not valid UTF-8.
    NotText,
    /// The mode byte is neither act nor render.
    UnknownMode,
    /// A target tag is unknown (the answer of a call shares this reason).
    UnknownTag,
    /// A presence byte is neither 0 nor 1, or it disagrees with its field.
    BadPresence,
    /// The parameters on the wire are not in strictly ascending order of name.
    UnsortedParams,
    /// Bytes remain after the last field.
    TrailingBytes,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooManyParams => "too many parameters",
            Self::DuplicateParam => "a parameter is given twice",
            Self::ParamValueTooLong => "a parameter value is too long",
            Self::TargetTooLong => "the target text is too long",
            Self::DetailTooLong => "a detail text is too long",
            Self::BadName => "a name is not valid",
            Self::BadObjectId => "an object id is not valid",
            Self::WrongVersion => "wrong version",
            Self::WrongDomain => "wrong domain tag",
            Self::Truncated => "truncated",
            Self::FieldTooLong => "a field is too long",
            Self::NotText => "a text field is not valid text",
            Self::UnknownMode => "unknown mode",
            Self::UnknownTag => "unknown tag",
            Self::BadPresence => "bad presence byte",
            Self::UnsortedParams => "parameters are not sorted",
            Self::TrailingBytes => "trailing bytes",
        })
    }
}

impl std::error::Error for CommandError {}
