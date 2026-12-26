//! `fs-core-time`: the time facts of the core: the instant [`Utc`], and the boot-time facts [`BootId`], [`Ticks`] and the port
//! [`TicksSource`].
//!
//! An instant is stored as UTC milliseconds since the epoch and compared and sorted as a number. The canonical text is
//! `YYYY-MM-DDTHH:MM:SS.mmmZ` for the years 0 to 9999. Reading a text into an instant (RFC 3339 with an offset) is a job of the
//! formats, not of this value. Layer 0: no dependency, std only.
//!
//! Pattern: Value object.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod boot;
mod utc;

pub use boot::{BOOT_ID_MAX, BootId, BootIdProblem, Ticks, TicksSource};
pub use utc::Utc;
