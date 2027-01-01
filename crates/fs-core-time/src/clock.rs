//! `Clock`: the port that says what time it is now.
//!
//! Pattern: Port - the host (or the clock object of a family) implements it; a program takes a `Clock` from its caller and never reads the
//! system time itself, so a test can stop the clock. The clock itself is not here: this crate holds the value `Utc` and the port, no adapter.

use crate::utc::Utc;

/// What time it is now, as an instant. One method on purpose: there is nothing to configure, and no implementation can answer in two forms.
pub trait Clock: Send + Sync {
    /// The instant now.
    fn now(&self) -> Utc;
}
