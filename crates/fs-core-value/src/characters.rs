//! The ONE complete list of the Unicode format characters (general category `Cf`), as of Unicode 16.
//!
//! The standard library has no category table, so the list is written out here once. Every crate of ours that must refuse invisible
//! characters asks [`is_format_character`] instead of keeping a shorter list of its own. No dependency.
//!
//! Pattern: Guard.

/// The ranges (first and last code point, both included) of the Unicode general category `Cf`, as of Unicode 16, in ascending order and
/// without overlap.
pub const FORMAT_RANGES: [(u32, u32); 21] = [
    (0x00AD, 0x00AD),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

/// Whether `c` is an invisible format character: Unicode category `Cf` (the bidirectional marks, overrides and isolates, the zero-width
/// marks, the soft hyphen, the byte order mark, the tag characters). Such a character changes how a text is shown, so a name or a
/// single-line text may not hold one.
///
/// The line and paragraph separators `U+2028` and `U+2029` are NOT in category `Cf` (they are `Zl` and `Zp`) and give `false`; a caller
/// that refuses them asks for them itself.
#[must_use]
pub fn is_format_character(c: char) -> bool {
    let code = u32::from(c);
    FORMAT_RANGES
        .iter()
        .any(|&(first, last)| (first..=last).contains(&code))
}
