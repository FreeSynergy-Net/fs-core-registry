//! `Revision` and `MediaType`: what each accepts and refuses.
//!
//! Pattern: Conformance rows.

use fs_core_value::{MediaType, Revision, ValueProblem};

/// RM-1: a revision starts at one and rises by one.
#[test]
fn rm1_a_revision_starts_at_one_and_rises_by_one() {
    assert_eq!(Revision::first().number(), 1);
    assert_eq!(Revision::first().next().number(), 2);
    assert!(Revision::first() < Revision::first().next());
    assert_eq!(Revision::from_number(7).map(Revision::number), Some(7));
}

/// RM-2: zero is no revision.
#[test]
fn rm2_zero_is_no_revision() {
    assert_eq!(Revision::from_number(0), None);
    assert_eq!(Revision::try_from(0_u64), Err(ValueProblem::OutOfRange));
    assert_eq!(Revision::try_from(5_u64).map(u64::from), Ok(5));
}

/// RM-3: the highest revision never wraps to zero.
#[test]
fn rm3_the_highest_revision_never_wraps_to_zero() {
    let top = Revision::from_number(u64::MAX).unwrap();
    assert_eq!(top.next(), top);
}

/// RM-4: a media type is folded and loses its parameters.
#[test]
fn rm4_a_media_type_is_folded_and_loses_its_parameters() {
    let t = MediaType::parse(" Text/Markdown; charset=utf-8 ").expect("a media type");
    assert_eq!(t.as_str(), "text/markdown");
    assert_eq!((t.kind(), t.subtype()), ("text", "markdown"));
    assert_eq!(t.to_string(), "text/markdown");
}

/// RM-5: what rfc 6838 does not allow is refused.
#[test]
fn rm5_what_rfc_6838_does_not_allow_is_refused() {
    assert_eq!(MediaType::parse(""), Err(ValueProblem::Empty));
    assert_eq!(MediaType::parse(" ; a=b"), Err(ValueProblem::Empty));
    for bad in [
        "text", "/x", "text/", "te xt/x", "text/x y", "-a/b", "a/-b", "a/b/c",
    ] {
        assert_eq!(
            MediaType::parse(bad),
            Err(ValueProblem::BadMediaType),
            "{bad}"
        );
    }
    assert!(MediaType::parse("application/vnd.oasis.opendocument.text").is_ok());
}

/// RM-6: a type and a subtype have 127 characters at most.
#[test]
fn rm6_a_type_and_a_subtype_have_127_characters_at_most() {
    let name =
        |first: usize, second: usize| format!("{}/{}", "a".repeat(first), "b".repeat(second));
    for ok in [name(127, 1), name(1, 127), name(127, 127)] {
        assert_eq!(MediaType::parse(&ok).unwrap().as_str(), ok);
    }
    for bad in [name(128, 1), name(1, 128), name(128, 128)] {
        assert_eq!(MediaType::parse(&bad), Err(ValueProblem::BadMediaType));
    }
}
