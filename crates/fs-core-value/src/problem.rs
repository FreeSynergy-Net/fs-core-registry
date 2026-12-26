//! `ValueProblem`: why typed text is not a value of a checked type.
//!
//! Pattern: Value Object + catalog (`ErrorCode`) - a plain code compared by value. The sentence belongs to the program:
//! the message key is `value-problem-<name>` ([`fs_core_code::message_key`]). A new reason is appended when a new value needs
//! it (a `match` outside this crate needs an `_` arm); a released name is never renamed or reused.

use fs_core_code::{Coded, ErrorCode};

/// Why typed text is not (yet) a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValueProblem {
    /// Nothing typed.
    Empty,
    /// Longer than the type allows.
    TooLong,
    /// A character the type does not hold (an upper-case letter where only lower case is allowed, a control character).
    Character,
    /// Not a URI or IRI (RFC 3986/3987).
    BadUri,
    /// A URI or IRI must be absolute: it needs a scheme (`https:`).
    NotAbsolute,
    /// Not one of the allowed entries (a word that is no word of the closed set).
    NotInList,
    /// A number outside what the type holds (a revision is never 0).
    OutOfRange,
    /// Not a media type: `type/subtype` of RFC 6838.
    BadMediaType,
    /// Not an identifier of the form the type allows (an object id is a UUID of version 7).
    BadId,
    /// A dotted name needs a namespace: one segment alone is not a name (`common` where `common.cancel` is meant).
    NoNamespace,
    /// A dotted name has more segments than the type allows.
    TooManySegments,
    /// A context reference does not start with a dot and one of its root words (`subject`, `input`, `step`).
    UnknownRoot,
    /// The word of an outcome is not one of the four (`yes`, `no`, `nothing`, `not-yet`).
    UnknownOutcome,
}

impl ErrorCode for ValueProblem {
    const PREFIX: &'static str = "value-problem-";
    const ALL: &'static [Self] = &[
        Self::Empty,
        Self::TooLong,
        Self::Character,
        Self::BadUri,
        Self::NotAbsolute,
        Self::NotInList,
        Self::OutOfRange,
        Self::BadMediaType,
        Self::BadId,
        Self::NoNamespace,
        Self::TooManySegments,
        Self::UnknownRoot,
        Self::UnknownOutcome,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooLong => "too-long",
            Self::Character => "character",
            Self::BadUri => "bad-uri",
            Self::NotAbsolute => "not-absolute",
            Self::NotInList => "not-in-list",
            Self::OutOfRange => "out-of-range",
            Self::BadMediaType => "bad-media-type",
            Self::BadId => "bad-id",
            Self::NoNamespace => "no-namespace",
            Self::TooManySegments => "too-many-segments",
            Self::UnknownRoot => "unknown-root",
            Self::UnknownOutcome => "unknown-outcome",
        }
    }
}

impl ValueProblem {
    /// The problem as a code of `fs-core-code`, without parameters.
    #[must_use]
    pub fn coded(self) -> Coded<Self> {
        Coded::new(self)
    }
}

/// The message key (`value-problem-empty`), for logs and for the key of a program's text; never a sentence.
impl std::fmt::Display for ValueProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&fs_core_code::message_key(*self))
    }
}

impl std::error::Error for ValueProblem {}

impl From<ValueProblem> for Coded<ValueProblem> {
    fn from(problem: ValueProblem) -> Self {
        Coded::new(problem)
    }
}
