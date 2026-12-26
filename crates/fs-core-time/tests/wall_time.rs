//! The wall time: rows WT-1 to WT-9.
//!
//! Pattern: Conformance rows (golden texts, every refusal, calendar edges).

use fs_core_time::{Date, TimeProblem, WallTime};

fn make(y: u16, mo: u8, d: u8, h: u8, mi: u8, s: u8) -> Result<WallTime, TimeProblem> {
    WallTime::new(y, mo, d, h, mi, s)
}

/// WT-1: golden texts, fields and round trip.
#[test]
fn wt1_golden_and_round_trip() {
    for (fields, text) in [
        ((2026, 12, 26, 9, 5, 7), "2026-12-26T09:05:07"),
        ((0, 1, 1, 0, 0, 0), "0000-01-01T00:00:00"),
        ((9999, 12, 31, 23, 59, 59), "9999-12-31T23:59:59"),
    ] {
        let (y, mo, d, h, mi, s) = fields;
        let value = make(y, mo, d, h, mi, s).unwrap();
        assert_eq!(value.text(), text);
        assert_eq!(value.to_string(), text);
        assert_eq!(text.len(), 19);
        assert_eq!(WallTime::parse(text), Ok(value));
        assert_eq!(WallTime::parse(&value.text()), Ok(value));
    }
    let value = make(2026, 12, 26, 9, 5, 7).unwrap();
    assert_eq!(
        (
            value.year(),
            value.month(),
            value.day(),
            value.hour(),
            value.minute(),
            value.second()
        ),
        (2026, 12, 26, 9, 5, 7)
    );
}

/// WT-2: leap years, 1900 no, 2000 yes, 2024 yes.
#[test]
fn wt2_leap_years() {
    assert_eq!(make(1900, 2, 29, 0, 0, 0), Err(TimeProblem::OutOfRange));
    assert!(make(2000, 2, 29, 0, 0, 0).is_ok());
    assert!(make(2024, 2, 29, 0, 0, 0).is_ok());
    assert_eq!(make(2023, 2, 29, 0, 0, 0), Err(TimeProblem::OutOfRange));
    assert!(make(0, 2, 29, 0, 0, 0).is_ok());
    assert_eq!(
        WallTime::parse("1900-02-29T00:00:00"),
        Err(TimeProblem::OutOfRange)
    );
    assert!(WallTime::parse("2000-02-29T00:00:00").is_ok());
}

/// WT-3: month ends.
#[test]
fn wt3_month_ends() {
    for (month, last) in [
        (1, 31),
        (2, 28),
        (3, 31),
        (4, 30),
        (5, 31),
        (6, 30),
        (7, 31),
        (8, 31),
        (9, 30),
        (10, 31),
        (11, 30),
        (12, 31),
    ] {
        assert!(make(2023, month, last, 0, 0, 0).is_ok(), "{month}");
        assert_eq!(
            make(2023, month, last + 1, 0, 0, 0),
            Err(TimeProblem::OutOfRange),
            "{month}"
        );
        assert_eq!(
            make(2023, month, 0, 0, 0, 0),
            Err(TimeProblem::OutOfRange),
            "{month}"
        );
    }
    assert_eq!(make(2023, 0, 1, 0, 0, 0), Err(TimeProblem::OutOfRange));
    assert_eq!(make(2023, 13, 1, 0, 0, 0), Err(TimeProblem::OutOfRange));
}

/// WT-4: hour, minute and second bounds; second 60 and year 10000 are refused.
#[test]
fn wt4_clock_bounds() {
    assert_eq!(make(2026, 1, 1, 24, 0, 0), Err(TimeProblem::OutOfRange));
    assert_eq!(make(2026, 1, 1, 0, 60, 0), Err(TimeProblem::OutOfRange));
    assert_eq!(make(2026, 1, 1, 0, 0, 60), Err(TimeProblem::OutOfRange));
    assert_eq!(make(10_000, 1, 1, 0, 0, 0), Err(TimeProblem::OutOfRange));
    assert_eq!(
        WallTime::parse("2016-12-31T23:59:60"),
        Err(TimeProblem::OutOfRange)
    );
    assert_eq!(
        WallTime::parse("2026-13-01T00:00:00"),
        Err(TimeProblem::OutOfRange)
    );
    assert_eq!(
        WallTime::parse("2026-01-01T24:00:00"),
        Err(TimeProblem::OutOfRange)
    );
}

