//! The two names of the start of a workflow are typed words on `ParamName`, in one place.
//!
//! Pattern: Conformance rows AN-1 to AN-4.

use fs_core_command::ParamName;

/// AN-1: the subject parameter is `subject` and says so.
#[test]
fn the_subject_is_one_word() {
    let subject = ParamName::subject();
    assert_eq!(subject.as_str(), "subject");
    assert!(subject.is_subject());
    assert_eq!(subject.input_name(), None);
}

/// AN-2: an input parameter is `input-<name>` and gives its name back.
#[test]
fn an_input_parameter_gives_its_name_back() {
    let param = ParamName::input("title").unwrap();
    assert_eq!(param.as_str(), "input-title");
    assert_eq!(param.input_name(), Some("title"));
    assert!(!param.is_subject());
}

/// AN-3: a name that is no kebab word, and an empty name, make no input parameter.
#[test]
fn a_bad_input_name_is_refused() {
    assert!(ParamName::input("").is_err());
    assert!(ParamName::input("Title").is_err());
    assert!(ParamName::input("a b").is_err());
}

/// AN-4: a parameter that is neither the subject nor starts with the prefix is no input; the bare prefix is no input.
#[test]
fn other_parameters_are_no_input() {
    assert_eq!(ParamName::parse("title").unwrap().input_name(), None);
    // The bare prefix is not even a kebab word, so it never reaches `input_name`.
    assert!(ParamName::parse("input-").is_err());
}
