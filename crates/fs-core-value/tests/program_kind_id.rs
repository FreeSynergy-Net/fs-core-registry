//! The id of a program kind: dotted parts of mixed-case letters, digits, `-` and `_`, the first a letter.
//!
//! Pattern: Conformance rows.

use fs_core_value::{CheckedName, KindKey, PROGRAM_KIND_ID_MAX, ProgramKindId, ValueProblem};

#[test]
fn a_program_kind_id_is_dotted_parts_that_keep_their_case() {
    for good in [
        "net.freesynergy.Tasks",
        "Tasks",
        "a-b_C.d9",
        "n".repeat(PROGRAM_KIND_ID_MAX).as_str(),
    ] {
        let id = ProgramKindId::parse(good).expect(good);
        assert_eq!(id.as_str(), good);
        assert_eq!(id.to_string(), good);
    }
}

#[test]
fn an_empty_or_too_long_id_is_refused_with_its_own_word() {
    assert_eq!(ProgramKindId::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        ProgramKindId::parse(&"n".repeat(PROGRAM_KIND_ID_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
}

#[test]
fn a_bad_character_an_empty_part_or_a_first_byte_that_is_no_letter_is_refused() {
    for bad in [
        "1a",
        "-a",
        "_a",
        ".a",
        "a.",
        "a..b",
        "a b",
        "a/b",
        "p\u{e9}rson",
    ] {
        assert_eq!(
            ProgramKindId::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
}

#[test]
fn it_is_not_the_lower_case_key_of_a_record_kind() {
    assert!(ProgramKindId::parse("net.freesynergy.Tasks").is_ok());
    assert!(KindKey::parse("net.freesynergy.Tasks").is_err());
    assert!(KindKey::parse("task").is_ok() && ProgramKindId::parse("task").is_ok());
}
