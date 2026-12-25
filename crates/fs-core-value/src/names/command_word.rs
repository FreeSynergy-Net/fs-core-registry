//! The word of a command.
//!
//! Pattern: Value Object - a kebab word checked once, then read as written.

use super::{CheckedName, KEBAB_WORD_MAX, check_kebab};
use crate::ValueProblem;

/// The longest word of a command, in bytes.
pub const COMMAND_WORD_MAX: usize = KEBAB_WORD_MAX;

/// The word of a command (`create`, `member-add`): a kebab word of 1 to 63 bytes (lower-case ASCII letters, digits, `-`;
/// the first a letter, the last a letter or digit, no `--`). It holds no dot. No `Default`: there is no empty word.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommandWord(String);

impl CheckedName for CommandWord {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        check_kebab(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for CommandWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
