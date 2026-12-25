//! The answer of a command: one output value, an id, or a refusal.
//!
//! This is a minimal draft: an answer names its object by id and does not carry the object itself.
//!
//! Pattern: Value Object - closed, plain data.

use fs_core_value::ObjectId;

use super::{AnswerError, AnswerValue, CodeWord, FormatName};

/// Why a command gave no output, by the owner of the refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefusalCode {
    /// A format refused the syntax; the text is `<format>-syntax`.
    FormatSyntax(FormatName),
    /// The word registry does not know the word: `word-unknown`.
    WordUnknown,
    /// The door refused, with its own code.
    ///
    /// This is only text: a module's answer can carry any [`CodeWord`] too. A reader takes it as the door's refusal only when the
    /// answer came over the door's own channel.
    Door(CodeWord),
}

const SYNTAX: &str = "-syntax";
const UNKNOWN: &str = "word-unknown";

impl RefusalCode {
    /// The code as text: `<format>-syntax`, `word-unknown` or the door's own code.
    #[must_use]
    pub fn as_text(&self) -> String {
        match self {
            Self::FormatSyntax(format) => format!("{format}{SYNTAX}"),
            Self::WordUnknown => UNKNOWN.to_owned(),
            Self::Door(code) => code.to_string(),
        }
    }

    /// Read a code from its text; the exact inverse of [`as_text`](Self::as_text).
    ///
    /// # Errors
    /// [`AnswerError::BadName`] when the text is no kebab word.
    pub fn parse(text: &str) -> Result<Self, AnswerError> {
        if text == UNKNOWN {
            return Ok(Self::WordUnknown);
        }
        match text.strip_suffix(SYNTAX) {
            Some(format) => Ok(Self::FormatSyntax(FormatName::parse(format)?)),
            None => Ok(Self::Door(CodeWord::parse(text)?)),
        }
    }
}

/// A refusal: its code and, optionally, where it failed (for example the parameter).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The code.
    pub code: RefusalCode,
    /// Free text about the place; at most 1 KiB.
    pub detail: Option<String>,
}

/// The answer of a command. Minimal on purpose: an id says which object, and the host reads the object itself.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandAnswer {
    /// The id of the record the command made or read.
    Record(ObjectId),
    /// The id of the object the command made or read.
    Object(ObjectId),
    /// The output value the command made; the part that asked reads it at its own edge.
    Output(AnswerValue),
    /// The command was refused.
    Refused(Refusal),
}
