//! The family of an operating system: the three words, read exactly and written back.
//!
//! Pattern: Conformance rows OF-1 to OF-3.

use fs_core_value::{OsFamily, ValueProblem};

/// OF-1: every family reads back from its word and writes the same word.
#[test]
fn every_family_round_trips() {
    for family in OsFamily::ALL.iter().copied() {
        assert_eq!(OsFamily::parse(family.name()), Ok(family));
        assert_eq!(family.to_string(), family.name());
        assert_eq!(family.name().parse::<OsFamily>(), Ok(family));
    }
}

/// OF-2: the words are the three agreed ones, in this order.
#[test]
fn the_words_are_linux_windows_apple() {
    let words: Vec<&str> = OsFamily::ALL.iter().map(|family| family.name()).collect();
    assert_eq!(words, ["linux", "windows", "apple"]);
}

/// OF-3: only the exact lower-case word reads: no case fold, no spaces, no empty text, no other platform.
#[test]
fn only_the_exact_word_reads() {
    for text in [
        "",
        "Linux",
        "LINUX",
        " linux",
        "linux ",
        "macos",
        "web",
        "windows\n",
    ] {
        assert_eq!(
            OsFamily::parse(text),
            Err(ValueProblem::NotInList),
            "{text:?}"
        );
    }
}
