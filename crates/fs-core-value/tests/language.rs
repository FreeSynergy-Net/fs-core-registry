//! The language name: the shape of a BCP 47 tag, case kept as written.
//!
//! Pattern: Conformance rows.

use fs_core_value::{CheckedName, LANGUAGE_MAX, Language, ValueProblem};

#[test]
fn a_language_is_subtags_of_letters_and_digits_that_keep_their_case() {
    for good in [
        "de",
        "pt-BR",
        "zh-Hant-TW",
        "de-CH-1996",
        "es-419",
        "EN-us",
        "sgn-DE",
    ] {
        let tag = Language::parse(good).expect(good);
        assert_eq!(tag.as_str(), good);
        assert_eq!(tag.to_string(), good);
    }
    assert_eq!(Language::parse("pt-BR").unwrap().primary(), "pt");
    assert_eq!(Language::parse("de").unwrap().primary(), "de");
}

#[test]
fn english_is_the_fallback_and_is_a_valid_tag() {
    let en = Language::english();
    assert_eq!(en.as_str(), "en");
    assert_eq!(Language::parse("en"), Ok(en));
}

#[test]
fn an_empty_or_too_long_tag_is_refused_with_its_own_word() {
    assert_eq!(Language::parse(""), Err(ValueProblem::Empty));
    let longest = format!("de-{}", "a".repeat(LANGUAGE_MAX - 3));
    assert_eq!(longest.len(), LANGUAGE_MAX);
    // a subtag of more than 8 bytes is a shape error before the length matters
    assert_eq!(Language::parse(&longest), Err(ValueProblem::Character));
    let long_but_shaped = ["de", "abcdefgh", "abcdefgh", "abcdefgh", "abcde"].join("-");
    assert_eq!(long_but_shaped.len(), LANGUAGE_MAX);
    assert!(Language::parse(&long_but_shaped).is_ok());
    assert_eq!(
        Language::parse(&format!("{long_but_shaped}x")),
        Err(ValueProblem::TooLong)
    );
}

#[test]
fn a_bad_shape_is_refused() {
    for bad in [
        "d",
        "1e",
        "d1",
        "-de",
        "de-",
        "de--CH",
        "de_CH",
        "de CH",
        "deutsche1",
        "de-abcdefghi",
        "d\u{e9}",
        "de-\u{e9}",
    ] {
        assert_eq!(
            Language::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
}
