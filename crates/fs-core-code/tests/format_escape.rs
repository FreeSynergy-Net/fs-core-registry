//! A code shown in a log escapes every Unicode format character, by the one list of `fs-core-characters`: also the ranges the earlier
//! copy of the list missed.
//!
//! Pattern: Conformance rows.

use fs_core_code::{Coded, ErrorCode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Demo {
    One,
}

impl ErrorCode for Demo {
    const PREFIX: &'static str = "demo-error-";
    const ALL: &'static [Self] = &[Self::One];
    fn as_str(self) -> &'static str {
        "one"
    }
}

#[test]
fn the_ranges_the_earlier_copy_missed_and_the_separators_are_escaped() {
    for (c, escape) in [
        ('\u{890}', "\\u{890}"),
        ('\u{891}', "\\u{891}"),
        ('\u{13430}', "\\u{13430}"),
        ('\u{1343F}', "\\u{1343f}"),
        ('\u{1BCA0}', "\\u{1bca0}"),
        ('\u{1BCA3}', "\\u{1bca3}"),
        ('\u{2028}', "\\u{2028}"),
        ('\u{200D}', "\\u{200d}"),
    ] {
        let shown = Coded::new(Demo::One)
            .with_text("t", format!("a{c}b"))
            .erase()
            .to_string();
        assert!(!shown.contains(c), "{c:?} must not appear in {shown:?}");
        assert!(shown.contains(escape), "{escape} in {shown:?}");
    }
}

#[test]
fn plain_text_and_the_neighbours_of_the_ranges_are_not_escaped() {
    let shown = Coded::new(Demo::One)
        .with_text("t", "größe-日本 \u{88F}\u{892}")
        .erase()
        .to_string();
    assert!(shown.contains("größe-日本"), "{shown:?}");
    assert!(
        shown.contains('\u{88F}') && shown.contains('\u{892}'),
        "{shown:?}"
    );
}
