//! `ChangeOrigin`: parsed once, no way to forge or default one.
//!
//! Pattern: Conformance rows.

use fs_core_value::{ChangeOrigin, Reference, ValueProblem};

/// CO-1: an empty part is not said and a clean part is kept.
#[test]
fn co1_an_empty_part_is_not_said_and_a_clean_part_is_kept() {
    let o = ChangeOrigin::new(None, "tasks", "", " laptop ").unwrap();
    assert_eq!(o.program(), Some("tasks"));
    assert_eq!(o.instance(), None);
    assert_eq!(o.device(), Some("laptop"), "trimmed");
    assert!(!o.is_untold());
}

/// CO-2: a bad part is refused at the edge.
#[test]
fn co2_a_bad_part_is_refused_at_the_edge() {
    assert_eq!(
        ChangeOrigin::new(None, "a\nb", "", "").unwrap_err(),
        ValueProblem::Character
    );
    assert_eq!(
        ChangeOrigin::new(None, "", &"x".repeat(256), "").unwrap_err(),
        ValueProblem::TooLong
    );
    assert!(ChangeOrigin::new(None, "", &"x".repeat(255), "").is_ok());
    assert_eq!(
        ChangeOrigin::new(None, "a\u{202e}b", "", "").unwrap_err(),
        ValueProblem::Character
    );
}

/// CO-3: the untold origin names nothing.
#[test]
fn co3_the_untold_origin_names_nothing() {
    let o = ChangeOrigin::untold();
    assert!(o.is_untold());
    assert_eq!(
        (o.person(), o.program(), o.instance(), o.device()),
        (None, None, None, None)
    );
    assert_eq!(o, ChangeOrigin::new(None, "", "  ", "").unwrap());
}

/// CO-4: a person makes the origin told.
#[test]
fn co4_a_person_makes_the_origin_told() {
    let person = Reference::parse("urn:uuid:0192f5a0-7b1c-7cde-8f00-123456789abc").unwrap();
    let o = ChangeOrigin::new(Some(person.clone()), "", "", "").unwrap();
    assert_eq!(o.person(), Some(&person));
    assert!(!o.is_untold());
}
