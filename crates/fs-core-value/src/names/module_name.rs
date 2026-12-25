//! The short name of a module.
//!
//! Pattern: Value Object - a kebab word checked once, then read as written. A module can never be passed where a command
//! word is meant.

use super::{CheckedName, KEBAB_WORD_MAX, check_kebab};
use crate::ValueProblem;

/// The longest name of a module, in bytes.
pub const MODULE_NAME_MAX: usize = KEBAB_WORD_MAX;

/// The short name of a module: the part of a command key before the dot (`event` of `event.create`). A kebab word of
/// 1 to 63 bytes (lower-case ASCII letters, digits, `-`; the first a letter, the last a letter or digit, no `--`). No
/// `Default`: there is no empty module.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModuleName(String);

impl CheckedName for ModuleName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        check_kebab(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ModuleName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
