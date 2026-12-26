//! `ObjectId`, basic values and the problem codes.
//!
//! Pattern: Conformance rows.

use std::collections::HashSet;

use fs_core_code::{ErrorCode, message_key};
use fs_core_value::{
    BasicType, BasicValue, Canonical, MediaType, ObjectId, Reference, ValueProblem, Written,
};

const V7: &str = "0190f2c0-7b1e-7abc-8def-0123456789ab";
const V4: &str = "0190f2c0-7b1e-4abc-8def-0123456789ab";

/// ID-1: only version 7 is made, from bytes and from text; the id keeps its bytes.
#[test]
fn id1_only_version_7_is_made() {
    let id: ObjectId = V7.parse().unwrap();
    assert_eq!(ObjectId::from_bytes(*id.as_bytes()), Ok(id));
    let mut v4 = *id.as_bytes();
    v4[6] = 0x4a;
    assert_eq!(ObjectId::from_bytes(v4), Err(ValueProblem::BadId));
    assert_eq!(V4.parse::<ObjectId>(), Err(ValueProblem::BadId));
    for bad in [
        "x",
        "",
        "0190f2c0-7b1e-7abc-8def-0123456789a",
        "0190f2c0x7b1e-7abc-8def-0123456789ab",
        "0190f2c0-7b1e-7abc-8def-0123456789ag",
    ] {
        assert_eq!(bad.parse::<ObjectId>(), Err(ValueProblem::BadId), "{bad}");
    }
}

/// ID-2: the nil id is refused.
#[test]
fn id2_the_nil_id_is_refused() {
    assert_eq!(ObjectId::from_bytes([0; 16]), Err(ValueProblem::BadId));
    assert_eq!(
        "00000000-0000-0000-0000-000000000000".parse::<ObjectId>(),
        Err(ValueProblem::BadId)
    );
}

/// ID-3: the text is hyphenated lower case; the simple, braced and urn forms are read.
#[test]
fn id3_text_is_hyphenated_lower_case_and_other_forms_are_read() {
    let upper = V7.to_uppercase();
    for written in [
        format!("urn:uuid:{upper}"),
        upper.replace('-', ""),
        format!("{{{upper}}}"),
    ] {
        assert_eq!(written.parse::<ObjectId>().unwrap().to_string(), V7);
    }
}

/// ID-4: ids order and hash by their bytes.
#[test]
fn id4_ids_order_and_hash_by_their_bytes() {
    let low: ObjectId = V7.parse().unwrap();
    let high: ObjectId = "0190f2c0-7b1e-7abc-8def-0123456789ac".parse().unwrap();
    assert!(low < high);
    assert_eq!(HashSet::from([low, low]).len(), 1);
}

/// ID-5: a basic value has a kind, a canonical text and a check that keeps nothing.
#[test]
fn id5_basic_values_have_kind_and_canonical_text() {
    assert_eq!(ObjectId::KIND, BasicType::ObjectId);
    assert_eq!(MediaType::KIND, BasicType::MediaType);
    assert_eq!(Reference::KIND, BasicType::Reference);
    let id = <ObjectId as BasicValue>::parse(&format!(" {} ", V7.to_uppercase())).unwrap();
    assert_eq!(Canonical::of(&id).as_str(), V7);
    assert_eq!(<MediaType as BasicValue>::check("Text/X"), Ok(()));
    assert_eq!(
        <MediaType as BasicValue>::check("x"),
        Err(ValueProblem::BadMediaType)
    );
    assert_eq!(
        <ObjectId as BasicValue>::suggest("0", &[V7]),
        Vec::<String>::new()
    );
    assert_eq!(Written::new(" a ").as_str(), " a ");
}

/// PR-1: the codes of the problems are stable (name and message key); the list holds every code once.
#[test]
fn pr1_the_codes_of_the_problems_are_stable() {
    let codes = [
        (ValueProblem::Empty, "empty"),
        (ValueProblem::TooLong, "too-long"),
        (ValueProblem::Character, "character"),
        (ValueProblem::BadUri, "bad-uri"),
        (ValueProblem::NotAbsolute, "not-absolute"),
        (ValueProblem::NotInList, "not-in-list"),
        (ValueProblem::OutOfRange, "out-of-range"),
        (ValueProblem::BadMediaType, "bad-media-type"),
        (ValueProblem::BadId, "bad-id"),
        (ValueProblem::NoNamespace, "no-namespace"),
        (ValueProblem::TooManySegments, "too-many-segments"),
        (ValueProblem::UnknownRoot, "unknown-root"),
        (ValueProblem::UnknownOutcome, "unknown-outcome"),
    ];
    assert_eq!(ValueProblem::ALL.len(), codes.len());
    for (problem, code) in codes {
        assert!(ValueProblem::ALL.contains(&problem));
        assert_eq!(problem.as_str(), code);
        assert_eq!(message_key(problem), format!("value-problem-{code}"));
        assert_eq!(problem.to_string(), message_key(problem));
        assert_eq!(problem.coded().code(), problem);
    }
}
