//! The bidirectional controls, a named subset of the format characters.
//!
//! Pattern: Guard.

/// Whether `c` is a bidirectional control that can make a text read differently from what it is: the embeddings and overrides
/// (`U+202A` to `U+202E`) and the isolates (`U+2066` to `U+2069`). A named subset of [`crate::FORMAT_RANGES`]. The marks `U+200E` and `U+200F`
/// (LRM, RLM), the zero-width joiners and every other format character are NOT in it: they are ordinary in person text.
#[must_use]
pub fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}
