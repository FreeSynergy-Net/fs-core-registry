//! `Line`: one line of plain text.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - text checked once (trimmed, composed to NFC, no control or
//! direction character), then read as written. It is the value of the basic kind `line`; a text in several languages is a
//! different value (`Translated`, in the text module) that holds these.

use crate::text_line::one_line;
use crate::{CheckedName, ValueProblem};

/// The most characters of a line (a character, not a byte).
pub const LINE_MAX_CHARS: usize = 4096;

/// One line of plain text: 1 to [`LINE_MAX_CHARS`] characters after trimming, composed to NFC, with no control character,
/// no line or paragraph separator and no bidirectional override or isolate. No `Default`: there is no empty line.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Line(String);

impl CheckedName for Line {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        // A character is at most 4 bytes: longer input is refused before it is trimmed or composed.
        if text.len() > LINE_MAX_CHARS * 4 {
            return Err(ValueProblem::TooLong);
        }
        one_line(text, LINE_MAX_CHARS).map(Self)
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
