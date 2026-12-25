//! The one rule of a clean line of text.
//!
//! Pattern: Specification - what a one-line part of a value looks like; the values that hold such a part ask this one
//! place instead of each holding a copy.

use unicode_normalization::UnicodeNormalization;

use crate::ValueProblem;

/// A character no text of ours holds: a control character, a line or paragraph separator (U+2028, U+2029), or a
/// bidirectional override or isolate (U+202A to U+202E, U+2066 to U+2069), which can make a text read differently from
/// what it is.
pub(crate) fn bad_char(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Trims, composes to NFC, refuses bad characters and over-long text (`max_chars` counts characters).
///
/// # Errors
/// `Empty` (nothing left after trimming), `Character` (a bad character), `TooLong`.
pub(crate) fn one_line(typed: &str, max_chars: usize) -> Result<String, ValueProblem> {
    let t = typed.trim();
    if t.is_empty() {
        return Err(ValueProblem::Empty);
    }
    if t.chars().any(bad_char) {
        return Err(ValueProblem::Character);
    }
    let t: String = t.nfc().collect();
    if t.chars().count() > max_chars {
        return Err(ValueProblem::TooLong);
    }
    Ok(t)
}
