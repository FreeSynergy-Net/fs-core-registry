//! `ContextRef`: the three kinds, the text form, the canonical bytes and every refusal.
//!
//! Pattern: Conformance rows CX-1 to CX-8.

use fs_core_value::{
    CONTEXT_REF_LIMITS, CheckedName, ContextRef, ContextRefBytesError, FieldPath, InputName,
    StepName, ValueProblem,
};

fn reference(text: &str) -> ContextRef {
    ContextRef::parse(text).expect("a reference")
}

fn field(len: usize) -> String {
    "a".repeat(len)
}

/// CX-1: the three kinds parse and write their canonical text.
#[test]
fn three_kinds_round_trip_as_text() {
    assert_eq!(reference(".subject"), ContextRef::Subject);
    assert_eq!(
        reference(".input.repository"),
        ContextRef::Input(InputName::parse("repository").unwrap())
    );
    let step = reference(".step.fetch.head.sha");
    assert_eq!(
        step,
        ContextRef::Step {
            step: StepName::parse("fetch").unwrap(),
            field: FieldPath::parse("head.sha").unwrap(),
        }
    );
    for text in [".subject", ".input.a-1", ".step.s1.x", ".step.s.a.b.c.d"] {
        let parsed = reference(text);
        assert_eq!(parsed.text(), text);
        assert_eq!(parsed.to_string(), text);
        assert_eq!(text.parse::<ContextRef>(), Ok(parsed));
    }
}

/// CX-2: a root that is not one of the three, and a missing dot, is `UnknownRoot`; the subject has no field.
#[test]
fn roots_are_closed() {
    for bad in [
        "subject",
        "input.x",
        ".",
        "..",
        ".env.x",
        ".Subject",
        ".file.x",
        ". subject",
    ] {
        assert_eq!(
            ContextRef::parse(bad),
            Err(ValueProblem::UnknownRoot),
            "{bad}"
        );
    }
    for bad in [".subject.x", ".subject.", ".subject.a.b", ".input.a.b"] {
        assert_eq!(
            ContextRef::parse(bad),
            Err(ValueProblem::TooManySegments),
            "{bad}"
        );
    }
}

/// CX-3: names and fields follow the kebab rule; nothing is folded or trimmed.
#[test]
fn names_follow_the_kebab_rule() {
    assert_eq!(ContextRef::parse(""), Err(ValueProblem::Empty));
    for empty in [
        ".input", ".input.", ".step", ".step.a", ".step.a.", ".step..x",
    ] {
        assert_eq!(
            ContextRef::parse(empty),
            Err(ValueProblem::Empty),
            "{empty}"
        );
    }
    for bad in [
        ".input.Upper",
        ".input.a_b",
        ".input.-a",
        ".step.PR-prepare.x",
        ".step.a.B",
        ".step.a.x y",
        " .subject",
        ".subject ",
        ".input.a b",
        ".step.a.x.",
        ".step.a.1x",
    ] {
        assert!(ContextRef::parse(bad).is_err(), "{bad:?}");
    }
    // a dot inside a step name cannot exist: the first dot ends the name
    assert_eq!(StepName::parse("a.b"), Err(ValueProblem::Character));
    assert_eq!(
        ContextRef::parse(".input.Upper"),
        Err(ValueProblem::Character)
    );
    assert_eq!(
        ContextRef::parse(&format!(".input.{}", field(64))),
        Err(ValueProblem::TooLong)
    );
    assert!(ContextRef::parse(&format!(".input.{}", field(63))).is_ok());
}

/// CX-4: four field segments pass, five do not; the whole text is at most 255 bytes.
#[test]
fn limits_are_one_table() {
    assert_eq!(CONTEXT_REF_LIMITS.segment_bytes, 63);
    assert_eq!(CONTEXT_REF_LIMITS.field_segments, 4);
    assert_eq!(CONTEXT_REF_LIMITS.text_bytes, 255);
    assert!(ContextRef::parse(".step.a.b.c.d.e").is_ok());
    assert_eq!(
        ContextRef::parse(".step.a.b.c.d.e.f"),
        Err(ValueProblem::TooManySegments)
    );
    // ".step." + 63 + "." + 63 + "." + 63 + "." + 57 = 255
    let fits = format!(
        ".step.{}.{}.{}.{}",
        field(63),
        field(63),
        field(63),
        field(57)
    );
    assert_eq!(fits.len(), 255);
    assert!(ContextRef::parse(&fits).is_ok());
    let over = format!(
        ".step.{}.{}.{}.{}",
        field(63),
        field(63),
        field(63),
        field(58)
    );
    assert_eq!(over.len(), 256);
    assert_eq!(ContextRef::parse(&over), Err(ValueProblem::TooLong));
    let step = StepName::parse(&field(63)).unwrap();
    let path = FieldPath::parse(&format!(
        "{}.{}.{}.{}",
        field(63),
        field(63),
        field(63),
        field(63)
    ))
    .unwrap();
    assert_eq!(ContextRef::step(step, path), Err(ValueProblem::TooLong));
    assert_eq!(FieldPath::from_segments([]), Err(ValueProblem::Empty));
}

