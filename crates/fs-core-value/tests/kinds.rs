//! `BasicType`, `ValueKindName`, `StandardName`, `Count`, `FileRef`.
//!
//! Pattern: Conformance rows.

use fs_core_value::{
    BasicType, CheckedName, Count, FileRef, KindName, MediaType, Reference, STANDARD_NAME_MAX,
    StandardName, ValueKindName, ValueProblem,
};

/// BT-1: every basic kind has a number and a word that read back; the numbers are 1.. in order; `unknown` is no word.
#[test]
fn bt1_numbers_and_words_round_trip() {
    for (index, &kind) in BasicType::ALL.iter().enumerate() {
        assert_eq!(usize::from(kind.number()), index + 1);
        assert_eq!(BasicType::from_number(kind.number()), Some(kind));
        assert_eq!(BasicType::from_word(kind.word()), Some(kind));
    }
    assert_eq!(BasicType::ALL.len(), 32);
    assert_eq!(BasicType::from_number(0), Some(BasicType::Unknown));
    assert_eq!(BasicType::from_number(33), None);
    assert_eq!(BasicType::MultilineText.word(), "multilineText");
    assert_eq!(BasicType::Unknown.word(), "unknown");
    assert_eq!(BasicType::from_word("unknown"), None);
    assert_eq!(BasicType::from_word("Email"), None);
}

/// VK-1: a value kind name is a basic word or a type name; a whole is a narrow kind name.
#[test]
fn vk1_value_kind_names() {
    let email = ValueKindName::parse("email").unwrap();
    assert_eq!(email.as_basic(), Some(BasicType::Email));
    assert_eq!(email.as_whole(), None);
    assert_eq!(ValueKindName::basic(BasicType::Email), Some(email.clone()));
    assert_eq!(ValueKindName::basic(BasicType::Unknown), None);
    let person = ValueKindName::parse("Person").unwrap();
    assert_eq!(person.as_whole().map(CheckedName::as_str), Some("Person"));
    assert_eq!(person.to_string(), "Person");
    for bad in ["person", "A.b", "A-b", "A_b", "unknown"] {
        assert!(ValueKindName::parse(bad).is_err(), "{bad}");
    }
    assert_eq!(ValueKindName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        ValueKindName::whole(&KindName::parse("a.b").unwrap()),
        Err(ValueProblem::Character)
    );
    assert!(email > person);
}

/// SN-1: a standard name is one non-empty line of at most 256 bytes.
#[test]
fn sn1_standard_names() {
    assert_eq!(
        StandardName::parse("RFC 9553 Card").unwrap().as_str(),
        "RFC 9553 Card"
    );
    assert_eq!(StandardName::parse("  "), Err(ValueProblem::Empty));
    assert_eq!(StandardName::parse("a\nb"), Err(ValueProblem::Character));
    assert!(StandardName::parse(&"a".repeat(STANDARD_NAME_MAX)).is_ok());
    assert_eq!(
        StandardName::parse(&"a".repeat(STANDARD_NAME_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
}

/// CN-1: a count allows its bounds and nothing beyond.
#[test]
fn cn1_count_bounds() {
    let one = Count {
        min: 0,
        max: Some(1),
    };
    assert!(one.allows(0) && one.allows(1) && !one.allows(2));
    let some = Count { min: 1, max: None };
    assert!(!some.allows(0) && some.allows(1_000));
}

/// FR-1: a file reference holds its three parts and compares by all of them.
#[test]
fn fr1_file_ref_compares_by_all_parts() {
    let file = FileRef {
        iri: Reference::parse("https://example.org/f").unwrap(),
        sha256: [7; 32],
        media_type: MediaType::parse("image/png").unwrap(),
    };
    assert_eq!(file.clone(), file);
    assert_ne!(
        FileRef {
            sha256: [8; 32],
            ..file.clone()
        },
        file
    );
    assert_ne!(
        FileRef {
            media_type: MediaType::parse("image/jpeg").unwrap(),
            ..file.clone()
        },
        file
    );
}
