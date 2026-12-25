//! The name of a format, the first part of a syntax refusal code.
//!
//! Pattern: Value Object - checked once, then read as written. A kebab word ([`check_kebab`]); it refuses with
//! [`AnswerError::BadName`].

use std::fmt;

use fs_core_value::check_kebab;

use super::AnswerError;

/// The name of a format (`markdown`, `program-file`): the first part of a syntax refusal code `<format>-syntax`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormatName(String);

impl FormatName {
    /// The name `text`, kept as written.
    ///
    /// # Errors
    /// [`AnswerError::BadName`] when `text` is not a kebab word.
    pub fn parse(text: &str) -> Result<Self, AnswerError> {
        check_kebab(text).map_err(|_| AnswerError::BadName)?;
        Ok(Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FormatName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