/// CX-5: golden bytes of the three kinds.
#[test]
fn golden_bytes() {
    assert_eq!(ContextRef::Subject.to_bytes(), [0]);
    assert_eq!(
        reference(".input.ab").to_bytes(),
        [1, 0, 0, 0, 2, b'a', b'b']
    );
    assert_eq!(
        reference(".step.s.x.yz").to_bytes(),
        [
            2, 0, 0, 0, 1, b's', 2, 0, 0, 0, 1, b'x', 0, 0, 0, 2, b'y', b'z'
        ]
    );
}

/// CX-6: bytes round trip for every kind.
#[test]
fn bytes_round_trip() {
    for text in [".subject", ".input.a", ".step.a.b", ".step.a-1.b.c.d.e"] {
        let parsed = reference(text);
        assert_eq!(ContextRef::from_bytes(&parsed.to_bytes()), Ok(parsed));
    }
}

/// CX-7: strict decoding refuses what is not canonical.
#[test]
fn decode_is_strict() {
    use ContextRefBytesError as E;
    assert_eq!(ContextRef::from_bytes(&[]), Err(E::Truncated));
    assert_eq!(ContextRef::from_bytes(&[3]), Err(E::UnknownKind));
    assert_eq!(ContextRef::from_bytes(&[0, 0]), Err(E::TrailingBytes));
    assert_eq!(
        ContextRef::from_bytes(&[1, 0, 0, 0, 2, b'a']),
        Err(E::Truncated)
    );
    assert_eq!(
        ContextRef::from_bytes(&[1, 0, 0, 0, 1, b'a', 0]),
        Err(E::TrailingBytes)
    );
    assert_eq!(
        ContextRef::from_bytes(&[2, 0, 0, 0, 1, b's', 0]),
        Err(E::BadCount)
    );
    assert_eq!(
        ContextRef::from_bytes(&[2, 0, 0, 0, 1, b's', 5]),
        Err(E::BadCount)
    );
    assert_eq!(
        ContextRef::from_bytes(&[1, 0, 0, 0, 64]),
        Err(E::FieldTooLong)
    );
    assert_eq!(
        ContextRef::from_bytes(&[1, 0, 0, 0, 1, 0xff]),
        Err(E::NotText)
    );
    assert_eq!(
        ContextRef::from_bytes(&[1, 0, 0, 0, 1, b'A']),
        Err(E::Value(ValueProblem::Character))
    );
    assert_eq!(
        ContextRef::from_bytes(&[1, 0, 0, 0, 0]),
        Err(E::Value(ValueProblem::Empty))
    );
    // a segment with a dot is no kebab word, even in bytes
    assert_eq!(
        ContextRef::from_bytes(&[2, 0, 0, 0, 1, b's', 1, 0, 0, 0, 3, b'a', b'.', b'b']),
        Err(E::Value(ValueProblem::Character))
    );
    assert_eq!(E::BadCount.to_string(), "context-ref-bytes-bad-count");
}

/// CX-8: the names reject what a reference would misread.
#[test]
fn names_are_checked_alone() {
    assert!(InputName::parse("repository").is_ok());
    assert_eq!(InputName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(InputName::parse("A"), Err(ValueProblem::Character));
    assert_eq!(
        StepName::parse("a".repeat(64).as_str()),
        Err(ValueProblem::TooLong)
    );
    assert_eq!(FieldPath::parse("a.b").unwrap().segments().len(), 2);
    assert_eq!(FieldPath::parse("a.b").unwrap().to_string(), "a.b");
}
