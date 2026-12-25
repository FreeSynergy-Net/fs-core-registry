//! Checked names: kind, command word, module. One row per refusal; the program name has its own file.
//!
//! Pattern: Conformance rows.

use fs_core_value::{
    COMMAND_WORD_MAX, CheckedName, CommandWord, KIND_NAME_MAX, KindName, MODULE_NAME_MAX,
    ModuleName, ValueProblem, check_kebab,
};

const GOOD_KINDS: [&str; 6] = ["Person", "Task", "a", "scene.mesh", "A-b_c.1", "Z9"];
const BAD_KINDS: [&str; 14] = [
    " Person", "Person ", "1a", ".a", "-a", "_a", "a b", "a/b", "a:b", "a\n", "a\0", "Persön",
    "Äa", "aé",
];
const GOOD_WORDS: [&str; 5] = ["create", "member-add", "a", "x9", "a-1-b"];
const BAD_WORDS: [&str; 16] = [
    "Create", "1a", "-a", "a-", "a--b", "a_b", "a.b", ".a", "a.", "a b", "a/b", "a*", " a", "a\n",
    "pérson", "a\0",
];

/// NM-1: a good kind name is kept as written.
#[test]
fn nm1_kind_name_keeps_a_good_name_as_written() {
    let longest = "a".repeat(KIND_NAME_MAX);
    for text in GOOD_KINDS.into_iter().chain([longest.as_str()]) {
        let name = KindName::parse(text).unwrap();
        assert_eq!((name.as_str(), name.to_string().as_str()), (text, text));
    }
}

/// NM-2: a kind name refuses empty, too long and every bad character; case counts.
#[test]
fn nm2_kind_name_refuses_what_is_no_name() {
    assert_eq!(KindName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(KIND_NAME_MAX, 64);
    assert_eq!(KindName::parse(&"a".repeat(65)), Err(ValueProblem::TooLong));
    for text in BAD_KINDS {
        assert_eq!(
            KindName::parse(text),
            Err(ValueProblem::Character),
            "{text:?}"
        );
    }
    assert_ne!(KindName::parse("Person"), KindName::parse("person"));
}

/// NM-3: a command word and a module name are kebab words; each refuses the same bad words.
#[test]
fn nm3_command_word_and_module_name_are_kebab_words() {
    assert_eq!((COMMAND_WORD_MAX, MODULE_NAME_MAX), (63, 63));
    for text in GOOD_WORDS {
        assert_eq!(CommandWord::parse(text).unwrap().to_string(), text);
        assert_eq!(ModuleName::parse(text).unwrap().as_str(), text);
        assert_eq!(check_kebab(text), Ok(()));
    }
    for text in BAD_WORDS {
        assert_eq!(
            CommandWord::parse(text),
            Err(ValueProblem::Character),
            "{text:?}"
        );
        assert_eq!(
            ModuleName::parse(text),
            Err(ValueProblem::Character),
            "{text:?}"
        );
    }
}

/// NM-4: an empty or over-long kebab word is refused by its own reason, at the edge of 63 bytes.
#[test]
fn nm4_kebab_word_length_edges() {
    assert_eq!(CommandWord::parse(""), Err(ValueProblem::Empty));
    assert_eq!(ModuleName::parse(""), Err(ValueProblem::Empty));
    assert!(CommandWord::parse(&"a".repeat(63)).is_ok());
    assert!(ModuleName::parse(&"a".repeat(63)).is_ok());
    assert_eq!(
        CommandWord::parse(&"a".repeat(64)),
        Err(ValueProblem::TooLong)
    );
    assert_eq!(
        ModuleName::parse(&"a".repeat(64)),
        Err(ValueProblem::TooLong)
    );
}
