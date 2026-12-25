//! The code word a door refuses with. Pattern: Conformance rows CW-1 to CW-3.

use fs_core_command::{AnswerError, CodeWord};

#[test]
fn cw_1_a_kebab_word_is_a_code_word_and_reads_as_written() {
    for text in ["forbidden", "not-found", "a1"] {
        let code = CodeWord::parse(text).expect("a kebab word");
        assert_eq!(code.as_str(), text);
        assert_eq!(code.to_string(), text);
    }
}

#[test]
fn cw_2_the_reserved_codes_are_refused() {
    assert_eq!(CodeWord::parse("word-unknown"), Err(AnswerError::BadName));
    for bad in ["x-syntax", "-syntax", "html-fs-object-syntax"] {
        assert_eq!(CodeWord::parse(bad), Err(AnswerError::BadName), "{bad:?}");
    }
    assert!(CodeWord::parse("syntax").is_ok());
    assert!(CodeWord::parse("word-unknown-too").is_ok());
}

#[test]
fn cw_3_what_is_not_a_kebab_word_is_refused() {
    for bad in ["", "Forbidden", "a_b", "-a", "a-", "a--b", "a b"] {
        assert_eq!(CodeWord::parse(bad), Err(AnswerError::BadName), "{bad:?}");
    }
}
