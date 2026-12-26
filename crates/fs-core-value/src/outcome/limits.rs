//! The limits of an outcome, as one table of data.
//!
//! Pattern: Specification table - the numbers the parser and the decoder read, named nowhere else.

use crate::KEBAB_WORD_MAX;

/// The limits of an outcome, as data: read by the parser and the decoder, named nowhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutcomeLimits {
    /// The longest reason or pending word, in bytes (the kebab rule).
    pub name_bytes: usize,
    /// The longest canonical text, in bytes.
    pub text_bytes: usize,
}

/// The one table of limits of [`Outcome`](crate::Outcome); raised only by a later minor release.
pub const OUTCOME_LIMITS: OutcomeLimits = OutcomeLimits {
    name_bytes: KEBAB_WORD_MAX,
    text_bytes: 100,
};
