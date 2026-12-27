//! The key of a kind: dotted lower-case parts, the first a letter.
//!
//! Pattern: Conformance rows.

use fs_core_value::{CheckedName, KIND_KEY_MAX, KindKey, ValueProblem};

#[test]
fn a_kind_key_is_dotted_lower_case_parts_the_first_a_letter() {
    for good in [
        "task",
        "note.document",
        "a-b_c.d9",
        "n".repeat(KIND_KEY_MAX).as_str(),
    ] {
        assert_eq!(KindKey::parse(good).unwrap().as_str(), good);
    }
    assert_eq!(KindKey::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        KindKey::parse(&"n".repeat(KIND_KEY_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
    for bad in [
        "Task",
        "1a",
        "-a",
        "note.",
        ".note",
        "note..doc",
        "a b",
        "a/b",
        "pérson",
    ] {
        assert_eq!(KindKey::parse(bad), Err(ValueProblem::Character), "{bad:?}");
    }
}
