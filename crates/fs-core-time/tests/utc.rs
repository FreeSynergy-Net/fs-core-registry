//! The instant: rows UT-1 to UT-4.
//!
//! Pattern: Conformance rows (known instants, the edges of the year range).

use fs_core_time::Utc;

/// UT-1: an instant is milliseconds, compared and sorted as numbers.
#[test]
fn ut1_millis_and_order() {
    let (a, b) = (Utc::from_millis(5), Utc::from_millis(-5));
    assert_eq!((a.millis(), b.millis()), (5, -5));
    assert!(b < a);
}

/// UT-2: known instants have their canonical text.
#[test]
fn ut2_known_instants() {
    for (ms, text) in [
        (0, "1970-01-01T00:00:00.000Z"),
        (1_700_000_000_123, "2023-11-14T22:13:20.123Z"),
        (1_794_821_405_123, "2026-11-16T09:30:05.123Z"),
        (-1, "1969-12-31T23:59:59.999Z"),
        (951_782_400_000, "2000-02-29T00:00:00.000Z"),
    ] {
        assert_eq!(
            Utc::from_millis(ms).to_rfc3339().as_deref(),
            Some(text),
            "{ms}"
        );
    }
}

/// UT-3: the first and last instant with a text are the edges of the years 0 to 9999; one more is none.
#[test]
fn ut3_the_year_range_edges() {
    assert_eq!(
        Utc::from_millis(-62_167_219_200_000)
            .to_rfc3339()
            .as_deref(),
        Some("0000-01-01T00:00:00.000Z")
    );
    assert_eq!(
        Utc::from_millis(253_402_300_799_999)
            .to_rfc3339()
            .as_deref(),
        Some("9999-12-31T23:59:59.999Z")
    );
    assert_eq!(Utc::from_millis(-62_167_219_200_001).to_rfc3339(), None);
    assert_eq!(Utc::from_millis(253_402_300_800_000).to_rfc3339(), None);
}

/// UT-4: the text of a leap day and of the day after it.
#[test]
fn ut4_leap_days() {
    assert_eq!(
        Utc::from_millis(1_709_164_800_000).to_rfc3339().as_deref(),
        Some("2024-02-29T00:00:00.000Z")
    );
    assert_eq!(
        Utc::from_millis(1_709_251_200_000).to_rfc3339().as_deref(),
        Some("2024-03-01T00:00:00.000Z")
    );
}
