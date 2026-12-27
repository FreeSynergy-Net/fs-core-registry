//! The two names of the start of a workflow are one place: both are valid parameter names, the prefix is a prefix of an input name and `subject` is not an input name.
//!
//! Pattern: Conformance rows AN-1 to AN-3.

use fs_core_command::{INPUT_PREFIX, ParamName, SUBJECT};

/// AN-1: the subject parameter is a valid parameter name.
#[test]
fn the_subject_is_a_parameter_name() {
    assert_eq!(SUBJECT, "subject");
    assert!(ParamName::parse(SUBJECT).is_ok());
}

/// AN-2: the prefix followed by an input name is a valid parameter name that strips back to the input name.
#[test]
fn an_input_name_with_the_prefix_is_a_parameter_name() {
    assert_eq!(INPUT_PREFIX, "input-");
    let written = format!("{INPUT_PREFIX}title");
    assert!(ParamName::parse(&written).is_ok());
    assert_eq!(written.strip_prefix(INPUT_PREFIX), Some("title"));
}

/// AN-3: the subject is not read as an input (it does not start with the prefix).
#[test]
fn the_subject_is_no_input() {
    assert!(!SUBJECT.starts_with(INPUT_PREFIX));
}
