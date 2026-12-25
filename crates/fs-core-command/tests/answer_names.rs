//! The format name and the answer error. Pattern: Conformance rows AN-1 to AN-3.

use std::error::Error;

use fs_core_command::{AnswerError, CommandError, FormatName};

#[test]
fn an_1_a_kebab_word_is_a_format_name_and_reads_as_written() {
    for text in ["markdown", "program-file", "html-fs-object"] {
        let name = FormatName::parse(text).expect("a kebab word");
        assert_eq!(name.as_str(), text);
        assert_eq!(name.to_string(), text);
    }
}

#[test]
fn an_2_what_is_not_a_kebab_word_is_refused_with_bad_name() {
    for bad in ["", "Markdown", "a_b", "-a", "a-", "a--b", "a b"] {
        assert_eq!(FormatName::parse(bad), Err(AnswerError::BadName), "{bad:?}");
    }
}

#[test]
fn an_3_a_field_reason_is_carried_whole_with_its_message_and_source() {
    let error = AnswerError::from(CommandError::Truncated);
    assert_eq!(error, AnswerError::Read(CommandError::Truncated));
    assert_eq!(error.to_string(), CommandError::Truncated.to_string());
    assert!(error.source().is_some());
    assert!(AnswerError::BadName.source().is_none());
    assert_eq!(
        AnswerError::DetailTooLong.to_string(),
        "a detail text is too long"
    );
}
