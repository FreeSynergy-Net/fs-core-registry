//! The plain text values: one line and several lines, composed, trimmed, without control or direction characters.
//!
//! Pattern: Conformance rows.

use fs_core_value::{CheckedName, LINE_MAX_CHARS, Line, PROSE_MAX_CHARS, Prose, ValueProblem};

#[test]
fn a_line_is_trimmed_and_composed_and_kept() {
    assert_eq!(Line::parse("  Hello  ").unwrap().as_str(), "Hello");
    assert_eq!(Line::parse("e\u{301}").unwrap().as_str(), "\u{e9}", "NFC");
    assert_eq!(
        Line::parse(&"x".repeat(LINE_MAX_CHARS))
            .unwrap()
            .as_str()
            .len(),
        LINE_MAX_CHARS
    );
    assert_eq!(Line::parse("a b").unwrap().to_string(), "a b");
}

#[test]
fn a_line_refuses_empty_long_and_unreadable_text() {
    assert_eq!(Line::parse(""), Err(ValueProblem::Empty));
    assert_eq!(Line::parse("   "), Err(ValueProblem::Empty));
    assert_eq!(
        Line::parse(&"x".repeat(LINE_MAX_CHARS + 1)),
        Err(ValueProblem::TooLong)
    );
    for bad in [
        "a\nb",
        "a\0b",
        "a\u{2028}b",
        "a\u{202E}b",
        "a\u{2066}b",
        "a\tb\u{7}",
    ] {
        assert_eq!(Line::parse(bad), Err(ValueProblem::Character), "{bad:?}");
    }
}

#[test]
fn a_prose_unifies_line_ends_trims_each_line_and_both_ends() {
    let prose = Prose::parse("\n\r\n a  \r\nb \t\n\n").unwrap();
    assert_eq!(prose.as_str(), " a\nb");
    assert_eq!(Prose::parse("one\r two").unwrap().as_str(), "one\n two");
    assert_eq!(Prose::parse("a\tb").unwrap().as_str(), "a\tb");
    assert_eq!(Prose::parse("e\u{301}").unwrap().as_str(), "\u{e9}");
}

#[test]
fn a_prose_refuses_empty_long_and_unreadable_text() {
    assert_eq!(Prose::parse(""), Err(ValueProblem::Empty));
    assert_eq!(Prose::parse(" \n \n"), Err(ValueProblem::Empty));
    assert_eq!(
        Prose::parse(&"x".repeat(PROSE_MAX_CHARS + 1)),
        Err(ValueProblem::TooLong)
    );
    assert!(Prose::parse(&"x".repeat(PROSE_MAX_CHARS)).is_ok());
    for bad in ["a\0b", "a\u{2028}b", "a\u{202E}b", "a\u{7}b"] {
        assert_eq!(Prose::parse(bad), Err(ValueProblem::Character), "{bad:?}");
    }
}
