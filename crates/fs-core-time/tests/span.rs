//! The span: rows SP-1 to SP-6.
//!
//! Pattern: Conformance rows (canonical spelling table, refusals, bounds, round trips).

use fs_core_time::{SPAN_LIMITS, Span, TimeProblem};

/// SP-1: the canonical spelling table, both directions.
#[test]
fn sp1_canonical_table() {
    for (days, seconds, text) in [
        (0, 0, "PT0S"),
        (1, 0, "P1D"),
        (0, 90, "PT1M30S"),
        (0, 3600, "PT1H"),
        (1, 3600, "P1DT1H"),
        (0, 1, "PT1S"),
        (0, 60, "PT1M"),
        (0, 3661, "PT1H1M1S"),
        (0, 3601, "PT1H1S"),
        (0, 86_400, "PT24H"),
        (2, 59, "P2DT59S"),
        (36_500, 0, "P36500D"),
        (0, 4_294_967_295, "PT1193046H28M15S"),
    ] {
        let span = Span::new(days, seconds).unwrap();
        assert_eq!(span.text(), text);
        assert_eq!(span.to_string(), text);
        assert_eq!(Span::parse(text), Ok(span), "{text}");
        assert_eq!((span.days(), span.seconds()), (days, seconds));
    }
}

/// SP-2: a day is not 86400 seconds, the parts are never merged.
#[test]
fn sp2_never_merged() {
    assert_ne!(Span::new(1, 0), Span::new(0, 86_400));
    assert_ne!(Span::parse("P1D"), Span::parse("PT24H"));
}

/// SP-3: other spellings and shapes are refused.
#[test]
fn sp3_refusals() {
    assert_eq!(Span::parse(""), Err(TimeProblem::Empty));
    for text in [
        "P1W",
        "PT1.5S",
        "PT1,5S",
        "-P1D",
        "+P1D",
        "PT60S",
        "PT61M",
        "P0D",
        "T1H",
        "P",
        "PT",
        "P1DT",
        "P1DT0S",
        "PT0M",
        "PT01S",
        "P01D",
        "PT1S1M",
        "PT1M1H",
        "P1HT",
        "P1D1D",
        "PT1H1H",
        "PTT1H",
        "P1DT1DT",
        "pt1s",
        "P1d",
        "PT1s",
        "PT 1S",
        "P1",
        "PT1",
        "PT1X",
        "PTS",
        "PDT1S",
        "P1DT1H ",
        " P1D",
        "P-1D",
        "PT-1S",
        "P1Y",
        "P1M",
        "P1DT1H1M1S1",
        "PT1H0M1S",
    ] {
        assert_eq!(Span::parse(text), Err(TimeProblem::Character), "{text:?}");
    }
}

/// SP-4: the bounds, days 36500 and seconds 4294967295.
#[test]
fn sp4_bounds() {
    assert_eq!(
        (SPAN_LIMITS.days, SPAN_LIMITS.seconds),
        (36_500, 4_294_967_295)
    );
    assert!(Span::new(36_500, 4_294_967_295).is_ok());
    assert_eq!(Span::new(36_501, 0), Err(TimeProblem::OutOfRange));
    assert_eq!(Span::new(0, 4_294_967_296), Err(TimeProblem::OutOfRange));
    assert_eq!(Span::parse("P36501D"), Err(TimeProblem::OutOfRange));
    assert_eq!(
        Span::parse("PT1193046H28M16S"),
        Err(TimeProblem::OutOfRange)
    );
    assert_eq!(
        Span::parse("PT99999999999999999999H"),
        Err(TimeProblem::OutOfRange)
    );
    assert_eq!(
        Span::parse("P99999999999999999999D"),
        Err(TimeProblem::OutOfRange)
    );
    assert_eq!(Span::parse("P4294967296D"), Err(TimeProblem::OutOfRange));
}

/// SP-5: round trip over a spread of values, every accepted text is its own canonical form.
#[test]
fn sp5_round_trip() {
    for days in [0, 1, 7, 365, 36_500] {
        for seconds in [
            0,
            1,
            59,
            60,
            61,
            3599,
            3600,
            3601,
            86_399,
            86_400,
            1_000_000,
            4_294_967_295,
        ] {
            let span = Span::new(days, seconds).unwrap();
            let parsed = Span::parse(&span.text()).unwrap();
            assert_eq!(parsed, span);
            assert_eq!(parsed.text(), span.text());
        }
    }
}

/// SP-6: ordering is by days, then seconds.
#[test]
fn sp6_ordering() {
    assert!(Span::new(0, 5).unwrap() < Span::new(0, 6).unwrap());
    assert!(Span::new(0, 4_000_000_000).unwrap() < Span::new(1, 0).unwrap());
    assert!(Span::new(1, 5).unwrap() > Span::new(1, 4).unwrap());
}
