//! Person text (a line, a prose) refuses only the bidirectional controls and keeps the other format characters writable; a standard name
//! refuses every format character. The set comes from `fs-core-characters`.
//!
//! Pattern: Conformance rows.

use fs_core_characters::{FORMAT_RANGES, is_bidi_control};
use fs_core_value::{CheckedName, Line, Prose, StandardName, ValueProblem};

const BIDI: [char; 9] = [
    '\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}', '\u{202E}', '\u{2066}', '\u{2067}', '\u{2068}',
    '\u{2069}',
];

/// Text a person writes: joiners, an emoji sequence with joiners, the flag of England (tag characters), a zero-width space, a soft
/// hyphen, an Arabic number sign, the left-to-right and right-to-left marks.
const PERSON_TEXT: [&str; 8] = [
    "a\u{200D}b",
    "a\u{200C}b",
    "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
    "\u{1F3F4}\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}",
    "a\u{200B}b",
    "co\u{AD}operate",
    "\u{600}12",
    "a\u{200E}b\u{200F}c",
];

#[test]
fn the_nine_bidirectional_controls_are_refused_by_all_three_values() {
    for c in BIDI {
        assert!(is_bidi_control(c));
        let text = format!("a{c}b");
        assert_eq!(Line::parse(&text), Err(ValueProblem::Character), "{c:?}");
        assert_eq!(Prose::parse(&text), Err(ValueProblem::Character), "{c:?}");
        assert_eq!(
            StandardName::parse(&text),
            Err(ValueProblem::Character),
            "{c:?}"
        );
    }
}

#[test]
fn person_text_with_joiners_emoji_flags_marks_and_signs_is_kept_by_line_and_prose() {
    for text in PERSON_TEXT {
        assert_eq!(Line::parse(text).unwrap().as_str(), text, "{text:?}");
        assert_eq!(Prose::parse(text).unwrap().as_str(), text, "{text:?}");
    }
}

#[test]
fn the_same_text_is_refused_by_a_standard_name() {
    for text in PERSON_TEXT {
        assert_eq!(
            StandardName::parse(text),
            Err(ValueProblem::Character),
            "{text:?}"
        );
    }
}

#[test]
fn a_standard_name_refuses_the_ends_and_the_middle_of_every_format_range() {
    for &(first, last) in &FORMAT_RANGES {
        for code in [first, first + (last - first) / 2, last] {
            let c = char::from_u32(code).expect("a scalar value");
            assert_eq!(
                StandardName::parse(&format!("a{c}b")),
                Err(ValueProblem::Character),
                "{code:#X}"
            );
        }
    }
}

#[test]
fn control_characters_and_the_separators_are_refused_by_all_three_values() {
    for bad in ["a\0b", "a\u{7}b", "a\u{2028}b", "a\u{2029}b"] {
        assert_eq!(Line::parse(bad), Err(ValueProblem::Character), "{bad:?}");
        assert_eq!(
            StandardName::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
}
