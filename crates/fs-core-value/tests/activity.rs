//! `ActivityKind`: the closed list of activity words.
//!
//! Pattern: Conformance rows.

use std::collections::HashSet;

use fs_core_value::{ActivityKind, ValueProblem};

/// AK-1: every word round trips through `parse`, `FromStr` and `Display`.
#[test]
fn ak1_every_word_round_trips() {
    for kind in ActivityKind::ALL {
        let word = kind.as_str();
        assert_eq!(ActivityKind::parse(word), Ok(*kind));
        assert_eq!(word.parse::<ActivityKind>(), Ok(*kind));
        assert_eq!(kind.to_string(), word);
    }
}

/// AK-2: a typo, a lower-case word and an empty text are refused as not in the list.
#[test]
fn ak2_typo_and_lower_case_are_refused() {
    for text in [
        "Creat",
        "view",
        "create",
        "VIEW",
        "",
        " View",
        "View ",
        "Tentative",
    ] {
        assert_eq!(
            ActivityKind::parse(text),
            Err(ValueProblem::NotInList),
            "{text:?}"
        );
    }
}

/// AK-3: `ALL` has 17 entries without a duplicate, and no word repeats.
#[test]
fn ak3_all_has_seventeen_without_duplicate() {
    assert_eq!(ActivityKind::ALL.len(), 17);
    let kinds: HashSet<_> = ActivityKind::ALL.iter().collect();
    assert_eq!(kinds.len(), 17);
    let words: HashSet<_> = ActivityKind::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(words.len(), 17);
}

/// AK-4: every `activity` value the module catalogs use today parses.
#[test]
fn ak4_the_catalog_words_parse() {
    for word in [
        "Add", "Create", "Delete", "Move", "Read", "Remove", "Update", "View",
    ] {
        assert!(ActivityKind::parse(word).is_ok(), "{word}");
    }
}

#[cfg(feature = "serde")]
mod with_serde {
    use super::{ActivityKind, ValueProblem};

    /// AK-5: serde writes the word and reads it back.
    #[test]
    fn ak5_serde_round_trips() {
        for kind in ActivityKind::ALL {
            let json = serde_json::to_string(kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.as_str()));
            assert_eq!(serde_json::from_str::<ActivityKind>(&json).unwrap(), *kind);
        }
    }

    /// AK-6: serde refuses a typo, a lower-case word and a non-text with the message key of the problem.
    #[test]
    fn ak6_serde_refuses() {
        for json in ["\"view\"", "\"Creat\"", "\"\""] {
            let text = serde_json::from_str::<ActivityKind>(json)
                .unwrap_err()
                .to_string();
            assert!(
                text.contains(&ValueProblem::NotInList.to_string()),
                "{text}"
            );
        }
        assert!(serde_json::from_str::<ActivityKind>("3").is_err());
    }
}
