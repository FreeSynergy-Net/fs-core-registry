//! The boot-time facts: rows BT-1 to BT-5.
//!
//! Pattern: Conformance rows (the accepted and refused texts, the order and the edge of the sum, the port as an object).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use fs_core_time::{BOOT_ID_MAX, BootId, BootIdProblem, Ticks, TicksSource};

/// BT-1: a boot id is one clean line of 1 to 64 characters of `[0-9a-zA-Z-]`; the text comes back as it went in.
#[test]
fn bt1_a_boot_id_is_one_clean_line() {
    assert_eq!(BOOT_ID_MAX, 64);
    for ok in ["a", "0190-ABC-def", &"a".repeat(64)] {
        let id = BootId::parse(ok).unwrap();
        assert_eq!((id.to_string().as_str(), id.as_str()), (ok, ok));
    }
}

/// BT-2: an empty, a too long and a not clean text each have their own reason; case counts.
#[test]
fn bt2_refused_boot_ids() {
    assert_eq!(BootId::parse(""), Err(BootIdProblem::Empty));
    assert_eq!(BootId::parse(&"a".repeat(65)), Err(BootIdProblem::TooLong));
    for bad in ["a b", "a_b", "a\n", "a.b", "é", "a/b"] {
        assert_eq!(BootId::parse(bad), Err(BootIdProblem::Character), "{bad:?}");
    }
    assert_ne!(BootId::parse("A"), BootId::parse("a"), "case counts");
    assert_eq!(BootIdProblem::Empty.to_string(), "boot id is empty");
}

/// BT-3: ticks order as time, add without wrapping, and say their elapsed time.
#[test]
fn bt3_ticks_order_and_add_without_wrapping() {
    let (a, b) = (
        Ticks::since_boot(Duration::from_secs(1)),
        Ticks::since_boot(Duration::from_secs(2)),
    );
    assert!(a < b);
    assert_eq!(a.checked_add(Duration::from_secs(1)), Some(b));
    assert_eq!(
        Ticks::since_boot(Duration::MAX).checked_add(Duration::from_nanos(1)),
        None
    );
    assert_eq!(b.elapsed(), Duration::from_secs(2));
}

struct Counter(Option<u64>);

impl TicksSource for Counter {
    fn read(&self) -> Option<(BootId, Ticks)> {
        self.0.map(|s| {
            (
                BootId::parse("boot-1").unwrap(),
                Ticks::since_boot(Duration::from_secs(s)),
            )
        })
    }
}

/// BT-4: a source without a counter answers `None`; a source works as an object.
#[test]
fn bt4_a_ticks_source_works_as_an_object() {
    let none: Box<dyn TicksSource> = Box::new(Counter(None));
    assert!(none.read().is_none());
    let some: Box<dyn TicksSource> = Box::new(Counter(Some(3)));
    assert_eq!(
        some.read(),
        Some((
            BootId::parse("boot-1").unwrap(),
            Ticks::since_boot(Duration::from_secs(3))
        ))
    );
}

/// A source that moves to the next boot at each look: the id and the ticks of one answer always belong together.
struct Rebooting(AtomicU64);

impl TicksSource for Rebooting {
    fn read(&self) -> Option<(BootId, Ticks)> {
        let look = self.0.fetch_add(1, Ordering::SeqCst);
        // Boot `n` runs for `n` seconds when it is looked at: the ticks name their boot.
        Some((
            BootId::parse(&format!("boot-{look}")).unwrap(),
            Ticks::since_boot(Duration::from_secs(look)),
        ))
    }
}

/// BT-5: the trait has the one method `read`, so a boot id of one look can never come with the ticks of another: a
/// source that reboots between looks still hands out id and ticks of the same look.
#[test]
fn bt5_one_read_keeps_the_boot_id_and_the_ticks_of_one_look() {
    let source = Rebooting(AtomicU64::new(1));
    for _ in 0..5 {
        let (boot, ticks) = source.read().unwrap();
        let look: u64 = boot
            .as_str()
            .strip_prefix("boot-")
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(ticks.elapsed(), Duration::from_secs(look));
    }
}
