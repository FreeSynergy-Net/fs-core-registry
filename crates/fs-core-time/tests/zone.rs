//! The zone name: rows ZN-1 to ZN-4.
//!
//! Pattern: Conformance rows (accept list, refuse list, limits).

use std::collections::HashSet;

use fs_core_time::{TimeProblem, ZONE_LIMITS, Zone};

/// ZN-1: real names are accepted and kept as given.
#[test]
fn zn1_accepts() {
    for text in [
        "UTC",
        "Europe/Berlin",
        "America/Argentina/Buenos_Aires",
        "Etc/GMT+1",
        "Etc/GMT-14",
        "America/Port-au-Prince",
        "Asia/Ho_Chi_Minh",
        "a",
        "0",
        "europe/berlin",
    ] {
        let zone = Zone::parse(text).unwrap();
        assert_eq!(zone.as_str(), text);
        assert_eq!(zone.to_string(), text);
    }
}

/// ZN-2: case counts, there is no folding.
#[test]
fn zn2_case_counts() {
    let (a, b) = (
        Zone::parse("Europe/Berlin").unwrap(),
        Zone::parse("europe/berlin").unwrap(),
    );
    assert_ne!(a, b);
    assert!(a < b);
    let set: HashSet<Zone> = [a.clone(), b, a].into_iter().collect();
    assert_eq!(set.len(), 2);
}

/// ZN-3: every shape refusal.
#[test]
fn zn3_refusals() {
    assert_eq!(Zone::parse(""), Err(TimeProblem::Empty));
    for text in [
        "/",
        "/UTC",
        "UTC/",
        "Europe//Berlin",
        "Europe/../Berlin",
        "..",
        "../etc",
        ".",
        "Europe/.hidden",
        "-Berlin",
        "_x",
        "+1",
        "Europe/Ber lin",
        "Europe\\Berlin",
        "Europe/Berlin\n",
        "Europe/Berlín",
        "Europe/Berlin:x",
        " UTC",
    ] {
        assert_eq!(Zone::parse(text), Err(TimeProblem::Character), "{text:?}");
    }
}

/// ZN-4: the limits, total 64 bytes and segment 32 bytes.
#[test]
fn zn4_limits() {
    assert_eq!(
        (ZONE_LIMITS.total_bytes, ZONE_LIMITS.segment_bytes),
        (64, 32)
    );
    assert!(Zone::parse(&"a".repeat(32)).is_ok());
    assert_eq!(Zone::parse(&"a".repeat(33)), Err(TimeProblem::TooLong));
    let two = format!("{}/{}", "a".repeat(32), "b".repeat(31));
    assert_eq!(two.len(), 64);
    assert!(Zone::parse(&two).is_ok());
    assert_eq!(Zone::parse(&format!("{two}c")), Err(TimeProblem::TooLong));
    assert_eq!(Zone::parse(&"a/".repeat(40)), Err(TimeProblem::TooLong));
}
