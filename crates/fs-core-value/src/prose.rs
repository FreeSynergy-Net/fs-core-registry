//! `Prose`: several lines of plain text.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - text checked once (line ends unified to `\n`, the end of
//! every line trimmed, blank lines at both ends dropped, composed to NFC, no control character except `\n` and a tab), then
//! read as written.

use unicode_normalization::UnicodeNormalization;

use crate::text_line::bad_char;
use crate::{CheckedName, ValueProblem};

/// The most characters of a prose (a character, not a byte).
pub const PROSE_MAX_CHARS: usize = 65_536;

/// Several lines of plain text: 1 to [`PROSE_MAX_CHARS`] characters, line ends `\n`, trailing blanks of a line and blank lines at
/// both ends dropped, NFC. No `Default`: there is no empty prose.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Prose(String);

impl CheckedName for Prose {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        // A character is at most 4 bytes: longer input is refused before anything is copied, replaced or composed.
        if text.len() > PROSE_MAX_CHARS * 4 {
            return Err(ValueProblem::TooLong);
        }
        let unified = text.replace("\r\n", "\n").replace('\r', "\n");
        if unified
            .chars()
            .any(|c| bad_char(c) && c != '\n' && c != '\t')
        {
            return Err(ValueProblem::Character);
        }
        let lines: Vec<&str> = unified.split('\n').map(str::trim_end).collect();
        let joined: String = lines.join("\n").trim_matches('\n').nfc().collect();
        if joined.trim().is_empty() {
            return Err(ValueProblem::Empty);
        }
        if joined.chars().count() > PROSE_MAX_CHARS {
            return Err(ValueProblem::TooLong);
        }
        Ok(Self(joined))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Prose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
