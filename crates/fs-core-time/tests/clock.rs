//! The port `Clock`: rows CK-1 and CK-2.
//!
//! Pattern: Conformance rows (an implementation behind the trait object).

use fs_core_time::{Clock, Utc};

struct Stopped(Utc);

impl Clock for Stopped {
    fn now(&self) -> Utc {
        self.0
    }
}

/// CK-1: a program takes the clock as a trait object and reads the instant through it.
#[test]
fn ck1_a_clock_behind_a_trait_object() {
    let clock: Box<dyn Clock> = Box::new(Stopped(Utc::from_millis(1_795_428_900_000)));
    assert_eq!(clock.now().millis(), 1_795_428_900_000);
    assert_eq!(clock.now(), clock.now());
}

/// CK-2: the port is `Send + Sync`, so a clock can be shared between threads.
#[test]
fn ck2_the_port_can_cross_threads() {
    fn shared<T: Send + Sync + ?Sized>() {}
    shared::<dyn Clock>();
}
