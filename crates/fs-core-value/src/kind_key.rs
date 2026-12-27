//! The key of a kind that a format fills or writes from.
//!
//! Pattern: Value Object - the key of a kind (`task`, `note.document`), checked once. It is the first part of the command
//! keys of that kind and the shape a format fills; it is NOT the capitalised kind name (`Task`) a link routes by.

use std::fmt;

use crate::{CheckedName, ValueProblem};

/// The longest key of a kind, in bytes.
pub const KIND_KEY_MAX: usize = 64;

/// Whether `text` is one or more parts joined by `.`: every part at least one byte of lower-case ASCII letters, digits,
/// `-` or `_`; no empty part.
fn all_parts_plain(text: &str) -> bool {
    let inside = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_');
    text.split('.')
        .all(|part| !part.is_empty() && part.bytes().all(inside))
}

/// The key of a kind: 1 to [`KIND_KEY_MAX`] bytes of lower-case ASCII letters, digits, `-`, `_`, joined by `.`, no part
/// empty (`note.` and `note..doc` are refused), the first a letter. No `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindKey {
    key: String,
}

impl CheckedName for KindKey {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(ValueProblem::Empty);
        };
        if text.len() > KIND_KEY_MAX {
            return Err(ValueProblem::TooLong);
        }
        if !first.is_ascii_lowercase() || !all_parts_plain(text) {
            return Err(ValueProblem::Character);
        }
        Ok(Self {
            key: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.key
    }
}

impl fmt::Display for KindKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.key)
    }
}
