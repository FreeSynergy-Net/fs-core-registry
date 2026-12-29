//! The Unicode format characters (category `Cf`, Unicode 16): the list is the one the library `fs-lib-package-spec` carried, every range
//! is checked at both ends, in the middle and on both neighbours.
//!
//! Pattern: Conformance rows.

use fs_core_characters::{FORMAT_RANGES, is_bidi_control, is_format_character};

/// The expected list, written out again here on purpose: the rows must not test the list against itself.
const EXPECTED: [(u32, u32); 21] = [
    (0x00AD, 0x00AD),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

fn is_format(code: u32) -> bool {
    is_format_character(char::from_u32(code).expect("a scalar value"))
}

#[test]
fn the_list_has_the_21_ranges_of_unicode_16_in_order_without_overlap() {
    assert_eq!(FORMAT_RANGES, EXPECTED);
    for pair in FORMAT_RANGES.windows(2) {
        assert!(pair[0].1 < pair[1].0, "{pair:?} is not ascending and apart");
    }
    for &(first, last) in &FORMAT_RANGES {
        assert!(first <= last);
    }
}

#[test]
fn every_range_holds_both_ends_and_the_middle_and_ends_on_its_neighbours() {
    for &(first, last) in &EXPECTED {
        assert!(is_format(first), "first end {first:#X}");
        assert!(is_format(last), "last end {last:#X}");
        assert!(
            is_format(first + (last - first) / 2),
            "middle of {first:#X}"
        );
        assert!(!is_format(first - 1), "below {first:#X}");
        assert!(!is_format(last + 1), "above {last:#X}");
    }
}

#[test]
fn every_code_point_of_every_range_is_a_format_character() {
    let mut count = 0_u32;
    for &(first, last) in &EXPECTED {
        for code in first..=last {
            assert!(is_format(code), "{code:#X}");
            count += 1;
        }
    }
    assert_eq!(count, 170, "the number of Cf code points in the 21 ranges");
}

#[test]
fn ordinary_characters_and_the_line_separators_are_not_format_characters() {
    for c in [
        'a',
        'Z',
        '0',
        ' ',
        '\n',
        '\t',
        '\u{e9}',
        '\u{4e2d}',
        '\u{1F600}',
    ] {
        assert!(!is_format_character(c), "{c:?}");
    }
    // U+2028 and U+2029 are categories Zl and Zp, not Cf: the caller that refuses them asks for them itself.
    assert!(!is_format_character('\u{2028}'));
    assert!(!is_format_character('\u{2029}'));
}

#[test]
fn the_bidirectional_controls_and_the_zero_width_marks_are_found() {
    for c in [
        '\u{202E}',
        '\u{2066}',
        '\u{2069}',
        '\u{200B}',
        '\u{200D}',
        '\u{FEFF}',
        '\u{AD}',
        '\u{E0041}',
    ] {
        assert!(is_format_character(c), "{c:?}");
    }
}

#[test]
fn the_bidirectional_controls_are_the_nine_embeddings_overrides_and_isolates_and_all_are_format_characters()
 {
    let bidi: Vec<u32> = (0x202A..=0x202E).chain(0x2066..=0x2069).collect();
    assert_eq!(bidi.len(), 9);
    for code in &bidi {
        let c = char::from_u32(*code).expect("a scalar value");
        assert!(is_bidi_control(c), "{code:#X}");
        assert!(is_format_character(c), "{code:#X} is also Cf");
    }
    for edge in [0x2029, 0x202F, 0x2065, 0x206A] {
        assert!(!is_bidi_control(char::from_u32(edge).unwrap()), "{edge:#X}");
    }
}

#[test]
fn the_marks_the_joiners_and_other_format_characters_are_not_bidirectional_controls() {
    for c in [
        '\u{200B}',
        '\u{200C}',
        '\u{200D}',
        '\u{200E}',
        '\u{200F}',
        '\u{AD}',
        '\u{FEFF}',
        '\u{600}',
        '\u{E0067}',
        '\u{E007F}',
        'a',
    ] {
        assert!(!is_bidi_control(c), "{c:?}");
    }
}
