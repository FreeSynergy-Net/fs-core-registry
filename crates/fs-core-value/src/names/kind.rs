//! The name of a kind of object.
//!
//! Pattern: Value Object - the name of a kind (`Person`, `Task`), checked once. It is what a link routes by and what rights
//! are asked about. It is NOT the word of a command (`update` of `person.update`): that one is a `CommandWord`.

use super::CheckedName;
use crate::ValueProblem;

/// The longest name of a kind, in bytes.
pub const KIND_NAME_MAX: usize = 64;

/// The name of a kind (`Person`, `Task`): 1 to [`KIND_NAME_MAX`] bytes of ASCII letters, digits, `-`, `_`, `.`, the first a
/// letter. Case counts. No `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindName(String);

impl CheckedName for KindName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(ValueProblem::Empty);
        };
        if text.len() > KIND_NAME_MAX {
            return Err(ValueProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
        if !first.is_ascii_alphabetic() || !text.bytes().all(inside) {
            return Err(ValueProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for KindName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
