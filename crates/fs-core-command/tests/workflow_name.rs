//! The name of a workflow: the shipped flows are dotted (`object.create.direct`), so the dotted shape is the rule. Pattern: Conformance rows WN-1 to WN-4.

use fs_core_command::{
    Command, Mode, Target, VERSION, WORKFLOW_NAME_MAX, WORKFLOW_SEGMENTS_MAX, WorkflowName, decode,
    encode,
};

const SHIPPED: [&str; 16] = [
    "encounter.fight-small-big.show",
    "encounter.jump-on-head.show",
    "encounter.sit-on.show",
    "game.end.direct",
    "game.move.shown",
    "game.start.direct",
    "game.undo.direct",
    "object.archive.direct",
    "object.clone.direct",
    "object.create.direct",
    "object.delete.confirmed",
    "object.link.direct",
    "object.restore.direct",
    "object.unarchive.direct",
    "object.unlink.direct",
    "object.update.direct",
];

/// WN-1: every shipped flow name is a workflow name and reads back as written.
#[test]
fn every_shipped_flow_name_is_a_workflow_name_and_reads_back_as_written() {
    for name in SHIPPED {
        assert_eq!(WorkflowName::parse(name).unwrap().as_str(), name, "{name}");
    }
    assert!(
        WorkflowName::parse("weekly-review").is_ok(),
        "one segment stays a name"
    );
}

/// WN-2: a bad shape is refused.
#[test]
fn a_bad_shape_is_refused() {
    let long_segment = "a".repeat(64);
    let too_many = ["a"; WORKFLOW_SEGMENTS_MAX + 1].join(".");
    let segment = "a".repeat(50);
    let too_long = format!("{segment}.{segment}.{segment}"); // every segment is fine, the whole is 152 bytes
    for bad in [
        "",
        ".",
        "a.",
        ".a",
        "a..b",
        "A.b",
        "a.B",
        "a b",
        "a.-b",
        "a.b-",
        "a.b--c",
        "1a.b",
        "a_b.c",
        "a/b.c",
        &long_segment,
        &too_many,
        &too_long,
    ] {
        assert!(WorkflowName::parse(bad).is_err(), "{bad:?}");
    }
    assert!(
        WorkflowName::parse(&format!("{0}.{0}.{1}", segment, "a".repeat(26))).is_ok(),
        "128 bytes pass"
    );
    assert_eq!(WORKFLOW_NAME_MAX, 128);
    let most = ["a"; WORKFLOW_SEGMENTS_MAX].join(".");
    assert!(
        WorkflowName::parse(&most).is_ok(),
        "the most segments still pass"
    );
}

/// WN-3: a dotted name is carried through the canonical bytes and the text.
#[test]
fn a_dotted_name_is_carried_through_the_canonical_bytes_and_the_text() {
    for name in SHIPPED {
        let target = Target::Workflow {
            name: WorkflowName::parse(name).unwrap(),
        };
        let command = Command::new(Mode::Act, target, Vec::new()).unwrap();
        let bytes = encode(&command).unwrap();
        assert_eq!(bytes[0], VERSION);
        assert_eq!(decode(&bytes).unwrap(), command, "{name}");
    }
}

/// WN-4: the canonical bytes of a dotted workflow target are fixed.
#[test]
fn the_canonical_bytes_of_a_dotted_workflow_target_are_fixed() {
    let name = "object.create.direct";
    let command = Command::new(
        Mode::Act,
        Target::Workflow {
            name: WorkflowName::parse(name).unwrap(),
        },
        Vec::new(),
    )
    .unwrap();
    let mut expected = vec![VERSION, 0, 0, 0, 12];
    expected.extend_from_slice(b"fs-command/1");
    expected.extend_from_slice(&[0, 3, 0, 0, 0, u8::try_from(name.len()).unwrap()]);
    expected.extend_from_slice(name.as_bytes());
    expected.extend_from_slice(&[0, 0]);
    assert_eq!(encode(&command).unwrap(), expected);
}
