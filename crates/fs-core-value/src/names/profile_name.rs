//! The name of a permit profile.
//!
//! Pattern: Value Object - a kebab word checked once, then read as written. A profile can never be passed where a module
//! or a command word is meant.

use super::{CheckedName, KEBAB_WORD_MAX, check_kebab};
use crate::ValueProblem;

/// The longest name of a permit profile, in bytes.
pub const PROFILE_NAME_MAX: usize = KEBAB_WORD_MAX;

/// The name of a permit profile (`bot-seat`): a kebab word of 1 to 63 bytes (lower-case ASCII letters, digits, `-`; the
/// first a letter, the last a letter or digit, no `--`). No `Default`: there is no empty profile.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProfileName(String);

impl CheckedName for ProfileName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        check_kebab(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProfileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
