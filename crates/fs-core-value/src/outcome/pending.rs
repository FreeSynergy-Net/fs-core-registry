//! The pending, as a code.
//!
//! Pattern: Value Object - a kebab word checked once, then read as written. It is a stable code, never a sentence: a screen says
//! it through a text object.

use crate::ValueProblem;
use crate::{CheckedName, check_kebab};

/// The thing a decision still waits for (`not-yet:<pending>`): a kebab word of 1 to 63 bytes (lower-case ASCII letters, digits, `-`; the first a letter, the last a letter or digit,
/// no `--`). It never holds a colon, so the text of an outcome is never ambiguous. No `Default`: there is no empty word.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pending(String);

impl CheckedName for Pending {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        check_kebab(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Pending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
