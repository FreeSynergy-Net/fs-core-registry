//! The one rule of a clean line of text.
//!
//! Pattern: Specification - what a one-line part of a value looks like; the values that hold such a part ask this one
//! place instead of each holding a copy.

use unicode_normalization::UnicodeNormalization;

use fs_core_characters::{is_bidi_control, is_format_character};

use crate::ValueProblem;

/// A character no person text of ours holds: a control character, a line or paragraph separator (U+2028, U+2029), or a bidirectional
/// control (the embeddings and overrides U+202A to U+202E, the isolates U+2066 to U+2069), which can make a text read differently from
/// what it is. The other format characters stay writable: the joiners U+200C and U+200D, emoji and flag sequences, the marks U+200E and
/// U+200F, U+200B, the soft hyphen, the Arabic number signs. The set is [`is_bidi_control`] of `fs-core-characters`, never a copy.
pub(crate) fn bad_char(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') || is_bidi_control(c)
}

/// A character no standard name holds: everything [`bad_char`] refuses, and every other Unicode format character (category `Cf`, the
/// one list [`is_format_character`] of `fs-core-characters`): a name is compared and shown in many places, so it is kept plain.
pub(crate) fn bad_name_char(c: char) -> bool {
    bad_char(c) || is_format_character(c)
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
