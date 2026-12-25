//! The code a door refuses with, as a checked kebab word.
//!
//! Pattern: Value Object - checked once, then read as written. A kebab word ([`check_kebab`]) that is neither `word-unknown`
//! nor ends in `-syntax`; it refuses with [`AnswerError::BadName`]. The door that owns the codes converts it to its own type.

use std::fmt;

use fs_core_value::check_kebab;

use super::AnswerError;

/// A kebab word that is neither `word-unknown` nor ends in `-syntax`, so a code read back is never taken for another kind of
/// refusal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CodeWord(String);

impl CodeWord {
    /// The code word `text`, kept as written.
    ///
    /// # Errors
    /// [`AnswerError::BadName`] when `text` is not a kebab word, is `word-unknown` or ends in `-syntax`.
    pub fn parse(text: &str) -> Result<Self, AnswerError> {
        if text == "word-unknown" || text.ends_with("-syntax") {
            return Err(AnswerError::BadName);
        }
        check_kebab(text).map_err(|_| AnswerError::BadName)?;
        Ok(Self(text.to_owned()))
    }

    /// The code word as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CodeWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
