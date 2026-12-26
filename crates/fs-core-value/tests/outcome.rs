//! `Outcome`: the four kinds, the text form, the canonical bytes and every refusal.
//!
//! Pattern: Conformance rows OU-1 to OU-8.

use fs_core_value::{
    CheckedName, OUTCOME_LIMITS, ObjectId, Outcome, OutcomeBytesError, Pending, Reason,
    ValueProblem,
};

const ID_TEXT: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
const ID_BYTES: [u8; 16] = [
    0x01, 0x89, 0x0a, 0x5d, 0xac, 0x96, 0x77, 0x4b, 0xbc, 0xce, 0xb3, 0x02, 0x09, 0x9a, 0x80, 0x57,
];

fn id() -> ObjectId {
    ID_TEXT.parse().expect("an id")
}

fn outcome(text: &str) -> Outcome {
    Outcome::parse(text).expect("an outcome")
}

fn refused(text: &str) -> ValueProblem {
    Outcome::parse(text).expect_err("must be refused")
}

fn no(reason: &str) -> Outcome {
    Outcome::No(Reason::parse(reason).unwrap())
}

fn field(kind: u8, word: &str) -> Vec<u8> {
    let mut bytes = vec![kind];
    bytes.extend_from_slice(&u32::try_from(word.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(word.as_bytes());
    bytes
}

/// OU-1: the four kinds parse and write their one canonical text.
#[test]
fn four_kinds_round_trip_as_text() {
    assert_eq!(outcome("yes"), Outcome::Yes(None));
    assert_eq!(outcome(&format!("yes:{ID_TEXT}")), Outcome::Yes(Some(id())));
    assert_eq!(outcome("no:not-allowed"), no("not-allowed"));
    assert_eq!(outcome("nothing"), Outcome::Nothing);
    assert_eq!(
        outcome("not-yet:waiting-for-review"),
        Outcome::NotYet(Pending::parse("waiting-for-review").unwrap())
    );
    for text in [
        "yes",
        "yes:01890a5d-ac96-774b-bcce-b302099a8057",
        "no:a",
        "no:a-1",
        "nothing",
        "not-yet:b2",
    ] {
        let parsed = outcome(text);
        assert_eq!(parsed.text(), text);
        assert_eq!(parsed.to_string(), text);
        assert_eq!(text.parse::<Outcome>(), Ok(parsed));
    }
}

/// OU-2: what is not exactly the canonical text is refused with its code.
#[test]
fn refusals_have_their_codes() {
    assert_eq!(refused(""), ValueProblem::Empty);
    for bad in [
        "maybe", "Yes", "YES", "yes ", " yes", "nothing ", "no ", "y", ":", "not_yet",
    ] {
        assert_eq!(refused(bad), ValueProblem::UnknownOutcome, "{bad:?}");
    }
    assert_eq!(refused("no:"), ValueProblem::Empty);
    assert_eq!(refused("no"), ValueProblem::Empty);
    assert_eq!(refused("not-yet:"), ValueProblem::Empty);
    assert_eq!(refused("not-yet"), ValueProblem::Empty);
    assert_eq!(refused("no:Bad"), ValueProblem::Character);
    assert_eq!(refused("no:a:b"), ValueProblem::Character);
    assert_eq!(refused("no:a b"), ValueProblem::Character);
    assert_eq!(refused("no:a "), ValueProblem::Character);
    assert_eq!(refused("not-yet:a_b"), ValueProblem::Character);
    assert_eq!(refused("nothing:x"), ValueProblem::Character);
    assert_eq!(refused("nothing:"), ValueProblem::Character);
}

/// OU-3: the word limit is 63 bytes, the text limit 100; the table is the one source.
#[test]
fn limits_are_data() {
    assert_eq!(OUTCOME_LIMITS.name_bytes, 63);
    assert_eq!(OUTCOME_LIMITS.text_bytes, 100);
    let longest = "a".repeat(OUTCOME_LIMITS.name_bytes);
    assert_eq!(outcome(&format!("no:{longest}")), no(&longest));
    assert_eq!(
        refused(&format!("no:{}", "a".repeat(64))),
        ValueProblem::TooLong
    );
    assert_eq!(
        refused(&format!("not-yet:{}", "a".repeat(64))),
        ValueProblem::TooLong
    );
    assert_eq!(refused(&"a".repeat(101)), ValueProblem::TooLong);
}

/// OU-4: a `yes` object id is the hyphenated lower-case form of a version 7 id, nothing else.
#[test]
fn yes_id_is_strict() {
    assert_eq!(refused("yes:"), ValueProblem::BadId);
    assert_eq!(refused("yes:abc"), ValueProblem::BadId);
    assert_eq!(
        refused("yes:00000000-0000-0000-0000-000000000000"),
        ValueProblem::BadId
    );
    assert_eq!(
        refused("yes:01890a5d-ac96-374b-bcce-b302099a8057"),
        ValueProblem::BadId
    );
    for other in [
        "yes:01890A5D-AC96-774B-BCCE-B302099A8057",
        "yes:01890a5dac96774bbcceb302099a8057",
        "yes:{01890a5d-ac96-774b-bcce-b302099a8057}",
        "yes:urn:uuid:01890a5d-ac96-774b-bcce-b302099a8057",
    ] {
        assert!(Outcome::parse(other).is_err(), "{other}");
    }
    assert_eq!(
        refused("yes:01890A5D-AC96-774B-BCCE-B302099A8057"),
        ValueProblem::Character
    );
    assert_eq!(
        refused("yes:01890a5d-ac96-774b-bcce-b302099a8057 "),
        ValueProblem::BadId
    );
}

/// OU-5: golden bytes of the four kinds, and the round trip. A word field is four length bytes (big-endian) and then the bytes: the
/// same layout the command crate writes for its fields (`write_field`), kept here as a private copy; the literals below are that layout.
#[test]
fn golden_bytes() {
    assert_eq!(Outcome::Yes(None).to_bytes(), [0, 0]);
    let mut with_id = vec![0, 1];
    with_id.extend_from_slice(&ID_BYTES);
    assert_eq!(Outcome::Yes(Some(id())).to_bytes(), with_id);
    assert_eq!(
        no("busy").to_bytes(),
        [1, 0, 0, 0, 4, b'b', b'u', b's', b'y']
    );
    assert_eq!(Outcome::Nothing.to_bytes(), [2]);
    assert_eq!(
        outcome("not-yet:ab").to_bytes(),
        [3, 0, 0, 0, 2, b'a', b'b']
    );
    for text in [
        "yes",
        &format!("yes:{ID_TEXT}"),
        "no:busy",
        "nothing",
        "not-yet:ab",
    ] {
        let value = outcome(text);
        assert_eq!(Outcome::from_bytes(&value.to_bytes()), Ok(value));
    }
}

/// OU-6: a kind byte that is not 0 to 3, a bad presence byte, and a cut input.
#[test]
fn kind_presence_and_truncation() {
    assert_eq!(
        Outcome::from_bytes(&[4]),
        Err(OutcomeBytesError::UnknownKind)
    );
    assert_eq!(
        Outcome::from_bytes(&[255]),
        Err(OutcomeBytesError::UnknownKind)
    );
    assert_eq!(
        Outcome::from_bytes(&[0, 2]),
        Err(OutcomeBytesError::BadPresence)
    );
    assert_eq!(Outcome::from_bytes(&[]), Err(OutcomeBytesError::Truncated));
    assert_eq!(Outcome::from_bytes(&[0]), Err(OutcomeBytesError::Truncated));
    assert_eq!(
        Outcome::from_bytes(&[0, 1, 1, 2]),
        Err(OutcomeBytesError::Truncated)
    );
    assert_eq!(Outcome::from_bytes(&[1]), Err(OutcomeBytesError::Truncated));
    assert_eq!(
        Outcome::from_bytes(&[1, 0, 0, 0, 4, b'a']),
        Err(OutcomeBytesError::Truncated)
    );
    assert_eq!(
        Outcome::from_bytes(&[3, 0, 0]),
        Err(OutcomeBytesError::Truncated)
    );
}

/// OU-7: bytes after the outcome, a word over the limit, text that is not UTF-8, and a field that breaks its rule.
#[test]
fn trailing_long_text_and_value() {
    for good in [vec![0, 0], vec![2], field(1, "a"), field(3, "a")] {
        let mut more = good.clone();
        more.push(0);
        assert_eq!(
            Outcome::from_bytes(&more),
            Err(OutcomeBytesError::TrailingBytes)
        );
    }
    assert_eq!(
        Outcome::from_bytes(&field(1, &"a".repeat(64))),
        Err(OutcomeBytesError::FieldTooLong)
    );
    assert_eq!(
        Outcome::from_bytes(&[1, 0, 0, 0, 1, 0xff]),
        Err(OutcomeBytesError::NotText)
    );
    assert_eq!(
        Outcome::from_bytes(&field(1, "")),
        Err(OutcomeBytesError::Value(ValueProblem::Empty))
    );
    assert_eq!(
        Outcome::from_bytes(&field(3, "Bad")),
        Err(OutcomeBytesError::Value(ValueProblem::Character))
    );
    assert_eq!(
        Outcome::from_bytes(&field(1, "a:b")),
        Err(OutcomeBytesError::Value(ValueProblem::Character))
    );
    let mut nil = vec![0, 1];
    nil.extend_from_slice(&[0; 16]);
    assert_eq!(
        Outcome::from_bytes(&nil),
        Err(OutcomeBytesError::Value(ValueProblem::BadId))
    );
}

/// OU-8: the error text is a stable key, and a value problem keeps its own key.
#[test]
fn error_keys() {
    for (error, key) in [
        (OutcomeBytesError::Truncated, "outcome-bytes-truncated"),
        (OutcomeBytesError::UnknownKind, "outcome-bytes-unknown-kind"),
        (OutcomeBytesError::BadPresence, "outcome-bytes-bad-presence"),
        (
            OutcomeBytesError::FieldTooLong,
            "outcome-bytes-field-too-long",
        ),
        (OutcomeBytesError::NotText, "outcome-bytes-not-text"),
        (
            OutcomeBytesError::TrailingBytes,
            "outcome-bytes-trailing-bytes",
        ),
        (
            OutcomeBytesError::Value(ValueProblem::UnknownOutcome),
            "value-problem-unknown-outcome",
        ),
    ] {
        assert_eq!(error.to_string(), key);
    }
}
