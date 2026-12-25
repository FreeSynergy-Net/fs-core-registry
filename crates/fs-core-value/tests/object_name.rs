//! `ObjectName` and `ProfileName`: the dotted name of a shared object and the kebab name of a permit profile.
//!
//! Pattern: Conformance rows ON-1 to ON-3, PF-1 to PF-2.

use fs_core_value::{
    CheckedName, OBJECT_NAME_MAX, OBJECT_NAME_SEGMENTS_MAX, ObjectName, PROFILE_NAME_MAX,
    ProfileName, ValueProblem,
};

/// ON-1: a good name is kept as written.
#[test]
fn on1_a_good_name_is_kept_as_written() {
    for text in [
        "common.cancel",
        "icon.document-save",
        "sound.x-freesynergy-done",
        "a.b",
        "a1.2b.c-3",
        "a.b.c.d.e.f.g.h",
    ] {
        let name = ObjectName::parse(text).unwrap();
        assert_eq!((name.as_str(), name.to_string().as_str()), (text, text));
    }
    assert_eq!((OBJECT_NAME_MAX, OBJECT_NAME_SEGMENTS_MAX), (96, 8));
    let longest = format!("a.{}", "b".repeat(OBJECT_NAME_MAX - 2));
    assert!(ObjectName::parse(&longest).is_ok());
}

/// ON-2: each broken rule is refused by its own reason.
#[test]
fn on2_each_broken_rule_has_its_reason() {
    for (written, problem) in [
        ("", ValueProblem::Empty),
        ("common", ValueProblem::NoNamespace),
        ("a.b.c.d.e.f.g.h.i", ValueProblem::TooManySegments),
        ("common..new", ValueProblem::Character),
        ("common.", ValueProblem::Character),
        (".common", ValueProblem::Character),
        ("common.-new", ValueProblem::Character),
        ("common.new-", ValueProblem::Character),
        ("common.new--one", ValueProblem::Character),
        ("menu_new.a", ValueProblem::Character),
        ("Common.new", ValueProblem::Character),
        ("common.nöw", ValueProblem::Character),
        ("common.new\n", ValueProblem::Character),
        ("common new.a", ValueProblem::Character),
    ] {
        assert_eq!(ObjectName::parse(written), Err(problem), "{written:?}");
    }
}

/// ON-3: the edge of 96 bytes.
#[test]
fn on3_length_edge() {
    let long = format!("a.{}", "b".repeat(OBJECT_NAME_MAX - 1));
    assert_eq!(ObjectName::parse(&long), Err(ValueProblem::TooLong));
}

/// PF-1: a kebab word is a profile name and reads as written.
#[test]
fn pf1_a_kebab_word_is_a_profile_name() {
    let name = ProfileName::parse("bot-seat").unwrap();
    assert_eq!(
        (name.as_str(), name.to_string().as_str()),
        ("bot-seat", "bot-seat")
    );
    assert!(ProfileName::parse(&"a".repeat(PROFILE_NAME_MAX)).is_ok());
}

/// PF-2: what is not a kebab word is refused, by its reason.
#[test]
fn pf2_what_is_not_a_kebab_word_is_refused() {
    assert_eq!(ProfileName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        ProfileName::parse(&"a".repeat(PROFILE_NAME_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
    for bad in [
        "Bot",
        "bot_seat",
        "1bot",
        "-bot",
        "bot-",
        "bot--seat",
        "bot.seat",
        "bot seat",
    ] {
        assert_eq!(
            ProfileName::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
}
