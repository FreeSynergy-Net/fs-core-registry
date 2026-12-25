//! What goes into a check and what comes out of it.
//!
//! Pattern: Value Object - the written text and the canonical text are two types, so one is never taken for the other.

use crate::BasicValue;

/// One value as somebody wrote it (typed, read from a file or the wire). Not checked.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Written {
    text: String,
}

impl Written {
    /// The text as it came in at the outer edge.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
        }
    }

    /// The text, unchanged.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// The canonical text of a checked value (equal values have equal canonical text).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Canonical {
    text: String,
}

impl Canonical {
    /// The canonical text of a value that is already checked. Only a [`BasicValue`] makes one, so the text of a
    /// `Canonical` was never typed.
    #[must_use]
    pub fn of<V: BasicValue>(value: &V) -> Self {
        Self {
            text: value.canonical(),
        }
    }

    /// The text, for the outer edge only (store, wire, display).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}
