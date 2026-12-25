//! The one rule of a kebab word.
//!
//! Pattern: Specification - what a kebab word looks like (a command word, and every later name that is one); every name asks this one
//! place instead of holding a copy.

use crate::ValueProblem;

/// The longest kebab word, in bytes.
pub const KEBAB_WORD_MAX: usize = 63;

/// Checks that `text` is a kebab word: 1 to [`KEBAB_WORD_MAX`] bytes of lower-case ASCII letters, digits and `-`; the
/// first a letter, the last a letter or digit, no `--`. No dot, no underscore, no upper case.
///
/// # Errors
/// `Empty`, `TooLong`, or `Character` for any other break of the form.
pub fn check_kebab(text: &str) -> Result<(), ValueProblem> {
    let (Some(first), Some(last)) = (text.bytes().next(), text.bytes().next_back()) else {
        return Err(ValueProblem::Empty);
    };
    if text.len() > KEBAB_WORD_MAX {
        return Err(ValueProblem::TooLong);
    }
    let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    let formed = first.is_ascii_lowercase()
        && (last.is_ascii_lowercase() || last.is_ascii_digit())
        && text.bytes().all(inside)
        && !text.contains("--");
    if formed {
        Ok(())
    } else {
        Err(ValueProblem::Character)
    }
}
