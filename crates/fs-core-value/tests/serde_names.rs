//! The optional serde forms of the two names: round trips and refusals.
//!
//! Pattern: Conformance rows.
#![cfg(feature = "serde")]

use fs_core_value::{CheckedName, ObjectName, ProfileName};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// The text of the error a refusal gives.
fn refused<T: DeserializeOwned>(json: &str) -> String {
    serde_json::from_str::<T>(json)
        .err()
        .expect("must be refused")
        .to_string()
}

fn round<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: &T, json: &str) {
    assert_eq!(serde_json::to_string(value).unwrap(), json);
    assert_eq!(&serde_json::from_str::<T>(json).unwrap(), value);
}

/// SR-9: a profile name and an object name are their text; what the parser refuses is refused with its problem key.
#[test]
fn sr9_profile_name_and_object_name() {
    round(&ProfileName::parse("bot-seat").unwrap(), "\"bot-seat\"");
    round(
        &ObjectName::parse("common.cancel").unwrap(),
        "\"common.cancel\"",
    );
    assert!(refused::<ProfileName>("\"Bot\"").contains("value-problem-character"));
    assert!(refused::<ProfileName>("\"\"").contains("value-problem-empty"));
    assert!(refused::<ObjectName>("\"common\"").contains("value-problem-no-namespace"));
    assert!(
        refused::<ObjectName>("\"a.b.c.d.e.f.g.h.i\"").contains("value-problem-too-many-segments")
    );
    assert!(refused::<ObjectName>("\"common..x\"").contains("value-problem-character"));
    assert!(serde_json::from_str::<ObjectName>("7").is_err());
}

/// SR-10: a context reference and its parts are their text; what the parser refuses is refused with its problem key.
#[test]
fn sr10_context_reference() {
    use fs_core_value::{ContextRef, FieldPath, InputName, StepName};
    round(
        &ContextRef::parse(".step.a.b.c").unwrap(),
        "\".step.a.b.c\"",
    );
    round(&ContextRef::Subject, "\".subject\"");
    round(&FieldPath::parse("a.b").unwrap(), "\"a.b\"");
    round(&InputName::parse("repo").unwrap(), "\"repo\"");
    round(&StepName::parse("fetch").unwrap(), "\"fetch\"");
    assert!(refused::<ContextRef>("\".subject.x\"").starts_with("value-problem-too-many-segments"));
    assert!(refused::<ContextRef>("\"input.x\"").starts_with("value-problem-unknown-root"));
}

/// SR-11: an outcome and its two words are their text; what the parser refuses is refused with its problem key.
#[test]
fn sr11_outcome() {
    use fs_core_value::{Outcome, Pending, Reason};
    round(&Outcome::Nothing, "\"nothing\"");
    round(&Outcome::parse("no:busy").unwrap(), "\"no:busy\"");
    round(&Reason::parse("busy").unwrap(), "\"busy\"");
    round(&Pending::parse("review").unwrap(), "\"review\"");
    assert!(refused::<Outcome>("\"maybe\"").contains("value-problem-unknown-outcome"));
    assert!(refused::<Outcome>("\"no:\"").contains("value-problem-empty"));
    assert!(refused::<Reason>("\"a:b\"").contains("value-problem-character"));
    assert!(serde_json::from_str::<Outcome>("3").is_err());
}