/// WT-5: one spelling, every other text is refused.
#[test]
fn wt5_refusals() {
    assert_eq!(WallTime::parse(""), Err(TimeProblem::Empty));
    for text in [
        "2026-12-26T09:05:07Z",
        "2026-12-26T09:05:07.000",
        "2026-12-26T09:05:07+01:00",
        "2026-12-26T09:05:070",
        "２026-12-26T09:05:07",
    ] {
        assert_eq!(WallTime::parse(text), Err(TimeProblem::TooLong), "{text}");
    }
    for text in [
        "2026-12-26t09:05:07",
        "2026-12-26 09:05:07",
        "2026/12/26T09:05:07",
        "2026-12-26T09-05-07",
        "2026-12-26T09:05:0",
        "2026-12-26",
        "26-12-26T09:05:07",
        "2026-1-26T09:05:075",
        "+026-12-26T09:05:07",
        "2026-12-26T09:05:0x",
    ] {
        assert_eq!(WallTime::parse(text), Err(TimeProblem::Character), "{text}");
    }
}

/// WT-6: ordering is by the fields, field by field from the year.
#[test]
fn wt6_ordering() {
    let early = make(2026, 12, 26, 9, 5, 7).unwrap();
    for later in [
        make(2026, 12, 26, 9, 5, 8).unwrap(),
        make(2026, 12, 26, 9, 6, 0).unwrap(),
        make(2026, 12, 26, 10, 0, 0).unwrap(),
        make(2026, 12, 27, 0, 0, 0).unwrap(),
        make(2027, 1, 1, 0, 0, 0).unwrap(),
    ] {
        assert!(early < later);
    }
    let mut list = [
        make(2027, 1, 1, 0, 0, 0).unwrap(),
        early,
        make(0, 1, 1, 0, 0, 0).unwrap(),
    ];
    list.sort();
    assert_eq!(list[0].year(), 0);
    assert_eq!(list[1], early);
}

/// WT-7: known second counts, the edges and the seconds before 1970.
#[test]
fn wt7_seconds_known_values() {
    assert_eq!(make(1970, 1, 1, 0, 0, 0).unwrap().to_seconds(), 0);
    assert_eq!(make(1970, 1, 1, 0, 0, 1).unwrap().to_seconds(), 1);
    assert_eq!(make(1969, 12, 31, 23, 59, 59).unwrap().to_seconds(), -1);
    assert_eq!(make(1970, 1, 2, 0, 0, 0).unwrap().to_seconds(), 86_400);
    assert_eq!(make(2000, 1, 1, 0, 0, 0).unwrap().to_seconds(), 946_684_800);
    assert_eq!(
        make(2024, 2, 29, 12, 30, 45).unwrap().to_seconds(),
        1_709_209_845
    );
    assert_eq!(
        make(0, 1, 1, 0, 0, 0).unwrap().to_seconds(),
        -62_167_219_200
    );
    assert_eq!(
        make(9999, 12, 31, 23, 59, 59).unwrap().to_seconds(),
        253_402_300_799
    );
    assert_eq!(WallTime::from_seconds(0), make(1970, 1, 1, 0, 0, 0));
    assert_eq!(WallTime::from_seconds(-1), make(1969, 12, 31, 23, 59, 59));
    assert_eq!(
        WallTime::from_seconds(1_709_209_845),
        make(2024, 2, 29, 12, 30, 45)
    );
    assert_eq!(
        WallTime::from_seconds(-62_167_219_200),
        make(0, 1, 1, 0, 0, 0)
    );
    assert_eq!(
        WallTime::from_seconds(253_402_300_799),
        make(9999, 12, 31, 23, 59, 59)
    );
}

/// WT-8: the round trip over a spread of the range plus every edge, and one past each bound.
#[test]
fn wt8_seconds_round_trip_and_bounds() {
    for seconds in (-62_167_219_200..=253_402_300_799).step_by(1_000_003) {
        let value = WallTime::from_seconds(seconds).unwrap();
        assert_eq!(value.to_seconds(), seconds);
        assert_eq!(WallTime::parse(&value.text()), Ok(value));
    }
    for seconds in [
        -62_167_219_200,
        -62_167_219_199,
        -86_401,
        -86_400,
        -1,
        0,
        1,
        86_399,
        86_400,
        253_402_300_798,
        253_402_300_799,
    ] {
        assert_eq!(
            WallTime::from_seconds(seconds).unwrap().to_seconds(),
            seconds
        );
    }
    for seconds in [-62_167_219_201, 253_402_300_800, i64::MIN, i64::MAX] {
        assert_eq!(
            WallTime::from_seconds(seconds),
            Err(TimeProblem::OutOfRange)
        );
    }
}

/// WT-9: the date of a wall time agrees with the days of the seconds.
#[test]
fn wt9_date_agrees_with_seconds() {
    let value = make(2024, 2, 29, 23, 59, 59).unwrap();
    assert_eq!(value.date(), Date::new(2024, 2, 29).unwrap());
    assert_eq!(
        value.to_seconds().div_euclid(86_400),
        value.date().to_days()
    );
    let before = make(1969, 12, 31, 0, 0, 1).unwrap();
    assert_eq!(before.date().to_days(), -1);
    assert_eq!(before.to_seconds().div_euclid(86_400), -1);
}
