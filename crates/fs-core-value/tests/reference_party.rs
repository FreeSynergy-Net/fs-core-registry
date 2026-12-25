//! `Reference`, `PersonRef` and `PartyKind`.
//!
//! Pattern: Conformance rows.

use std::collections::HashSet;

use fs_core_value::{PARTY_KIND_WORDS, PartyKind, PersonRef, Reference, ValueProblem};

fn norm(typed: &str) -> String {
    Reference::parse(typed).expect("a reference").to_string()
}

/// RP-1: upper case scheme nid host and uuid become lower case.
#[test]
fn rp1_upper_case_scheme_nid_host_and_uuid_become_lower_case() {
    assert_eq!(
        norm("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000"),
        "urn:uuid:ab0e8400-e29b-41d4-a716-446655440000"
    );
    assert_eq!(norm("URN:Example:Name"), "urn:example:Name");
    assert_eq!(norm("HTTPS://Example.ORG/Path"), "https://example.org/Path");
    assert_eq!(
        norm("https://Us:Pw@EXAMPLE.org:8080/a"),
        "https://Us:Pw@example.org:8080/a"
    );
}

/// RP-2: percent codes get upper case hex and unreserved are decoded.
#[test]
fn rp2_percent_codes_get_upper_case_hex_and_unreserved_are_decoded() {
    assert_eq!(
        norm("https://example.org/a%2fb%7e%41"),
        "https://example.org/a%2Fb~A"
    );
}

/// RP-3: two spellings are equal and hash equal.
#[test]
fn rp3_two_spellings_are_equal_and_hash_equal() {
    let a = Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000").unwrap();
    let b = Reference::parse("urn:uuid:ab0e8400-e29b-41d4-a716-446655440000").unwrap();
    assert_eq!(a, b);
    assert_eq!(HashSet::from([a]).len(), HashSet::from([b.clone()]).len());
    assert!(
        HashSet::from([b.clone()])
            .contains(&Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000").unwrap())
    );
}

/// RP-4: a different uuid is not equal whatever the spelling.
#[test]
fn rp4_a_different_uuid_is_not_equal_whatever_the_spelling() {
    let a = Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000").unwrap();
    let other = Reference::parse("urn:uuid:ab0e8400-e29b-41d4-a716-446655440001").unwrap();
    assert_ne!(a, other);
    assert_ne!(
        a,
        Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440001").unwrap()
    );
}

/// RP-5: normal form is unchanged by parsing again.
#[test]
fn rp5_normal_form_is_unchanged_by_parsing_again() {
    for t in [
        "urn:uuid:ab0e8400-e29b-41d4-a716-446655440000",
        "https://example.org/a%2Fb",
        "mailto:A@b.org",
    ] {
        assert_eq!(norm(&norm(t)), norm(t));
    }
    assert_eq!(
        norm("https://example.org/a%2Fb"),
        "https://example.org/a%2Fb"
    );
}

/// RP-6: a mixed case path is not changed.
#[test]
fn rp6_a_mixed_case_path_is_not_changed() {
    assert_eq!(
        norm("https://example.org/Some/Mixed/../Path?Q=A#Frag"),
        "https://example.org/Some/Mixed/../Path?Q=A#Frag"
    );
    assert_eq!(norm("mailto:Mixed@Case.org"), "mailto:Mixed@Case.org");
}

/// RP-7: a non iri is refused as before.
#[test]
fn rp7_a_non_iri_is_refused_as_before() {
    assert_eq!(Reference::parse("").unwrap_err(), ValueProblem::Empty);
    assert_eq!(
        Reference::parse("no scheme").unwrap_err(),
        ValueProblem::BadUri
    );
    assert_eq!(
        Reference::parse("/relative").unwrap_err(),
        ValueProblem::NotAbsolute
    );
    assert_eq!(Reference::parse("x:").unwrap_err(), ValueProblem::BadUri);
}

/// RP-8: a reference needs something after the scheme.
#[test]
fn rp8_a_reference_needs_something_after_the_scheme() {
    assert_eq!(Reference::parse("x:"), Err(ValueProblem::BadUri));
    assert!(Reference::parse("x:y").is_ok());
}

/// RP-9: party kind words round trip and other words are refused.
#[test]
fn rp9_party_kind_words_round_trip_and_other_words_are_refused() {
    for word in PARTY_KIND_WORDS {
        assert_eq!(PartyKind::from_word(word).map(PartyKind::word), Some(*word));
    }
    for other in ["", "Person", "user", "person "] {
        assert_eq!(PartyKind::from_word(other), None, "{other:?}");
    }
}

/// RP-10: person references differ where they should.
#[test]
fn rp10_person_references_differ_where_they_should() {
    let id = Reference::parse("urn:uuid:0192f5a0-7b1c-7cde-8f00-123456789abc").unwrap();
    let copy = "0190f2c0-7b1e-7abc-8def-0123456789ab".parse().unwrap();
    let p = PersonRef {
        id,
        kind: PartyKind::Person,
        frozen_copy: Some(copy),
    };
    assert_ne!(
        p,
        PersonRef {
            frozen_copy: None,
            ..p.clone()
        }
    );
    assert_ne!(
        p,
        PersonRef {
            kind: PartyKind::Group,
            ..p.clone()
        }
    );
    assert_eq!(HashSet::from([p.clone(), p]).len(), 1);
}
