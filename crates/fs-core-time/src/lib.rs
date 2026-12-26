//! `fs-core-time`: the time facts of the core: the instant [`Utc`], the calendar values [`WallTime`], [`Zone`] and [`Span`], and
//! the boot-time facts [`BootId`], [`Ticks`] and the port [`TicksSource`].
//!
//! An instant is stored as UTC milliseconds since the epoch and compared and sorted as a number. The canonical text is
//! `YYYY-MM-DDTHH:MM:SS.mmmZ` for the years 0 to 9999. Reading a text into an instant (RFC 3339 with an offset) is a job of the
//! formats, not of this value. A [`WallTime`] is a local date and time without a zone, a [`Zone`] is only the checked name of
//! an IANA zone and a [`Span`] is nominal days plus exact seconds; none of them turns a wall time into an instant, because
//! that needs the rules of a zone, which belong to a port of the host. Layer 0: no dependency, std only.
//!
//! Pattern: Value object.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod boot;
mod problem;
mod span;
mod utc;
mod wall_time;
mod zone;

pub use boot::{BOOT_ID_MAX, BootId, BootIdProblem, Ticks, TicksSource};
pub use problem::TimeProblem;
pub use span::{SPAN_LIMITS, Span, SpanLimits};
pub use utc::Utc;
pub use wall_time::WallTime;
pub use zone::{ZONE_LIMITS, Zone, ZoneLimits};
