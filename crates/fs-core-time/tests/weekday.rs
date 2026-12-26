//! The weekday: rows WD-1 to WD-4.
//!
//! Pattern: Conformance rows (golden weekdays, index round trip, names, order).

use fs_core_time::{Date, WallTime, Weekday};

const WEEK: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

/// WD-1: the index counts from Monday, 0 to 6, and 7 is refused.
#[test]
fn wd1_index_round_trip() {
    for (index, day) in (0_u8..).zip(WEEK) {
        assert_eq!(day.monday_index(), index);
        assert_eq!(Weekday::from_monday_index(index), Some(day));
    }
    assert_eq!(Weekday::from_monday_index(7), None);
    assert_eq!(Weekday::from_monday_index(255), None);
}

/// WD-2: code keys (lower case English), the same for `as_str` and `Display`; order follows the index.
#[test]
fn wd2_names_and_order() {
    let names = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ];
    for (day, name) in WEEK.into_iter().zip(names) {
        assert_eq!(day.as_str(), name);
        assert_eq!(day.to_string(), name);
    }
    assert!(WEEK.windows(2).all(|pair| pair[0] < pair[1]));
}

/// WD-3: golden dates. 1970-01-01 (day 0) was a Thursday; the others are checked by counting from it: 2000-01-01 is day
/// 10957, and 10957 + 3 = 10960 = 7 * 1565 + 5, Saturday. 0000-01-01 is day -719528, and -719525 = 7 * -102790 + 5,
/// Saturday (proleptic Gregorian). 9999-12-31 is day 2932896, and 2932899 = 7 * 418985 + 4, Friday.
#[test]
fn wd3_golden_dates() {
    let cases = [
        ((1970, 1, 1), Weekday::Thursday),
        ((2000, 1, 1), Weekday::Saturday),
        ((2024, 2, 29), Weekday::Thursday),
        ((2026, 12, 26), Weekday::Saturday),
        ((0, 1, 1), Weekday::Saturday),
        ((9999, 12, 31), Weekday::Friday),
    ];
    for ((year, month, day), expected) in cases {
        let date = Date::new(year, month, day).unwrap();
        assert_eq!(
            i64::from(expected.monday_index()),
            (date.to_days() + 3).rem_euclid(7)
        );
        assert_eq!(date.weekday(), expected, "{date}");
    }
}

/// WD-4: a week of consecutive days runs Monday to Sunday, and a wall time has the weekday of its date at any clock time.
#[test]
fn wd4_consecutive_days_and_wall_time() {
    let monday = Date::new(2026, 12, 21).unwrap();
    for (offset, day) in (0_i64..).zip(WEEK) {
        let date = Date::from_days(monday.to_days() + offset).unwrap();
        assert_eq!(date.weekday(), day);
        let wall = WallTime::new(date.year(), date.month(), date.day(), 23, 59, 59).unwrap();
        assert_eq!(wall.weekday(), day);
    }
}
