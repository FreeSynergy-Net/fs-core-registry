//! The name of a named input of a workflow run.
//!
//! Pattern: Value Object - a kebab word checked once, then read as written. It follows the rule of a command parameter name, so an input a sheet declares always parses in a context reference.

use super::{CheckedName, KEBAB_WORD_MAX, check_kebab};
use crate::ValueProblem;

/// The longest name of an input, in bytes.
pub const INPUT_NAME_MAX: usize = KEBAB_WORD_MAX;

/// The name of an input of a run (`repository`): a kebab word of 1 to 63 bytes (lower-case ASCII letters, digits, `-`; the first a letter, the last a letter or
/// digit, no `--`). It never holds a dot, so a dotted reference text is never ambiguous. No `Default`: there is no empty name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InputName(String);

impl CheckedName for InputName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        check_kebab(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for InputName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
