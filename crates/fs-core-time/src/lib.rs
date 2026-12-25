//! `fs-core-time`: the instant of the core, [`Utc`].
//!
//! An instant is stored as UTC milliseconds since the epoch and compared and sorted as a number. The canonical text is
//! `YYYY-MM-DDTHH:MM:SS.mmmZ` for the years 0 to 9999. Reading a text into an instant (RFC 3339 with an offset) is a job of the
//! formats, not of this value. Layer 0: no dependency, std only.
//!
//! Pattern: Value object.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod utc;

pub use utc::Utc;
