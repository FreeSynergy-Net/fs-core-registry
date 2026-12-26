//! The date: rows DT-1 to DT-5.
//!
//! Pattern: Conformance rows (golden texts, day counts, every refusal, round trips).

use fs_core_time::{Date, TimeProblem};

fn make(y: u16, mo: u8, d: u8) -> Result<Date, TimeProblem> {
    Date::new(y, mo, d)
}

/// DT-1: golden texts, fields, ordering and round trip of the text.
#[test]
fn dt1_golden_and_order() {
    for ((y, mo, d), text) in [
        ((2026, 12, 26), "2026-12-26"),
        ((0, 1, 1), "0000-01-01"),
        ((9999, 12, 31), "9999-12-31"),
        ((1970, 1, 1), "1970-01-01"),
    ] {
        let value = make(y, mo, d).unwrap();
        assert_eq!(value.text(), text);
        assert_eq!(value.to_string(), text);
        assert_eq!(Date::parse(text), Ok(value));
        assert_eq!((value.year(), value.month(), value.day()), (y, mo, d));
    }
    assert!(make(2026, 12, 26).unwrap() < make(2026, 12, 27).unwrap());
    assert!(make(2026, 12, 31).unwrap() < make(2027, 1, 1).unwrap());
    assert!(make(2026, 1, 31).unwrap() < make(2026, 2, 1).unwrap());
}

/// DT-2: leap years and month ends.
#[test]
fn dt2_leap_years_and_month_ends() {
    assert_eq!(make(1900, 2, 29), Err(TimeProblem::OutOfRange));
    assert!(make(2000, 2, 29).is_ok());
    assert!(make(2024, 2, 29).is_ok());
    assert_eq!(make(2023, 2, 29), Err(TimeProblem::OutOfRange));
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
        assert!(make(2023, month, last).is_ok(), "{month}");
        assert_eq!(make(2023, month, last + 1), Err(TimeProblem::OutOfRange));
        assert_eq!(make(2023, month, 0), Err(TimeProblem::OutOfRange));
    }
    assert_eq!(make(2023, 0, 1), Err(TimeProblem::OutOfRange));
    assert_eq!(make(2023, 13, 1), Err(TimeProblem::OutOfRange));
    assert_eq!(make(10_000, 1, 1), Err(TimeProblem::OutOfRange));
}

/// DT-3: every refusal of `parse`.
#[test]
fn dt3_parse_refusals() {
    assert_eq!(Date::parse(""), Err(TimeProblem::Empty));
    for text in ["2024-02-03T", "2024-02-031", "2024-02-03Z", "２024-02-03"] {
        assert_eq!(Date::parse(text), Err(TimeProblem::TooLong), "{text}");
    }
    // A multi-byte character inside exactly ten bytes: it is refused by shape and never sliced.
    for text in [
        "2024-02-0",
        "2024-2-3",
        "2024/02/03",
        "2024-02/03",
        "2024 02 03",
        "+024-02-03",
        "2024-02-0x",
        "2024-02-é",
        "é24-02-03",
        "2024-0é-3",
    ] {
        assert_eq!(Date::parse(text), Err(TimeProblem::Character), "{text}");
    }
    for text in [
        "2024-02-30",
        "2024-13-01",
        "0000-00-10",
        "2023-02-29",
        "2024-01-00",
    ] {
        assert_eq!(Date::parse(text), Err(TimeProblem::OutOfRange), "{text}");
    }
}

/// DT-4: known day counts, the edges and the days before 1970.
#[test]
fn dt4_day_counts() {
    assert_eq!(make(1970, 1, 1).unwrap().to_days(), 0);
    assert_eq!(make(1970, 1, 2).unwrap().to_days(), 1);
    assert_eq!(make(1969, 12, 31).unwrap().to_days(), -1);
    assert_eq!(make(2000, 3, 1).unwrap().to_days(), 11_017);
    assert_eq!(make(2024, 2, 29).unwrap().to_days(), 19_782);
    assert_eq!(make(0, 1, 1).unwrap().to_days(), -719_528);
    assert_eq!(make(9999, 12, 31).unwrap().to_days(), 2_932_896);
    assert_eq!(Date::from_days(0), make(1970, 1, 1));
    assert_eq!(Date::from_days(-1), make(1969, 12, 31));
    assert_eq!(Date::from_days(19_782), make(2024, 2, 29));
    assert_eq!(Date::from_days(-719_528), make(0, 1, 1));
    assert_eq!(Date::from_days(2_932_896), make(9999, 12, 31));
}

/// DT-5: the round trip of the day count over the whole range, and out of range one past each bound.
#[test]
fn dt5_round_trip_and_bounds() {
    for days in (-719_528..=2_932_896).step_by(37) {
        let date = Date::from_days(days).unwrap();
        assert_eq!(date.to_days(), days);
        assert_eq!(Date::parse(&date.text()), Ok(date));
    }
    for days in [-719_528, -719_527, 2_932_895, 2_932_896] {
        assert_eq!(Date::from_days(days).unwrap().to_days(), days);
    }
    let mut previous = Date::from_days(-719_528).unwrap();
    for days in -719_527..=2_932_896 {
        let date = Date::from_days(days).unwrap();
        assert!(previous < date);
        previous = date;
    }
    assert_eq!(Date::from_days(-719_529), Err(TimeProblem::OutOfRange));
    assert_eq!(Date::from_days(2_932_897), Err(TimeProblem::OutOfRange));
    assert_eq!(Date::from_days(i64::MIN), Err(TimeProblem::OutOfRange));
    assert_eq!(Date::from_days(i64::MAX), Err(TimeProblem::OutOfRange));
}
