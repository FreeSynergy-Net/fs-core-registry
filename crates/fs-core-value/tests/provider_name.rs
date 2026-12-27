//! The provider key of a module: dotted ASCII, the first a letter, case counts.
//!
//! Pattern: Conformance rows.

use fs_core_value::{CheckedName, PROVIDER_NAME_MAX, ProviderName, ValueProblem};

#[test]
fn a_provider_name_is_kept_as_written() {
    for good in [
        "net.example.catalog",
        "A",
        "a-b_c.D9",
        "x".repeat(PROVIDER_NAME_MAX).as_str(),
    ] {
        assert_eq!(ProviderName::parse(good).unwrap().as_str(), good);
    }
}

#[test]
fn a_provider_name_refuses_what_is_not_a_key() {
    assert_eq!(ProviderName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        ProviderName::parse(&"x".repeat(PROVIDER_NAME_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
    for bad in [
        "1a", ".a", "-a", "_a", "a b", " a", "a ", "a/b", "a:b", "pérson", "a\n",
    ] {
        assert_eq!(
            ProviderName::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
}
