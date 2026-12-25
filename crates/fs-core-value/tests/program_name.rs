//! `ProgramName`: the short form of a program name, checked once. Pattern: Conformance rows PN-1 to PN-3 (the rows of the first copy, by name).

use fs_core_value::{CheckedName, PROGRAM_NAME_MAX, ProgramName, ValueProblem};

fn program(name: &str) -> ProgramName {
    ProgramName::parse(name).expect("a program name")
}

/// PN-1: a program name is the short form.
#[test]
fn a_name_is_the_short_form() {
    assert_eq!(
        ProgramName::of_installed("fs-calendars"),
        Ok(program("calendars"))
    );
    assert_eq!(
        ProgramName::of_installed("calendars"),
        Ok(program("calendars"))
    );
    assert_eq!(program("a-1").as_str(), "a-1");
    assert_eq!(program("a-1").to_string(), "a-1");
    assert_eq!(
        ProgramName::parse("fs-calendars"),
        Err(ValueProblem::NotInList)
    );
    assert_eq!(
        ProgramName::of_installed("fs-fs-x"),
        Err(ValueProblem::NotInList)
    );
}

/// PN-2: what is no name is refused.
#[test]
fn what_is_no_name_is_refused() {
    assert_eq!(ProgramName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(ProgramName::of_installed("fs-"), Err(ValueProblem::Empty));
    for bad in ["Calendars", "-a", "a-", "a--b", "a.b", "a/b", "..", "a b"] {
        assert_eq!(
            ProgramName::parse(bad),
            Err(ValueProblem::Character),
            "{bad}"
        );
    }
    for taken in ["language", "con", "prn", "aux", "nul", "com1", "lpt9"] {
        assert_eq!(
            ProgramName::parse(taken),
            Err(ValueProblem::NotInList),
            "{taken}"
        );
    }
    assert!(ProgramName::parse("com10").is_ok());
    assert!(ProgramName::parse(&"a".repeat(PROGRAM_NAME_MAX)).is_ok());
    assert_eq!(
        ProgramName::parse(&"a".repeat(PROGRAM_NAME_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
}

/// PN-3: look-alike names do not match.
#[test]
fn look_alike_names_do_not_match() {
    // exact comparison: no case folding, no trailing space, no format characters
    for odd in [
        "Calendars",
        "calendars ",
        " calendars",
        "calen\u{200b}dars",
        "calendars\n",
    ] {
        assert!(ProgramName::parse(odd).is_err(), "{odd:?}");
    }
}
